# Iteration 124 report: one caret reveal model for paste, and Spotlight mouse selection

**Project:** InkVault · **Date:** 2026-12-21 · **Working document:**
`docs/working/inkvault-iteration-124-worklog.md`

## Status

**SUCCESS**

Both reader requests are implemented and verified: a far paste now makes one animated index landing
and leaves the caret row visible, while local typing/arrow rows keep the minimal measured travel;
Spotlight drag selection extends and releases correctly through the occluding card, with the other
Spotlight input aspects checked in code and live through the debug bridge.

## What was done

- **Caret reveal (unified model preserved).** `reveal_active_caret` keeps its single minimal-travel
  rule. The one-row `editor_unpainted_reveal_travel` estimate now runs only when
  `unpainted_row_is_adjacent(item_ix, &window)` is true for the visible painted window (an arrow
  crossing the next block). A farther unpainted target — a multi-line paste, markdown-cleanup apply,
  or far undo jump — takes `unpainted_row_landing(item_ix, &window, 0)` against the fully visible
  window and `request_animated_editor_reveal` once.
- **Freshness and in-flight gates.** The non-tall path checks `editor_pointer_rows_are_current()`
  before using measured or estimated geometry; a stale capture waits a frame (`Moved` while a
  travel for this line is running, otherwise `Unresolved`). `editor_reveal_landing_in_flight()`
  prevents a queued or running landing tween from being re-measured, cancelled or retargeted by
  intermediate frames.
- **Spotlight mouse selection.** The Spotlight card's `.occlude()` blocks GPUI's root hit test, so
  root `on_mouse_move` / `on_mouse_up` never received drag events over it. Search-field drag and
  release are now serviced by `install_search_input_pointer_events`, registering window-level
  `MouseMoveEvent` and `MouseUpEvent` listeners from the input canvas paint closure. The same helper
  is installed by the sidebar global search and the Spotlight input; the existing drag anchor makes
  it a no-op outside a field press, and the point-to-caret helper clamps to either field end.
  Click, double/triple click, Shift-click, arrow keys, Home/End and Cmd+C/V/X/A routing were reviewed
  and exercised.
- **Debug harness and tests.** The debug bridge gained `paste` (temporary clipboard item restored
  afterwards) and `drag` (move, press, held-button moves, release), plus `state.spotlight.selection`,
  `caret`, `drag_anchor` and `input_bounds`; the probe CLI/script/README gained `paste` and `drag`.
  Unit test `an_unpainted_row_uses_the_one_row_estimate_only_when_it_is_adjacent` pins the adjacency
  rule and far landing; bridge parse tests cover the new commands and refusals.
- **Docs/version.** ADR-0292, ADR index row, CHANGELOG iteration 124 entry, worklog, report, version
  `0.1.124` in `Cargo.toml`, `Cargo.lock`, `packager.json`, and source-audit guard PY124A.

## Changed and new files

- `crates/app/src/ui/window/mod.rs` — reveal decision gates, pointer listener helper and install
  calls, debug bridge paste/drag dispatch.
- `crates/app/src/ui/window/editor_scroll.rs` — `unpainted_row_is_adjacent` pure helper.
- `crates/app/src/ui/window/tests.rs` — adjacency/landing unit test.
- `crates/app/src/ui/window/debug.rs` — Spotlight selection/caret/anchor/bounds snapshot, command
  match arms.
- `crates/app/src/debug_bridge.rs` — `Paste` and `Drag` commands, closed wire parsing, parse tests.
- `tools/ux-probe/ux_probe.py`, `tools/ux-probe/README.md` — `paste`/`drag` client commands and
  documentation.
- `scripts/source-audit.sh` — guard PY124A.
- `docs/adr/0292-iteration-124-caret-reveal-distinguishes-adjacent-crossing-from-far-landing-and-spotlight-servicing-is-window-level.md`,
  `docs/adr/README.md`, `CHANGELOG.md`,
  `docs/working/inkvault-iteration-124-worklog.md`,
  `docs/iteration_reports/inkvault-iteration-124-report.md`.
- `Cargo.toml`, `Cargo.lock`, `packager.json` — version `0.1.124` / iteration `124`.

## Key decisions

- One reveal rule stays; only the choice between the adjacent one-row estimate and a far index
  landing depends on adjacency. Reverting edits to the pre-123 margin path was rejected because it
  breaks the requested unification.
- Stale captures and an in-flight landing are waited on rather than re-measured; this prevents the
  landing tween from being cancelled or retargeted by intermediate frames.
- Pointer servicing is a window-level mouse listener rather than an element `on_mouse_move`, because
  an element listener stops when the pointer leaves the field and because the occluding card blocks
  the root hit test. Both search fields share one helper.
- Debug bridge `paste` restores the previous clipboard item, so live probing does not alter the
  reader's clipboard. `drag` uses the real window dispatch path.

## Verification

- `cargo check -p inkvault-app --all-targets --locked` passed.
- `cargo test -p inkvault-app --locked an_unpainted_row_uses` passed (1 test).
- `cargo test -p inkvault-app --locked debug_bridge::tests` passed (4 tests).
- Focused app tests, full workspace tests, clippy, fmt check and source audit were run after the
  implementation; results are recorded in the worklog.
- Live debug-bridge run on macOS with an isolated `HOME` and a fresh 420-line scratch note:
  - A 120-line paste through `paste_editor_clipboard` produced one landing tween
    `line 102, landing 102`; scroll top moved 0 → 54 → 85 → 98 → 102 over about 117 ms, no travel
    estimate ran (`travel: null`), and the caret row settled at 558–587 inside the 36–673 viewport.
  - In Cmd+P Spotlight, typing `long note`, dragging from `input_bounds.left + 65` to `+5` selected
    `1..9` reversed with caret 1; dragging from `+20` to `right + 20` selected `3..9` with caret 9
    and clamped at the field end; a click placed the caret; arrows, Shift+arrows, Cmd+A, Cmd+C and
    Cmd+V kept their expected selection/caret transitions.

## Commands

```bash
bash ./scripts/cargo_toolchain.sh --run fmt --all
bash ./scripts/cargo_toolchain.sh --run check -p inkvault-app --all-targets --locked
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked an_unpainted_row_uses
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked debug_bridge::tests
bash ./scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings
bash ./scripts/cargo_toolchain.sh --run test --workspace --locked
bash ./scripts/source-audit.sh
bash ./scripts/run-python.sh ./scripts/project_version.py --check
python3 /Users/user/Dev/skills_collection1/iterative-development/scripts/check_report.py docs/iteration_reports/inkvault-iteration-124-report.md
```

## Not done and limitations

—

## Notes for the next iteration

- Screenshots were not taken: this host has no Screen Recording permission, as in iteration 123.
  Visual confirmation of the selection highlight and landing animation therefore relies on state
  geometry (caret row inside viewport, selection range) and code inspection.
- The two pre-existing source-audit README guard failures and the pre-existing `cargo deny` advisory
  remain unrelated; no new gate failures were introduced.
- A double-click word selection drag in Spotlight still starts from the standard click sequence
  (second click selects the word); if draggable word selection is desired later, the second click
  can keep a drag anchor as well. This was not part of the reported defect.
