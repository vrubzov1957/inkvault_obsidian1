# InkVault iteration 100 worklog

Date: 2026-10-27
Branch: `feat/secured-vault-20261027` (iteration 99 is committed as `77e079a`; iteration 100 is the
uncommitted tree on top of it).
Report: `docs/iteration_reports/inkvault-iteration-100-report.md`

## 0. What this iteration inherits

Iteration 99 shipped the storage boundary, the SQLCipher cache, the `oxcrypt-core` gate and the
editor data plane. The next developer then began iteration 100 — vendoring `oxcrypt-core` under
`vendor/`, the passphrase-carrying switch, `crates/app/src/ui/window/encrypted_ui.rs`, the landing
wizard, the watcher that can be stopped before the container lock is released — and stopped in the
middle of one question: *where does gpui match a keybinding, and does `Cmd+V` in the prompt reach the
note behind it?* He had no Rust toolchain, so nothing was compiled, formatted or linted, and the
answer was left open.

This session had a working toolchain (rustup 1.98.0 through `scripts/cargo_toolchain.sh`) and
finished the iteration: the build, the gates, the one functional gap he was investigating, and the
documentation.

## 1. Task list and readiness criteria (final state)

| # | Task | Ready when | State |
|---|---|---|---|
| 1 | `spawn_workspace_switch` takes `Option<Zeroizing<String>>`; `advance_pending_vault_switch` carries it | compiles; a switch into an encrypted container without a password shows the prompt | **done** — `mod.rs` `PendingVaultSwitch.passphrase`, `request_vault_switch_with_passphrase`, `prepare_workspace_with_passphrase` |
| 2 | `LockVault` action: command, handler, menu/status entry | action exists, is bound and dispatched, audit passes | **done** — `commands.rs`, `on_lock_vault`, `app_menu.rs`, document `⋯` menu, `Protected` chip |
| 3 | `on_key_down` routes to `handle_unlock_key` / `handle_move_picker_key` | Escape/Enter/backspace act on the dialog, inert when none is open | **done** — first branch of `on_key_down` |
| 4 | `EntityInputHandler` routes printable input to the prompt | typing appends; the editor never receives it | **done** for text, **and completed here for the chords** — see §3 |
| 5 | Landing wizard "Create protected vault" | parent + name + password + confirmation + warning, then the vault opens | **done** — `landing.rs` `CreateEncryptedState`, `render_create_encrypted`, own `EntityInputHandler` |
| 6 | Encrypted Move → logical picker | picker opens, commit goes through `VaultStorage`, self/descendant refused | **done** — `MovePickerState`, `finish_move_to_folder` shared with the native picker |
| 7 | Watcher/poller lifetime | poll loop exits within one short slice; `Drop` cannot hang | **done** — `WatcherService::stop(true)` joins only the encrypted branch; 100 ms slices |
| 8 | Compile | `fmt-check`, `clippy`, `test`, `audit-source`, `audit-encrypted-vault`, `deny` pass with `--locked` | **done except `deny`** — not installed here; see §6 |

## 2. Code map

| Area | Files | Relevance |
|---|---|---|
| Vault switch | `crates/app/src/ui/window/mod.rs` (`request_vault_switch*`, `spawn_workspace_switch`, `PendingVaultSwitch`) | task 1 |
| Encrypted UI | `crates/app/src/ui/window/encrypted_ui.rs` | tasks 2–4, 6; `SecretLine`, unlock prompt, Move picker, `lock_vault`, `flush_encrypted_state` |
| Clipboard/action routing | `mod.rs` (`on_copy`, `on_cut`, `on_paste`, `on_paste_plain_text`, `on_select_all`, `on_undo`, `on_redo`, `formatting_targets_editor`) | task 4 — the gap this session closed |
| Landing | `landing.rs` (`CreateEncryptedState`, `render_create_encrypted`, `impl EntityInputHandler for LandingWindow`) | task 5 |
| Bootstrap | `bootstrap.rs` (`create_encrypted_workspace`, `finish_encrypted_workspace`, typed error mapping) | tasks 1, 5 |
| Provider | `crates/core/src/vault/storage/{cryptomator,oxcrypt}.rs`, `vendor/oxcrypt-core/` | KDF bounds, adapter boundary |
| Storage | `crates/core/src/vault/storage/{plain,import_export,types}.rs`, `search-index/src/{reader,writer}.rs` | lint fixes only |
| Audits | `scripts/source-audit.sh` (four new guards), `scripts/audit-encrypted-vault.sh` (KDF guard corrected) | task 8 |

## 3. Hypotheses (checked ⇒ result)

1. **`cargo check --workspace --all-targets` failed on the vendored crate's `include_str!` fixtures.**
   ⇒ **verified fixed**: `exclude = ["vendor/oxcrypt-core"]` in the root manifest. `cargo metadata`
   no longer lists it as a member, and the check passes with `--locked`.
2. **`--locked` was unverifiable in iteration 99.** ⇒ **verified**: `Cargo.lock` resolves the vendored
   graph; `cargo check/clippy/test --locked` all run.
3. **`Cmd+V` in the unlock prompt pastes into the note behind it.** ⇒ **verified true, and fixed.**
   gpui 0.2.2 `Window::dispatch_key_event` matches the keymap *first* (`dispatch_key`) and only falls
   through to `dispatch_keystroke`/`on_key_down`/text input when no binding matched. The prompt lives
   inside the workspace entity, so `Paste`/`Copy`/`Cut`/`SelectAll` were dispatched on the workspace
   and ran the editor's handlers. Fixed by the predicate `encrypted_dialog_owns_keyboard()`.
4. **The `select_all` and `clear` methods written in `encrypted_ui.rs` were dead code.** ⇒ **verified**
   (`-D warnings` failed on them) and they are now the two halves of the `Cmd+A`/cancel path.
5. **Clippy was red at baseline.** ⇒ **verified**: eight lints in iteration-99 code
   (`cryptomator_provider.rs`, `storage_contract.rs`, `search-index/{reader,writer}.rs`,
   `spelling/worker.rs`, `landing.rs`, `overlays.rs`, `mod.rs`) plus two dead-code warnings in
   `encrypted_ui.rs`. All fixed; the vendored crate keeps two `dead_code` warnings of its own and is
   not patched for them (it is third-party code, and `-D warnings` does not apply to dependencies).
6. **`cargo fmt` had never been run on the uncommitted tree.** ⇒ **verified**: `fmt --check` failed
   with diffs in `encrypted_ui.rs`, `landing.rs` and `mod.rs`. Running it also broke four audit
   guards that pinned *wrapping* — see §5.
7. **The encrypted-vault audit's KDF guard was written for a misreading of the format.** ⇒ **verified**:
   the guard pinned `10..=18` while the adapter checks N in `1024..=262_144`. The vendored source is
   explicit (`scrypt_cost_param: i32 << log2_n`, "standard Cryptomator default is 32768"), so the
   adapter is right and the guard and the iteration-99 prose were wrong. Corrected in both.
8. **The vendored snapshot really is the recorded upstream commit.** ⇒ **verified** against the clone
   the previous developer left in `tmp/oxcrypt-upstream`: `git diff --stat 50e49e8 916864f --
   crates/oxcrypt-core` is empty, `git archive 50e49e8 crates/oxcrypt-core | shasum -a 256` is
   `a7a37f98…769e4` (the value in `UPSTREAM.md`), and the only file differences are the two
   documented local patches plus `LICENSE`/`UPSTREAM.md`.

## 4. Plan and state

- [x] 4.1 Unblock the build: vendor targets, `Cargo.lock`, dead code.
- [x] 4.2 Task 1 — passphrase through the switch.
- [x] 4.3 Task 2 — `LockVault` command, dispatch, menu, indicator.
- [x] 4.4 Tasks 3–4 — keyboard and text routing, **plus the keymap-level chords** (§3.3).
- [x] 4.5 Task 5 — landing wizard.
- [x] 4.6 Tasks 6–7 — Move picker, watcher lifetime.
- [x] 4.7 `UPSTREAM.md` (verified, unchanged), i18n (already green), ADR-0203…0205, CHANGELOG.
- [x] 4.8 Gate run, recorded in §6.
- [x] 4.9 Report.

## 5. Decisions, risks, do-not-break

- The editor stays ignorant of the crypto: `VaultStorage` is the only contract the window/editor
  touch, and `oxcrypt_core` is imported by exactly one file. A provider swap must not need an editor
  refactor (ADR-0200, ADR-0202).
- No password reaches settings, logs, notices, the index or the clipboard. `Zeroizing<String>` only;
  copy and cut are refused on a password line (ADR-0203).
- The plain-vault path keeps its behaviour: `finish_move_to_folder` is the shared commit point, and
  the native picker still serves plain vaults (ADR-0205).
- **Do not pin rustfmt's wrapping in an audit guard.** Four guards broke when the tree was first
  formatted (`reconcile APIs re-exported`, `move uses storage-aware identity-preserving reconcile`,
  `plain trash uses OS Trash…`, and `Iteration 48 find paste…`). Three were rewritten to compare
  whitespace-collapsed text; the fourth sliced a function by a 1200-character budget and now slices
  to the next `fn`. This is the failure mode the guard-authoring skill calls out, and it cost the
  iteration one full audit cycle.
- **ADR-0165's guard overreached.** It asserted `not Path("vendor").is_dir()` under the message "the
  vendored tree was removed". ADR-0165 removed the vendored *gpui patch*; handbook §1.2/§18.2
  requires a vendored `oxcrypt-core`. The guard now pins `vendor/gpui` and the absence of
  `[patch.crates-io]`, which is what the ADR decided.
- Repository hygiene: the previous developer's upstream clone in `tmp/oxcrypt-upstream` (a nested git
  repository, which fails the "no nested git directory" guard) was verified against the vendored
  snapshot and then moved out of the tree to `/tmp/oxcrypt-upstream-verified`. An empty
  `fixtures/search-eval/corpus/#U0440…` directory left by an earlier extraction was removed.

## 6. Verification journal

| Command | Result | Note |
|---|---|---|
| `bash scripts/cargo_toolchain.sh --run check --workspace --all-targets --locked` | passed | 2 `dead_code` warnings from the vendored crate only |
| `… fmt --all -- --check` | passed | after `fmt --all`; the tree had never been formatted |
| `… clippy --workspace --all-targets --locked -- -D warnings` | passed | after 10 lint fixes (8 pre-existing) |
| `… test --workspace --locked` | passed | 1213 tests across all suites; includes the four new `SecretLine` tests |
| `python3 -S scripts/i18n_catalog.py --check` / `--coverage` | passed | 727 ids, one catalog |
| `bash scripts/audit-encrypted-vault.sh` | passed | KDF guard rewritten and probed (4 mutations) |
| `bash scripts/source-audit.sh` | passed | `PASS=994 FAIL=0`, including four new iteration-100 guards, probed (§7) |
| `cargo deny check` | **not run** | `cargo-deny` is not installed here (`just bootstrap` installs it); never reported as passing |

## 7. Guard probes

The four new guards were proven non-vacuous with `guard_probe.py` (mutate → the named guard must
fail → restore → it must pass). Cases: `cases.iteration-100.json` beside the skill — **13 cases, 13/13
non-vacuous**, covering the paste/copy/cut/select-all/formatting routing, the Lock order (flush,
`stop(true)`, `put_private_state("session", …)`, the dirty-document refusal), the Move picker
(`begin_logical_move`, the shared `finish_move_to_folder`, the descendant refusal) and the
documentation bundle (renaming ADR-0204 aside).

Two cases needed a second pass, and both are the same lesson: **the anchor must name the whole
decision, not one of its call sites.** `self.paste_into_unlock_prompt(&text, cx);` occurs twice — the
plain and the rich paste path — so the case had to set `"all": true` and mutate both; and the copy/cut
guard is a shared `if … return;` prefix, which the harness refuses to mutate unless `all` is set for
the same reason. The harness caught both as `PROBE BUG` rather than reporting a vacuous guard, which is
the behaviour that makes the probe trustworthy.

The KDF guard in `audit-encrypted-vault.sh` has no `check` shape, so it was probed with a four-mutation
script (`bound widened`, `power-of-two test dropped`, `r unchecked`, `p unchecked`); all four fail the
audit and the restored tree passes.
