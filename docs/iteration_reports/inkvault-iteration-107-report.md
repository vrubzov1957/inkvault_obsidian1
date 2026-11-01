# InkVault iteration 107 report

- **Status: SUCCESS**
- Date: 2026-11-01
- Worklog: `docs/working/inkvault-iteration-107-worklog.md`

## Summary

A maintenance iteration: the toolchain is now pinned to an exact release, the dependency graph was
raised inside semver, and the 2026-10 advisory batch was taken. `cargo audit` went from **21
vulnerabilities to 2**, and both remaining ones are upstream-blocked and stated rather than suppressed.

## What changed

1. **Toolchain — pinned exactly to `1.99.1`.**
   - `rust-toolchain.toml` `channel`: `"1.99"` → **`"1.99.1"`** (the newest stable per `rustup check`).
   - The current build is unchanged — `1.99` already resolved to 1.99.1 — but a floating channel lets
     two machines build the same commit with different compilers and lets a patch release enter a
     build with no diff in the tree. Applications pin; libraries keep an MSRV.
   - `Cargo.toml` `rust-version` stays `1.99` because that is an **MSRV floor**, not a build pin.
   - `scripts/cargo_toolchain.sh` still reads the one channel line and asks `rustup which cargo
     --toolchain <channel>`, so there is no second version literal to keep in step.

2. **Security fixes taken (two exact pins moved inside their own lines).**
   - `wasmtime` and `wasmtime-wasi`: `=48.0.5` → **`=48.0.8`** — the last patch of the 48 line, first
     with every fix from the 2026-10 batch: RUSTSEC-2026-0379 (aarch64 Cranelift `br_table` to the
     wrong target, **9.9 critical**), RUSTSEC-2026-0352 (`wasmtime-wasi` sandbox escape via symlink
     rename, 8.8), plus the medium/low cascade (0353–0364, 0378, 0420, 0422–0424).
   - `pulldown-cmark`: `=0.13.4` → **`=0.13.6`**, closing RUSTSEC-2026-0414 (exponential event growth
     with `ENABLE_WIKILINKS`, 7.5).
   - The runtime generation is kept at 48 rather than moved to 49/50: that is its own migration.

3. **Everything else inside semver.** `cargo update` for the rest of the graph. The remaining exact
   pins are ADR-backed contracts and were not renegotiated.

## Files

| File | Change |
|---|---|
| `rust-toolchain.toml` | `channel = "1.99.1"` |
| `Cargo.toml` | `wasmtime`/`wasmtime-wasi` `=48.0.8`, `pulldown-cmark` `=0.13.6`, each with the advisory it closes |
| `Cargo.lock` | `cargo update` + the two pinned bumps |
| `docs/working/inkvault-iteration-107-worklog.md` | new — working document |
| `CHANGELOG.md` | iteration 107 entry |
| `docs/iteration_reports/inkvault-iteration-107-report.md` | this report |

No source file changed and no ADR was needed: no API moved.

## Checks

| Command | Result |
|---|---|
| `rustup check` | passed — newest stable 1.99.1 |
| `cargo update` | passed — semver-only bump |
| `cargo check --workspace --all-targets --locked` | **passed** — `Finished dev profile` |
| `bash scripts/cargo_toolchain.sh --run test --workspace --locked` | **passed** — `EXIT=0`, 30 suites, **1306 passed / 0 failed** |
| `cargo audit` (before) | **21 vulnerabilities** + 13 warnings |
| `cargo audit` (after) | **2 vulnerabilities** (both upstream-blocked, §Not done) + 13 warnings |

The only build note is a **pre-existing** future-incompatibility warning (`block 0.1.6`,
`proc-macro-error2 2.0.1`) coming through `gpui 0.2.2`.

## Not done / limitations

- **`crypto-bigint 0.5.5` (RUSTSEC-2026-0387) and `rsa 0.9.10` (RUSTSEC-2023-0071) remain.** Both enter
  only through `jsonwebtoken 10.2.0` (`p256`/`p384` 0.13 and `rsa`). `jsonwebtoken 11.1.0`, the current
  release, **still pins `p256 0.13.2` and `p384 0.13.0`** (checked in the published manifest), so the
  major bump would not close either advisory and would break the encode/decode API the container
  format depends on. `rsa` has **no fixed upgrade** per the advisory. The `p256`/`p384` support is
  required by the vendored `oxcrypt-core`. Left visible; not added to any ignore list.
- **Unmaintained transitive crates** (`async-std`, `instant`, `paste`, `rustls-pemfile`, `rustybuzz`,
  `proc-macro-error2`, `block`) all arrive through `gpui 0.2.2` / its patched `gpui-component 0.5.1`.
  Closing them means moving the UI framework, not a library bump.
- **No live application run** and **no packaging** — this environment cannot drive the GPUI app.

## What matters for the next iteration

1. **`rust-toolchain.toml` is exact on purpose (apps pin).** Bump it deliberately, in a diff, not by
   floating the minor.
2. **A security fix reopens an exact pin.** `wasmtime` was pinned `=48.0.5` for a reason; the advisory
   is a stronger reason, and the move stayed inside the same line.
3. **`cargo audit` is now a recurring gate for this project.** It found 21 findings on a tree whose
   tests were green.

---

## Round 2 — the sample plugins' own Cargo trees (asked after round 1)

**Status: SUCCESS for this round.** The plugin trees are standalone `[workspace]` crates with their own
`Cargo.lock`, so neither the root `fmt/clippy/test --workspace` gates nor the round-1 toolchain bump
reached them. They were measured, repaired and verified; decision recorded in
`docs/adr/0233-iteration-107-the-plugin-trees-build-with-the-workspace-compiler.md`.

### What was found

1. **Four different compilers were named for the same build.** `rust-toolchain.toml` `1.99.1`, both
   `Justfile`s and `plugin-preflight.sh` `1.99`, `plugin-cargo.sh` default `1.98.0`,
   `plugin-preflight.ps1` `1.98.0`. The three plugin manifests declared `rust-version = "1.98.0"`.
2. **The documented sample build could not run here**: `wasm32-wasip2` was installed **only** on the
   `1.98.0` toolchain, while the recipe selected `1.99`.
3. **Four CI workflows still installed `1.98.0`** (`ci`, `manual-packages`, `release-macos`,
   `scheduled-audit`) — `release.yml` was the only one that already used `rustup show`.
4. **`source-audit.sh` was failing** (`FAIL: toolchain pinned`): its guard still grepped
   `channel = "1.99"`, which the round-1 exact pin made impossible to match.
5. **The SDK was not `fmt`-clean** (`sdk/.../src/tts.rs`, a double blank line); the workspace gate never
   reaches that tree.
6. **`wit-bindgen` was two releases behind** (`=0.59.0`, current `0.63.0`).

### What changed

- Build compiler is the workspace's exact pin (`1.99.1`) in both plugin Justfiles,
  `scripts/plugin-cargo.sh`, both preflight scripts and `docs/plugins/quickstart.md`; `rust-version` is
  the MSRV floor (`1.99`) in the three plugin/SDK manifests. `wasm32-wasip2` installed on `1.99.1`.
- `wit-bindgen` `=0.59.0` → **`=0.63.0`**, still an exact pin, in both plugins; their `Cargo.lock`s
  regenerated.
- The four workflows derive the channel from the manifest (`rustup show`) and add the WASI target to
  the active toolchain; no version literal remains in them.
- `source-audit.sh`'s guard now asserts the property (exact `X.Y.Z` channel whose `X.Y` equals the
  declared MSRV) instead of a literal.
- SDK's stray blank line removed (`fmt --check` clean).
- `docs/build/verification.md`'s current install commands moved to `1.99.1`.

### Checks (all run here, macOS aarch64, rustc 1.99.1)

| Command | Result |
|---|---|
| `just preflight` (markdown-cleanup) | passed — `cargo`/`rustc` 1.99.1, `wasm32-wasip2` installed |
| `just test` — markdown-cleanup | passed — 2 + 35 + 3 |
| `just test` — read-aloud | passed — 21 + 3 |
| `just build` — both (`wasm32-wasip2`, `--locked`) | passed — 421 460 B / 198 428 B |
| `just fmt-check` / SDK `fmt --check` | passed |
| `wasm-tools validate --features component-model` | valid, both components |
| `wasm-tools component wit` | same exports as the manifests declare |
| host instantiation (temporary test, then deleted) | passed — wasmtime 48.0.8, Pulley **and** Cranelift |
| `cargo audit --file plugins/*/Cargo.lock` | 0 vulnerabilities |
| `bash scripts/source-audit.sh` | **PASS=1011 FAIL=0** |
| workflow YAML parse | 5/5 OK |

### Not done / limitations

- The GitHub Actions jobs were **not executed** (no runner here); their YAML parses and each installs
  from the manifest, which is the same mechanism `release.yml` already used.
- `scripts/plugin-preflight.ps1` was **not executed** (no Windows host); its toolchain literal is aligned
  with the bash twin.
- The GPUI plugin **install/enable flow was not driven** in a window; the host-side contract it checks
  first (`validate_component_for_api`) was exercised directly against both rebuilt components.

### What matters for the next iteration

1. **A plugin tree is outside the workspace gates by design** — a toolchain or dependency bump must
   grep `plugins/` and `sdk/` explicitly. The new audit guard covers the pin; nothing covers the
   dependency review, so `cargo audit --file plugins/*/Cargo.lock` belongs in the same sweep.
2. **The bindings generator is a guest ABI decision.** Bump it only with the three checks above
   (validate, exported WIT, host instantiation).
