# InkVault — Iteration 50 report

**Date:** 2026-09-30  
**Status: COMPLETE (native compile + clippy + tests + audit + guard non-vacuity probes verified; GUI gesture traces and a bundled-`.app` media-key check still pending)**

## Diagnosis

Three field reports, and each one turned out to be a different kind of gap.

1. **A capability the workspace had no integration for at all.** The OS did not know InkVault was
   playing anything, so the media keys addressed some other application.
2. **A navigation-model gap.** Tabs could open, activate and close, and nothing else — no menu, no
   reorder, no way to protect a tab.
3. **A second entry point into a pipeline that already existed.** `Alt+Enter` produced system
   autocorrect suggestions; the right-click menu on the same word did not show them.

Every one was reproduced in the source before any edit. Item 1 needed field research first, because
the question was never "does a library exist" but "which one does not violate this workspace's
dependency and `unsafe` constitution".

## Что сделано

### 1. Host-owned OS media session (macOS)

New module `crates/app/src/platform/media_session.rs` (423 lines, the platform-neutral half plus a
`macos` submodule), registered in `crates/app/src/platform/mod.rs`.

- `MediaSession::new()` returns the handle **and** a `Receiver<MediaSessionEvent>`.
- Six remote commands are registered and enabled: toggle-play-pause, play, pause, next, previous,
  stop.
- The handler installed by `attach` does exactly one thing — `events.try_send(event)` — because
  `MPRemoteCommandCenter` invokes it on a thread this crate does not own.
- `tick` drains the channel through `drain_media_session_events`, dispatching to the entry points the
  toolbar and keyboard already use: `toggle_read_aloud`, `move_read_aloud(±1, false)`,
  `stop_read_aloud`.
- `sync_media_session` derives the now-playing metadata and playback state from the single Read Aloud
  state machine once per pump. `Idle`/`Error`/`Finished` map to `Stopped`, which releases the
  now-playing slot instead of leaving a frozen tile.
- `MEDIA_SESSION_IS_WIRED = cfg!(target_os = "macos")` is the capability constant. Windows (SMTC) and
  Linux (MPRIS) are documented stubs that report "unavailable".

**The dependency decision was made on measured evidence.** `souvlaki 0.8.3` was the first candidate
and is rejected: against the committed `Cargo.lock` it would add a third `core-graphics` major
(`^0.22` vs the `0.23.2`/`0.24.0` present), a third `cocoa` major (`^0.24` vs `0.25.0`/`0.26.0`), a
fourth `windows` major (`^0.44` vs `0.56.0`/`0.57.0`/`0.61.3`), and on Linux either a native
`libdbus-1` dependency or `zbus ^3.9` (vs the `5.19.0` already pulled in by `trash`) **plus a second
async runtime** — its `use_zbus` backend spawns its own thread and a `pollster` executor.
`objc2-media-player 0.3.2` requires `objc2 >=0.6.2,<0.8.0` (have `0.6.4`), `objc2-foundation ^0.3.2`
(have), `objc2-app-kit ^0.3.2` (have, optional and unused here) and `block2 >=0.6.1,<0.8.0` (already
in the graph via `objc2-app-kit`). **Measured: `Cargo.lock` changed by +12 lines and one new package,
with zero duplicate majors.**

**The cost, stated plainly:** every `objc2-media-player` method is `pub unsafe fn`, so this is the
workspace's **second** `unsafe_code` exception. The lint is `deny`, not `forbid`, and the guard's
stated purpose is that a second exception cannot appear *unnoticed* — not that one never can.

### 2. Tab locking, right-click menu and reorder

- `NavigationTab::locked` plus `SessionTab::locked` (`#[serde(default)]`, so an older session file
  still loads), threaded through open, restore and persist.
- `VaultModel`: `tab_is_locked`, `active_tab_is_locked`, `set_tab_locked`, `tab_index`, `move_tab`,
  `tabs_for_close_others`, `tabs_for_close_to_the_right`, and the free `closable_tab_ids` /
  `TabCloseScope` pair they share.
- `ContextMenuTarget::Tab(TabId)` with Close, Close Others, Close to the Right, Lock/Unlock (checked
  row), Move Left, Move Right. The id is the tab under the pointer, which is deliberately **not**
  necessarily the active tab.
- A locked tab shows a padlock, keeps a **dimmed but clickable** close button, and refuses to change
  the file it shows. Every refusal calls `show_notice` — the corner popup the report asked for, which
  already existed, so no second toast surface was added.
- `Ctrl+Tab` / `Ctrl+Shift+Tab` cycle tabs.

**The lock has a precise meaning, and it is asserted in both directions:**

> A lock constrains what may happen **to** a tab — it may not be closed and it may not change which
> file it shows. It never constrains the user's ability to reach it.

So `close_tab`, `navigate_active`, `go_back` and `go_forward` refuse a locked tab, while
`activate_tab`, `activate_next_tab` and `move_tab` do not.

**A bulk close is a query plus a loop, never a bulk mutation.** `tabs_for_close_others` /
`tabs_for_close_to_the_right` *return* candidates, and `request_close_tabs` runs each through
`request_close_tab` — so a tab holding unsaved edits reaches the same `pending_tab_close` /
save-confirmation path a lone close uses. A mutating `close_other_tabs` would have been shorter and
would have discarded work the user was never asked about. Locked tabs are skipped and counted, and
the summary reports what actually happened (`Closed N of M tabs; K waiting for save; K locked`).

### 3. Spelling corrections above Cut/Copy/Paste

Right-clicking a misspelled word in the editor now shows up to **3** corrections at the very top of
the menu; clicking one fixes the word and closes the menu.

- `editor_offset_for_pointer` resolves the source offset from the rows painted during prepaint, using
  the **plain** hit test rather than the drag-selection variant — a pointer outside the painted band
  has no word under it, and guessing the nearest row would offer corrections for a word the user
  never clicked. The caret is never consulted, because a right-click must not move it.
- `spell_suggestion_request_at(offset)` is the shared request builder (range lookup, revision guard,
  not-caught-up refusal). `Alt+Enter` passes the caret; the menu passes the pointer.
- `replace_spelling` is the shared apply path (document exists, revision matches, the range still
  spells the word), so a second implementation cannot forget the checks.
- `ContextMenuSpelling` is a **second state slot** beside the `Alt+Enter` popup, because one slot
  would let whichever entry point fired last steal the other's answer. Opening either retires the
  other.
- `suggestions: Option<Arc<[String]>>` distinguishes "still checking" (one placeholder row, replaced
  in place — the menu never blocks on the worker), "nothing to offer" (no row; the menu stays a plain
  Cut/Copy/Paste menu) and "here are the answers".

### Corrected on the way through

`VaultModel::activate_next_tab` was written by the tab work but had no caller, and its "skip locked
tabs" rule contradicted `active_tab_is_locked`'s own documentation that focusing a locked tab is
always allowed. Skipping makes a pinned tab unreachable from the keyboard — a reachability bug wearing
a safety badge — and lets a lock on one tab change how the keyboard moves between all the others. It
now lands on the neighbour unconditionally through the pure `cycled_tab_index` helper, is bound to
`Ctrl+Tab` / `Ctrl+Shift+Tab`, and both wrap-around cases have tests.

## Изменённые / новые файлы

New:

- `crates/app/src/platform/media_session.rs` — the media session (interface + `macos` backend).
- `crates/app/assets/icons/lock.svg` — the padlock.
- `docs/adr/0043-iteration-50-system-media-session-tab-locking-and-context-menu-spelling.md`
- `docs/architecture/inkvault-iteration-50-worklog.md` — the field research and task map, written
  before the first edit so the work survived context loss.
- `docs/iteration_reports/inkvault-iteration-50-report.md` (this file).

Modified:

- `crates/app/Cargo.toml`, `Cargo.lock` — `objc2-media-player` plus the direct `objc2` /
  `objc2-foundation` / `block2` entries the FFI module names.
- `crates/app/src/platform/mod.rs` — registers the module.
- `crates/app/src/ui/window.rs` — the media-session wiring, the tab menu, the lock guards, the
  spelling block, the pointer-offset helper.
- `crates/app/src/models/vault_model.rs` — the lock, the bulk-close queries, `cycled_tab_index`.
- `crates/core/src/session.rs` — `SessionTab::locked`.
- `crates/app/src/ui/icons.rs`, `crates/app/src/assets.rs` — the lock icon constant and whitelist.
- `crates/app/src/commands.rs`, `crates/app/src/keymap.rs` — `NextTab` / `PreviousTab`.
- `scripts/source-audit.sh` — the widened `unsafe` guard and 8 new Iteration-50 guards.
- `docs/adr/README.md`, `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` — the
  index line and the append-only `35.30. Iteration 50` amendment.

## Важные архитектурные решения

1. **The platform handler may only enqueue.** It runs on a thread we do not own; touching GPUI there
   is a re-entrant mutation of an entity the UI is midway through using. The module is GPUI-free and a
   guard asserts it.
2. **The session mirrors, it does not own.** Metadata and playback are derived once per pump from the
   single Read Aloud state machine, so a new Read Aloud path cannot leave the tile stale.
3. **A mirror that is not cleared keeps the keys.** `Idle`/`Error`/`Finished` → `Stopped` →
   `setNowPlayingInfo(None)` releases the slot.
4. **`souvlaki` is rejected on measured evidence**, recorded in the manifest comment and the ADR so
   the evaluation is not repeated.
5. **A lock constrains content, never reach.** Asserted in both directions by a guard.
6. **A bulk close is a query plus a loop**, so it cannot bypass save confirmation.
7. **A second entry point shares the pipeline, never the state.**
8. **"Still checking", "nothing" and "here they are" are three different states**, and the menu never
   blocks on the worker.

## Checks

- `cargo fmt --all --check` → **passed** (clean).
- `cargo clippy --workspace --all-targets --locked -- -D warnings` → **passed**, 0 lints. The only
  output is the pre-existing future-incompatibility notice for `block v0.1.6` /
  `proc-macro-error2 v2.0.1`, which is a notice about third-party crates, not a lint.
- `cargo test --workspace --locked` → **529 passed; 0 failed; 0 ignored** across 21 test binaries
  (Iteration 49: 519).
- `bash ./scripts/source-audit.sh` → **PASS=703 FAIL=0** (703 guards; 8 new this iteration, and the
  single-`unsafe`-exception guard widened in place to name two files).
- Guard non-vacuity probe (`/tmp/guard_probe50.py`) → **8/8 new guards proven non-vacuous**. For each:
  run clean (pass), inject the regression (fail), restore (pass).
- `just audit-source` → **not-run as such**: `just` is not on this host's PATH for the agent session.
  The recipe's body (`bash ./scripts/source-audit.sh`) was run directly, which is what the Justfile
  does.
- `cargo deny check` → **NOT RUN**: `cargo-deny` is not installed on this host (`error: no such
  command: 'deny'`), so the dependency-policy half of `just check` is unverified this iteration.
  Reported as not-run rather than as passing. The dependency change is small and its evidence is
  recorded above, but that is not the same as the policy check having run.
- GUI traces (the keyboard pause key, the forward button, Control Center, right-clicking a tab,
  right-clicking a misspelled word, a drag reorder) → **not-run**: they need a GPU host and a human at
  the pointer.

### One clippy lint, and what it was

`clippy::needless_return` fired on the `Stopped` arm of `publish` in `media_session.rs`: the match is
the last statement, so the arm's explicit `return;` was redundant. Removing it is
behaviour-preserving — the arm falls out of the function exactly like the other two — and the comment
now says so, because the `return;` reads as load-bearing when it is not.

### The audit's `gq` helper cannot see an untracked file

Found by the non-vacuity probe, which is what it is for: the probe reported that the
capability-constant guard **failed on the clean tree**, not that it failed to fail.

`gq` (the single-file, context-preserving search helper) uses `git grep` and returns early when
`git grep` reports "no match" (`rc == 1`), so it never reaches the plain-`grep` fallback on the next
line. `git grep` searches **tracked** files. `crates/app/src/platform/media_session.rs` is new and
therefore untracked, so every `gq` against it returned "not found" while the content was right there:

```
$ gq -q "pub enum MediaSessionEvent" crates/app/src/platform/media_session.rs   # rc=1
$ tree_grep_q -u "pub enum MediaSessionEvent" crates/app/src/platform/media_session.rs   # rc=0
```

The guard passed only because it also asserted things about tracked files; the media-session half was
inert. It now uses `tree_grep_q -u`, which is the helper that exists for exactly this and which
`search_q` already uses for the same reason.

**This is a trap for the next guard author, and it is not fixed here.** A guard written against a
brand-new file with `gq` will silently pass/fail on the file's *git staging state* rather than on its
content, and it will start working the moment the file is `git add`ed — which hides the mistake.
Guards over a new file must use `tree_grep_q -u` (or plain `grep`/`python3`). Making `gq` itself
untracked-aware is a change to shared infrastructure that every one of the 703 guards runs through,
and it was not worth taking on inside this iteration.

### Three older guards caught this iteration's edits

`context menu explicitly occludes underlying hitboxes`, `Iteration 25 document menu clamps to the live
window viewport` and `Iteration 26 document menu is anchored below its topbar trigger` all scan a
fixed line window after `fn render_context_menu` with `gq -A35`/`-A70`/`-A80`. Hoisting `checked_row`
out of the `Document` arm and expanding the editor's height estimate pushed their targets out of those
windows **without changing any behaviour**.

The guards are correct and were left intact. The fix belongs in the code that moved, not in the
guards: the shared closure now sits after the clamp block, where it is still in scope, and the height
computation became a named free function called on one line. Weakening a guard to accommodate an
insertion would remove the only thing watching that geometry.

## Точные команды проверки

```bash
export PATH="/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH"
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash ./scripts/source-audit.sh
python3 /tmp/guard_probe50.py          # 8/8 non-vacuous
cargo deny check                       # NOT RUN: cargo-deny is not installed on this host
```

## Известные ограничения

- **No GUI run happened in this session.** Everything is verified at the compile, unit-test and audit
  level only. In particular: whether the OS actually routes the media keys to InkVault, whether the
  Now Playing tile renders, whether the padlock reads well at 12 px, and whether the suggestion rows
  appear above the clipboard rows in a real paint are all structural arguments plus tests. None was
  observed on a device.
- **`MPRemoteCommandCenter` from a non-bundled binary is unverified.** `just dev` runs a bare
  executable, not a `.app`. If the framework requires a bundle, the honest statement is "works in the
  packaged build" — that must be recorded rather than papered over.
- **The drag reorder is deferred.** The field report asked for it conditionally ("if it works out"),
  and the context menu's Move Left / Move Right ships as the complete keyboard-free equivalent. The
  work to resume it is named in the worklog: `TabDragState { tab_id, origin, dragging }` mirroring
  `TreeDragState`, `begin_tab_drag_candidate` / `update_tab_drag` (threshold
  `TREE_DRAG_THRESHOLD_PX`) / `finish_tab_drag` → `VaultModel::move_tab`, and suppression of tab
  activation while `dragging` is set. GPUI's `on_drag`/`on_drop` is **not** the pattern — it is unused
  anywhere in this workspace.
- **Windows and Linux have no media session.** The stubs report "unavailable" and
  `MEDIA_SESSION_IS_WIRED` is `false` there. The intended APIs are named in the module header.
- **The `Alt+Enter` popup and the context menu cannot both be mid-request.** Opening either retires
  the other. This is deliberate, and it is why one worker channel can serve both.
- **`docs/architecture/inkvault-iteration-49-worklog.md` is an uncommitted leftover** from the
  previous iteration's session. It is not part of this iteration and can be deleted.
- **The `unsafe` surface grew by one audited module.** `platform/media_session.rs` joins
  `rich_clipboard.rs`. Both are pinned by path in one guard, and the guard also asserts that the
  media-session allowance sits on the `macos` submodule and that the platform-neutral half contains no
  `unsafe` at all.

## Следующей итерации важно

1. **Verify the media session on a real desktop** — the pause key, the forward button, Control Center
   — and check whether a bundled `.app` is required. Record the answer; do not assume it.
2. **Resume the tab drag reorder** if it is still wanted, following the pattern named above.
3. **`cargo deny check` is still unrun.** Either install `cargo-deny` on the host or stop treating
   `just check` as a complete gate.
4. **Teach `gq` about untracked files, or stop using it on new ones.** See the section above: a guard
   over a brand-new file silently reports "not found" until the file is staged, which hides the
   mistake rather than surfacing it.
5. **A future "Close All"** must follow the query-plus-loop shape, not a bulk mutation.
6. **Any future path that closes a tab or replaces the file a tab shows must consult the lock**, and
   any path that *reaches* a tab must not.
