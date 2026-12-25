# InkVault Plugin Quickstart (v0.1 DocumentTransform)

This document is for external plugin authors.

## Rust path (recommended)

You do not need to work with low-level Wasm manually.

1. Copy the `plugins/markdown-cleanup` example as a template.
2. Add your logic inside an implementation of `inkvault_plugin_sdk::DocumentTransform`.
3. Use the value types from `inkvault_plugin_sdk` (`TransformInput`, `TransformOutput`, `TextEdit`, `Warning`).
4. Test your transform with normal `cargo test`.
5. Leave the `mod guest` adapter unchanged. It is the generated WIT/Wasm bridge and packages the SDK implementation as an InkVault component.

The host owns permissions, document selection, revision checks, previews and applying edits.

## Other languages

The stable boundary is the WIT contract:

`sdk/wit/document-transform.wit`

A non-Rust author can:

1. Use the WIT file as the source contract.
2. Generate bindings for a supported language using the corresponding `wit-bindgen` workflow.
3. Implement the exported `DocumentTransform` interface:
   - receive `TransformInput`;
   - produce `TransformOutput` with bounded UTF-8 byte edits, summary and warnings.
4. Package the resulting Wasm component with `plugin.toml`.

## Optional visual metadata

`plugin.toml` may declare a host-rendered illustration without granting the component UI access:

```toml
icon = "icon.svg"
color = "#A78BFA"
```

`icon` is a package-local SVG basename (not a path or URL) and `color` is an optional `#RRGGBB`
tint. Put the SVG beside `plugin.toml` in the installable package. InkVault validates the bounded
passive SVG and copies it into its app-owned immutable plugin store; use `currentColor` in SVG
strokes/fills so the host can apply the declared tint consistently in Settings and Activity Rail.

Language support is intentionally outside InkVault core. The host only depends on the WIT component boundary.

## v0.1 scope

Supported:
- document transforms;
- host-rendered preview;
- bounded edit proposals;
- commands contributed by plugins;
- install/enable/disable lifecycle.

Not supported yet:
- arbitrary GPUI UI;
- filesystem/network authority;
- plugin marketplace;
- generic plugin settings schema;
- background services.

## Pinned Rust/WASI preflight

The sample plugin is intentionally built with the repository toolchain **Rust 1.100.0** (the exact
channel `rust-toolchain.toml` pins; the crates declare `rust-version = "1.100"` as their floor) and the
**`wasm32-wasip2`** target. Do not rely on whichever `cargo` happens to be first in `PATH`.

Before a test/build, run the cheap prerequisite check:

```bash
just plugin-sample-preflight
```

If it reports a missing toolchain/target, the opt-in repair is:

```bash
just plugin-sample-setup
```

Equivalent exact commands are:

```bash
rustup toolchain install 1.100.0 --profile minimal
rustup target add wasm32-wasip2 --toolchain 1.100.0
rustup run 1.100.0 cargo build \
  --manifest-path plugins/markdown-cleanup/Cargo.toml \
  --target wasm32-wasip2 --release --locked
```

Windows PowerShell can use `./scripts/plugin-preflight.ps1` (or `-Fix`). If `rustup` itself is
missing, install Rustup first (`winget install --id Rustlang.Rustup -e` on Windows, or the official
rustup installer on macOS/Linux). The sample uses `wit-bindgen` for its checked-in WIT boundary;
`cargo-component` is therefore not an undeclared requirement of this build path.
