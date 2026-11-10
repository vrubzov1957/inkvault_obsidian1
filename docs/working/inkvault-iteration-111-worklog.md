# InkVault — iteration 111 working document

Status: complete (automated gates green; native manual checklist and a full Windows build remain open)
Started: 2026-11-10
Completed: 2026-11-10
Reader's brief: move the whole program to the new GPUI (`gpui-pre` 0.3.9), and to whatever
tree-sitter / companion versions that requires.

## 1. Task

| # | Item | Acceptance criterion | State |
|---|---|---|---|
| 1 | Replace GPUI 0.2.2 with `gpui-pre` 0.3.9 in the workspace. | `Cargo.toml` names `gpui-pre = 0.3.9` exactly; `Cargo.lock` resolves one GPUI; the app starts through `gpui_platform::application()`. | **done** |
| 2 | Port every app call site to the 0.3.9 API. | `cargo check --workspace --all-targets --all-features` is clean. No `#[allow]` added to hide a break. | **done** |
| 3 | Bring companion crates (`tree-sitter`, `tree-sitter-md`, …) to the versions the new stack needs, or prove the current pins still work. | `cargo tree -d` shows no duplicate tree-sitter; the markdown parser tests pass. | **done** — unchanged, 0.3.9 has no tree-sitter dependency |
| 4 | Keep the app's behaviour unchanged. | Existing unit/integration tests pass; the manual checklist in `docs/working/inkvault-iteration-111-worklog-migration-scope.md` is run. | **tests done**, manual checklist not run (no interactive session) |
| 5 | Update the build/packaging path for the new entry point. | `just dev`, `just package-*` and the audit guards do not mention the old 0.2.2 entry point. | **done** |
| 6 | Docs: ADR, CHANGELOG, architecture notes, this worklog, iteration report. | Every claim matches the tree; the report names what could not be checked. | **done** |

## 2. Initial repository state

- Branch `main`, HEAD `d822ea8` (iteration 110), working tree has only the reader-provided
  untracked `docs/gpui039.md`.
- Toolchain pinned `1.99.1`; cargo is always invoked through `scripts/cargo_toolchain.sh --run`
  or `just`.
- **Pre-existing inconsistency:** `[workspace.metadata.inkvault] iteration` is `106`, while HEAD
  and the ADRs say iteration 110. `just version` therefore prints `0.1.0-106`. Iteration 111 sets
  it to `111`; the mismatch is recorded in the report rather than silently "fixed" to 110.
- Current GPUI: `gpui = "=0.2.2"` (`Cargo.toml:36`), no `gpui-component`, no `gpui_platform`.
- Reference project: `/Users/user/Dev/dbdelve`, which already builds against `gpui-pre` 0.3.9 and
  `gpui-pre-platform` 0.3.9.

## 3. Code map (GPUI surface)

| Area | File(s) | GPUI surface | Notes |
|---|---|---|---|
| Process entry | `crates/app/src/main.rs` | `Application::new`, `with_assets`, `on_open_urls`, `on_reopen`, `run` | 0.3.9 has no `Application::new`; platform crate provides the constructor |
| Window creation | `crates/app/src/bootstrap.rs` | `WindowOptions`, `TitlebarOptions`, `cx.open_window` | `WindowOptions` gained fields; defaults cover them |
| Root views | `ui/window/{mod,landing,settings,about}.rs` | `Render`, `Context`, `Entity`, `FocusHandle` | already on the Entity/Context API |
| Elements | `ui/*.rs` | `div`, `Styled`, `InteractiveElement`, `canvas`, `list`, `img`, `svg`, `anchored` | element API is broadly stable |
| Text | `ui/window/mod.rs`, `ui/editor_viewport_paint.rs`, `ui/editor_block.rs`, `minimap.rs` | `TextLayout`, `ShapedLine`, `TextRun`, `HighlightStyle`, `font`, `StrikethroughStyle` | the text system was rewritten in 0.3.x; expect most of the churn here |
| Images | `ui/window/image_paste.rs`, `inline_image.rs`, `image_preview.rs` | `ImageFormat`, `RenderImage`, `img`, `ImageSource` | check the new image source API |
| Clipboard | `rich_clipboard.rs`, `ui/window/mod.rs` | `ClipboardItem`, `ClipboardEntry` | 0.3.9 changed clipboard entries |
| Actions / keys | `keymap.rs`, `ui/window/mod.rs` | `KeyBinding`, `KeyContext`, `on_action`, `KeyDownEvent` | mostly stable |
| Platform | `platform/*.rs` | `Menu`, `MenuItem`, `SystemMenuType`, `PathPromptOptions`, `PlatformDisplay` | `app_menu` may need the new trait shape |
| Async | many `cx.spawn(...)` sites | `Context::spawn`, `AsyncApp`, `AsyncWindowContext` | signature now `AsyncFnOnce(WeakEntity<T>, &mut AsyncApp)`; `|this, cx|` still fits |
| Tests | `#[cfg(test)]` modules | `TestAppContext`, `VisualTestContext` | check the test-support feature path |

## 4. Hypotheses and checks

| # | Hypothesis | Check | Result |
|---|---|---|---|
| H1 | The app is already on the Entity/`Context` API, so this is not a `Model`/`View` migration. | 0.2.2 already exports `Entity`; no `Model<`/`View<` in `crates/app/src`. | confirmed |
| H2 | The entry point must move from `gpui::Application::new()` to `gpui_platform::application()`. | `gpui-pre` 0.3.9 has no `Application::new`; `gpui-pre-platform` exposes `application()`. | confirmed |
| H3 | Text layout/paint is the largest break. | `shape_line`, `TextRun`, `TextLayout` and `HighlightStyle` are unchanged; only `ShapedLine::paint`/`paint_background` gained `TextAlign` and `align_width`. Six call sites. | **refuted** — it was 6 argument insertions, not a rewrite |
| H4 | tree-sitter pins do not need to change. | `gpui-pre` 0.3.9 has no tree-sitter dependency; `cargo tree -d` checked in §8. | to confirm with `cargo tree` |
| H5 | Clipboard entries changed from a single item to a list of entries. | `ClipboardItem` already had `entries` in 0.2.2; 0.3.9 only added `ClipboardEntry::ExternalPaths`. | **partially refuted** — one new match arm |

## 5. Work plan

- [x] 5.1 Write `docs/working/inkvault-iteration-111-worklog-migration-scope.md` (what changes to what, batch rules).
- [x] 5.2 Swap the dependency and entry point; get a first `cargo check` error census (67 errors).
- [x] 5.3 Port in batches (text, images/clipboard, windows, platform, tests), one compile loop each.
- [x] 5.4 Decided by evidence: 0.3.9 has no tree-sitter dependency; the existing pins stay.
- [x] 5.5 Ran fmt, clippy, tests, source audit, i18n; results below.
- [x] 5.6 ADR-0253, CHANGELOG, architecture banners, report. Scratch files stay in gitignored
      `target/tmp/iter111/` and are not repository content.

## 6. Decisions, risks, must-not-break

- **D1 — Migration is a port, not a redesign.** No new features, no visual changes; the existing
  tests are the contract.
- **D2 — One GPUI in the graph.** `gpui-pre`'s lib name is `gpui`, so the dependency is renamed,
  not forked. No second 0.2.2 copy may remain.
- **D3 — No suppressions.** A compile error is fixed at the call site. `#[allow(dead_code)]` for a
  genuinely unused helper is acceptable only if the helper was already unused.
- **D4 — Pinned toolchain stays.** Every command goes through `scripts/cargo_toolchain.sh`.
- **Must not break:** the editor's text layout and hit-testing (caret, selection, IME), image
  previews, the custom titlebar, the menu bar, and the four gates (fmt, clippy, tests, audit).

## 7. Open questions

- **Q1 — Does `WindowOptions` require new fields at every construction site?** `..Default::default()`
  is already used in `bootstrap.rs`; check the others.
- **Q2 — Is `gpui_platform` needed as a direct dependency, or does `gpui-pre` re-export a
  constructor?** It does not; the platform crate is the documented entry point.
- **Q3 — Do we need `gpui` test-support for existing tests?** Only if they use `TestAppContext`;
  check before adding a feature.

## 8. Verification log

| Command | Result | Note |
|---|---|---|
| `python3 scripts/project_version.py` | `0.1.0-106` | pre-existing metadata mismatch; iteration now set to 111 |
| `curl crates.io gpui-pre/0.3.9` | downloaded | source inspected in `target/tmp/gpui-inspect` (scratch, gitignored) |
| `cargo check -p inkvault-app --all-targets` (first) | **67 errors** | classified; see `inkvault-iteration-111-worklog-migration-scope.md` §3 |
| `cargo check -p inkvault-app --all-targets` (after batch A1–A11) | **passed** (EXIT 0) | one batch fixed every error |
| `cargo check --workspace --all-targets --all-features` | **passed** (EXIT 0) | log `target/tmp/iter111/check-workspace.log` |
| `cargo fmt --all --check` | **passed** (EXIT 0) | after applying `cargo fmt --all` to the new argument lists |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **passed** (EXIT 0) | first run found 11 `let_unit_value` sites created by the new infallible `AsyncApp::update`; all fixed |
| `cargo test --workspace --locked` | **passed** (EXIT 0) | **1,385 passed, 2 ignored, 0 failed** across 30 suites; log `target/tmp/iter111/test-workspace.log` |
| `bash scripts/source-audit.sh` | **passed** (EXIT 0) | `PASS=1025 FAIL=0`; six guards updated for `Anchor`, the executor timer and the new paint signature |
| `i18n_catalog.py --check` | **passed** | `805 message ids, 1 catalog(s)` |
| `i18n_catalog.py --coverage` | **passed** | every catalog covers all 805 ids |
| `cargo tree -d --locked` | **passed** | one `gpui-pre v0.3.9`; no `gpui 0.2.2`; no duplicate `tree-sitter` |
| `cargo check --target x86_64-pc-windows-msvc -p inkvault-app --all-targets --locked` | **blocked** (EXIT 101) | fails in `openssl-sys` before our code: no Windows Perl/MSVC toolchain on this macOS host |

## 9. Step log

| Time | Step | Next |
|---|---|---|
| 12:25 | Read the brief, `docs/gpui039.md`, the reference project, the manifest and the current worklog. | API census |
| 12:35 | Downloaded and inspected `gpui-pre` 0.3.9 and `gpui-pre-platform`; confirmed the entry point and `spawn` shape. | First compile census |
| 12:48 | Swapped the dependency and entry point; first `cargo check` reported 67 errors, all classified into 11 fixes. | Migration guide |
| 12:55 | Wrote `inkvault-iteration-111-worklog-migration-scope.md` and applied the 11 fixes in one batch. | Full workspace check |
| 12:58 | `cargo check -p inkvault-app --all-targets` passed. | Workspace check, tests |
| 13:20 | Full workspace check and tests passed (67 errors fixed in one batch). | Final gates |
| 13:35 | fmt and clippy green after removing 11 unit `let` bindings. | Audit |
| 13:45 | Tests green: 1,385 passed, 2 ignored. Six audit guards updated for the new API spellings; audit 1025/1025. | Docs and report |
| 14:00 | ADR-0253, CHANGELOG, architecture banners, report; no Windows build available on this host. | Done |
