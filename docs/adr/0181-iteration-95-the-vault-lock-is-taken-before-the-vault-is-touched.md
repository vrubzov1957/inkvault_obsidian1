# ADR-0181: Iteration 95 — the vault lock is taken before the vault is touched, and the holder names itself

- Status: Accepted
- Date: 2026-10-24

## Context

Opening a vault in a second InkVault process could overwrite the first one's database. The lock that
was supposed to prevent this existed, was correct, and was taken in the right place *relative to the
session* — but not relative to the **metadata**.

Both open paths did this:

```rust
let metadata = ensure_metadata(&root)?;              // writes vault.json
let lock = VaultInstanceLock::acquire(&root)?;       // refuses only after that write
```

`ensure_metadata` is not a read. It stamps the schema version, normalises the presentation fields and
writes `vault.json` back. So the second instance's *first* act on a vault another process held was to
rewrite that process's settings file, and only then discover it should not have been there. The
window the reader saw ("coffins by default") was the symptom; the ordering was the cause.

Two things were also missing for the reader, and they are the reason the fix is larger than a
two-line reorder:

- The refused instance could say *that* the vault was busy, but not *who* held it, so "switch to that
  window" had nothing to act on.
- The landing screen and the vault picker offered a vault that was already open with no indication,
  which is how a reader arrives at the refusal in the first place.

## Decision

**The lock is acquired before anything reads or writes the vault, and the holder publishes who it is.**

1. `prepare_external_and_open` and `prepare_workspace_internal` acquire the lock first and call
   `ensure_metadata` second. A refused instance has then touched nothing.
2. `VaultInstanceLock::publish_owner` writes `owner.json` beside `vault.lock` in the per-vault cache
   directory: `{ pid, activation_port, activation_token }`. `Drop` removes it, and only if this handle
   published it, so a refused probe never deletes the holder's record.
3. `VaultOwner::can_activate()` is the single predicate for "this record is worth asking": a pid alone
   is not, because a build that publishes no endpoint cannot be asked to come forward and the UI must
   offer "close it there" instead of a button that does nothing.
4. `CoreError::VaultBusy { owner: Option<VaultOwner> }` carries the record, so "busy" and "busy, and
   here is who" are one error rather than a second probe racing the first.
5. `vault_owner_if_busy(root)` is the read-only probe the landing screen and the picker use. It takes
   a **shared** lock and releases it, which proves exclusivity is free without taking it, and it never
   creates `vault.lock` — a probe on a vault nobody opened must leave no trace, or every landing
   window would litter the cache directory of every recent vault.

**One process per vault stays the design.** Several processes, each with a *different* vault, are
untouched: the lock is per vault root, keyed by `vault_key(root)`, and nothing in this change is
process-global.

Rejected alternatives:

- **A process-global "InkVault is running" guard.** It would break the reader's stated workflow of
  running two windows on two vaults side by side, and it answers a question nobody asked.
- **`O_EXCL` on a pid file instead of an advisory lock.** A pid file survives a crash, so the next
  launch has to guess whether the pid is alive and whether it is the same process — the classic
  stale-lock problem, solved by the OS already.
- **Refusing at the metadata layer** (a version stamp that says "in use"). Same write-before-check
  defect one level down, and it puts a mutable field where an invariant belongs.
- **Retrying the lock with a timeout.** The answer is never going to become "yes" while the other
  window is open; a spinner would only delay the honest refusal.

## Consequences

- A second instance on a held vault performs **no write at all** before refusing. The regression is
  pinned by `a_held_vault_is_busy_and_names_its_owner`, which also asserts the unnamed case (busy, no
  record yet) and the probe case (`probing_an_unopened_vault_writes_nothing`).
- `owner.json` is a claim about a live process, so it is only ever written by the lock holder and
  removed by the same handle. A crashed holder leaves it behind; the lock is released by the kernel,
  so the probe answers "free" and the stale file is ignored rather than trusted.
- The landing screen can now say "this vault is open in another InkVault window" and offer a real
  action, and the picker can mark a recent vault as open elsewhere before the reader clicks it.
- The owner record is the interface between this decision and [ADR-0182](0182-iteration-95-a-refused-window-asks-the-holder-over-a-loopback-socket.md),
  which is what the port and token are for.
