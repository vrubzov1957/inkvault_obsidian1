# ADR-0233 — the plugin trees build with the workspace's exact compiler, and their bindings generator is current

**Status:** Accepted
**Date:** 2026-11-01
**Introduced by:** iteration 107, round 2 (the maintainer asked whether the sample plugins' own Cargo
trees and toolchain were updated and verified like the workspace).
**Rules invoked:** the handbook's rule that a claim nothing runs is not a pin, and
`docs/plugins/quickstart.md`'s own promise that the sample builds on the repository toolchain.

---

## Context

The two sample plugins (`plugins/markdown-cleanup`, `plugins/read-aloud`) and the author SDK
(`sdk/rust/inkvault-plugin-sdk`) are **standalone Cargo trees** — each declares `[workspace]`, each has
its own `Cargo.lock`, and none of them is a member of the root workspace. That isolation is deliberate
(a plugin author copies one directory), but it also means the root gates
(`cargo fmt/clippy/test --workspace`) never see them.

Measured at the start of this round, the isolation had let four things drift apart:

| Place | Said | Reality |
|---|---|---|
| `rust-toolchain.toml` | `1.99.1` | the workspace compiler |
| `scripts/plugin-preflight.sh` | `TOOLCHAIN="1.99"` | a second, floating number |
| `scripts/plugin-preflight.ps1` | `$Toolchain = "1.98.0"` | a **third** number, two minors behind |
| `scripts/plugin-cargo.sh` | default `1.98.0` | a **fourth** |
| both plugin `Justfile`s | `toolchain := "1.99"` | a fifth, and the one actually passed to cargo |
| the three plugin `Cargo.toml`s | `rust-version = "1.98.0"` | an MSRV claim 1.99 contradicts |
| `.github/workflows/{ci,scheduled-audit,manual-packages,release-macos}.yml` | install `1.98.0` | the four workflows still pinned the pre-1.99 compiler |
| `scripts/source-audit.sh` | `grep 'channel = "1.99"'` | the guard the 1.99.1 bump left behind — it **failed** |

The functional half of the drift was not theoretical: `wasm32-wasip2` was installed **only** on the
`1.98.0` toolchain, so `just plugin-sample-build` could not build the sample as written — the Justfile
selected 1.99, the target belonged to 1.98.0, and nothing in the tree said so.

The plugins also pinned `wit-bindgen = "=0.59.0"` while the current release is **0.63.0**.

## The decision

### 1. One number per meaning, and the number is the workspace's

* **The build compiler is the exact channel from `rust-toolchain.toml`** — `1.99.1` — in the plugin
  `Justfile`s, `scripts/plugin-cargo.sh`'s default, both preflight scripts and the quickstart. An exact
  patch pin is a build pin; a floating `1.99` is what let the five copies disagree in the first place.
* **`rust-version` is the MSRV floor** — `"1.99"` in the three plugin/SDK manifests, matching the
  workspace. It is a claim about the oldest compiler the crates build on, not a second build pin.
* **CI derives the channel instead of typing it.** All four workflows that used to install `1.98.0` now
  run `rustup show`, which installs and selects the `rust-toolchain.toml` channel with its components;
  the plugin job then adds the WASI target to the **active** toolchain
  (`rustup show active-toolchain | cut -d' ' -f1`) rather than to a literal. `release.yml` already
  worked this way; the other four were the drift.

### 2. The bindings generator moves to `wit-bindgen` 0.63.0

Both plugins declare `wit-bindgen = "=0.63.0"`. The pin stays **exact** — this is the crate that
generates the guest's canonical-ABI adapter, and a floating patch would be a silent change to a
component's exported shape.

The move is admitted by measurement, not by the changelog:

* both sample trees **build and test** on 1.99.1 (`--locked`, after the lock update);
* `wasm-tools validate --features component-model` accepts both `dist/*.wasm`;
* `wasm-tools component wit` still names the same export each manifest declares
  (`inkvault:document-transform/document-transform@0.1.0`, `inkvault:tts-provider/tts-provider@0.1.0`);
* the components **instantiate on the host runtime** — wasmtime 48.0.8, both engine lanes (Pulley and
  Cranelift) — against the pinned worlds, which is the check the app performs before enabling an
  installed plugin.

### 3. The audit guard asserts the property, not the number

`source-audit.sh`'s "toolchain pinned" check now requires that `rust-toolchain.toml` names an exact
`X.Y.Z` channel **and** that its `X.Y` equals the `rust-version` the workspace declares. Asserting the
literal is exactly how this guard was left behind by the 1.99.1 bump and reported `FAIL: toolchain
pinned` on a tree whose pin was correct.

## Consequences

* One compiler builds the workspace, the samples and the CI jobs; a bump is one line plus the guard
  that reads it.
* `wasm32-wasip2` is now installed on the pinned toolchain (the preflight offers the exact command when
  it is not), so the quickstart's build path works as written.
* The plugin code itself is **unchanged** — the only source edit is one stray blank line removed from
  `sdk/rust/inkvault-plugin-sdk/src/tts.rs`, which the SDK had never been `fmt --check`ed against.
  The rebuilt components are slightly smaller (read-aloud 200 749 → 198 428 bytes, markdown-cleanup
  418 436 → 421 460 bytes) with the same exported interface.
* `Cargo.lock` in each plugin tree moved: `wit-bindgen*`/`wit-*` 0.59 → 0.63, plus the patch releases the
  MSRV-aware resolver now permits at 1.99 (`bitflags`, `log`, `unicode-ident`, `syn`, …).
* `cargo audit --file` on both plugin locks reports **no vulnerability**.

## Alternatives considered

* **Leave the samples on 1.98 and only bump the workspace.** Rejected: it is the arrangement the
  quickstart denies, it left the WASI target on a compiler the tree no longer pins, and the drift was
  invisible until someone ran the recipe.
* **Point every manifest at `1.99` (floating) and let the workflows pin the build.** Rejected: it moves
  the reproducibility problem from the workflow to the manifest, which is the half a plugin author
  reads.
* **Add the plugin trees to the root workspace.** Rejected for the reason they are excluded today: the
  author-facing contract is that one directory is a complete crate, and `[workspace]` is what keeps a
  copied plugin independent of this repository's members.
* **Keep `wit-bindgen 0.59.0`.** Rejected after the measurement above: the newer release is current,
  the components it emits validate and instantiate on the pinned host, and the only visible change is
  size.
