# InkVault iteration 18 follow-up fix

Status: PARTIAL

## Fixed

- Fixed Rust compile regression introduced in iteration 18 fullscreen/editor optimization changes.
- `EditorBlockLayout::block` is a method, not a field. Updated all affected call sites in `crates/app/src/ui/window.rs` to use `block()`.

## Checks

- `cargo check -p inkvault-app --locked` → not-run: Rust toolchain/cargo is unavailable in this environment (`cargo: command not found`).

## Next verification

Run:

```bash
cargo run -p inkvault-app --locked --
```

or:

```bash
cargo check -p inkvault-app --locked
```

on the macOS development machine.
