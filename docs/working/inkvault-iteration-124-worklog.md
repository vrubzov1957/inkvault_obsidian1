# InkVault iteration 124 — one caret reveal model for paste and typing, and Spotlight pointer selection

**Status:** complete · **Version:** `0.1.124` · **Date:** 2026-12-21

## Task

Two reader-visible regressions/fixes:

1. **Caret reveal after paste and markdown-cleanup apply.** Iteration 123 unified edit reveal with
   arrow-key reveal, but a far paste made several tiny corrections and could leave the caret off
   screen. The unified model must stay one rule and behave for local typing, arrow keys, and far
   paste/cleanup without micro-jerks or an inaccurate final viewport.
2. **Mouse selection in the Spotlight panel.** Dragging with the left button in the Cmd+P input did
   not select text. Check the other Spotlight input aspects (click, double/triple click, Shift-click,
   arrow keys, Cmd+C/Cmd+V) and unify pointer servicing where useful.

### Acceptance criteria

| # | Criterion |
|---|---|
| 1 | A measured caret row, when rows are current, still travels by the exact minimal animated delta. |
| 2 | A target just outside the visible window keeps the one-row estimate travel (arrow crossing) and is corrected by measurement once painted. |
| 3 | A far unpainted target (paste, cleanup, undo jump) lands once by index through the measured fully-visible window, animated, and settles on the target instead of repeating one-row estimates. |
| 4 | Stale captured rows are never used to start a new correction; an in-flight landing is not cancelled/retargeted by intermediate frames. |
| 5 | Spotlight input pointer drag/release is serviced even though the Spotlight card occludes root hit-testing; click, double/triple click, Shift-click, arrows and clipboard remain correct. |
| 6 | Unit tests pin the reveal adjacency rule and pointer behaviour; gates pass; ADR-0292, CHANGELOG, README index and report written. |

## Initial repository state

- Branch `main`, HEAD `a3f48d2` (iteration 123 follow-up), working tree clean.
- Version `0.1.123` / iteration 123.
- Known pre-existing: two source-audit README guards fail; `cargo deny` advisory RUSTSEC-2026-0649.

## Code map

| File | Responsibility | Planned change |
|---|---|---|
| `crates/app/src/ui/window/mod.rs` | `reveal_active_caret`, search input pointer handlers, render_spotlight | Distinguish adjacent vs far unpainted targets, wait for in-flight landing/stale capture, install window-level pointer listeners for search inputs |
| `crates/app/src/ui/window/editor_scroll.rs` | Pure reveal helpers | Add adjacency helper with unit test |
| `crates/app/src/ui/window/tests.rs` | App unit tests | Add reveal adjacency/landing tests |
| `crates/app/src/ui/window/debug.rs`, `crates/app/src/debug_bridge.rs`, `tools/ux-probe/` | Development harness | Add `paste`/`drag` commands and Spotlight selection/caret/anchor/bounds snapshot |
| `scripts/source-audit.sh` | Behavior guards | Add PY124A |
| `docs/adr/0292-...md`, `docs/adr/README.md`, `CHANGELOG.md` | Decision record and log | Record iteration 124 |

## Hypotheses and checks

| # | Hypothesis | Check | Result | Conclusion |
|---|---|---|---|---|
| H1 | Iteration 123 routed paste through the unpainted-target estimate path unconditionally, so a far target repeats one-row travels until the deadline. | `reveal_active_caret`: `editor_unpainted_reveal_travel` runs before `unpainted_row_landing` for every unpainted target. | Confirmed in code | Use estimate only for a target adjacent to the visible window; far targets land once by index; ignore stale captures and in-flight landings. |
| H2 | Spotlight input drag fails because the card's `.occlude()` blocks root `on_mouse_move`/`on_mouse_up`. | GPUI `Frame::hit_test` stops at `BlockMouse`; input div has only `on_mouse_down`. | Confirmed in code | Register pointer servicing from the input canvas with `window.on_mouse_event` (global listener, filtered by active drag state). |

## Work plan

- [x] 1. Worklog (this file).
- [x] 2. Implement unified reveal decision and pure adjacency helper + tests.
- [x] 3. Implement Spotlight/search pointer servicing + review Spotlight input paths.
- [x] 4. Gates, live check, version/docs/report.

## Decisions, risks, must-not-break

- The single unified reveal rule is preserved; only the choice between one-row estimate and far
  index landing depends on adjacency.
- Unpainted target inside the visible run is settled, adjacent target uses estimate, farther target
  uses index landing.
- Stale capture rows wait one frame; a queued/running landing returns `Moved` and is not retargeted.
- Window-level pointer listeners are global but no-op unless the search drag anchor is set; release
  ends the anchor; both search fields install the same helper.
- Must not break: measured minimal travel for typing/arrows, tall-block shaped sub-row pass, travel
  retargeting on same/other line, sidebar search drag, clipboard routing.

## Verification log

| Command | Result | Notes |
|---|---|---|
| `bash ./scripts/cargo_toolchain.sh --run check -p inkvault-app --all-targets --locked` | passed | Compiles |
| `bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked an_unpainted_row_uses` | passed | 1 test |
| `bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked debug_bridge::tests` | passed | 4 tests |
| Live debug bridge port 7464, fresh 420-line note | passed | Paste of 120 lines: one tween line 102 → landing 102, scroll 0→54→85→98→102 in ~117 ms, travel null, caret row 558–587 inside viewport 36–673 |
| Live Spotlight drag | passed | Drag left→right selected 1..9 reversed caret 1; drag right selected 3..9 caret 9 clamped at end; click placed caret; arrows/shift-arrows/Cmd+A/Cmd+C/Cmd+V transitioned as expected |
| `bash ./scripts/cargo_toolchain.sh --run fmt --all --check` | passed | Clean |
| `bash ./scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed | No warnings |
| `bash ./scripts/cargo_toolchain.sh --run test --workspace --locked` | passed | All workspace tests |
| `bash ./scripts/source-audit.sh` | passed except two pre-existing README guards | PY124A passed; only Iteration 44 and Iteration 119 README guards failed as at base |
| `python3 .../check_report.py docs/iteration_reports/inkvault-iteration-124-report.md` | passed | Complete report, no contradictions |

## Step log

- 2026-12-21: Recon complete; worklog created.
- 2026-12-21: Reveal fix implemented: adjacency helper, stale/in-flight gates, tests.
- 2026-12-21: Spotlight pointer listener helper installed for Spotlight and global search.
- 2026-12-21: Debug bridge `paste`/`drag` and Spotlight snapshot fields added; probe and README
  updated.
- 2026-12-21: Live verification on isolated HOME/vault completed; version 0.1.124 bumped; ADR-0292,
  README row, CHANGELOG, PY124A and report written.
