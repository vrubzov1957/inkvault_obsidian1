# ADR-0253: GPUI is the pinned `gpui-pre` 0.3.9 snapshot, not the retired 0.2.2 release

- Status: Accepted
- Date: 2026-11-10
- Scope: iteration 111 (the whole interface layer moves to the new GPUI)
- Supersedes: the Part 1 decision of `docs/architecture/inkvault-gpui-upgrade-supplement-v1.md`
  ("stay on `gpui = 0.2.2`"); Part 2 of that document remains the guide to the new API.
- Related: ADR-0221 (the version and iteration are configuration), ADR-0038 (the in-process rich
  clipboard read), ADR-0165 (the line breaker stays upstream)

## Context

InkVault was pinned to `gpui = 0.2.2` from crates.io, a one-off October 2025 snapshot that the Zed
team has not republished. The replacement line is `gpui-pre`, a rolling republish of Zed's `main`:
its **library is still named `gpui`**, its platforms are separate crates (`gpui-pre-platform`,
`gpui-pre-macos`, `gpui-pre-windows`, `gpui-pre-linux`, `gpui-pre-wgpu`), and the constructor moved
from `Application::new()` to `gpui_platform::application()`.

The reader asked for the complete move, including whatever companion versions it needs. The
reference project `/Users/user/Dev/dbdelve` already builds against `gpui-pre` 0.3.9 and
`gpui-pre-platform` 0.3.9, which is the exact pair this ADR adopts.

The old supplement recommended staying on 0.2.2 because the new line was a different architecture
and the migration had no measured product win. That recommendation is now obsolete for two reasons:
the reader asked for the migration, and the pin can no longer receive fixes. The migration itself
turned out to be a bounded port (67 compile errors, eleven distinct fixes), not a rewrite.

## Decision

**The workspace depends on `gpui-pre` 0.3.9 and `gpui-pre-platform` 0.3.9, pinned exactly, with the
package rename that keeps the library name `gpui`.**

```toml
gpui = { package = "gpui-pre", version = "=0.3.9" }
gpui-platform = { package = "gpui-pre-platform", version = "=0.3.9", features = [
    "font-kit", "x11", "wayland",
] }
```

- **One GPUI in the graph.** `gpui-pre`'s lib name is `gpui`, so every `use gpui::…` stays as it
  was. `cargo tree -d` and `Cargo.lock` must show no second copy.
- **The platform crate is a direct dependency of the app**, because `gpui_platform::application()`
  is the only constructor. `font-kit` is the macOS text system; `x11` and `wayland` are the Linux
  backends and are inert elsewhere; the Linux backend panics on its first frame with neither on.
- **Tree-sitter pins stay.** `gpui-pre` has no tree-sitter dependency. The existing
  `tree-sitter = 0.26.13` and `tree-sitter-md = 0.5.3` already build and pass their tests; moving
  them would be an unmeasured change, not a requirement.
- **`fxc.exe` is still required on Windows.** It lives in `gpui-pre-windows/build.rs`, not in
  `gpui-pre`, so `scripts/windows_fxc.sh`, the Justfile export and the packaging path stay.
- **The port is at the call sites, not in a wrapper.** No adapter layer, no `#[allow]` to hide a
  break, and no behavioral change. The eleven fixes are the API's own replacements:
  `Timer` → `background_executor().timer`, `Corner` → `Anchor`,
  `gpui::background_executor()` → `cx.background_executor()`, `Menu.disabled`,
  `flex_grow()` → `flex_grow_1()`, `max_offset_for_scrollbar()` is a `Point`,
  `window.focus(&handle, cx)`, `paint_image` gained `image_bounds`, `ShapedLine::paint` gained
  `TextAlign`/`align_width`, `ClipboardEntry::ExternalPaths`, and `AsyncApp::update` is infallible.

## Consequences

- The editor keeps its Entity/`Context` architecture: 0.2.2 already used `Entity`, so this was not
  a `Model`/`View` migration. `Context::spawn` still takes `|this, cx|`.
- Text shaping is unchanged at the type level (`shape_line`, `TextRun`, `HighlightStyle`), so the
  prepared-block and shaped-line caches, the inline image path and the minimap keep their contracts.
  Only the six paint calls needed the new alignment arguments; the editor passes
  `TextAlign::default(), None`.
- `paint_image` now takes the clip bounds and the drawn rectangle separately. Every call site passes
  the same rectangle twice, except the full-window image preview, which passes `bounds, fitted`.
- `Application::new()` no longer exists; `main.rs` builds the app through `gpui_platform`. The
  `on_open_urls`/`on_reopen` callbacks and `run` are unchanged in shape.
- `AsyncApp::update` no longer returns `Result`. The activation listener's loop no longer checks
  `is_err()`: GPUI cancels the task with the app.
- The old `0.2.2` references in current code comments are updated. Historical ADRs, CHANGELOG
  entries and worklogs keep their version, because they record what was true then.
- **Not verified on this host:** a full Windows build. The cross-target `cargo check` reaches
  `openssl-sys` and stops because a Windows Perl/MSVC toolchain is absent. The Windows-only source
  was audited against 0.3.9 (`window.is_maximized`, `window.window_handle`, `WindowControlArea`,
  `window_control_area`, `WindowOptions`), and the `fxc` path was confirmed in
  `gpui-pre-windows`; none of the changed APIs is platform-gated. The release workflow remains the
  place where the real Windows build is proven.

## Alternatives considered

- **Stay on `gpui = 0.2.2`.** No further fixes, and the reader explicitly asked for the move.
- **Depend on Zed by git revision.** One source of truth, but it brings Zed's `[patch.crates-io]`
  graph, git dependencies and a much larger supply-chain surface. The registry snapshot keeps the
  lock registry-only and is the same code at the same revision as the reference project.
- **Adopt `gpui-component` as well.** Not needed: InkVault has no component-library dependency and
  its UI is its own. Adding one would be a second UI stack, not part of this migration.
- **Keep a local compatibility module for the old names.** A wrapper hides which API the code uses
  and becomes the next thing to migrate. The changes are small enough to make directly.

## Verification

- `cargo check --workspace --all-targets --all-features` — clean.
- `cargo test --workspace --locked` — all tests pass (see the iteration report for counts).
- `cargo tree -d` — one `gpui-pre`; no `gpui 0.2.2`.
- `cargo check --target x86_64-pc-windows-msvc -p inkvault-app --all-targets` — **blocked before our
  code** by `openssl-sys` needing a Windows Perl; recorded as an environment limitation.
- The manual checklist is in `docs/working/inkvault-iteration-111-worklog-migration-scope.md` §7.
