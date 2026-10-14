# ADR-0043: Iteration 50 host-owned OS media session, tab locking with a right-click menu, and spelling corrections in the editor context menu

- Status: Accepted
- Date: 2026-09-30
- Supersedes: nothing. This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only `35.30`
  amendment section. It extends **ADR-0038** (the single `unsafe_code` exception and the
  capability-constant pattern) and **ADR-0002** (navigation-flow tabs), and it restates one rule from
  **ADR-0029/ADR-0030** (the platform spellcheck boundary) for a second entry point. None of those is
  replaced.

## Context

Three field reports. One is a missing capability the workspace had no integration for at all, one is
a navigation-model gap, and one is a second entry point into a pipeline that already existed.

### 1. The operating system did not know InkVault was playing anything

Read Aloud works, but it plays **out of process**. `plugins/tts_host.rs` writes the synthesised
artifact to a private temp file and hands it to a player process: `/usr/bin/afplay` on macOS, a
generated PowerShell script driving `System.Windows.Media.MediaPlayer` on Windows, and the `linux`
branch of the same function. Pause exists only on Windows, through a `*.ctl` sidecar file; on macOS
there is no pause at all and the process is killed and restarted.

Nothing anywhere registered with a platform media session. A search for `MPRemoteCommandCenter`,
`MPNowPlayingInfoCenter`, SMTC, MPRIS, `MediaControls` and "Now Playing" returned nothing, and the
Read Aloud supplement
(`docs/architecture/inkvault-tts-read-aloud-plugin-supplement-v1.md`, 2136 lines) does not mention
media keys. So the keyboard pause key, the transport buttons on headphones, Control Center and the
Now Playing widget all addressed whichever **other** application owned the system's now-playing slot.
Pressing pause while InkVault read a note did nothing, and the forward button skipped somebody else's
track.

The mapping the field report asked for is direct, because a TTS "track" is a chunk:

| transport gesture | Read Aloud meaning |
|---|---|
| pause key / play-pause | `toggle_read_aloud` |
| forward / next-track button | `move_read_aloud(+1)` — the next chunk |
| back / previous-track button | `move_read_aloud(-1)` |
| stop | `stop_read_aloud` |

### 2. Tabs could not be managed, and nothing could be protected

The tab strip could open, activate and close a tab, and nothing else. There was no context menu, no
reorder, and no way to protect a tab from an accidental close. The reported need was a right-click
menu with **Close**, **Close Others**, **Close to the Right**, plus a **lock** that pins a tab's
content: a locked tab cannot be closed and cannot have the file it shows replaced, and an attempt at
either has to say so in the corner rather than silently doing nothing.

Two constraints made this more than a menu. First, "Close Others" can close a tab holding unsaved
edits, so it must reach the same save-confirmation path a single close uses rather than mutating the
model directly. Second, the lock had to be given a **precise** meaning, because the obvious reading —
"the tab is frozen" — would make the tab unreachable and is not what a pin is for.

### 3. The editor context menu ignored a misspelled word under the pointer

`Alt+Enter` already produced system autocorrect suggestions for the word at the caret
(`request_spell_suggestions` → `spellcheck_worker.suggestion_requests` → `apply_spell_suggestion_result`
→ `SpellSuggestionMenu`). Right-clicking the same word opened a menu offering only Cut, Copy, Paste,
Paste as Plain Text and Select All. The corrections existed; the surface the user was already in did
not show them.

The complication is that a right-click **must not move the caret** (macOS behaviour), so the
caret-based lookup `Alt+Enter` uses cannot be reused as-is. The pointer's source offset has to be
resolved independently, and carried on the menu, because the caret is not a place the menu may read
from.

## Decision

### 1. The media session is host-owned, per-platform, behind one neutral interface

A new module `crates/app/src/platform/media_session.rs` owns the whole feature. It exposes a
platform-neutral surface — `MediaSession::new()`, `set_metadata`, `set_playback`, the
`MediaSessionEvent` enum, and `MEDIA_SESSION_IS_WIRED` — and selects a backend with
`#[cfg(target_os = "macos")]`. The macOS backend is the only one implemented; Windows (SMTC through
the `windows` crate already in the graph) and Linux (MPRIS over the `zbus` version already pulled in
by `trash`) are documented in the module header and left as stubs that return "unavailable".

`MEDIA_SESSION_IS_WIRED` is the capability flag, in the shape ADR-0038 established with
`rich_clipboard::PASTE_READS_RICH_TEXT`: it is `cfg!(target_os = "macos")`, derived from the target
rather than asserted, so the rest of the application cannot claim a session it does not have.

**`souvlaki` was evaluated first and rejected on measured evidence.** Against the committed
`Cargo.lock` it would add a third `core-graphics` major (`^0.22` versus the `0.23.2`/`0.24.0`
present), a third `cocoa` major (`^0.24` versus `0.25.0`/`0.26.0`), a fourth `windows` major (`^0.44`
versus `0.56.0`/`0.57.0`/`0.61.3`), and on Linux either a native `libdbus-1` system dependency or
`zbus ^3.9` (versus the `5.19.0` already present) **plus a second async runtime** — its `use_zbus`
backend spawns its own thread and a `pollster` executor, which is the same shape as the "a dependency
that requires a second scheduler/lifecycle is an ADR-level runtime change" rule. `objc2-media-player
0.3.2` requires `objc2 >=0.6.2,<0.8.0` (present: `0.6.4`), `objc2-foundation ^0.3.2` (present),
`objc2-app-kit ^0.3.2` (present, optional and unused here) and `block2 >=0.6.1,<0.8.0` (already in
the graph via `objc2-app-kit`). Adding it changed `Cargo.lock` by **+12 lines and one new package,
with zero duplicate majors**.

The cost is stated plainly: every `objc2-media-player` method is `pub unsafe fn`, so this is the
**second** `unsafe_code` exception in the workspace. The workspace lint is `deny`, not `forbid`, and
ADR-0038's guard exists so that a second exception cannot appear *unnoticed* — not so that one can
never appear. The guard now names **both** audited files by path.

### 2. The platform handler enqueues and does nothing else

`MPRemoteCommandCenter` delivers a transport command on a thread this crate does not own. Calling into
the workspace from there would be a re-entrant mutation of an entity the UI is midway through using,
so the handler installed by `attach` does exactly one thing:

```rust
let handler = RcBlock::new(
    move |_event: NonNull<MPRemoteCommandEvent>| -> MPRemoteCommandHandlerStatus {
        let _ = events.try_send(event);
        MPRemoteCommandHandlerStatus::Success
    },
);
```

`MediaSession::new()` returns the handle **and** the receiving end. The existing frame pump drains it
in `tick` through `drain_media_session_events`, dispatching to the entry points the toolbar and the
keyboard already use (`toggle_read_aloud`, `move_read_aloud(±1, false)`, `stop_read_aloud`). That is
the same "worker → bounded channel → pump" shape the read-aloud, spellcheck and search workers use,
so it introduces no new lifecycle. The whole module is GPUI-free, and an audit guard asserts it: no
`use gpui`, no `gpui::`, and no `cx.`/`workspace.`/`self.` inside the handler block.

Registered commands: toggle/play/pause, next, previous, stop. Six commands rather than one
`togglePlayPause` so the discrete Play and Pause events can be honoured — `Play` only acts from
`Paused`, `Pause` only from `Preparing`/`Playing`, because the system may deliver either.

### 3. The session mirrors Read Aloud; it does not own a second copy of it

Outbound, `sync_media_session` runs once per pump and **derives** both halves of the now-playing tile
from the single Read Aloud state machine: the metadata (title = the current segment's text, artist =
the note name, album = the vault display name, duration = the chunk's `audio_seconds`) and the
playback state. It is derived rather than pushed from each transition site because there are many
transition sites and one derivation — a new Read Aloud path cannot leave the tile stale, and the
steady state costs two equality comparisons.

Three details are load-bearing:

- `Idle`, `Error` and `Finished` all map to `Stopped`, which calls `setNowPlayingInfo(None)` and
  releases the now-playing slot. Leaving a frozen tile would keep the media keys captured by an app
  that is not playing.
- `MPNowPlayingInfoPropertyPlaybackRate` is published as `1.0` while playing and `0.0` while paused,
  which is what lets the system advance the scrubber itself between publishes.
- Metadata labels are truncated through `bounded_label` at `METADATA_LABEL_CHARS` (120), on character
  boundaries with whitespace collapsed, because a paragraph-length title would be pasted into the
  system tile verbatim.

### 4. A tab lock pins a tab's content, never the user's ability to reach it

`NavigationTab::locked` is the single fact; `SessionTab::locked` carries it across restarts with
`#[serde(default)]` so an older session file still loads.

The invariant, stated once and asserted by a guard in both directions:

> A lock constrains what may happen **to** a tab — it may not be closed and it may not change which
> file it shows. It never constrains the user's ability to reach it.

So `close_tab`, `navigate_active`, `go_back` and `go_forward` refuse a locked tab, while
`activate_tab`, `activate_next_tab` and `move_tab` do not. Two consequences follow that a coarser rule
would have got wrong:

- **Cycling must not skip a locked tab.** Skipping makes a pinned tab unreachable from the keyboard —
  a reachability bug wearing a safety badge — and it lets a lock on one tab change how the keyboard
  moves between all the others. `activate_next_tab` delegates to a pure `cycled_tab_index` helper,
  which is also what makes both directions share one definition of "the neighbour".
- **A locked tab may be reordered.** Position is neither closing nor content.

The model refuses as a **backstop**; the UI checks first, because only the UI can explain why nothing
happened. Both `request_close_tab` and `navigate_to_file` test the lock and call `show_notice` with
the corner popup the report asked for. `show_notice` already existed, so no second toast surface was
added.

### 5. A bulk close is a loop over the single-close entry point

`VaultModel::tabs_for_close_others` and `tabs_for_close_to_the_right` **return** the tabs a bulk
command would close rather than applying it. They are pure queries, and they share one definition of
"which tabs does this close" (`closable_tab_ids`, with the `TabCloseScope` enum) so the two menu rows
cannot disagree about whether a locked tab counts.

The window then runs each candidate through `request_close_tab`, in a loop. This is the whole point:
a tab holding unsaved edits has to reach the same `pending_tab_close` / save-confirmation path a lone
close uses, otherwise "Close Others" would discard work the user was never asked about. A mutating
`close_other_tabs` would have been shorter and would have lost data.

The summary line reports what actually happened. A deferred close is not a closed tab, so the message
is `Closed N of M tabs` with `; K waiting for save` and `; K locked` appended when they apply. Locked
tabs are **skipped and counted**, not used to refuse the whole command, because refusing everything
because one tab is pinned is unhelpful.

### 6. The tab menu and the reorder both exist; the drag is the optional half

`ContextMenuTarget::Tab(TabId)` carries the tab the gesture started on, which is deliberately **not**
necessarily the active tab: "Close to the Right" and "Lock" are about the tab under the pointer. The
menu offers Close, Close Others, Close to the Right, Lock/Unlock as a checked row, and Move Left /
Move Right.

Move Left / Move Right is not a substitute for the drag the report asked for "if it works out" — it is
the keyboard-free equivalent, and it is what makes the reorder reachable when the drag is not. The
drag itself is recorded as deferred in the iteration report; the in-house pointer-drag pattern it
would follow (`TreeDragState` and its three methods) is named there so the work is resumable. GPUI's
`on_drag`/`on_drop` is **not** the pattern to use: it is unused anywhere in this workspace.

The padlock is a new `icons/lock.svg` rendered in the tab, and the close button **stays clickable**
while dimmed, because the report asked to be *told* why closing is refused. Hiding the affordance
would remove the explanation.

### 7. One spelling pipeline, two entry points

The editor's right-click resolves the source offset under the pointer through a new
`editor_offset_for_pointer`, which redoes the hit test against the rows painted during prepaint. It
uses the **plain** hit test (`editor_pointer_row_for_point`), not the drag-selection variant: a
pointer outside the painted band has no word under it, and guessing the nearest row would offer
corrections for a word the user never clicked.

Three things are shared rather than duplicated, so the two entry points cannot drift:

- `spell_suggestion_request_at(offset)` builds the request — the range lookup, the revision guard and
  the "the spellcheck pass has not caught up with the buffer" refusal. `Alt+Enter` passes the caret;
  the menu passes the pointer.
- `replace_spelling` applies a chosen correction, with the guards that make a stale target impossible:
  the document must exist, still be at the request's revision, and still spell the word at the
  remembered range.
- `apply_spell_suggestion_result` is the one dispatcher for the worker's answer.

The **state** is not shared. `ContextMenuSpelling` is a second slot on `ContextMenuState`, beside
`PendingSpellSuggestion` / `SpellSuggestionMenu` for the popup. One slot would let whichever entry
point fired last steal the other's answer, and the two surfaces have different lifetimes — the popup
anchors to the caret and dies on the next keystroke, the menu anchors to the pointer and outlives the
click that opened it. Opening either one retires the other, so only one can be mid-request.

`suggestions: Option<Arc<[String]>>` distinguishes three states that must render differently:
`None` is still checking (one placeholder row, replaced in place — the menu never blocks on the
worker), `Some(empty)` is resolved with nothing to offer (no row at all; the menu stays a plain
Cut/Copy/Paste menu), and `Some(non-empty)` is up to `CONTEXT_MENU_SPELLING_ROWS` (3) rows **above**
Cut/Copy/Paste. Above, because fixing the word is why the menu was opened; burying it under the
clipboard rows would make the shortest path the longest one.

A click applies through `replace_spelling` and closes the menu.

### 8. Reorder of two menu arms forced the menu geometry to stay one screenful

The `checked_row` helper was hoisted out of the `Document` arm so the `Tab` arm could share it, and
the editor's estimated height became a call to a free function. Both moves were made to keep
`render_context_menu`'s geometry inside the fixed line window that three older guards
(`context menu explicitly occludes underlying hitboxes`, `Iteration 25 document menu clamps to the
live window viewport`, `Iteration 26 document menu is anchored below its topbar trigger`) scan with
`gq -A35`/`-A70`/`-A80`.

Those guards are correct and were not weakened. They read a fixed number of lines after
`fn render_context_menu`, so inserting code above the lines they assert on fails them without any
behaviour changing. The fix belongs in the code that moved, not in the guards: the shared closure now
sits after the clamp block where it is still in scope, and the height computation is a named free
function called on one line. This is recorded because the same trap will fire for the next
insertion.

## Consequences

- **The workspace has a second audited `unsafe_code` exception, and the guard names both files.**
  `crates/app/src/platform/media_session.rs` joins `crates/app/src/rich_clipboard.rs`. The guard
  additionally asserts that the allowance sits on the `macos` submodule and that the platform-neutral
  half of the file contains no `unsafe` at all, so a future edit cannot move the allowance to the top
  of the module and widen it to the whole file.
- **`objc2-media-player` is the only new dependency**, macOS-only, `default-features = false`, with
  the artwork path (`objc2-app-kit` / `objc2-av-foundation` / `objc2-core-media`) left out. The lock
  diff is +12 lines and one package with zero duplicate majors. `souvlaki` is rejected and the
  evidence is in §1 and in the manifest comment, so the evaluation is not repeated.
- **`cargo deny check` was not run.** It is not installed on this host. The iteration report records
  it as `not-run` with the exact command rather than as passing.
- **The media session is macOS-only and says so.** Windows and Linux are stubs behind
  `MEDIA_SESSION_IS_WIRED`, with the intended API named in the module header. Nothing in the UI
  claims otherwise.
- **Whether `MPRemoteCommandCenter` accepts handlers from a non-bundled binary is unverified.** `just
  dev` runs a bare executable, not a `.app`. This is an open empirical question recorded in the
  iteration report; if a bundle is required the honest statement is "works in the packaged build",
  and it must be recorded rather than papered over.
- **A lock is a content pin, not a freeze.** Any future path that closes a tab or replaces the file a
  tab shows must consult `tab_is_locked` / `active_tab_is_locked`, and the model refuses as a
  backstop. Any future path that *reaches* a tab must not.
- **A bulk close is a query plus a loop, never a bulk mutation.** `tabs_for_close_others` and
  `tabs_for_close_to_the_right` return candidates precisely so the caller cannot skip the
  save-confirmation path. A future "Close All" must follow the same shape.
- **A spelling request carries its revision, and the range is re-validated before the edit lands.**
  Both entry points share `replace_spelling`; a second implementation would be a second place to
  forget the check.
- **The drag reorder is deferred, and the reason is recorded** rather than the feature being quietly
  dropped. The context menu's Move Left / Move Right ships as the equivalent.
- **`activate_next_tab` was corrected, not merely wired.** It previously skipped locked tabs, which
  contradicted `active_tab_is_locked`'s own documentation that focusing a locked tab is always
  allowed. It now lands on the neighbour unconditionally, through the pure `cycled_tab_index` helper,
  and the two wrap-around cases have tests. `Ctrl+Tab` / `Ctrl+Shift+Tab` are bound to it — the
  tab-cycling convention every tabbed application shares, and deliberately not `Cmd+Tab` on macOS,
  which is the system application switcher.
- **Three older guards caught this iteration's edits.** They were left intact and the code was moved
  to satisfy them. A guard that fails because code was inserted above its fixed line window is doing
  its job imperfectly; weakening it would remove the only thing watching that geometry.

---

**Amended by ADR-0089 (Iteration 72).** `Alt+Enter` asked the platform for spelling suggestions.
While the correction popup is shown it now **accepts** the correction instead, and `Escape` dismisses
it. Neither binding is global: both carry the `SpellingPopup` key context, which the editor element
takes only while a proposal is on screen, so in every other state the chord means what this record
says it means. The context menu's own spelling block is unchanged.
