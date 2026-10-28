# InkVault iteration 100 report

- **Status: PARTIAL**
- Date: 2026-10-27
- Branch: `feat/secured-vault-20261027` (iteration 99 is `77e079a`; iteration 100 is the tree on top)
- Worklog: `docs/working/inkvault-iteration-100-worklog.md`

## Summary

Iteration 99 made an encrypted vault readable. Iteration 100 makes it a vault the reader can
**create, open, use and close**, and it closes the one question the previous session left open — where
gpui matches a keybinding, and whether `Cmd+V` in the passphrase prompt reaches the note behind it.
The answer was yes: `Window::dispatch_key_event` dispatches the keymap action *before* it ever
considers `on_key_down` or text input, so `Paste`/`Copy`/`Cut`/`SelectAll` ran the editor's handlers
while the prompt was up. That is now routed by a single predicate, `encrypted_dialog_owns_keyboard()`.

The architecture the user asked for is intact: the editor knows nothing about cryptography,
`VaultStorage` is the only storage contract the window touches, and `oxcrypt_core` is imported by
exactly one file. Swapping the provider is a change in one adapter plus one factory, not an editor
refactor.

Status is **PARTIAL**, not DONE, for a reason outside this machine: official-client interoperability
(handbook §1.3, §15.2) was not run, and `cargo-deny` is not installed here. Every gate that can run
locally is green.

## Where the password lives

- **Nowhere on disk.** The passphrase exists only as a `Zeroizing<String>`: in the pending vault
  switch, in the unlock prompt's `SecretLine`, and in the `unlock` call. It is never written to
  settings, logs, notices, the search index, the SQLCipher cache or the clipboard (`Cmd+C`/`Cmd+X` are
  refused on a password line, ADR-0203).
- **What is on disk** is `masterkey.cryptomator` — the vault master key wrapped by scrypt(N, r=8, p=1)
  with a random salt. The unwrapped `MasterKey` lives inside the provider's `VaultOperations` for the
  life of the open vault and never leaves it except through the scoped, zeroizing cache-key callback.
- **Another machine** opening the same container needs the same passphrase. There is no key escrow,
  no device pairing and no sync of the secret: copy the directory and you have copied ciphertext.
- **A different password** does not partially work. `extract_master_key` fails, the adapter returns
  `StorageError::AuthenticationFailed`, and nothing in the container is mutated — the files are simply
  unreadable, and the prompt comes back with the typed error rather than a half-open vault. This is
  the honest failure mode for "a file encrypted with a different password": it is not a locked file,
  it is not the file you can see.

## What changed

1. **The landing screen creates protected vaults.** Parent folder, name, password, confirmation, the
   20-code-point rule, the no-recovery warning and its acknowledgement are one modal form. Nothing is
   written until Create is pressed; the window is replaced only after creation, a format-8 self-check,
   the atomic rename and the reopen have all succeeded.
2. **The unlock is a first-class switch, not an error path.** `PendingVaultSwitch` and
   `spawn_workspace_switch` carry an `Option<Zeroizing<String>>` into
   `bootstrap::prepare_workspace_with_passphrase`, so switching into a container asks for the password
   instead of failing, and a failed unlock returns the prompt with the reason attached.
3. **The dialogs own the keyboard** (ADR-0203). The unlock prompt and the logical Move picker are
   consulted before the lightbox and every other surface. Printable input goes to the prompt through
   `EntityInputHandler`; `Cmd+A` selects the line, `Cmd+V` pastes into it (dropping line breaks instead
   of folding them), `Cmd+C`/`Cmd+X` are refused, and `Undo`/`Redo` plus every Markdown formatting
   command are inert while a dialog is open.
4. **`LockVault` is a domain command.** It refuses while any document is dirty, saving, conflicted,
   missing or errored; otherwise it writes session and decorations into SQLCipher private state,
   flushes the index, joins the watcher that holds the decrypted handle, and only then replaces the
   window with the landing screen. Reachable from the application menu, the document `⋯` menu and a
   persistent "Protected" indicator in the topbar.
5. **Move in an encrypted vault asks the tree, not the OS** (ADR-0205). The system picker can only
   name ciphertext directories, so the in-app picker lists decrypted folders, refuses a move into the
   item itself or a descendant, and commits through the same `finish_move_to_folder` the native picker
   uses — so a plain vault keeps its old behaviour.
6. **The provider is vendored as a path dependency, and `scryptCostParam` is N** (ADR-0204).
   `vendor/oxcrypt-core` is excluded from the workspace (its benches `include_str!` upstream fixtures
   that the snapshot does not carry), and the KDF is validated as a power of two in
   `1024..=262_144` with `r = 8`, `p = 1`. The iteration-99 claim of `log2(N)` in `10..=18` was wrong
   in the prose, the ADR and the audit guard; all three are corrected.
7. **The watcher can be stopped.** `WatcherService::stop(true)` joins only the encrypted poller, whose
   loop uses 100 ms slices, so `Drop` and `LockVault` cannot hang on a sleeping thread.
8. **The gates actually run.** The tree had never been formatted and carried ten clippy findings, eight
   of them from iteration-99 code. Both are fixed, `Cargo.lock` resolves the vendored graph, and
   `--locked` is verified rather than assumed.

## Changed files

- `crates/app/src/ui/window/encrypted_ui.rs` (new) — unlock prompt, `SecretLine`, logical Move picker,
  `lock_vault`, `flush_encrypted_state`, `encrypted_dialog_owns_keyboard()`, clipboard entry points,
  and four unit tests for the secret line.
- `crates/app/src/ui/window/mod.rs` — passphrase through `PendingVaultSwitch`/`spawn_workspace_switch`;
  clipboard and formatting action routing; `LockVault` handler.
- `crates/app/src/ui/window/landing.rs` — create-protected-vault wizard and its input handler.
- `crates/app/src/bootstrap.rs`, `crates/app/src/commands.rs`, `crates/app/src/platform/app_menu.rs`,
  `crates/app/src/ui/window/lifecycle_helpers.rs`, `crates/app/src/platform/paths.rs` — creation and
  switch plumbing, command registration, menu entry, typed error mapping.
- `crates/core/src/vault/storage/{cryptomator,oxcrypt,plain,import_export,types}.rs`,
  `crates/core/src/vault/scan.rs`, `crates/core/src/save/{mod,worker}.rs`,
  `crates/search-index/src/{reader,writer}.rs`, `crates/app/src/spelling/worker.rs`,
  `crates/app/src/ui/window/overlays.rs`, `crates/core/tests/{cryptomator_provider,storage_contract}.rs`
  — clippy and formatting fixes; no behaviour change.
- `Cargo.toml` — `exclude = ["vendor/oxcrypt-core"]`.
- `scripts/source-audit.sh` — four new iteration-100 guards (clipboard routing, Lock order and flush,
  the Move picker, the documentation bundle) plus repairs to five guards that had pinned rustfmt
  wrapping or an overreaching path assumption.
- `scripts/audit-encrypted-vault.sh` — the KDF guard now pins the whole condition instead of a literal
  range that encoded the wrong interpretation.
- `crates/app/assets/locales/ru.json` — the new strings.
- `docs/adr/0203-*`, `docs/adr/0204-*`, `docs/adr/0205-*`, `docs/adr/README.md`, `CHANGELOG.md`,
  `docs/working/inkvault-iteration-100-worklog.md`, this report.

## Checks

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | passed |
| `cargo check --workspace --all-targets --locked` | passed |
| `cargo test --workspace --locked` | passed (1213 tests, 0 failed) |
| `python3 -S scripts/i18n_catalog.py --check` / `--coverage` | passed (727 ids) |
| `bash scripts/audit-encrypted-vault.sh` | passed; its KDF guard proven with four mutations |
| `bash scripts/source-audit.sh` | `PASS=994 FAIL=0`; the four new guards proven non-vacuous, 13/13 probe cases |
| `cargo deny check` | **not run** — `cargo-deny` is not installed here; never reported as passing |

Toolchain: rustup 1.98.0 through `scripts/cargo_toolchain.sh`, macOS (aarch64). Linux and Windows
builds were not run.

## Remaining blockers

- **Provider interoperability is unproven.** Handbook §1.3/§15.2 require a bidirectional fixture
  matrix against the official Cryptomator client. The vendored snapshot is verified byte-for-byte
  against upstream commit `50e49e8` (`a7a37f98…769e4`), and a Format 8 create/reopen round-trip plus a
  wrong-password non-mutation test pass — but that is self-consistency, not interoperability. The
  provider is **not release-approved**.
- **`cargo deny check`** and the dependency/licence review did not run.
- **Import is not a user flow.** The storage layer can import, but no window action reaches it, for
  plain or encrypted vaults alike; it stays on the list for a later iteration.
- **Interoperability and cross-platform verification** of SQLCipher/FTS5 must happen on Linux and
  Windows before release.
- **A password change / rekey flow** does not exist. Changing the passphrase means creating a new
  container and moving items through the in-app Move, which is correct but unkind.

## Next actions

1. Vendor nothing further; instead build the official-client fixture matrix (§15.2) on a machine with
   the Cryptomator CLI available, and run the bidirectional check.
2. Install `cargo-deny` via `just bootstrap`, run `cargo deny check`, `cargo tree -d`, and refresh the
   third-party notices.
3. Wire Import onto `VaultStorage` behind one command so both vault kinds get it, then test the
   encrypted path end to end (import → scan → index → search hit).
4. Run the full gate set on Linux and Windows.
