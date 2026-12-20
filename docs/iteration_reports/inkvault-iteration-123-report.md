# Iteration 123 report: tab chrome polish, grouped undo, one caret reveal rule, find fixes and split panes

**Project:** InkVault · **Date:** 2026-12-20 · **Working document:**
`docs/working/inkvault-iteration-123-worklog.md`

## Status

**SUCCESS**

All requested items (1, 2, 4, 5, 6, 7, 8, 9) are implemented; item 3 was cancelled by the reader and
the vertical tab list stays in the right pane. Automated gates pass, and a live debug-bridge run on
macOS verified the split-pane behavior (wheel scroll, scrollbar, click activation and scroll
preservation) through the real window input paths. The other UI changes were verified by code,
unit tests and the source audit; pixel screenshots cannot be taken on this host.

## What was done

- **Item 1 — tab chrome.** Horizontal tab trailing controls (speaker, padlock, close) are 24 px
  centred boxes with 12 px glyphs; every tab label uses one explicit size/family and active state
  changes only colour and ground. Labels are measured against
  `tab_label_width_budget(zoom, trailing_icons, measured_width)` using the tab's real laid-out width
  (`tab_width_measure_capture`) and end with `…` when truncated. Vertical tabs and split pane
  headers reuse `tab_display_label`.
- **Follow-up — one file per tab.** Opening a file already shown in a pane of the current tab is
  stopped with the corner notice `A file can be opened only once in this tab` (Russian translated):
  **Open in Split**, file navigation (tree, palette, links, search) and pane history all check before
  acting, and the model refuses duplicate panes/navigation/history targets as a backstop.
- **Item 2 — spelling popup.** The keep handler moved from the popup root to the correction text;
  the close cross is a revert-only hit region, so it dismisses like `Escape`. Unit test covers
  `popup_action_at_x`.
- **Item 3 — vertical tabs (cancelled).** Removal reverted; setting and right-pane mode remain, and
  the setting text and Russian catalog state that the vertical tab list lives in the right pane.
- **Item 4 — find outlines in code.** Cached and rich fenced-code branches build and paint
  `find_match_outline_overlay` like ordinary text rows.
- **Item 5 — undo reveals the edit.** `edit_history(undo, cx)` synchronises the reveal line, ensures
  the caret is visible, queues the navigation reveal and starts the animated travel after undo/redo.
- **Item 6 — grouped undo.** Single-character inserts and single-grapheme backspace/delete-forward
  coalesce by kind, 1.2 s window and contiguity; newline, paste, selection edits, cursor movement,
  composition finish and undo/redo break the group. History depth stays 256. Six adapter tests.
- **Item 7 — one reveal rule.** Removed the edit/navigation split and margin rows; arrows, typing and
  undo use minimal row travel and index landing with zero extra margin rows. Blocks taller than the
  viewport keep the shaped sub-cell correction; all travel is animated.
- **Item 8 — find field focus.** First focus-acquiring click selects all found text; second click or
  arrow collapses the selection. Pure helper `find_pointer_selects_all` and test.
- **Item 9 — split panes.** `NavigationTab` now holds ordered `TabPane`s with `PaneId`, own
  back/forward history and active pane index. Model APIs add `open_in_split`, `activate_pane`,
  `close_pane`, `panes_of_tab`, `tab_for_pane`, `pane_exists`, `pane_showing_file`; soft cap
  `MAX_SPLIT_PANES = 8` at the split entry point (the model has no fixed limit). Active file, title
  and sidebar highlight/reveal follow the active pane. Lock protects pane layout only: split and
  close-pane are refused, while file changes and back/forward still work. Session stores `panes` and
  `active_pane` with legacy single-pane fallback. Split tabs show panes side by side with a short
  header row and close cross per pane. File-list context menu adds **Open in Split** (current tab).
  Read Aloud plans, panel rows, suspended plans and live player ownership are keyed by `PaneId`; tab
  marker aggregates panes; each split column renders its own player row at its width only when that
  pane has a plan. Russian strings added for the three new UI labels. Test covers split
  open/activate/close/lock semantics; test covers per-pane Read Aloud rows.
- **Follow-up — split panes share one editor model.** Inactive panes are no longer a static
  preview: each inactive pane is a persistent read-only `EditorSurface` with its own `ListState`,
  projection/source cache, visual-row model and scrollbar, painting rows through the same
  `render_editor_block` as the active editor (same typography, width cap, tables, code blocks,
  embedded images, line numbers, read-only inline title). The only differences are no caret /
  selection / decorations and no keyboard or platform input. The pane's own list receives the
  mouse wheel; a transparent overlay with `block_mouse_except_scroll()` blocks row clicks/hover,
  activates the pane on click and lets scroll through; the pane scrollbar sits in front of the
  overlay and supports thumb drag and track jump. Each pane's scroll position (top source line +
  sub-block pixels) is saved to the session `file_view_state` on pane/tab switches and in the
  throttled live capture and restored into that pane's own list, so switching panes no longer
  moves either viewport. The old `render_split_pane_preview` is removed. Two new tests
  (`split_pane_scrollbar_round_trips_visual_rows`,
  `split_pane_scroll_anchor_round_trips_through_the_projection`) and audit guard PY123G pin the
  mapping and the architecture.
- **Follow-up — debug bridge and one screenshot abstraction.** `state.window` now carries the
  window identity (pid, title, painted bounds, scale) sampled on every shell frame, and
  `state.split` carries every pane of the active tab with its own file, list, scroll top, viewport
  and painted scrollbar rectangles, captured rows and Read Aloud flags. New commands `open_in_split
  {path}`, `activate_pane {pane}` and `close_pane {pane}` call the same flows the UI calls; `wheel`
  accepts an optional `x`/`y` to dispatch at a pane's centre. Screenshots moved out of the probe's
  Windows-only branch into `tools/ux-probe/capture.py`: one `capture_window(state, path)` entry
  point, a `CaptureBackend` interface and one backend per host (Win32 GDI, macOS CoreGraphics +
  `screencapture`, honest refusal elsewhere). The client matches the window by pid first and title
  second, validates the PNG header and returns the same answer shape on every host. Audit guard
  PY123H pins the bridge fields/commands and the single abstraction. ADR-0291 supersedes the
  Windows-only screenshot clause of ADR-0169.

## Key decisions

- ADR-0290 keeps tab chrome, grouped undo, one caret reveal rule, find fixes and split panes in one
  iteration; the vertical tab list stays in the right pane (item 3 was cancelled by the reader).
- ADR-0290 D12 makes each inactive split pane the same read-only editor model with its own list,
  projection and scrollbar; the painted surface is the resolved surface, not the runtime panel.
- ADR-0291 supersedes the Windows-only screenshot clause of ADR-0169: the bridge owns window
  identity, the driver owns pixels, and `capture.py` is the one screenshot abstraction with a
  backend per host. The bridge's development-only install gate is unchanged.

## Changed and new files

| File | Status | Change |
|---|---|---|
| `crates/core/src/document/editor_adapter.rs` | modified | Grouped undo (`ActiveUndoGroup`, 1.2 s, depth 256) and six unit tests |
| `crates/core/src/session.rs` | modified | `SessionPane`, `SessionTab.panes`/`active_pane`, legacy fallback and rewrite handling |
| `crates/app/src/models/vault_model.rs` | modified | `PaneId`, `TabPane`, multi-pane `NavigationTab`, split/pane APIs, pane-aware navigation, removal, tombstones, tests migration |
| `crates/app/src/ui/window/mod.rs` | modified | Tab bar spacing/ellipsis, grouped undo reveal wiring, unified `reveal_active_caret`, split rendering, pane flows, lock semantics |
| `crates/app/src/ui/window/read_aloud.rs` | modified | Pane-keyed plans/panel/player, tab marker aggregation, per-pane player and tests |
| `crates/app/src/ui/window/overlays.rs` | modified | File-list context menu **Open in Split** |
| `crates/app/src/ui/window/find.rs` | modified | `find_pointer_selects_all` focus-click rule |
| `crates/app/src/ui/window/editor_render.rs` | modified | Find outline overlay in fenced code rows; split pane scrollbar and read-only split inline title |
| `crates/app/src/ui/window/editor_scroll.rs` | modified | Pure split-pane scrollbar frame/target and pane scroll anchor/offset helpers |
| `crates/app/src/ui/window/text_measure.rs` | modified | `TAB_MAX_WIDTH` and measured-width `tab_label_width_budget` |
| `crates/app/src/ui/tab_bar.rs` | modified | `tab_width_measure_capture` for label budget and one follow-up frame on change |
| `crates/app/src/ui/spelling_popup.rs` | modified | Close cross revert-only; keep on correction text; hit-region test helper |
| `crates/app/src/ui/window/tests.rs` | modified | Split pane model/session test, find field test, split scrollbar round-trip and pane scroll anchor tests |
| `crates/app/src/debug_bridge.rs` | modified | `open_in_split`, `activate_pane`, `close_pane` and optional wheel position in the closed wire vocabulary, with parse tests |
| `crates/app/src/ui/window/debug.rs` | modified | `window` identity, `split` pane snapshot and the entity-side split command handlers routed through the UI flows |
| `tools/ux-probe/capture.py` | new | The one screenshot abstraction: `CaptureBackend`, Win32 GDI / macOS CoreGraphics + `screencapture` / refusal backends, `backend_for_host`, `capture_window` |
| `tools/ux-probe/ux_probe.py` | modified | Uses `capture_window`; adds `open-in-split`, `activate-pane`, `close-pane`, `wheel --x --y` and their script steps; no platform capture code |
| `tools/ux-probe/README.md` | modified | Commands, snapshot fields and the one-abstraction screenshot contract |
| `crates/app/assets/locales/ru.json` | modified | Russian translations for the three new UI strings |
| `scripts/source-audit.sh` | modified | Guards updated for pane-keyed Read Aloud, layout-only lock, unified reveal, one label function across three views; Iteration 123 docs guard, PY123G split-editor guard and PY123H bridge/screenshot guard |
| `docs/adr/0290-iteration-123-tab-chrome-polish-grouped-undo-unified-caret-reveal-find-fixes-and-split-panes.md` | new | Decision record |
| `docs/adr/0291-iteration-123-the-debug-bridge-reports-split-panes-and-screenshots-share-one-abstraction.md` | new | Decision record for the bridge and screenshot abstraction |
| `docs/adr/README.md` | modified | ADR-0290 and ADR-0291 index rows |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | modified | §35.44 iteration 123 amendment |
| `CHANGELOG.md` | modified | Iteration 123 user-visible entries |
| `docs/working/inkvault-iteration-123-worklog.md` | new/modified | Working log, decisions, verification |
| `Cargo.toml`, `Cargo.lock`, `packager.json`, `plugins/markdown-cleanup/Cargo.lock` | modified | Version `0.1.123` / iteration 123 |

## Verification

| Command | Result | Notes |
|---|---|---|
| `bash scripts/cargo_toolchain.sh --run fmt --all --check` | passed | rustfmt clean |
| `bash scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed | no warnings |
| `bash scripts/cargo_toolchain.sh --run test --workspace --locked` | passed | all workspace test binaries passed; includes new grouped-undo, split-pane and per-pane Read Aloud tests |
| `bash scripts/audit-encrypted-vault.sh` | passed | SQLCipher/storage audit |
| `python3 scripts/i18n_catalog.py --check` | passed | 1019 message ids covered |
| `python3 scripts/project_version.py --check` | passed | `0.1.123`, iteration 123 |
| `bash scripts/source-audit.sh` | 2 pre-existing README guards fail | Iteration 44 Vox Russian phrase and Iteration 119 README release link; both unrelated to this iteration and present at base; PY123E/F/G/H pass |
| `cargo build -p inkvault-app --locked` | passed | debug binary used by the live probe |
| `cargo check -p inkvault-app --locked` | passed | type-check after the bridge changes |
| Live debug bridge on macOS — isolated `HOME`, fresh vault, port 7455 | passed | split state, open/activate/close, wheel on active and inactive panes, click activation and scroll preservation; raw samples `tmp/iter123-split-samples.json` |
| `python3 tools/ux-probe/ux_probe.py shot …` | failed on this host — reported honestly | the macOS backend matched the app's window by pid (CoreGraphics number 15379, bounds equal to `state.window.bounds`, scale 2), then `/usr/sbin/screencapture` refused both `-l` and `-R` with `could not create image from window` / `from rect`; no Screen Recording permission on this host, so no picture is claimed |
| `cargo deny check` | not run | pre-existing RUSTSEC-2026-0649 serde_json 1.0.154 noted at base |

## Commands

Live commands used on macOS with an isolated `HOME` and a fresh vault (bridge port 7455):

```text
cargo build -p inkvault-app --locked
HOME="$LAB/home" ./target/debug/inkvault --debug-bridge 7455 "$LAB/vault"
python3 tools/ux-probe/ux_probe.py --port 7455 open-in-split notes/a.md
python3 tools/ux-probe/ux_probe.py --port 7455 open-in-split notes/second.md
python3 tools/ux-probe/ux_probe.py --port 7455 wheel --dy -300 --x 730 --y 354.5
python3 tools/ux-probe/ux_probe.py --port 7455 activate-pane 0
python3 tools/ux-probe/ux_probe.py --port 7455 close-pane 1
python3 tools/ux-probe/ux_probe.py --port 7455 shot "$LAB/shot.png"
python3 tools/ux-probe/ux_probe.py --port 7455 quit
```

`tools/ux-probe/ux_probe.py script` also ran a step file with `open-in-split:`,
`wheel: 0,-300,730,354.5` and `activate-pane:` on a fresh vault (port 7456, exit 0).

## Not done and limitations

None

## Verification limits

- No pixel screenshot was obtained on this host: `screencapture` fails for every mode even though
  the window was found by pid. Tab spacing/ellipsis, popup close, find code outline, undo scroll,
  typing reveal and split header/player placement were not visually inspected; they are verified by
  code inspection, unit tests and the source audit. Manual visual check is recommended.
- Direct typing in an unfocused split pane is not supported: clicking a pane activates it first
  (the active pane is the editable editor; inactive panes are the same editor model read-only).
- Windows GDI capture was not exercised on this macOS host; the Windows backend is the ported
  existing mechanism and is pinned by the source audit, not by a live Windows run in this session.
- The live probe used a fresh scratch vault with two 242-item notes; other vault shapes (encrypted
  vaults, images, locked tabs) were exercised by unit tests and the model guards, not by the live
  harness.

## Notes for the next iteration

- Pixel verification still needs a host with Screen Recording permission (or a Windows desktop);
  the harness now makes that a one-command check rather than a per-host script.
- The remaining tab/chrome/find/undo items would benefit from a human visual pass; the live bridge
  can drive them but cannot provide pixels on this host.

