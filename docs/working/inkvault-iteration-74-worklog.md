# InkVault — iteration 74 worklog

Task sources (both untracked, supplied with this iteration):
- `inkvault-ui-shell-profiles-implementation-handbook-v1.md` — **normative contract** for item 1.
- `inkvault-ui-shell-profiles-supplement-v2.md` — motivation/architecture; subordinate to v1 where they differ.

Repo state at start: `git status` clean apart from those two untracked handbooks; HEAD = `a66b28c`
(iteration 73 rev 5). Baseline `cargo check --workspace --all-targets --locked` → exit 0.

---

## Task list, each with a checkable done-criterion

| # | Task | Done-criterion |
|---|---|---|
| 1 | UI shell profiles (`Standard`/`Code`/`Notes`) per handbook v1 | every handbook §3.4 matrix row resolved by the pure resolver and *rendered* from `EffectiveShell`; profile per vault, survives restart; unknown id preserved; hard locks reject without state change; Settings has a profile selector; `⋯` menu + `Cmd/Ctrl-,` reach Settings |
| 2 | Find-in-file: next/prev moves the viewport but the hit is not visible | navigation lands the hit **inside** the viewport; pure test pins the landing arithmetic |
| 3 | Scrollbar shows the text caret instead of the arrow | no scrollbar surface (editor, tree, right pane, git) shows `IBeam` on hover |

---

## 2. Bug 3 — scrollbar cursor (DONE)

**Root cause.** The editor body sets `CursorStyle::IBeam` on itself
(`mod.rs` `render_editor`, the `body` div) and the editor scrollbar is a *descendant* of that body.
gpui resolves a hovered cursor in `Window::cursor_style` (`gpui-0.2.2/src/window.rs:763`) by folding
`next_frame.cursor_styles` **in reverse paint order** and taking the first request whose hitbox
`is_hovered`. A bar that names no cursor of its own therefore inherits the body's `IBeam`. The old
code said this was deliberate ("No cursor is set anywhere on the bar") — that intent was about not
showing the up/down *resize* glyph, and it accidentally left the bar claiming to be editable text.

**Fix.** Name the default cursor explicitly on the thumb and the track:
- `crates/app/src/ui/window/editor_render.rs::render_editor_surface_scrollbar` — `.cursor(CursorStyle::Arrow)` on thumb + track.
- `crates/app/src/ui/window/mod.rs::render_scrollbar` — same, for tree / right pane / git-history / git-changes.
`Arrow` is the default cursor, not a resize affordance, so the original intent is preserved.

**Verification.** `cargo check -p inkvault-app --all-targets` → exit 0. Manual check listed in the report
(no automated test can assert a platform cursor).

---

## 3. Bug 2 — find-in-file reveal (DONE)

**Root cause.** `scroll_editor_to_source_line_centred` put the hit's block at the top with an exact,
index-addressed `ListState::scroll_to`, then pulled the viewport back up half a screen with
`ListState::scroll_by(px(-pull_up))`. `scroll_by` (`gpui-0.2.2/src/elements/list.rs:323`) resolves its
distance through the list's **measured-height summary**: it adds the distance to
`cursor.start().height` at the current item and then seeks the item that contains the result. The
editor list is virtual and measures only what it paints (`ListMeasuringBehavior::Visible`,
`ListState::new(0, Top, px(96.0))`), and `ListItem::Unmeasured` contributes zero height — so the
summary is a *lower bound* on the document. A pull-up from a far hit therefore seeks an item too
early and lands the viewport **above** the hit: the note moves, and the match is below the fold. The
page-turn path already refuses `scroll_by` for exactly this reason (`mod.rs` page-turn docs).

**Fix.** Address the pull-up **by index**, through the editor's stable source-line unit space — the
same two steps the scrollbar's own `progress -> offset` direction takes:
- new pure helper `editor_offset_for_units(map, target_units, item_count, block_line_height)`
  (`crates/app/src/ui/window/editor_page_math.rs`) = `block_index_for_source_line` +
  `stable_offset_within_block`; testable without gpui.
- `centre_editor_list_on_top(source_line, row_offset)` converts the pull-up to source lines with the
  hit block's own line metric (`editor_block_line_metric`, ADR-0074/0076) and calls the helper.
- `editor_scrollbar_target_offset` now calls the same helper, so there is **one** source→offset
  mapping in the app instead of two that can drift.
- `clear_find_results` cancels a running editor scroll tween when it actually clears something, so a
  tween started for a hit cannot keep moving the note after the bar stops naming one (the
  "No matches, yet the editor still slides" report).

**Verification.** `cargo test -p inkvault-app --bins` → 499 passed, 0 failed (was 497; +2 new).
New tests: `a_centred_reveal_names_its_landing_by_index`,
`a_centred_reveal_uses_the_block_s_own_line_height` (`crates/app/src/ui/window/tests.rs`).

**Not claimed.** Pixel-exact centring is not derivable from the list's public API when the blocks
between the viewport and the hit have never been painted: the block *index* is then chosen from the
line estimate. The landing is anchored to a real block boundary and the hit stays well inside the
viewport; see the report's "not done / limits".

---

## 4. Item 1 — UI shell profiles

Status per handbook §11 step:

| Step | State |
|---|---|
| 1. core profile / raw id / overrides + resolver tests | **done** — `crates/core/src/shell/{profile,resolver,tests}.rs` |
| 2. metadata fields + round-trip tests, schema 3 | **done** — `VaultPresentationSettings.shell_profile` + `shell_soft_overrides`, 4 tests |
| 3. `SettingsWriter` actor + typed patches | **not done** — reason in ADR-0094 and report §6.1 |
| 4. bootstrap profile parsing before root creation | **done** — the initial `EffectiveShell` is resolved from the inputs before the struct literal, and `refresh_effective_shell()` runs at the top of `render` |
| 5. `effective_shell` + `shell_policy.rs` | **done** — `crates/app/src/ui/window/shell_policy.rs` |
| 6. renderers + sidebar reveal call sites | **done for every matrix row**; the panel choke point is `allow_temporary_surface`, wired into the Git rail button |
| 7. Settings / menu / profile exit + key bindings | **Settings selector + `⋯` menu done**; no new key binding (the handbook leaves Notes shortcuts to a product decision) |
| 8. transition cleanup, anchor restoration, follow suspension, notices | **done** — `apply_profile_transition` (no anchor disturbance), `follow_suspended_until_active_file`, `ShellNoticeDeduper` |
| 9. platform smoke, benchmark, source audits | **not run** — no display server; see report §6.6 |
| 10. ADR + release notes after the gates | **done** — ADR-0094 (+ index entry) and the CHANGELOG entry |

Decisions taken where the handbook left a choice: `status_bar_visible` is a *new* effective-only row
(no persisted base), because the handbook forbids reusing `show_status_bar` as whole-bar policy;
`app_menu_visible` is true in all three profiles (the `⋯` is the exit path); the breadcrumb and the
focus control stay in every profile; the `⋯` control is enabled with no document so an empty vault can
still reach Settings.

## 5. Verification journal

| Command | Result |
|---|---|
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all --check` | exit 0 (after `cargo fmt --all`) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --locked` | exit 0 — **886 passed / 0 failed** across 26 suites (iteration 73: 866) |
| `cargo test -p inkvault-core --lib` | 199 passed (was 181) |
| `cargo test -p inkvault-app --bins` | 499 passed (was 497) |
| `bash -n scripts/source-audit.sh` | exit 0 |
| `bash ./scripts/source-audit.sh` (this iteration) | exit 127, `PASS=705 FAIL=1` |
| `bash ./scripts/source-audit.sh` (baseline, `git stash -u`) | exit 127, `PASS=705 FAIL=1` |

### The audit regression and its repair

The first audit run of this iteration was `PASS=699 FAIL=7` against a baseline of `PASS=705 FAIL=1` —
six guards broken by this iteration's text changes. They are the VACUOUS-trap's mirror image: the
guards are *pinned to source text*, so a legitimate move of that text turns them red even though the
invariant they name still holds.

| Guard | What it pinned | Why it moved |
|---|---|---|
| `sidebar renderer owns the panel and the bottom bar owns the mode rail` | `!editor_focus_active && self.app.sidebar_visible` | the render assembly now reads `shell.sidebar_visible` |
| `sidebar hidden state is enforced before rail/tree rendering` | same | same |
| `focus shell keeps the top command bar while hiding tabs sidebar and hidden minimap work` | that string + `!editor_focus_active && self.app.settings.show_tabs` | `shell.tabs_visible` |
| `Iteration 24/25 left activity rail and tree share one vault-owned sidebar visibility` | that string | same |
| `the status-bar setting gates the readouts and never the rail or the panel toggles` | `assert "let readouts = self.app.settings.show_status_bar;" in status` | `let readouts = self.shell().status_readouts_visible;` |
| `Iteration 26 committed workspace colors resolve from each vault selection` | `gq -A8 "impl Render for WorkspaceWindow"` | the two inserted refresh lines pushed the pinned call past 8 lines |

Repair: re-pinned the five `gq -q` strings and the one Python `assert` to the **whole new construct**
(not a fragment — a shorter pin would be the vacuous assertion the workflow warns about), and moved the
refresh insertion **below** `theme::sync_selection_color_tokens` rather than widening `-A8`. Re-run:
`PASS=705 FAIL=1`, identical to the baseline.

### The two pre-existing audit defects (not repaired, out of scope)

1. `./scripts/source-audit.sh: line 2794: assert: command not found` — an Iteration-50 guard's Python
   body reaches the shell instead of `python3`, so the script aborts (exit 127) and every guard after
   line 2794 never runs. Present in the baseline.
2. `FAIL: the read-only lock refuses every editor change and shows the lock in the chrome` — present in
   the baseline.

## 6. Final state

All three brief items are addressed: items 2 and 3 are **done and tested**; item 1 is **done for the
model, persistence, composition and both reachable surfaces**, with three pieces explicitly not done
(the `SettingsWriter` actor, the settings-target generation counter, and pixel-exact centring across
never-painted content) — each with its reason in the report. The report is
`docs/iteration_reports/inkvault-iteration-74-report.md`.

---

## 7. Revision 2 — the Settings label duplication (`set1.png`)

**Reported.** The user supplied `set1.png`: in Settings every converted row's label and description were
drawn **twice** and the *outer* copy was squeezed to roughly one character per line, so the section read
as a vertical column of single letters ("S i d e b a r / S h o w …") beside a normal row. The user then
widened the report: *"there it's not only in the Interface section but also in other Settings sections."*

**Root cause — a nested row, not a duplicated card.** The Interface conversion wrapped the new composed
row **inside** the row it was replacing:

```rust
.child(
    Self::setting_row(&self.settings, "Sidebar", "Show or hide the vault navigation pane.")
        .child(self.shell_setting_row(ShellKey::SidebarVisible, "Sidebar", "…", sidebar, id, listener)),
)
```

`shell_setting_row` already *is* a whole row — it calls `Self::setting_row(settings, label, description)`
internally (line 142) and then appends the control. So the outer call contributed a second
label/description column with **no control of its own**, and `setting_row`'s
`.justify_between()` + `.gap_5()` + inner `.flex_1().min_w(0)` gave that childless column a ~0 px width
and let it wrap character by character. The row content was correct; only the *envelope* was wrong.

**Why other sections were affected too.** The conversion covered eight rows, and two of them —
`ShellKey::LineNumbers` and `ShellKey::Minimap` — live in the **Editor** section, not Interface. The
symptom travelled with the rows, so the fix had to cover every converted site, exactly as the user said.

**Repair.** Removed the outer `Self::setting_row(...)` envelope from all eight converted rows, leaving
`.child(self.shell_setting_row(...))`. Also dropped the profile row's zero-width filler child.

The mechanical part was fiddly and worth recording, because two scripted passes each broke the file in a
different way and neither was caught until `cargo check` ran:

| Pass | Result |
|---|---|
| `re.sub` collapsing the envelope, strict pattern | collapsed 6 of 8 — the two single-line rows carry a comma before the closing `)` that the pattern rejected |
| second, comma-tolerant pass | collapsed the remaining 2 |
| paren-walker #1 | removed 0 — off-by-one, it started at the index *after* the `(` |
| paren-walker #2 | removed 8, but three sites were left as `)),` → `expected …, found ,` |
| line-targeted pass | repaired 3 of the 6 remaining sites, but removed the wrapper closer from three others |
| **normalising pass** | for each converted site, read the tail after the `shell_setting_row` closer and assert it is *either* `)),` *or* `),` followed by the wrapper's own `)`; rewrite both to the single correct shape |
| trailing-whitespace + blank-line pass | the aborted passes had left 6 whitespace-only lines, which `rustfmt` reports as `left behind trailing whitespace` |

**The lesson, in the workflow's own terms.** Every one of those passes was a text edit asserted by
*shape*, and each one was "verified" by reading the diff rather than by compiling. A structural edit to a
nested expression needs a **structural** check: the pass that finally worked is the one that located the
call by paren-matching, read what actually followed it, and asserted the expected shape *before* writing.
An independent bracket-depth scan (strings, char literals, raw strings, comments all skipped) reporting
`final depth: 0` was also useful — but note it was **not sufficient**: the file was already balanced while
still failing to parse, because the defect was a stray `,` at brace depth 4, not an unbalanced paren.
Balance is not well-formedness.

**Verification after the repair.**

| Check | Result |
|---|---|
| `cargo fmt --all --check` | PASS |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS |
| `cargo test --workspace --locked` | 886 passed, 0 failed |
| `bash ./scripts/source-audit.sh` | exit 127, `PASS=705 FAIL=1` — identical to baseline |

A structural scan for any *remaining* nested row (`setting_row(` whose argument span contains another
`setting_row(`) reports **0** — so no section is left with the defect.

**Not verified by a test.** The duplication is a layout defect and no automated test in this repo renders
the Settings window, so the repair rests on the structural scan plus the code reading above; the honest
statement is that the *shape* is proven and the *pixels* are not. Recorded as such in the report.

