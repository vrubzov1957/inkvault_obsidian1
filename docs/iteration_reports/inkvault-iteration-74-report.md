# InkVault — Iteration 74 report

**Status:** **PARTIAL.** Items 2 and 3 of the brief are **done**; item 1 (the UI shell profiles) is
**implemented for the whole model, persistence and composition contract** but leaves three things
explicitly not done — the `SettingsWriter` actor, the settings-target generation counter, and
pixel-exact centring across never-painted content. See §6.

**Task:** three items — (1) implement the UI shell profile system per
`inkvault-ui-shell-profiles-implementation-handbook-v1.md` so the interface can be switched between a
Sublime-like and a Simplenote-like shell; (2) fix the in-file find popup, which moved the note but did
not show the hit; (3) make the pointer an ordinary arrow over a scrollbar instead of the text caret.

**Baseline:** iteration 73 rev 5 (`a66b28c`). `git status` was clean apart from the two untracked
handbooks supplied with this iteration; `cargo check --workspace --all-targets --locked` exit 0.

**Design record:** **ADR-0094** — three built-in shell profiles, a centred reveal that addresses its
landing by index, and a scrollbar that stops claiming to be editable text. It **supersedes** two rules
from ADR-0055 (§14 and §19) and quotes them. Nothing else is superseded.

---

## 1. Item 2 — the in-file find reveal

**Symptom.** Stepping to the next/previous hit scrolled the editor but left the hit off screen; the
active-match yellow was therefore never seen. The reader also reported the bar saying there were no
matches while the editor still slid by dozens of lines.

**Root cause.** `scroll_editor_to_source_line_centred` put the hit's block at the top with an exact,
index-addressed `ListState::scroll_to`, then pulled the viewport back up half a screen with
`ListState::scroll_by(px(-pull_up))`. `scroll_by`
(`gpui-0.2.2/src/elements/list.rs:323`) resolves its distance through the list's **measured-height
summary**: it adds the distance to `cursor.start().height` at the current item and then seeks the item
containing the result. The editor list is virtual and measures only what it paints
(`ListMeasuringBehavior::Visible`; `ListState::new(0, Top, px(96.0))`), and `ListItem::Unmeasured`
contributes zero height — so the summary is a **lower bound** on the document. A pull-up from a far hit
therefore seeks an item too early and lands the viewport **above** the hit. The page-turn path had
already refused `scroll_by` for exactly this reason (ADR-0056: *"the page step must never go back to
`scroll_by`"*); the centred reveal was the last caller still using it.

**Fix.** Address the pull-up **by index**, through the editor's stable source-line unit space:

- new pure helper `editor_offset_for_units(map, target_units, item_count, block_line_height)`
  (`crates/app/src/ui/window/editor_page_math.rs`) — `block_index_for_source_line` +
  `stable_offset_within_block`, testable without gpui;
- `centre_editor_list_on_top(source_line, row_offset)` converts the pull-up from pixels to source
  lines with the hit block's own line metric (ADR-0074/0076) and calls the helper;
- `editor_scrollbar_target_offset` now calls the **same** helper, so there is one source→offset
  mapping in the app instead of two that can drift;
- `clear_find_results` cancels a running editor scroll tween when it actually clears something, so a
  tween started for a hit cannot keep moving the note after the counter stops naming one.

**Why the landing is right.** `scroll_to` places the named item at the scroll top minus
`offset_in_item` regardless of the summary, so the landing is exact for the block it names. The
**choice of block** is approximate when the blocks between the viewport and the hit have never been
painted; see §6.

## 2. Item 3 — the scrollbar cursor

**Root cause.** The editor body sets `CursorStyle::IBeam` on itself and the editor scrollbar is a
**descendant** of that body. gpui resolves a hovered cursor in `Window::cursor_style`
(`gpui-0.2.2/src/window.rs:763`) by folding `next_frame.cursor_styles` in **reverse paint order** and
taking the first request whose hitbox `is_hovered`. A bar that names no cursor of its own therefore
inherits the body's I-beam. The old comment said this was deliberate (*"No cursor is set anywhere on
the bar"*), but the intent behind it was only that the bar must not show the up/down *resize* glyph.

**Fix.** `.cursor(CursorStyle::Arrow)` on the thumb and track of every scrollbar:
`render_editor_surface_scrollbar` (`editor_render.rs`) and `render_scrollbar` (`mod.rs`, for the tree,
right pane, Git history and Git changes). `Arrow` is the default cursor, not a resize affordance, so
the original intent is preserved.

## 3. Item 1 — the shell profiles: what was built

### Core (`crates/core/src/shell/`, new)

| File | What it holds |
|---|---|
| `profile.rs` | `ShellProfile` + ids, `PersistedShellProfile` (raw-id identity with serde impls), `ShellKey` (17 rows), `SidebarSurface`, `PrefValue`, `ShellSoftOverrides`, `KeyPolicy` and the exhaustive `key_policy(profile, key)` table, `ShellError` |
| `resolver.rs` | `AllowedSidebarSurfaces` (byte mask), `FileSurfacePolicy`, `EffectiveShell` (+ `resolved_surface`, `is_locked`), `ShellInput`, `resolve` |
| `tests.rs` | 15 tests: the exhaustive 17×3 policy table, one resolution test per profile, soft-override precedence, unknown/missing id, the serde contract, the raw-field round trip, the focus overlay, the Temporary-files forcing, the file-lock/temporary-panel split, value-shape checking, the refusal message |

### Persistence (`crates/core/src/vault/metadata.rs`)

`VaultPresentationSettings` gains `shell_profile: Option<String>` and `shell_soft_overrides`, both
additive — **`VAULT_METADATA_SCHEMA` stays 3**. `shell_profile()`, `set_shell_profile()` (the only
explicit profile mutation) and `set_shell_soft_override()` added. Four new tests, including
`an_unknown_profile_id_survives_an_unrelated_metadata_write` and
`a_non_string_profile_field_is_a_metadata_error`.

### App adapter (`crates/app/src/ui/window/shell_policy.rs`, new)

`effective_shell` / `shell_profile` / `shell_dirty` / `shell_unknown_profile_noticed` /
`shell_notice_deduper` / `follow_suspended_until_active_file` on `WorkspaceWindow`, plus:
`shell`, `shell_surface`, `shell_input`, `refresh_effective_shell`, `locked_by`, `set_shell_pref`,
`allow_temporary_surface`, `close_disallowed_surface`, `show_file_surface`, `select_profile`,
`exit_profile`, `apply_profile_transition`, `notice_unknown_profile_if_needed`, `shell_notice`, and
the effective-value accessors (`effective_spellcheck`, `effective_correction_popup`,
`effective_minimap_mode`, `effective_line_numbers`, `effective_flat_two_line`,
`effective_follow_active_file`, `effective_right_pane_visible`, `shell_is_profiled`).

`refresh_effective_shell()` runs at the **top of `render`**, so no frame can paint a stale composition.

### Renderers

| Row | Where it is read now |
|---|---|
| Vault selector, document-control cluster | `render_topbar` (the traffic-light pad stays in every profile; the breadcrumb, `⋯` and focus control stay too) |
| Tabs | `render` assembly + `overlays.rs` (the document menu's tab branch) |
| Sidebar visibility, name filter, action strip, file surface | `render_sidebar`, through `resolved_surface` |
| Status bar (whole bar) / readouts | `render` assembly / `render_status` |
| Right pane | `render` assembly, `right_pane_visible()` and the minimap reservation |
| Minimap mode | the four `minimap_*` readers |
| Line numbers, two-line flat list | the editor render closure and the flat-list renderer |
| Spellcheck underline / correction popup | `spellcheck.rs`, `spelling.rs` |
| Follow | `request_sidebar_reveal_for_active_file`, `disable_sidebar_follow_for_manual_scroll`, `enter_sidebar_file_view`, `capture_sidebar_view_state_model`, the follow button, `git.rs` |

### Surfaces the reader can reach

- **Settings → Interface** gains a **Profile** row first (`Standard` / `Code` / `Notes`), and the eight
  rows the matrix touches render the *composed* value, with a lock glyph, the profile name and *"Fixed
  by Notes. Choose Standard to change it."* when the profile owns the row. A locked row carries **no
  click handler at all**.
- **`⋯` document menu** gains `Profile: Standard / Code / Notes`, `Settings…` and
  `Exit profile → Standard`. The `⋯` control is now enabled with no document and an empty vault, which
  is what makes a minimal shell escapable by pointer.

## 4. Changed and new files

| Path | What changed and why |
|---|---|
| `crates/core/src/shell/{mod,profile,resolver,tests}.rs` | **new** — the pure model, the resolver, the tables |
| `crates/core/src/lib.rs` | registers `pub mod shell` |
| `crates/core/src/vault/metadata.rs` | the two additive fields, `shell_profile()`, `set_shell_profile`, `set_shell_soft_override`, 4 tests |
| `crates/app/src/ui/window/shell_policy.rs` | **new** — the workspace adapter and its choke points |
| `crates/app/src/ui/window/editor_page_math.rs` | **new** `editor_offset_for_units` (the shared source→offset mapping) |
| `crates/app/src/ui/window/editor_render.rs` | the scrollbar's `Arrow` cursor |
| `crates/app/src/ui/window/mod.rs` | the shell fields, the per-frame refresh, the render gates, the topbar/sidebar/status/right-pane gates, the effective-value reads, the `editor_scrollbar_target_offset` refactor onto the shared helper, the `centre_editor_list_on_top` rewrite, the follow suspension, `render_document_more_control` always enabled |
| `crates/app/src/ui/window/overlays.rs` | the document menu's profile section, `profile_menu_row_id`/`profile_menu_row_label`, the menu height estimate, the tab-branch tab gate |
| `crates/app/src/ui/window/settings.rs` | `target_shell` cache, the Profile row, `shell_setting_row`, the eight converted rows, `select_target_profile`, `set_target_shell_soft`, `refresh_target_shell` |
| `crates/app/src/ui/window/find.rs` | the tween cancellation in `clear_find_results` |
| `crates/app/src/ui/window/git.rs` | `show_git_changes` widened to `pub(super)`; the rail button goes through `allow_temporary_surface`; the follow read |
| `crates/app/src/ui/window/spellcheck.rs`, `spelling.rs` | the effective-value reads |
| `crates/app/src/ui/window/tests.rs` | the two new centred-reveal tests |
| `docs/adr/0094-…md`, `docs/adr/README.md` | the decision record and its index entry |
| `docs/working/inkvault-iteration-74-worklog.md` | the iteration's working document |
| `CHANGELOG.md` | the iteration-74 entry |

## 5. Checks

| Command | Result |
|---|---|
| `cargo check --workspace --all-targets --locked` | **passed** (exit 0) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** (exit 0, no warnings) |
| `cargo fmt --all --check` | **passed** (exit 0; `cargo fmt --all` was run first) |
| `cargo test --workspace --locked` | **passed** — **886 passed / 0 failed** across 26 suites (exit 0). Iteration 73 reported 866, so **+20** |
| `cargo test -p inkvault-core --lib` | **passed** — 199 (was 181 before this iteration: +15 shell, +4 metadata −1) |
| `cargo test -p inkvault-app --bins` | **passed** — 499 (was 497: +2 centred-reveal tests) |
| `cargo deny check` | **not-run** — `cargo deny` is not installed |
| `bash ./scripts/source-audit.sh` | **failed** — exit 127 (aborts at line 2794); `PASS=705 FAIL=1`, **identical to the baseline**. Red before this iteration and still red; see §7 |

**No pre-existing failures were found and hidden:** the full workspace suite is green, and every
failure list is empty. The only red gate is the source audit, which is red for the reasons recorded in
§7 and in the project memory (the `window.rs` → `window/` split in iteration 68, plus a script bug that
aborts it); the reader has left it red by instruction since iteration 73. The six audit guards that
this iteration's text changes broke **were found by the baseline comparison, repaired, and re-verified**
— see §7.

**New tests.** `a_centred_reveal_names_its_landing_by_index` and
`a_centred_reveal_uses_the_block_s_own_line_height` (`crates/app/src/ui/window/tests.rs`) pin the
landing arithmetic: the block the landing names, the offset inside it, the clamp at the document start,
the clamp past the last block, the empty list, and that a wrapped block is measured by its own line
height. The core shell tests pin the matrix and the persistence contract.

**Manual checks** (no automated test can assert a platform cursor or a real frame):

1. Hover the editor's scrollbar and the file tree's, the right pane's and both Git scrollbars — the
   pointer must be the ordinary arrow, and the editor's text caret must not appear.
2. In a long note (several hundred lines), open the in-file find bar, search for a word with hits far
   apart, and press `Enter` / the down chevron repeatedly: each press must land the hit **inside** the
   viewport, roughly centred, with the yellow active-match mark visible on it. Repeat with a wrapped
   paragraph and near the top and the bottom of the note.
3. With the find bar open and a query that matches nothing, press the steppers: the editor must not
   move.
4. Settings → Interface → **Profile**: choose `Code`, confirm the vault selector, document-control
   cluster, name filter, action strip and right pane disappear and the file list becomes flat;
   confirm the locked rows show the lock glyph and their descriptions and cannot be clicked; confirm
   the `⋯` menu offers `Exit profile → Standard` and that choosing it restores everything.
5. Choose `Notes`: tabs, right pane, minimap, gutter and the bottom bar disappear; the list is
   two-line; the name filter is still there; the spelling rows read *On* by default and can be turned
   off (the override survives a profile switch and a restart).
6. Reopen the app: the profile must come back. Then edit `.inkvault/vault.json` to
   `"shell_profile": "zen"` and reopen: the shell must be Standard, a notice must say the id is
   unknown, and the file must still say `"zen"` after the app has written it again.
7. In `Code`, open the Git panel from the activity rail (allowed) and then switch to `Notes`: the
   panel must close back to the flat list.
8. Manual scroll the file list in `Notes` (follow must stop), then switch to another note (follow must
   resume).

## 6. Not done and limits

1. **The `SettingsWriter` actor** (handbook §4.3) is **not implemented**. The profile contract does not
   depend on it: the feature's own persistence is vault metadata, which already goes through the
   existing atomic writer, and the app-settings path is unchanged. The actor's value is ordering,
   debouncing and a shutdown flush for concurrent app-settings patches — a hardening of a
   pre-existing path, and the handbook's own risk table lists it as "schedule a persistence spike"
   rather than as a rule this feature needs. Reported as not done, with the reason.
2. **Stale settings target** (handbook §6.4) is **not implemented as a generation counter.** The
   in-window vault switch calls `Window::replace_root`, which builds a **new** `WorkspaceWindow` and
   drops the old entity, so a Settings window bound to the old vault cannot reach a live workspace at
   all (`WindowHandle::update` fails) — a counter would be dead weight on top of that. The broader
   risk the handbook names ("a full `AppSettings` snapshot can lose unrelated changes") is unchanged
   and remains documented.
3. **Pixel-exact centring across never-painted content** is not achievable through the list's public
   API. When the blocks between the viewport and the hit have never been painted, the *block* the
   landing names is chosen from the settings line estimate; the offset inside that block is exact. The
   error is bounded to a few lines and the hit stays well inside the viewport, which is strictly
   better than the previous unbounded shortfall — but the handbook's "the row lands in the middle"
   holds exactly only when the intervening blocks have been measured.
4. **The Settings profile selector routes only the rows listed in §3.** The profile is selected and
   every matrix row is enforced, but the Settings surface does not yet offer a *control* for every
   free row's profile interaction (for instance there is no per-row "reset the override" affordance
   for the two soft spelling rows beyond toggling them back).
5. **`scripts/source-audit.sh` is not repaired.** It has been red since the `window.rs` → `window/`
   split (iteration 68) and a scripted fix is impossible for the reasons recorded in the project
   memory (the backend probe cannot accept a directory, 17 guards do arithmetic on `grep -c`, 3 use
   raw `grep -A/-B`, some guards are Python and reference the deleted `window.rs`). No iteration-74
   bundling guard was added, because adding a guard to an audit that cannot run green would produce a
   guard that is neither provable nor useful.
6. **Platform smoke and the two-line benchmark** (handbook §10 "UI smoke acceptance") were not run:
   the environment has no display server, and a real frame is needed for both. The items that are
   checkable without a display are covered by the tests in §5 and by the manual list above.

## 7. The source audit

`bash ./scripts/source-audit.sh` was run three times — on this iteration's tree, on the baseline with
the changes stashed (`git stash -u` / `git stash pop`), and again after the guard repair below — so the
numbers are a comparison rather than an assertion.

| Run | `PASS` | `FAIL` | Exit |
|---|---|---|---|
| baseline (changes stashed) | 705 | 1 | 127 |
| this iteration, first run | 699 | **7** | 127 |
| this iteration, after the repair | 705 | 1 | 127 |

**The first run was a real regression and it was mine.** Six guards pin source text that the profile
work legitimately moved:

- four guards pinned `!editor_focus_active && self.app.sidebar_visible` (now
  `!editor_focus_active && shell.sidebar_visible`);
- one pinned `!editor_focus_active && self.app.settings.show_tabs` (now
  `!editor_focus_active && shell.tabs_visible`);
- one Python guard asserted the exact line
  `let readouts = self.app.settings.show_status_bar;` inside `render_status` (now
  `let readouts = self.shell().status_readouts_visible;`);
- and `Iteration 26 …` greps `impl Render for WorkspaceWindow` with `-A8`, which my two inserted
  refresh lines pushed the pinned call past.

Every one of those guards describes an invariant that **still holds** — the sidebar is still gated
before the rail and the tree, the readouts setting still gates only the readouts child and never the
rail or the two panel toggles, the focus shell still keeps the command bar. What moved is the *text*.
The guards were re-pinned to the new constructs (whole lines, not fragments), and the render-head
insertion was moved below `theme::sync_selection_color_tokens` so the `-A8` window is not widened —
widening it would have been the weaker fix. The final run is **identical to the baseline**: the same
one pre-existing failure and the same pre-existing abort.

The audit remains red for reasons that predate this iteration and are not repaired here:

1. `./scripts/source-audit.sh: line 2794: assert: command not found` — an Iteration-50 guard's Python
   body is executed by the shell instead of by `python3`, so the script aborts at that line (exit 127)
   and every guard after it never runs. This is a script bug, present in the baseline.
2. `FAIL: the read-only lock refuses every editor change and shows the lock in the chrome` — also
   present in the baseline.

The reader has left the audit red by instruction since iteration 73, and the project memory records
that a scripted repair is not possible (the backend probe cannot accept a directory, 17 guards do
arithmetic on `grep -c`, 3 use raw `grep -A/-B`, and some guards are Python that reference the deleted
`window.rs`). No iteration-74 bundling guard was added, because adding a guard to an audit that cannot
run to completion would produce a guard that is neither provable nor useful.

## 8. Commands

```sh
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all --check
cargo test --workspace --locked
bash ./scripts/source-audit.sh          # red before and after this iteration
```

## 9. What matters for the next iteration

1. **The `SettingsWriter` actor** is the largest piece of the handbook that is still missing. If it is
   wanted, the first question to settle is the one the handbook leaves open: whether the app-settings
   path needs a process-wide writer at all, given that the vault switch replaces the window entity and
   the profile's own persistence is already atomic per vault.
2. **Pixel-exact centring** needs the list's summary to be complete for the region between the
   viewport and the target. One way is to make the editor's centred reveal a *two-frame* move: land
   the hit's block at the top (exact, index-addressed), then pull up on the **next** frame using
   `bounds_for_item` geometry, which by then covers the block above. That is a bounded, testable
   change and it would make the "row in the middle" promise exact for every case.
3. **The `⋯` menu is now the app menu**, and the handbook asks for a `Settings` entry and the profile
   section there; both are in. A keyboard route out of a profile (a command + binding) is not added:
   the handbook deliberately leaves the Notes shortcuts to a product decision, and the `⋯` menu plus
   `Cmd/Ctrl-,` are the two routes that exist.
4. **A guard for the two new invariants** — "no shell-row write outside `set_shell_pref`" and "no
   temporary surface opens without `allow_temporary_surface`" — is what the handbook's §10 "Source
   audits" asks for. It belongs with the audit repair, not before it.

## 10. Revision 2 — the Settings label duplication

**Reported by the user, with `set1.png` and then widened:** the Interface section's converted rows drew
their label and description twice, the outer copy squeezed to about one character per line — and the same
defect was present in **other Settings sections**, not only Interface.

**Cause.** The conversion nested the new composed row inside the row it replaced:

```rust
.child(
    Self::setting_row(&self.settings, "Sidebar", "Show or hide the vault navigation pane.")
        .child(self.shell_setting_row(ShellKey::SidebarVisible, "Sidebar", "…", sidebar, id, listener)),
)
```

`shell_setting_row` already *is* a whole row — it calls `Self::setting_row(settings, label, description)`
internally and appends the control. The outer call therefore added a second label/description column
that owned no control, and `setting_row`'s `.justify_between()` / `.gap_5()` / inner
`.flex_1().min_w(0)` shrank it to ~0 px, wrapping it character by character. Row content was right; the
envelope was wrong.

**Why "other sections" is literally correct.** Two of the eight converted rows — `ShellKey::LineNumbers`
and `ShellKey::Minimap` — live in the **Editor** section. The symptom travelled with the rows.

**Repair.** Removed the outer envelope from all eight converted rows, leaving
`.child(self.shell_setting_row(…))`; removed the profile row's zero-width filler child; removed the six
whitespace-only lines and the trailing whitespace that the aborted scripted passes had left behind
(`rustfmt` reports those as `left behind trailing whitespace`).

**Verification.**

| Check | Result |
|---|---|
| `cargo fmt --all --check` | PASS |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS |
| `cargo test --workspace --locked` | 886 passed; 0 failed |
| `bash ./scripts/source-audit.sh` | exit 127; `PASS=705 FAIL=1` — **identical to the baseline** |
| structural scan for a remaining nested row | **0** occurrences |

**Honest limit.** The duplication is a layout defect and this repo has no test that renders the Settings
window. The repair is therefore proven at the level of *structure* (no nested row remains, every
converted site has exactly the closing parens its expression needs, and the tree compiles, lints, formats
and tests clean) and **not** at the level of pixels. A pixel check needs a run of the app; it is listed as
unverified rather than claimed.

**Process note worth carrying forward.** Three scripted text passes broke the file in three different ways
before `cargo check` was run, and each was "verified" by reading the diff. An independent bracket-depth
scan reporting `final depth: 0` was reassuring and **insufficient** — the file was balanced while still
unparseable, because the defect was a stray `,` at brace depth 4, not an unbalanced paren. Balance is not
well-formedness; only the compiler decides.
