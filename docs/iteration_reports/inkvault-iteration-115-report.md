# Iteration 115 report: a find hit you can see, and JSON that travels

**Project:** InkVault · **Date:** 2026-11-19 · **Working document:** `docs/working/inkvault-iteration-115-worklog.md`

## Status

**PARTIAL**

All six task items are implemented, compiled and covered by green automated gates. The reader's
test of the first find fix found two remaining defects; both were corrected in the same iteration
and re-verified in a live window through the debug bridge. The iteration stays PARTIAL for one
reason only: no interactive walkthrough was run for the original-paste warning card, so its
acceptance steps below are written out rather than marked as performed.

Find is now match-index navigation: every press changes the hit or reports an edge, several hits in
one soft-wrapped paragraph are all reachable, and the hit's own painted row is brought on screen —
including in a later paragraph, where the old source-unit fallback jumped to the top of the
document. Find/Next/Previous still re-anchor on a caret the reader has moved, as in Sublime Text 4.
The paste card gained an uncompressed "original" copy behind a size/resolution warning, the
remaining English notices speak the interface language, and every `.json` the vault uses is
auto-committed as configuration rather than waiting behind Git LFS.

## What was done

1. **A find hit is centred on its own row and always brought on screen** — **done**. The reveal
   decides visibility on the hit's painted *row*, not its block, so a wrapped paragraph taller than
   the viewport no longer re-centres forever. `centred_offset_from_rows` converts the row's measured
   distance into a `ListOffset`. The arrival frame never falls back to source units: a block no
   frame has laid out is put at the top (the hit is visible) and the request is re-armed once, so the
   next frame centres it exactly. This is what keeps a hit in a second paragraph from jumping to
   offset 0. Evidence: `crates/app/src/ui/window/editor_scroll.rs`,
   `crates/app/src/ui/window/mod.rs` (`scroll_editor_to_source_line_centred`,
   `centre_editor_list_on_top`, `centre_editor_list_above`), tests
   `a_find_hit_deep_inside_a_wrapped_line_is_centred_on_its_row` and
   `a_hit_in_a_block_no_frame_has_painted_refuses_to_guess_a_pull_up`.
2. **Find navigation walks matches, and anchors on a moved caret** — **done**. The `Find` control is
   match-index navigation (`find_control_step`): reveal the anchored hit once after a query edit,
   then advance one index and wrap at the end with a message. It cannot skip the other hits in a
   wrapped paragraph or repeat one, which was the reader's report. The steppers remain one-hit
   moves that stop at the edge; `FindState::navigation_caret` records the caret at the last
   navigation, and `find_match_index_from_caret` re-anchors both controls once the caret has moved
   (first match at/after the caret forward, last match before it backward, a match containing the
   caret skipped). Evidence: `crates/app/src/ui/window/find.rs`,
   `crates/app/src/ui/window/find_helpers.rs`, `crates/app/src/models/find_state.rs`, tests
   `the_find_control_walks_all_hits_on_one_wrapped_line_and_wraps_once`,
   `the_find_control_reveals_first_and_wraps_a_single_hit`,
   `a_moved_caret_picks_the_adjacent_hit_at_every_edge`,
   `the_stepper_reveals_once_then_stops_at_each_edge`.
3. **An uncompressed original picture can be pasted into `media/`** — **done**. The paste card has a
   separate "original" row beside the compressed copy. Picking it validates every pasted picture's
   header, then writes the source bytes unchanged and links them. A picture larger than 4 MiB or
   4096 px on either side stops at a warning card that names the risk ("Insert anyway" / "Back");
   confirming inserts without re-encoding. An unreadable header is refused before anything is
   written. Evidence: `ImagePasteChoice::Original`, `original_needs_warning`, `image_dimensions`;
   test `the_original_warning_starts_above_four_megabytes_or_4096_pixels`, plus
   `image_dimensions_read_the_header_and_refuse_a_non_picture`.
4. **The remaining notices are translated** — **done**. The trash move ("Moved …"), file-operation,
   Git, plugin, theme, Read Aloud, tab, settings and landing notices, the find counter/strip and the
   paste-card strings now go through `tr`/`tr_args`; `ru.json` gained 175 message ids and covers all
   1004 ids the source draws. Evidence: `crates/app/assets/locales/ru.json`,
   `crates/app/src/ui/window/*.rs`; `i18n_catalog.py --check --coverage`.
5. **JSON is configuration for the auto-commit and for LFS** — **done**. `is_json_path` drives three
   rules: `auto_commit_keeps` keeps JSON under `NotesAndConfig`, `is_media_path` returns `false` for
   it, and the managed `.gitattributes` block exempts `*.json` directly after `*.md`. A JSON commit
   that meets an older managed block rewrites it first (`ensure_managed_attributes`), so an
   existing repository does not need Git LFS to commit its settings. Evidence:
   `crates/app/src/git/command.rs`; tests
   `auto_commit_records_json_configuration_without_the_media_scope`,
   `a_json_commit_migrates_an_older_gitattributes_block_first`,
   `media_is_everything_that_is_not_a_note_or_json_configuration`.
6. **Iteration hygiene** — **done**. Manifest 115 (`0.1.0-115`), ADR-0257/0258 and their index
   entries, the CHANGELOG entry and this report; the three audit guards that pinned the old English
   format strings were updated to the translation call shapes, and the find-related guards were
   updated when the notice literals moved into `tr`.

## Correction pass after the reader's test

The reader tested the built app and reported that find navigation still did not work: it sometimes
hung on one hit (the screen jerked and returned without advancing), and the found text often stayed
outside the visible area. The first fix had left two architectural problems:

- `Find` chose "the first hit whose **source line** is below the top block". A soft-wrapped
  paragraph is one block and one source line with many hits, so every hit in it was skipped, and
  when it held all the hits the control kept naming the first one. Each press restarted the same
  scroll tween: the jerk.
- The centring code still used "half a viewport back, in source lines" whenever the hit's block had
  no painted rows. In a multi-block note that subtraction resolves above the hit — usually to the
  document start — so a hit in a second paragraph landed at offset 0, off screen.

The corrections are the `find_control_step` rule and the two-phase reveal described above. Both were
verified live through the debug bridge: a lab note with a tall wrapped paragraph (eight hits) and a
second paragraph (a ninth). Every `Enter` advanced 0→7 with the row top on the viewport centre;
the ninth landed visibly in the second paragraph (row top 208 in a 257 px viewport, as close to the
middle as the document end allows); `Shift+Enter` returned to hit 7; a press at the edge did not
move the viewport; and a find issued after an edit still centred its hit. ADR-0257 was amended with
the correction.

### Second correction pass

A further reader test found two regressions in that correction.

- **The animated transition was gone.** Scrolling straight to the block top and then re-arming made
  the second tween degenerate (its start and target were the same line), so a find jump teleported.
  The tween is back in both branches. The arrival frame leaves an unpainted block at the top, and
  the tween's last frame arms exactly one refinement frame (`refine_centred_scroll`,
  `centred_scroll_refined`); that frame measures the block and applies the centring directly, with
  no second animation. A block that still cannot be measured stays at the top instead of looping.
- **The first press ignored the caret's direction.** A query result anchored its active index on the
  first hit at/after the caret but did not record the caret, so `navigation_caret` was `None` and the
  first press revealed the stored index. With the caret at the end of the file, `↑` showed the
  first hit instead of the last. `apply_find_result` now records the caret it anchored on, and the
  first press anchors on the live caret in the pressed direction; later presses walk the index.

Live verification: a twelve-paragraph note with three hits; sampling `scroll_top` after a
navigation showed the tween moving through several list items (`0 → 3 → 8`) before landing with the
row top on the viewport centre (194.5 at a centre of 194.5); with the caret moved to the end
(631/631), `↑` landed on hit 3 of 3, visible at the end of the document, and the next `↑` walked to
hit 2 (row top 194.5, exactly centred) and then hit 1.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/app/src/ui/window/find.rs` | modified | Caret anchor for the steppers and `Find`, edge notices, translated find strip |
| `crates/app/src/ui/window/find_helpers.rs` | modified | `find_control_step`, `find_stepper_step` (direction-aware first press), `find_match_index_from_caret`, translated counter |
| `crates/app/src/models/find_state.rs` | modified | `navigation_caret`, recorded by the query result and every navigation |
| `crates/app/src/models/editor_view_state.rs` | modified | `centred_scroll_refined`, the one-refinement bound |
| `crates/app/src/ui/window/editor_scroll.rs` | modified | `centred_offset_from_rows` row arithmetic |
| `crates/app/src/ui/window/mod.rs` | modified | Row-based centring, two-phase reveal for an unpainted block, translated file-operation notices |
| `crates/app/src/ui/window/tests.rs` | modified | Tall wrapped-row centring test and the unpainted-block regression test |
| `crates/app/src/ui/window/debug.rs` | modified | Debug snapshot `find`/`editor` blocks used by the live walkthrough |
| `crates/app/src/ui/window/image_paste.rs` | modified | `Original` choice, warning card, uncompressed store path, threshold test |
| `crates/app/src/image_preview.rs` | modified | `image_dimensions` header probe and its test |
| `crates/app/src/ui/window/chord.rs`, `chrome_helpers.rs`, `git.rs`, `image_prompt.rs`, `landing.rs`, `lifecycle_helpers.rs`, `overlays.rs`, `plugins.rs`, `read_aloud.rs`, `settings.rs`, `trash_panel.rs` | modified | User-visible strings routed through `tr`/`tr_args` |
| `crates/app/assets/locales/ru.json` | modified | 175 new message ids; 1004/1004 coverage |
| `crates/app/src/git/command.rs` | modified | `is_json_path`, JSON in the default scope, `*.json` LFS exemption, managed-block migration, three tests |
| `scripts/source-audit.sh` | modified | Guards follow the translated literals, the match-index find rule and the row-only arrival |
| `Cargo.toml` | modified | Iteration 114 → 115 |
| `docs/adr/0257-iteration-115-find-anchors-on-the-caret-and-centres-its-row.md` | new | Find anchoring and row centring decision |
| `docs/adr/0258-iteration-115-json-is-configuration-not-media.md` | new | JSON-as-configuration decision |
| `docs/adr/README.md` | modified | ADR-0257/0258 index entries |
| `CHANGELOG.md` | modified | Reader-visible iteration-115 entry |
| `docs/working/inkvault-iteration-115-worklog.md` | new | This iteration's working document |
| `docs/iteration_reports/inkvault-iteration-115-report.md` | new | This report |

## Key decisions

- Anchor on the caret only after a find navigation moved the active hit, not on every press. A
  permanent caret anchor would make repeated `↓` presses stay in one place. ADR-0257:
  `docs/adr/0257-iteration-115-find-anchors-on-the-caret-and-centres-its-row.md`.
- Centre from painted row geometry, not from a derived source line. A wrapped block has one source
  line and many rows, so row geometry is the only space that can name the hit's distance. ADR-0257.
- Do not select the found text as part of the fix: it would make "the reader moved the caret" and
  "find moved the caret" indistinguishable. ADR-0257.
- Treat every `.json` as configuration, matching what the Source Control panel already shows with
  media hidden, rather than building an allow-list. ADR-0258:
  `docs/adr/0258-iteration-115-json-is-configuration-not-media.md`.
- An oversized original is a confirmation, not a refusal: the reader explicitly chose the original,
  so the warning names the risk and "Insert anyway" still writes it. Unreadable headers are refused.

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `just check-compile` | passed | `Finished dev profile`; only the pre-existing `block 0.1.6` future-incompatibility note |
| `just fmt-check` | passed | clean after `just fmt` reformatted two edited blocks |
| `just clippy` | passed | workspace, all targets, all features, `-D warnings`; five `needless_borrow` findings in the new `tr_args` calls were fixed |
| `just test` | passed | 1418 passed, 0 failed, 2 ignored across the workspace; `inkvault-app` 895/895 |
| `just audit-source` (first run) | failed | `boot-fix3`, iteration-54 and iteration-66 guards still pinned the English `format!` shapes; three guard updates followed |
| `just audit-source` (after guard updates) | passed | `SUMMARY: PASS=1025 FAIL=0` |
| `cargo test -p inkvault-app --locked find` (correction passes) | passed | 34 passed, 0 failed |
| `python3 tools/ux-probe/ux_probe.py` find walkthrough, one tall wrapped paragraph | passed | 8 hits; every `Enter` advanced and centred its row; the edge press did not move the viewport |
| `python3 tools/ux-probe/ux_probe.py` find walkthrough, second paragraph added | passed | the ninth hit stayed visible in the second paragraph; no jump to offset 0; `Shift+Enter` returned to hit 7 |
| `python3 tools/ux-probe/ux_probe.py` find walkthrough, after an edit | passed | the rebuilt list still centred the hit (row top 164.5, centre 164.5) |
| `python3 tools/ux-probe/ux_probe.py` sample after `Shift+Enter` | passed | several intermediate list positions, then the centred landing |
| `python3 tools/ux-probe/ux_probe.py` caret at the end, `↑` | passed | hit 3 of 3, visible |
| `python3 scripts/i18n_catalog.py --check --coverage` | passed | `ok: every catalog covers all 1004 message ids` |
| `scripts/project_version.py --check` | passed | `ok: 0.1.0-115 (release 0.1.0, iteration 115)` |
| `check_report.py` on this report | passed | structure and required sections verified |

**Fixed errors and their regression tests:**

- The new managed-`.gitattributes` migration also fired for `.inkvault/vault.json` alone, so a
  vault-config commit picked up `.gitattributes` beside it. The existing
  `git::command::tests::auto_commit_records_the_vault_config_and_nothing_on_an_idle_tick` caught it
  on the first workspace run; the migration now excludes the vault config (every earlier block
  already exempted it) and the test passes unchanged.
- Five `clippy::needless_borrow` errors in freshly translated `tr_args` arguments (`&name`,
  `&disclosure`, `&from.file_name()`, `&relative.file_name()`). Fixed; `just clippy` is clean.

## Commands

```bash
# build and the full gate set
just check-compile
just fmt-check
just clippy
just test
just audit-source

# focus
cargo test -p inkvault-app find --locked
cargo test -p inkvault-app image --locked
cargo test -p inkvault-app git::command --locked

# translation and bookkeeping
python3 scripts/i18n_catalog.py --check --coverage
bash scripts/run-python.sh scripts/project_version.py --check
python3 /Users/user/.config/opencode/skills/iterative-development/scripts/check_report.py \
  docs/iteration_reports/inkvault-iteration-115-report.md
```

**Manual verification:**

1. Open a note with a long paragraph that soft-wraps into many rows, plus a second paragraph with
   one more hit; search for the text and press `Next` repeatedly. Every press should advance to the
   next hit and land its row in the middle, including hits below the middle of a wrapped paragraph;
   the hit in the second paragraph should be visible without the view moving to the top of the note.
   Pressing `Find` at the last hit should wrap to the first with a message.
2. Place the caret between two matches with the find bar open and press `Next`: the nearest match
   below the caret is selected. Move the caret again and press `Previous`: the nearest match above it
   is selected. Press `Next` repeatedly without moving the caret: the highlight advances one match at
   a time and stops at the end with "No more matches below".
3. Copy a picture over 4 MiB (or over 4096 px on a side), paste it, and pick the original row: a
   warning card appears; "Insert anyway" writes the bytes unchanged into `media/`, "Back" returns to
   the card. A picture under both limits inserts without the card.
4. Change language to Russian and move a note to the trash: the "Moved …" toast is Russian, as are
   the Git, plugin, theme, Read Aloud and settings notices.
5. In a vault with JSON settings and `git_auto_commit_media` off, let the timer run: the JSON file is
   committed; a new picture is not. The repository's `.gitattributes` contains the `*.json`
   exemption.

## Not done and limitations

| Item | Reason | Evidence |
|---|---|---|
| No interactive GUI session was run for the paste warning card | The checks are compile, unit and source-audit level; the manual steps above are the acceptance walkthrough | `just check-compile`, `just test`, `just audit-source` |

## Notes for the next iteration

- If find should also select the hit's text, that is a separate contract change: the current anchor
  deliberately distinguishes "the reader moved the caret" from "find moved the caret" (ADR-0257).
- A `.json` that is really a large dataset now travels as an ordinary Git object. `.gitignore` is the
  documented escape hatch; if large JSON appears in practice, revisit the rule rather than adding an
  allow-list (ADR-0258).
- The uncompressed original path writes the source bytes as-is; it does not strip EXIF metadata. If
  privacy becomes a requirement, that belongs beside the compression choice.
