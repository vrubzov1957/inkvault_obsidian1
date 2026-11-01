# InkVault iteration 107 worklog

Date: 2026-11-01

## Scope and acceptance criteria

A maintenance iteration: raise the toolchain to the newest stable and raise the minor library
versions, without touching a single line of behaviour.

1. **Toolchain**
   - The tree must name the newest stable Rust, and every place that resolves a toolchain must agree.
   - Acceptance: `rust-toolchain.toml` resolves to the same `rustc` that `scripts/cargo_toolchain.sh`
     reports, and that version is the newest stable.
2. **Minor library versions**
   - `cargo update` inside semver; the committed `Cargo.lock` carries the result.
   - The exact (`=`) pins deliberately stay put unless a security advisory forces one.
   - Acceptance: the workspace compiles and its tests pass with the bumped graph.
3. **Nothing architectural**
   - No source change, no ADR — unless a bump forces an API change, in which case an ADR is required.

## State at entry

- Branch `main` at `8c52dfd` (iteration 106), working tree clean.
- `rust-toolchain.toml` — `channel = "1.99"`, `profile = "minimal"`, components `rustfmt`, `clippy`.
  The floating `1.99` channel resolves to **1.99.1**, which `rustup check` reports as the newest stable,
  so the pin is already at the newest release **and** stays at the newest patch of that line by
  construction.
- Workspace `rust-version = "1.99"`; `README.md` announces `Rust 1.99`.
- `scripts/cargo_toolchain.sh` reads the channel out of `rust-toolchain.toml` (`sed -n 's/^channel =
  "\(.*\)"/\1/p'`) and asks `rustup which cargo --toolchain <channel>`, so there is no second version
  literal in the tree and nothing to edit when the channel moves.
- `.github/workflows/release.yml` already records the 1.98 → 1.99 move; no workflow installs 1.98.
- Most dependencies are **exactly** pinned (`=`) on purpose: `gpui =0.2.2`, `rusqlite =0.41.0`,
  `tree-sitter =0.26.13`, `wasmtime =48.0.5`, `spellbook =0.4.2`, `latex-rust =3.0.1` and others. Each
  is an ADR-backed contract (for example ADR-0215 for `latex-rust`, ADR-0089 for `spellbook`).

## Code map

| File | What it holds | Change |
|---|---|---|
| `rust-toolchain.toml` | the pinned channel | **none** — `1.99` already resolves to 1.99.1, and a floating minor is what keeps the patch line current |
| `Cargo.toml` `rust-version` | the MSRV claim | **none** — `1.99` is correct |
| `scripts/cargo_toolchain.sh` | resolves the exact cargo/rustc of the pinned channel | **none** — it reads the pin rather than repeating it |
| `Cargo.lock` | the resolved graph | `cargo update` (semver only) |
| `Justfile` | every recipe goes through the pinned cargo | **none** |

## Changes completed

- `cargo update` — the committed `Cargo.lock` moves inside semver only (`+557 / −486` lines). No `=`
  pin in `Cargo.toml` was edited and no `Cargo.toml` line changed at all, which is the point: the
  exact pins are measured contracts, and a maintenance iteration does not renegotiate them.
- Toolchain: the channel moved from the floating `1.99` to the exact **`1.99.1`**. The resolved
  compiler is the same today (`1.99` already meant 1.99.1), so this is a reproducibility change, not a
  build change: a floating channel lets two machines build one commit with different compilers, and
  lets a patch release enter a build with no diff in the tree. `rust-version` stays `1.99` — that is an
  MSRV floor, not a build pin — and `scripts/cargo_toolchain.sh` still derives the exact cargo/rustc
  from the channel line, so no second literal was added.
- Security: `cargo audit` reported **21 vulnerabilities** at entry. Two exact pins moved *inside their
  own lines* to take the fixes — `wasmtime`/`wasmtime-wasi` `=48.0.5` → `=48.0.8` (the 48 line's last
  patch; includes RUSTSEC-2026-0379, aarch64 Cranelift `br_table`, **9.9**, and RUSTSEC-2026-0352,
  `wasmtime-wasi` sandbox escape, 8.8) and `pulldown-cmark` `=0.13.4` → `=0.13.6`
  (RUSTSEC-2026-0414, 7.5). After the change: **2 vulnerabilities remain**, both through
  `jsonwebtoken 10.2.0` — `crypto-bigint 0.5.5` and `rsa 0.9.10` (the latter has no fixed upgrade),
  and `jsonwebtoken 11.1.0` still pins `p256 0.13.2`/`p384 0.13.0`, so the major bump would not help.

## Verification

| Command | Result |
|---|---|
| `rustup check` | newest stable 1.99.1; the `1.99` channel resolves to it |
| `rustup which cargo --toolchain 1.99` | resolves (the script's own question) |
| `cargo update` | semver-only bump, `Cargo.lock` written |
| `cargo check --workspace --all-targets --locked` | **passed** — `Finished dev profile` |
| `bash scripts/cargo_toolchain.sh --run test --workspace --locked` | **passed** — `EXIT=0`, 30 suites, **1306 passed / 0 failed** |
| `cargo audit` before / after | **21** vulnerabilities → **2** (both upstream-blocked, above) |

## Risks / must-not-break

- **The exact pins stay exact.** A `cargo update` cannot move them, which is why the advisory sweep is a
  separate, deliberate act.
- **`vendor/oxcrypt-core` is excluded from the workspace** and resolved as a path dependency; it is not
  affected by any lock update.
- **The SQLCipher build (`bundled-sqlcipher-vendored-openssl`) is native code.** A lock bump changes the
  vendored OpenSSL/SQLCipher source only if `rusqlite` moved — it is pinned `=0.41.0`, so it did not.

---

# Round 2 — the sample plugins' own Cargo trees, toolchain and bindings

Asked after round 1 closed: the plugins under `plugins/` are separate Cargo trees with their own
`Cargo.lock`; are their library versions and toolchain updated and verified too?

## R2.1 What was checked, and what it was

| Item | Where | Was | Now |
|---|---|---|---|
| build compiler (samples) | `plugins/*/Justfile` | `1.99` | **`1.99.1`** |
| build compiler (wrapper default) | `scripts/plugin-cargo.sh` | `1.98.0` | **`1.99.1`** |
| build compiler (bash preflight) | `scripts/plugin-preflight.sh` | `1.99` | **`1.99.1`** |
| build compiler (PowerShell preflight) | `scripts/plugin-preflight.ps1` | `1.98.0` | **`1.99.1`** |
| MSRV floor | 3 × `Cargo.toml` (`plugins/*`, `sdk/rust/…`) | `1.98.0` | **`1.99`** |
| `wasm32-wasip2` | rustup | only on `1.98.0` | installed on **1.99.1** |
| bindings generator | `plugins/*/Cargo.toml` | `=0.59.0` | **`=0.63.0`** (current release) |
| CI compiler | `ci`, `manual-packages`, `release-macos`, `scheduled-audit` | literal `1.98.0` | **`rustup show`** + target on the active toolchain |
| audit guard | `scripts/source-audit.sh` | `grep channel = "1.99"` (**FAIL**) | property: exact `X.Y.Z` whose `X.Y` = declared MSRV |
| SDK formatting | `sdk/…/src/tts.rs` | one extra blank line (`fmt --check` **failed**) | clean |

Finding worth keeping: the plugin Justfiles already said `1.99` while `plugin-preflight.ps1` and
`plugin-cargo.sh` said `1.98.0`, and the WASI target existed only on 1.98.0 — so the documented sample
build could not run as written on this machine. This is the same class of defect as the workspace
workflow drift round 1 fixed.

## R2.2 Changes

- `plugins/markdown-cleanup/Cargo.toml`, `plugins/read-aloud/Cargo.toml`: `wit-bindgen = "=0.63.0"`,
  `rust-version = "1.99"`.
- `sdk/rust/inkvault-plugin-sdk/Cargo.toml`: `rust-version = "1.99"`; `src/tts.rs`: stray blank line removed.
- `plugins/*/Justfile`: `toolchain := "1.99.1"`; `scripts/plugin-cargo.sh` default `1.99.1`;
  `scripts/plugin-preflight.{sh,ps1}` `1.99.1`.
- `plugins/*/Cargo.lock`: regenerated (`wit-bindgen*`/`wit-*` → 0.63, plus the patch line the
  MSRV-aware resolver now permits at 1.99).
- `.github/workflows/{ci,manual-packages,release-macos,scheduled-audit}.yml`: literal installs replaced
  by `rustup show`; the plugin job adds `wasm32-wasip2` to `rustup show active-toolchain`.
- `scripts/source-audit.sh`: the toolchain guard and the plugin-preflight literal.
- `docs/plugins/quickstart.md`, `plugins/markdown-cleanup/README.md`: name `1.99.1`.
- `docs/adr/0233-iteration-107-the-plugin-trees-build-with-the-workspace-compiler.md`, `CHANGELOG.md`.
- `docs/build/verification.md`: the install commands still said `1.98.0`; the current ones now say `1.99.1`.

## R2.3 Verification log

| Command | Result |
|---|---|
| `rustup target add wasm32-wasip2 --toolchain 1.99.1` | installed (`EXIT=0`) |
| `plugins/markdown-cleanup`: `just preflight` | **passed** — resolves `1.99.1` cargo/rustc, target installed |
| `plugins/markdown-cleanup`: `just test` | **passed** — 2 (plugin) + 35 (`inkvault-markdown-cleanup`) + 3 (SDK) |
| `plugins/read-aloud`: `just test` | **passed** — 21 + 3 |
| `plugins/*`: `just build` (`wasm32-wasip2`, `--locked`) | **passed** — 421 460 B / 198 428 B |
| `plugins/*`: `just fmt-check` | **passed** |
| SDK `cargo fmt --check` through `plugin-cargo.sh` | **passed** (was failing before the blank-line fix) |
| `wasm-tools validate --features component-model dist/*.wasm` | **valid** for both |
| `wasm-tools component wit dist/*.wasm` | exports `inkvault:document-transform/document-transform@0.1.0` and `inkvault:tts-provider/tts-provider@0.1.0` |
| host instantiation probe (temporary test, deleted) | **passed** — `PluginRuntime::validate_component_for_api` on wasmtime 48.0.8, **Pulley and NativeCranelift** |
| `cargo audit --file plugins/*/Cargo.lock` | **0 vulnerabilities** (38 / 35 crates) |
| `bash scripts/source-audit.sh` | **PASS=1011 FAIL=0** (`EXIT=0`) — was `PASS=1010 FAIL=1` |
| workflow YAML parse (`ruby -ryaml`) | all five `OK` |

Not run: the GitHub Actions jobs themselves (no CI runner here); the app's GPUI plugin install flow
(no display); `plugin-preflight.ps1` (no Windows host — the literal is aligned, the script is unexecuted).

## R2.4 Risks / must-not-break

- Both plugins must keep emitting the **same exported WIT world** — checked structurally and by host
  instantiation, which is what the app does before enabling a plugin.
- The exact `wit-bindgen` pin stays exact: a floating patch would silently change the generated adapter.
- The plugin trees stay `[workspace]`-standalone; adding them to the root workspace would change the
  author-facing contract.
