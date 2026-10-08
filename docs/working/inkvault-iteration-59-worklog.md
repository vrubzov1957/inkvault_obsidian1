# InkVault — iteration 59 worklog (working doc)

Baseline: `f322a57` on `main` (clean tree). Project id: `inkvault`.
This file is the iteration's scratchpad: it must survive a context compaction, so it records *where*
everything is, *what* the four requests mean, *what* is already true, and *what* is left.

---

## 0. The four requests (verbatim intent, translated)

The reader numbered them 3, 2, 3, 4 in the original message. Kept in their order below, with the
number the reader used in brackets.

**[R1 — reader's "3"] The Read Aloud "To file" control must not clobber a tab.**
When "To file" is pressed in the TTS player panel (and the status-bar speaker, see R2):
- if a tab already shows the spoken file → **go to that tab** (activate it), do not replace anything;
- else if the current tab is **unlocked** → open the file **in the current tab** (replace its content);
- else (current tab is **locked to another file**, or there is **no tab at all**) → open a **new tab**.

**[R2 — reader's "2"] The status-bar speaker is a session indicator, not an audio indicator.**
- It must be **visible whenever the player plan is active** (session live: not stopped/finished/failed).
- When audio is actually playing it must **light up in the accent colour**.
- Clicking it still goes to the spoken file, with the same tab rules as R1.

**[R3 — reader's "3"] Scrolling the file list ends follow.**
- When the user starts scrolling the tree list or the flat list, the **Follow active file** icon must
  be **disabled** (grey, not active).
- Verify the converse: **without** scrolling it must not switch itself off, and follow must really
  work — opening a file in any tab, or switching tabs/files, must move the list to that file,
  **centred in the viewport as much as the list allows**.

**[R4 — reader's "4"] Remember the reader's scroll position; follow overrides it.**
- Scrolling the list **remembers** where the reader left it.
- Pressing **Follow active file** lights the icon, **centres** the file open in the Markdown editor,
  and switching tabs / history stack / backlinks keeps the panel following that file.
- Switching between **tree and flat** modes must also centre (follow on) / not centre (follow off);
  when not centred, the **remembered scroll position for that mode should come back**.

---

## 1. Where everything lives (map)

All app UI is one giant file: `crates/app/src/ui/window.rs` (≈39 k lines, the view entity is
`WorkspaceWindow`, struct at line 5981, `impl` at 6342).

| Concern | Symbol | Location |
|---|---|---|
| Read Aloud panel button "To file" | `read-aloud-to-file` → `jump_to_current_read_aloud_chunk` | window.rs 28405 / 7550 |
| Read Aloud panel renderer | `render_read_aloud_launch_panel` | window.rs 28075 |
| Status-bar speaker | `status_read_aloud_button`, inserted via `.when_some(read_aloud_button, …)` in `render_status` | window.rs 28931 / 28983 |
| "Is sound playing" | `read_aloud_is_audible` | window.rs 7919 |
| "Is this note being read" | `read_aloud_targets_active_document` | window.rs 7897 |
| Speaker click → navigate + caret | `follow_read_aloud_position` | window.rs 7937 |
| Document → file | `file_id_for_document` | window.rs 7924 |
| Navigation entry point | `navigate_to_file(file_id, NavigationDisposition)` | window.rs 10226 |
| Disposition enum | `NavigationDisposition { CurrentTab, NewTab }` | window.rs 2333 |
| Tab activation flow | `activate_tab_flow` | window.rs 10297 |
| Tabs model | `VaultModel { tabs, active_tab, … }`, `NavigationTab { id, current_file, back, forward, locked }` | models/vault_model.rs 30 / 16 |
| Tab lookup helpers | `active_tab`, `active_file`, `active_tab_is_locked`, `navigate_active`, `open_new_tab` | vault_model.rs 199–300 |
| Follow toggle | `sidebar_follow_button`, `toggle_sidebar_follow_active` | window.rs 24149 / 21543 |
| Follow flag (persisted) | `VaultSession::sidebar_follow_active_file` | core/src/session.rs 649 |
| Follow → reveal request | `request_sidebar_reveal_for_active_file` | window.rs 21527 |
| Reveal consumers | `reveal_pending_tree_file`, `reveal_pending_flat_file` | window.rs 21566 / 21588 |
| Centring helper | `center_fixed_row_list_item` | window.rs 36787 |
| Scroll-restore consumers | `restore_pending_tree_scroll`, `restore_pending_flat_scroll` | window.rs 21610 / 21622 |
| Remembered positions (persisted) | `session.sidebar_tree_top_path`, `session.sidebar_flat_top_path` | core/src/session.rs 651–652 |
| Position capture | `capture_sidebar_view_state_model` / `_if_changed` | window.rs 21634 / 21673 |
| Position restore at startup | `initial_tree_scroll_restore` / `initial_flat_scroll_restore` | window.rs 6427–6428, 6563–6564 |
| List states | `tree_list`, `tree_list_ids`, `flat_list`, `flat_list_ids` | window.rs 6099–6106 |
| List row sync | `sync_tree_list_rows`, `sync_flat_list_rows` | window.rs 21431 / 21466 |
| Tree / flat renderers | `render_tree`, `render_flat_files` | window.rs ~21960 / 22532 |
| Sidebar toolbar (follow button lives here) | `render_sidebar` | window.rs 23509 |
| Mode switches | `show_file_tree`, `show_flat_files`, `show_git_changes` | window.rs 19019 / 19027 / 19035 |
| Custom scrollbar drag | `begin_scrollbar_drag` / `update_scrollbar_drag` | window.rs 19903 / 19938 |
| Manual-scroll precedent | `disable_read_aloud_follow_for_manual_scroll` | window.rs 7270 |

### 1.1 The `list()` scroll hook (the only user-scroll signal for a `ListState`)

gpui 0.2.2 `gpui-0.2.2/src/elements/list.rs`:
- `ListState::set_scroll_handler(&self, handler: impl FnMut(&ListScrollEvent, &mut Window, &mut App))`
  (line 310). The handler is invoked **only** from `StateInner::scroll` (line 487), which is reached
  **only** from the wheel `on_mouse_event` registered in `List::paint` (line 1081).
- `ListScrollEvent { visible_range, count, is_scrolled }` (line 86).
- `scroll_to`, `scroll_to_reveal_item`, `scroll_by` and `set_offset_from_scrollbar` mutate
  `logical_scroll_top` **directly** and never call the handler ⇒ programmatic scrolls are silent, which
  is exactly what R3/R4 need.
- Consequence: the **custom scrollbar drag** (`ScrollbarKind::Tree`, window.rs 19967) is a user scroll
  that the handler cannot see ⇒ it must be hooked separately in `begin_scrollbar_drag`.
- `set_scroll_handler` is not used anywhere in this repo yet.

---

## 2. What is already true (so we do not rebuild it)

- **Follow → reveal is wired for every navigation path.** `request_sidebar_reveal_for_active_file()` is
  called from `navigate_to_file` (10257), `activate_tab_flow` (10309), `navigate_history` (10355),
  `close_tab` (21217) and both mode switches (19023, 19031). It is already gated on
  `session.sidebar_follow_active_file`, and it already expands the tree ancestors of the target.
- **The active row is already the highlight**: the tree/flat rows paint `BG_SELECTED` from
  `vault.active_file()`, not from `selected_node` (ADR-0028).
- **Position memory exists**: `capture_sidebar_view_state_model` records the top row's relative path
  into `session.sidebar_tree_top_path` / `sidebar_flat_top_path` (throttled at 250 ms, and again from
  `sync_session_model` before every session write), and the two paths are restored into
  `pending_*_scroll_restore` at startup.
- **The two lists are independent `ListState`s**, so within one session each mode already retains its
  own exact scroll position across mode switches.
- **The manual-scroll-disables-follow pattern already exists for the editor's Read Aloud follow**
  (`disable_read_aloud_follow_for_manual_scroll`, wired to the editor wheel handler at 34270 and to
  the editor scrollbar drag at 19925). R3 is the same idea for a different flag and a different list.

## 3. What is actually missing (the work)

| # | Gap | Evidence |
|---|---|---|
| G1 | "To file" / speaker click always uses `CurrentTab`, so it **replaces the current tab even when the spoken file is already open in another tab**, and it is **refused with a notice when the current tab is locked**. | window.rs 7560 and 7945: both call `navigate_to_file(file_id, NavigationDisposition::CurrentTab)`. `navigate_to_file` refuses `CurrentTab` into a locked tab (10237–10243). |
| G2 | The status speaker is **built only while audible** and is **always `ICON_MUTED`**. | window.rs 28987–28989 (`read_aloud_is_audible().then(…)`), 28963 (`ICON_MUTED`). |
| G3 | Nothing disables `sidebar_follow_active_file` on a manual scroll of the tree/flat list. | no `set_scroll_handler` call anywhere; `begin_scrollbar_drag` handles `ScrollbarKind::Tree` with no follow hook (19923). |
| G4 | Follow **reveals but does not centre**: `request_sidebar_reveal_for_active_file` sets `pending_sidebar_reveal_center = false`. | window.rs 21540. |
| G5 | Mode switches do **not** restore the remembered position when follow is off, and the follow-centring (once added) would **overwrite** the remembered position because the capture is unconditional. | `show_file_tree`/`show_flat_files` (19019/19027) only call the (gated) reveal; `capture_sidebar_view_state_model` (21634) has no follow guard. |

## 4. Plan (one coherent change per gap)

**G1 — a new navigation intent, "take me to this file without destroying a tab".**
- `VaultModel::tab_showing_file(file_id) -> Option<TabId>`: the active tab if it shows the file, else the
  first tab that does.
- `WorkspaceWindow::reveal_read_aloud_file(file_id)`: focus that tab; else `CurrentTab` when a tab exists
  and is unlocked; else `NewTab`.
- Both `jump_to_current_read_aloud_chunk` and `follow_read_aloud_position` route through it.

**G2 — the speaker asks the session, the colour asks the audio.**
- New predicate `read_aloud_session_active()`: a plan exists and the status is not
  `Idle | Finished | Error` (same shape as `read_aloud_targets_active_document`, without the document
  term). Gates the *presence* of the button.
- `status_read_aloud_button` paints `ACCENT` when `read_aloud_is_audible()` and `ICON_MUTED` otherwise.

**G3 — a wheel or a scrollbar drag over the file list ends follow.**
- Install a `set_scroll_handler` on `tree_list` and `flat_list` once (from `WorkspaceWindow::new`),
  calling `disable_sidebar_follow_for_manual_scroll()`.
- Hook the same call into `begin_scrollbar_drag` for `ScrollbarKind::Tree`.
- The new `disable_sidebar_follow_for_manual_scroll()` mirrors the editor's: it clears the pending
  reveal and the flag, and marks the session dirty.

**G4 — follow centres.**
- `request_sidebar_reveal_for_active_file` sets `pending_sidebar_reveal_center = true` (it only runs
  while follow is on, so "reveal" and "centre" are the same request there).

**G5 — the reader's position survives a follow-centring, and comes back on a mode switch.**
- The remembered position is the *reader's*: `capture_sidebar_view_state_model` skips capture while
  `sidebar_follow_active_file` is set (follow owns the scroll; there is no reader position to record).
- `show_file_tree` / `show_flat_files`: follow on → centred reveal; follow off → re-arm
  `pending_*_scroll_restore` from the session path.
- `restore_pending_tree_scroll` / `restore_pending_flat_scroll` skip the scroll when the list is already
  at the remembered row, so a restore never snaps the reader's sub-row offset to the row top.

## 5. Verification plan

- Extend/amend the source-audit guards for the status speaker (PY58J) and add new ones for R1–R4; prove
  every one non-vacuous with the `inkvault-guard-probe` skill (`cases.iteration-59.json`).
- Unit tests: `VaultModel::tab_showing_file` (active-tab preference, fallback, none).
- New ADR `0063` with an explicit `Supersedes:` quoting ADR-0060's "built only when the answer is true"
  and ADR-0061's "Both speaker glyphs are painted with `ICON_MUTED`".
- Four gates: `scripts/source-audit.sh`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo fmt --all --check`, `cargo test --workspace --locked`. `cargo deny` → **not-run** (not installed).

## 6. Status board

- [x] Reconnaissance + this map.
- [x] G1 tab-reuse navigation — `VaultModel::tab_showing_file` / `tab_showing_file_in` (+3 unit tests),
      `WorkspaceWindow::reveal_read_aloud_file`, and both doors routed through it
      (`jump_to_current_read_aloud_chunk`, `follow_read_aloud_position`).
- [x] G2 session-gated, accent-when-audible speaker — `read_aloud_session_active()` gates presence;
      `status_read_aloud_button` reads `audible` once and paints `if audible { ACCENT } else { ICON_MUTED }`;
      the tooltip verb follows the same split.
- [x] G3 manual scroll ends follow — `install_sidebar_scroll_handlers` (both lists, called once from
      `WorkspaceWindow::new`), `disable_sidebar_follow_for_manual_scroll`, and the `ScrollbarKind::Tree`
      arm of `begin_scrollbar_drag`.
- [x] G4 follow centres — `pending_sidebar_reveal_center = true` in
      `request_sidebar_reveal_for_active_file` (restores ADR-0031's rule).
- [x] G5 remembered position survives centring / returns on mode switch — `enter_sidebar_file_view` asked
      by both switches, the early return in `capture_sidebar_view_state_model`, and the
      already-at-the-row skip in both restores.
- [x] Guards + probe — PY59A–PY59E; `cases.iteration-59.json`, **39/39** non-vacuous (first run of the
      four feature guards: 35/35).
- [x] ADR-0063 — supersedes two rules in ADR-0060 and one in ADR-0061; restores ADR-0031's centring;
      `docs/adr/README.md` appended.
- [x] Four gates + report + zip.

## 7. Outcome

Baseline `f322a57`. All four gates green: audit `SUMMARY: PASS=804 FAIL=0`, `cargo fmt --all --check`
exit 0, clippy exit 0, `cargo test --workspace --locked` → 21 suites, **625 tests, 0 failed** (622 at the
baseline). `cargo deny` → **not-run** (not installed). Report
`docs/iteration_reports/inkvault-iteration-59-report.md`; archive `dist/inkvault-iteration-59-result.zip`.

### The one gate-harness defect this iteration found

`${PIPESTATUS[0]}` is a **bash** array. This repo's shell is zsh, where `PIPESTATUS` is unset, so the
four-gate recipe's `… | tail -N; echo "EXIT=${PIPESTATUS[0]}"` prints `EXIT=` — empty — and a green-looking
log proves nothing. Re-run without the pipe: `cargo clippy … > log 2>&1; echo "EXIT=$?"`. (In zsh the
array is `${pipestatus[1]}` — lowercase, and 1-based.) The recipe in
`.workbuddy-ai/memory/repo-workflow.md` still carries the broken form.

### Durable lessons (mirrored into the report)

- "Go to X" ≠ "open X here": the first may reuse a tab, the second destroys what is in front of the
  reader — and is *refused* for a pinned tab, so the control does nothing at all.
- One control, two facts, two channels: presence = the session, colour = the audio. Collapsing them
  hides the route back to a paused session exactly when it is needed.
- A mode over a scroll position and the reader's hand cannot both own it; the hand wins, and the ending
  must also drop the queued reveal or the list moves once more *after* the reader took over.
- The capture must be *skipped*, not overwritten, while follow owns the scroll — otherwise a mode switch
  faithfully restores the position the *mode* chose.
- `set_scroll_handler` is the right door because only the wheel can open it (`scroll_to` is silent), so
  follow's own centring cannot switch follow off.
- ADR-0031 has required centring since iteration 40 and the code did the opposite; 800 guards and four
  green gates saw nothing because **no guard asserted it**. An accepted rule with no guard is a rule the
  code can drift away from silently.


---

## 8. Correction after shipping: the file-list scroll crashed the app

The packaged build aborted on the first wheel over the file list. Full account in the report's
"Correction" section and in **ADR-0064**; the short version:

- **Cause:** gpui calls a `set_scroll_handler` callback from `StateInner::scroll` **while the list's own
  `RefCell` is `borrow_mut`'d** (`list.rs` 1085 → 487 → 525). The handler called
  `disable_sidebar_follow_for_manual_scroll` → `mark_session_dirty` → `sync_session_model` →
  `capture_sidebar_view_state_model` → `self.tree_list.logical_scroll_top()` (`self.0.borrow()`, `:318`)
  → `already borrowed: BorrowMutError` → panic → abort.
- **Why the new early return did not save it:** the capture skips while `sidebar_follow_active_file` is
  set, but the caller clears that flag on its first line — so the capture ran.
- **Fix:** the state change stays synchronous; the persist is queued (`deferred_session_dirty`) and drained
  by `tick` via `apply_deferred_session_dirty`, where no list borrow is held. The position is still the
  reader's, because `StateInner::scroll` writes `logical_scroll_top` *before* calling the handler.
- **Guard:** `Iteration 59 correction the sidebar scroll handler cannot re-enter the list it is scrolling`
  (`PY59E`) — the installer must contain no `mark_session_dirty` / `logical_scroll_top` /
  `capture_sidebar_view_state_model` / `scroll_to`.
- **Gates after the correction:** audit `PASS=805 FAIL=0`, fmt/clippy clean, 625 tests, probe
  `non-vacuous 47/47` (6 labels). `cargo deny` not-run.
- **Not verified at runtime by me:** the repo has no gpui test harness, so no automated test can press a
  wheel. The rebuild plus a real scroll is the reader's check.
