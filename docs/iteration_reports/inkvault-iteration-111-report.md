# InkVault iteration 111 report

## Status

**Status: SUCCESS (with a platform limitation recorded below)**

- Date: 2026-11-10
- Item: move the whole program from GPUI 0.2.2 to the pinned `gpui-pre` 0.3.9 line
- ADR: [0253](../adr/0253-iteration-111-gpui-is-the-pinned-pre-snapshot.md)
- Worklog: `docs/working/inkvault-iteration-111-worklog.md`
- Migration guide: `docs/working/inkvault-iteration-111-worklog-migration-scope.md`

## Summary

The interface layer now builds against `gpui-pre` **0.3.9** and `gpui-pre-platform` **0.3.9**, pinned
exactly. The old `gpui 0.2.2` was a one-off October 2025 snapshot that is no longer republished; the
new line is the maintained republish of Zed's `main`, and its library is still named `gpui`, so the
migration did not touch a single `use gpui::…` path.

The first compile after the dependency swap reported **67 errors**. They collapsed into **eleven
distinct API changes**, all applied at the call sites: the timer moved onto the executor, `Corner`
became `Anchor`, the free `background_executor()` became a method, `Menu` gained `disabled`,
`flex_grow()` became `flex_grow_1()`, the scrollbar offset became a `Point`, `Window::focus` takes a
context, `paint_image` takes clip and image bounds separately, `ShapedLine::paint` takes alignment,
`ClipboardEntry` gained `ExternalPaths`, and `AsyncApp::update` stopped returning a `Result`. There is
no compatibility shim and no new `#[allow]`.

The entry point moved from the removed `Application::new()` to `gpui_platform::application()`.
Tree-sitter did **not** move: 0.3.9 has no tree-sitter dependency, so `tree-sitter 0.26.13` and
`tree-sitter-md 0.5.3` stay and their tests pass. Windows keeps its `fxc.exe` requirement, because it
comes from `gpui-pre-windows`, not from the core crate.

## What changed

1. **Dependencies and entry point**
   - `Cargo.toml` — `gpui = { package = "gpui-pre", version = "=0.3.9" }` and
     `gpui-platform = { package = "gpui-pre-platform", version = "=0.3.9", features = ["font-kit",
     "x11", "wayland"] }`. The old `gpui = "=0.2.2"` is gone from `Cargo.lock` as well.
   - `crates/app/Cargo.toml` — `gpui-platform.workspace = true`.
   - `crates/app/src/main.rs` — `gpui_platform::application().with_assets(assets::Assets)`.
   - `[workspace.metadata.inkvault] iteration` — `106` → `111`. The tree said 106 while HEAD and the
     ADRs said 110; the mismatch is recorded here rather than silently normalising to 110.

2. **The eleven call-site changes**
   - `activation.rs` — `AsyncApp::update` is infallible; the `.is_err()` branch is gone.
   - `platform/app_menu.rs` — three `Menu` initialisers carry `disabled: false`.
   - `ui/window/mod.rs` — executor timers, `window.focus(..., cx)`, `paint_image` bounds,
     `ShapedLine::paint` alignment, `Anchor`, `.y` for the scrollbar offset, `.flex_grow_1()`.
   - `ui/window/{landing,settings,plugins}.rs` — executor timers and context-aware focus.
   - `ui/window/{overlays,editor_render,read_aloud,find,encrypted_ui,inline_math}.rs` — focus,
     paint, anchor and layout replacements.
   - `ui/editor_viewport_paint.rs`, `ui/minimap.rs` — the two new paint arguments at six call sites.
   - `rich_clipboard.rs` — the `ClipboardEntry::ExternalPaths` arm.

3. **Windows**
   - `scripts/windows_fxc.sh`, its Justfile export, CI's SDK resolution step and the packaging script
     stay. `gpui-pre-windows/build.rs` still looks for `fxc.exe` when building a non-debug Windows
     binary, so removing the path would break that build.
   - Windows-only source (`is_maximized`, `window_handle`, `WindowControlArea`, `window_control_area`)
     was checked against 0.3.9. None of the changed APIs is behind `target_os`.

4. **Guards and documentation**
   - Six audit guards matched the old source spelling. They now match the real code:
     `background_executor().timer(...)` instead of `Timer::after`, `Anchor::TopRight` instead of
     `Corner::TopRight`, and the multi-line `ShapedLine::paint` call. Their intent is unchanged.
   - `docs/adr/0253-*` and the ADR index; banners on the foundation research and GPUI upgrade
     supplement, whose "stay on 0.2.2" decision is superseded.
   - `CHANGELOG.md`, README badge/profile, build/packaging comments, the worklog, the migration guide
     and this report.

## Findings

- **The migration was a port, not an architecture change.** InkVault already used `Entity` and
  `Context` under 0.2.2, and 0.3.9 kept `Render`, `Context::spawn`, `open_window`, `TextRun`,
  `HighlightStyle` and the menu types. The text system did not need a rewrite: six paint calls needed
  two extra arguments.
- **`AsyncApp::update` becoming infallible is a source-level trap.** Removing the old `Result`
  handling left eleven `let _ =` bindings whose value is now `()`. `cargo check` accepts them; clippy
  with `-D warnings` does not, and it found all eleven. They are gone rather than suppressed.
- **`paint_image`'s first argument changed meaning.** It used to be the image rectangle; now it is the
  clip bounds and the second argument is the image rectangle. Every call passes the same rectangle
  twice except the full-window preview, which passes `bounds, fitted`. This is the change most likely
  to produce a silently clipped picture and is on the manual checklist.
- **The audit is a second compiler for API spellings.** Six guards failed after the port even though
  the behaviour was correct. Updating them was necessary, but each replacement still asserts the same
  property (a cancellable tween, a confirm-in-place timer, an anchored menu, a painted shaped line).
- **The iteration metadata was stale.** `Cargo.toml` said 106, HEAD said 110. A release built before
  this iteration would have reported `0.1.0-106`; it now reports `0.1.0-111`.

## Checks

| Gate | Command | Result |
|---|---|---|
| Check | `cargo check --workspace --all-targets --all-features` | **clean** |
| Format | `cargo fmt --all --check` | **clean** |
| Clippy | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **clean** (11 `let_unit_value` sites fixed) |
| Tests | `cargo test --workspace --locked` | **1,385 passed, 2 ignored, 0 failed** (30 suites) |
| Audit | `bash scripts/source-audit.sh` | **PASS=1025 FAIL=0** |
| i18n | `i18n_catalog.py --check` / `--coverage` | **805 ids, 805/805 covered** |
| Dependency graph | `cargo tree -d --locked` | one `gpui-pre 0.3.9`; **no `gpui 0.2.2`**; no duplicate `tree-sitter` |

## Limitations and what is not verified

- **No full Windows build.** A cross-target check from macOS stops in `openssl-sys`:
  `perl` is not a Windows Perl, so OpenSSL's `VC-WIN64A` configuration fails with exit 101. That is
  before any InkVault code is compiled. The Windows-only source was inspected against 0.3.9 and the
  `fxc` path was confirmed, but **this iteration does not claim a successful Windows build**. The
  release workflow owns that proof.
- **No interactive run.** The manual checklist in the migration guide (launch, image paint, focus,
  menu bar, caret blink, Read Aloud strip) was not executed: there is no GUI session here. The tests
  cover the logic; the checklist remains open for the first native run.
- **The audit guards changed.** Updating a guard is a change to the verification, not a pass by
  itself. Each was read against the current code, and the full audit was rerun to 1025/1025.
- **No performance measurement.** The renderer changed, so old frame timings are not comparable.
  This iteration makes no speed claim.
- The `block 0.1.6` future-incompatibility warning remains; it is transitive through `gpui-pre`, not
  introduced here, and does not affect the build.
