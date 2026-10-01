# Iteration 50 — working doc (field research + task map + execution log)

**Date:** 2026-09-30  

Written **before** any edit, so the work survives context loss. Read §0 first, then the item you are
resuming in §2, then §4 for what is already done.

## 0. Baseline / jurisdiction

- Baseline commit: `6b7007f` (the iteration-49 tree is on top of it, uncommitted).
- Iteration 49 is **complete and verified**: audit `PASS=695 FAIL=0`, `cargo fmt --all --check` clean,
  clippy clean, `cargo test --workspace --locked` 519 passed / 0 failed, and 21/21 audit guards
  proven non-vacuous. Its report is `docs/iteration_reports/inkvault-iteration-49-report.md`.
- Constitution (unchanged): the implementation handbook
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` is **frozen**; behaviour
  changes land as a **new** numbered ADR (`docs/adr/`, next free number **0043**) plus a new
  append-only handbook amendment (`35.30. Iteration 50`). Reference material under
  `docs/architecture/inkvault-*.md` is secondary to the handbook and the ADRs.
- Verification bar before claiming done (all four, plus guard probes):
  - `bash ./scripts/source-audit.sh` (`just` is not on the agent PATH)
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
  - `cargo test --workspace --locked`
  - probe every new guard by injecting its regression (`/tmp/guard_probe49.py` is the harness
    pattern: it sources the audit prologue so `gq`/`grep_q` exist, then drops `set -euo pipefail`).
- Toolchain: export `/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin` before any
  `cargo` call. Never run the audit concurrently with a mutation probe. Long background `cargo` runs
  get SIGTERM if a foreground command starts while they run.

## 1. Field research — system media control (item 1)

### 1.1 What exists today (measured, not assumed)

Playback is **out of process**. `crates/app/src/plugins/tts_host.rs`:

- `prepare_audio` (`:1128`) writes the TTS artifact to a private temp file (`wav`/`mp3`/`aiff`).
- `spawn_prepared_audio` (`:1156`) → `spawn_audio_player` (`:1773`):
  - macOS: `Command::new("/usr/bin/afplay").arg(path)`
  - Windows: a generated PowerShell script that drives `System.Windows.Media.MediaPlayer`, polled
    through a `*.ctl` sidecar file
  - Linux: the `linux` branch of the same function
- `pause_prepared_audio` / `resume_prepared_audio` (`:1166`/`:1172`) exist **only on Windows** and work
  by writing `pause`/`play` into the sidecar file. On macOS there is no pause at all — the process is
  killed and restarted.
- `crates/app/src/plugins/read_aloud.rs` owns the queue: `ReadAloudState` (`:428`) with
  `start`/`current`/`pause`/`resume`/`stop`/`seek_preserving_buffer`, and `ReadAloudWorker` (`:381`)
  with `speak`/`pause`/`resume`/`stop`/`skip_to`. A "chunk" is a `SpeechSegment` inside a
  `SpeechPlan`.

**There is no media-session registration anywhere.** Confirmed by search: no `MPRemoteCommandCenter`,
no `MPNowPlayingInfoCenter`, no SMTC, no MPRIS, no `MediaControls`, no `Now Playing`. The reference
supplement `docs/architecture/inkvault-tts-read-aloud-plugin-supplement-v1.md` (2136 lines) does not
mention media keys at all. This is greenfield.

Consequence: the OS does not know InkVault is playing anything, so the media keys go to whichever
other app owns the Now Playing slot, and nothing appears in Control Center.

### 1.2 The OS APIs (the thing that actually has to be called)

| platform | API | what it buys |
|---|---|---|
| macOS | `MediaPlayer` framework: `MPRemoteCommandCenter` + `MPNowPlayingInfoCenter` | media keys (F7/F8/F9, the keyboard pause key, AirPods, Control Center, the Now Playing widget, `nowplaying-cli`) are routed to the app; `togglePlayPauseCommand`, `nextTrackCommand`, `previousTrackCommand` are delivered as callbacks |
| Windows | `Windows.Media.Playback` SMTC (`SystemMediaTransportControls`) | the hardware media keys and the taskbar/OSD transport flyout |
| Linux | MPRIS v2 over D-Bus (`org.mpris.MediaPlayer2.*`) | `playerctl`, GNOME/KDE media widgets, the media keys |

The mapping the user asked for is direct:

- **pause key / play-pause** → `togglePlayPauseCommand` → `toggle_read_aloud`
- **forward / next-track button** → `nextTrackCommand` → `move_read_aloud(+1)`
- **back / previous-track button** → `previousTrackCommand` → `move_read_aloud(-1)`
- **stop** → `stopCommand` → `stop_read_aloud`

### 1.3 Candidate libraries, with the evidence that decides it

The question is not "does a library exist" but "which one does not violate this workspace's
dependency and `unsafe` constitution". Measured against the committed `Cargo.lock`:

**`souvlaki 0.8.3`** (MIT, 2025-06-24, 1408 LoC, cross-platform). Its macOS implementation is a pure
`msg_send!` implementation that does **not** install an `NSApplicationDelegate` — it only calls
`MPRemoteCommandCenter.sharedCommandCenter` and `MPNowPlayingInfoCenter.defaultCenter`, so the
README's "needs a winit event loop" note is satisfied by GPUI's own `NSApplication`. Its declared
dependencies versus what this lock already contains:

| souvlaki requires | already in `Cargo.lock`? | verdict |
|---|---|---|
| `objc ^0.2.7` | **yes** (`0.2.7`) | free |
| `block ^0.1.6` | **yes** (`0.1.6`) | free |
| `dispatch ^0.2.0` | **yes** (`0.2.0`) | free |
| `base64 ^0.22.1` | **yes** (`0.22.1`) | free |
| `core-graphics ^0.22.2` | **no** (we have `0.23.2`, `0.24.0`) | **adds a third `core-graphics` major** |
| `cocoa ^0.24.0` | **no** (we have `0.25.0`, `0.26.0`) | **adds a third `cocoa` major** (and appears unused in 0.8.3's source) |
| `windows ^0.44` | **no** (we have `0.56.0`, `0.57.0`, `0.61.3`) | **adds a fourth `windows` major** |
| Linux default: `dbus ^0.9` + `dbus-crossroads ^0.5` | no | **native libdbus-1 system dependency** |
| Linux `use_zbus`: `zbus ^3.9` + `zvariant ^3.10` + `pollster` | **no** (we have `zbus 5.19.0`) | **adds a second `zbus` major**, and per its own docs it "spawns another thread and starts an async pollster runtime" |

So `souvlaki` keeps all `unsafe` out of the workspace (good) but adds **four duplicate majors** and,
on Linux, either a native system library or **a second async runtime/lifecycle**. The handbook is
explicit on both counts:

- `deny.toml` has `multiple-versions = "warn"` — these would not fail `cargo deny check`, but they
  are exactly the surface the constitution watches.
- Handbook §4.2: "Adding a new utility dependency still requires a concrete reason and
  `cargo deny check`, but not an ADR unless it changes architecture/runtime/license policy."
- Handbook `:2366`: "A future dependency that absolutely requires Tokio is an ADR-level runtime
  change because it creates a second scheduler/lifecycle." `souvlaki`'s zbus backend is the same
  shape (its own thread + `pollster` runtime).
- Handbook `:3658`: "Small-team maintainability wins over speculative abstraction. A new
  crate/service/runtime/cache requires a concrete problem."

**`objc2-media-player 0.3.2`** (Zlib OR Apache-2.0 OR MIT, 2025-10-04, by the `objc2` maintainer).
Its dependency requirements versus this lock:

| requires | already in `Cargo.lock`? |
|---|---|
| `objc2 >=0.6.2, <0.8.0` | **yes** (`objc2 0.6.4`) |
| `objc2-foundation ^0.3.2` | **yes** (`0.3.2`) |
| `objc2-app-kit ^0.3.2` (optional, artwork only) | **yes** (`0.3.2`) |
| `block2 >=0.6.1, <0.8.0` (optional) | **yes**, already in the graph via `objc2-app-kit` |

**Zero duplicate majors. No new crate versions at all** — only the `objc2-media-player` crate itself,
in the same family as the `objc2-app-kit 0.3.2` this workspace already depends on for the pasteboard.
This is precisely the precedent the clipboard ADR set.

Its cost: every method is `pub unsafe fn` (`sharedCommandCenter`, `togglePlayPauseCommand`,
`nextTrackCommand`, `addTargetWithHandler`, …). In-house macOS code therefore needs `unsafe`, i.e. a
**second** audited exception alongside `rich_clipboard.rs`.

That is not forbidden — the workspace lint is `deny` (not `forbid`) and the guard's stated purpose is
that "a second one cannot appear **unnoticed**". The clipboard module's own doc comment already
describes the intended shape of a second platform module ("one small module carrying the single
audited `#[allow(unsafe_code)]`, then flip this constant"), so there is an in-repo pattern for this
exact move.

### 1.4 Decision

**In-house, per-platform, behind one host-owned interface; macOS first.**

- New module `crates/app/src/platform/media_session.rs` — the **platform-neutral** surface:
  `MediaSession::new()`, `set_metadata(MediaMetadata)`, `set_playback(MediaPlayback)`,
  `attach(handler)` / `detach()`, and a capability constant in the shape of
  `rich_clipboard::PASTE_READS_RICH_TEXT` (working name `MEDIA_SESSION_IS_WIRED`).
- macOS implementation: `objc2-media-player 0.3.2` with `default-features = false` and only
  `["std", "MPRemoteCommandCenter", "MPRemoteCommand", "MPNowPlayingInfoCenter"]` (no
  `objc2-app-kit`/`objc2-av-foundation`/`objc2-core-media` artwork path, no `bitflags`), plus `block2`
  for the handler blocks. One `#[allow(unsafe_code)]` submodule, documented and pinned by an audit
  guard exactly like the pasteboard one.
- Windows: SMTC through the `windows` crate version already in the graph (`0.56.0`/`0.57.0`/`0.61.3`
  — pick the one the app already resolves). Linux: MPRIS over the `zbus 5.19.0` already in the graph
  via `trash`. Both are **planned but not wired in this iteration** unless time allows; the module
  returns "unavailable" and the doc comment records the plan, exactly as
  `rich_clipboard::PASTE_READS_RICH_TEXT` does for Windows/Linux today.

Rejected: `souvlaki`. It is the right library for a greenfield app, but here it costs four duplicate
majors plus (on Linux) a native system library or a second async runtime, to avoid ~200 lines of
audited macOS FFI in a workspace that has already accepted that trade once.

### 1.5 Wiring design (why it cannot re-enter GPUI)

The `MPRemoteCommandCenter` handler block runs on a thread we do not own. Touching GPUI state from it
is the classic re-entrancy bug, so the handler must **not** call into the workspace. It pushes a
`MediaSessionEvent` (`Toggle` / `Play` / `Pause` / `Next` / `Previous` / `Stop`) into an
`async_channel::Sender`, and the existing frame pump (`tick`, `window.rs:5498`) drains it and calls the
functions that already exist:

| event | existing entry point |
|---|---|
| `Toggle` / `Play` / `Pause` | `toggle_read_aloud(cx)` |
| `Next` | `move_read_aloud(1, false, cx)` |
| `Previous` | `move_read_aloud(-1, false, cx)` |
| `Stop` | `stop_read_aloud(cx)` |

That is the same "worker → bounded channel → pump" shape the read-aloud worker, the spellcheck worker
and the search worker already use, so it introduces no new lifecycle.

Outbound, the session is updated wherever the read-aloud state already changes, so there is **one
owner per fact**:

- `set_playback(Playing { progress })` / `Paused` / `Stopped` from the read-aloud state transitions.
- `set_metadata` when the audible chunk changes: title = the current segment's text (truncated to a
  bounded length), artist = the note name, album = the vault display name. A TTS "track" is a chunk,
  so the Control Center scrubber must be a *progress within the chunk*, not a document position —
  `MediaPosition` takes a `Duration`, and `tts_host::audio_duration_seconds` (`:1236`) already knows
  the chunk's length.

## 2. Item maps

### 2.1 Item 1 — system media control for the host-owned TTS playback

**Where to change**

- new `crates/app/src/platform/media_session.rs` (interface + capability constant + macOS submodule),
  registered in `crates/app/src/platform/mod.rs`.
- `crates/app/Cargo.toml` → the `[target.'cfg(target_os = "macos")'.dependencies]` block, next to
  `objc2-app-kit`.
- `crates/app/src/ui/window.rs`:
  - `WorkspaceWindow` gains `media_session: MediaSession` and
    `media_session_events: Receiver<MediaSessionEvent>` (or the sender is stored and the receiver
    lives in the session struct).
  - `tick` (`:5498`) drains the receiver, mirroring the existing
    `changed |= self.apply_spell_suggestion_result(result);` line at `:5542`.
  - `toggle_read_aloud` / `move_read_aloud` / `stop_read_aloud` push metadata + playback state.
- `scripts/source-audit.sh`: a guard pinning the channel-only handler and the capability constant.
- **`unsafe` exception**: `scripts/source-audit.sh` currently pins the single exception to
  `rich_clipboard.rs`; the guard must be widened to exactly two named files, and ADR-0043 must say
  why. This is the one place where a *guard* has to change meaning rather than be re-pointed.

**Risks / open questions**

- Does `MPRemoteCommandCenter` accept handlers when the app is not a bundled `.app`? (`just dev` runs
  a bare binary.) Needs an empirical check; if it needs a bundle, the honest answer is "works in the
  packaged build", and that must be recorded rather than papered over.
- `MPNowPlayingInfoCenter` needs `NSNumber`/`NSString` values for `MPMediaItemPropertyTitle`,
  `MPMediaItemPropertyPlaybackDuration` and `MPNowPlayingInfoPropertyElapsedPlaybackTime`.
- macOS routes the media keys to the **most recently active** Now Playing app. Registering means
  InkVault steals them while it is playing — which is the intent, but the session must be torn down on
  stop so it does not keep the slot.

### 2.2 Item 2 — tab right-click menu, lock/unlock, reorder

**Where to change**

- `crates/app/src/models/vault_model.rs`
  - `NavigationTab` (`:17`) gains `pub locked: bool`.
  - `VaultModel` gains the operations: `close_other_tabs(tab_id)`, `close_tabs_to_the_right(tab_id)`,
    `set_tab_locked(tab_id, bool)`, `move_tab(from, to)`. All of them must keep `active_tab`,
    `active_document` and `session` consistent — `close_tab` (`:17459`) is the reference for what
    closing has to do.
- `crates/core/src/session.rs`
  - `SessionTab` (`:550`) gains `#[serde(default)] pub locked: bool` (backward-compatible; the two
    `Vec` fields already carry `#[serde(default)]`). Restore/persist in `restore_tabs` and
    `sync_session_navigation`.
- `crates/app/src/ui/window.rs`
  - `ContextMenuTarget` (`:1565`) gains `Tab(TabId)`.
  - `render_context_menu` (`:26700`): a `Tab` arm with **Close**, **Close Others**, **Close to the
    Right**, a separator, and **Lock**/**Unlock** (checked row, reusing the `checked_row` helper the
    `Document` arm already defines at `:26818`), plus **Move Left**/**Move Right** as the keyboard-free
    equivalent of the drag. The `estimated_height` match at `:26743` needs a `Tab` entry.
  - `render_tabbar` (`:21559`): add `.on_mouse_down(MouseButton::Right, …)` on the tab body opening
    `ContextMenuTarget::Tab(tab_id)`; render a lock glyph when `tab.locked`; and add the in-house drag
    reorder.
  - **Blocked actions**: `request_close_tab` (`:17184`) and `activate_tab_flow` (`:8469`) both return
    early for a locked tab and call `show_notice("Tab is locked — unlock it first")`. The user asked
    for "a popup in the corner": `show_notice` is the existing corner toast (`app.status_message`), so
    no new surface is needed.
  - **Reorder**: follow the established in-house pointer-drag pattern
    (`tree_drag` / `begin_tree_drag_candidate` `:15414` / `update_tree_drag` `:15428` /
    `finish_tree_drag` `:15446`, and the activity-rail equivalent at `:19508`), **not** GPUI's
    `on_drag`/`on_drop` — that API is unused anywhere in this workspace, and the sidebar already has a
    working, tested reorder of its own.

**Risks / open questions**

- "Close Others"/"Close to the Right" must not close a **locked** tab. Decide: skip locked tabs
  silently, or refuse the whole command with a notice. Recommendation: skip them and report how many
  were skipped, because refusing the whole command on one locked tab is unhelpful.
- "Close Others" can dirty documents → it must go through the same `pending_tab_close` /
  save-confirmation path as `request_close_tab`, not around it.
- Closing a tab that is **not** the active one must not steal focus.

### 2.3 Item 3 — spelling suggestions at the top of the editor right-click menu

**Where to change**

- `crates/app/src/ui/window.rs`
  - The editor's right-click already opens `ContextMenuTarget::Editor` at the pointer
    (`:28938`–`:28950`, `MouseButton::Right`). At that moment compute the **source offset** under the
    pointer with the existing `editor_pointer_row_for_selection` (`:30251`) +
    `source_offset_for_pointer` helpers, then check it against the current misspelling ranges
    (`SpellcheckResult::ranges`).
  - If it lands in a misspelling, request suggestions for that word through the existing
    `SpellSuggestionRequest` channel (the worker already exists: `spellcheck.rs`,
    `MAX_SUGGESTIONS = 10`) and remember the target range on the context-menu state.
  - `ContextMenuState` (`:1573`) gains the pending suggestion slot (generation-guarded, the same
    pattern as `file_tooltip_pending_preview` and `PendingSpellSuggestion`).
  - `render_context_menu`'s `Editor` arm (`:26768`) renders **up to 3** suggestions at the **top**,
    above Cut/Copy/Paste, each as an `item_base` row that calls
    `apply_selected_spell_suggestion`-equivalent for that specific word and closes the menu; a
    separator follows. When the request is still in flight, show a disabled "Checking spelling…" row
    that is replaced in place — never block the menu on the worker.
- The existing `Alt+Enter` path (`request_spell_suggestions` `:12231`,
  `apply_spell_suggestion_result` `:12294`, `SpellSuggestionMenu` `:1585`,
  `render_spell_suggestion_menu` `:26631`) stays as it is; the context menu is a second entry point
  into the same apply function, not a second implementation.

**Risks / open questions**

- Right-clicking must not move the caret (macOS behaviour). The context menu therefore has to carry
  its own `Range<SourceOffset>`; it must not reuse `find`/caret state.
- The misspelling set is revision-bound. If the document changes between the right-click and the
  suggestion result, the range must be re-validated against the revision and dropped if stale — the
  same generation guard `apply_spell_suggestion_result` already uses.

## 3. Cross-cutting invariants to respect

- `unsafe_code` is `deny`; `rich_clipboard.rs` is the only exception today, pinned by an audit guard.
  Item 1 adds a second one — ADR + guard update required, and the guard must name **both** files so a
  third cannot appear unnoticed.
- New dependencies: `objc2-media-player 0.3.2` (macOS only, `default-features = false`) is the only
  one this iteration should add. `souvlaki` is rejected (see §1.3). Any dependency change requires
  `cargo deny check` — which is **not installed on this host**, so it must be reported as `not-run`
  with the exact command, never as passing.
- One owner per fact: the media session mirrors read-aloud state, it does not own a second copy of it.
- `show_notice` (`app.status_message`) is the existing corner popup; do not add a second toast surface.
- A render phase must not spawn a task that invalidates the view it is building
  (`WindowInvalidator` refuses `cx.notify()` during a draw) — queue work, drain it in `tick`.
- Virtual lists resolve through `get(index)` and degrade; never index.
- `just` is not on the agent PATH: run `bash ./scripts/source-audit.sh` directly.
- The handbook and accepted ADRs are append-only. New ADR = `0043-*.md`; handbook gets a new
  `35.30. Iteration 50` section at the tail; `docs/adr/README.md` is the one index that is appended.

## 4. Task list

| # | task | status |
|---|---|---|
| R | field research for item 1 (OS APIs, candidate crates, dependency evidence) | [x] |
| 1a | `platform/media_session.rs`: interface + capability constant + macOS submodule | [x] |
| 1b | `objc2-media-player` wired in `crates/app/Cargo.toml`, minimal features | [x] |
| 1c | `MediaSessionEvent` channel + `tick` drain + hooking `toggle/move/stop_read_aloud` | [x] |
| 1d | metadata + playback state pushed from the read-aloud state transitions | [x] |
| 1e | audit guard for the channel-only handler and the capability constant | [x] |
| 2a | `NavigationTab::locked` + `SessionTab::locked` (`#[serde(default)]`) + restore/persist | [x] |
| 2b | `VaultModel`: `tabs_for_close_others`, `tabs_for_close_to_the_right`, `set_tab_locked`, `move_tab` | [x] |
| 2c | `ContextMenuTarget::Tab` + the menu arm (Close / Close Others / Close to the Right / Lock / Move) | [x] |
| 2d | locked tab blocks `request_close_tab` and `navigate_to_file` → corner notice | [x] |
| 2e | lock glyph in the tab; right-click opens the menu | [x] |
| 2f | in-house drag reorder following `tree_drag` | **deferred** — see §5 |
| 3a | right-click resolves the source offset and matches the misspelling set | [x] |
| 3b | suggestion request bound to the context menu, generation-guarded | [x] |
| 3c | up to 3 suggestions rendered above Cut/Copy/Paste; click applies and closes | [x] |
| 4 | audit guards + non-vacuity probes | [x] — 8 guards, 8/8 proven non-vacuous |
| 5 | ADR-0043, handbook `35.30`, `docs/adr/README.md` | [x] |
| 6 | `docs/iteration_reports/inkvault-iteration-50-report.md` + `inkvault-iteration-50-result.zip` | [x] |
| 7 | four-command verification matrix | [x] — `PASS=703 FAIL=0`, fmt clean, clippy 0 lints, 529 tests |

### Two deviations from the plan, and why

- **2d moved from `activate_tab_flow` to `navigate_to_file`.** The plan named `activate_tab_flow` as
  the second place to block a locked tab. That was wrong: activating a tab does not change which file
  it shows, and blocking it would have made a locked tab unreachable — the opposite of the invariant
  `active_tab_is_locked` states. `navigate_to_file` is the single funnel every sidebar click, quick
  open and wikilink goes through, so one guard there covers all ten call sites.
- **2b changed shape from mutating methods to queries.** `close_other_tabs` / `close_tabs_to_the_right`
  as model mutations would have bypassed `pending_tab_close` and discarded unsaved edits without
  asking. They are `tabs_for_close_others` / `tabs_for_close_to_the_right`, returning candidates that
  the window loops through `request_close_tab`.
- **`activate_next_tab` was corrected, not just wired.** It skipped locked tabs, contradicting
  `active_tab_is_locked`'s own documentation. It now lands on the neighbour unconditionally through a
  pure `cycled_tab_index` helper, bound to `Ctrl+Tab` / `Ctrl+Shift+Tab`.

## 5. Execution log

**Iteration 49 was committed as `497aa57`** ("feat: add separator command, improve links and search")
while this iteration was being planned, and `HEAD` moved to it. The iteration-49 tree is therefore
the base for everything below, not `6b7007f`. `docs/adr/0042-*.md`, the handbook `35.29` amendment,
`docs/iteration_reports/inkvault-iteration-49-report.md` and the 15 Iteration-49 audit guards are all
in that commit. The `/tmp/inkvault-baseline` worktree is still parked at `6b7007f` and must be removed
before packaging.

### Item 1 — system media session (macOS)

**Decision, taken on evidence rather than preference.** `souvlaki 0.8.3` was the first candidate and
is rejected: against this committed `Cargo.lock` it would add a third `core-graphics` major
(`^0.22` vs the `0.23.2`/`0.24.0` present), a third `cocoa` major (`^0.24` vs `0.25.0`/`0.26.0`), a
fourth `windows` major (`^0.44` vs `0.56.0`/`0.57.0`/`0.61.3`), and on Linux either a native
`libdbus` dependency or `zbus ^3.9` (vs the `5.19.0` already pulled in by `trash`) plus a second
async runtime. `objc2-media-player 0.3.2` requires `objc2 >=0.6.2,<0.8.0` (we have `0.6.4`),
`objc2-foundation ^0.3.2` (we have it), `objc2-app-kit ^0.3.2` (we have it) and
`block2 >=0.6.1,<0.8.0` (already in the graph via `objc2-app-kit`).

**Measured, not assumed:** adding it changed `Cargo.lock` by **+12 lines and one new package** —
`objc2-media-player 0.3.2`, whose own dependency list resolves to `objc2`, `objc2-foundation` and
`bitflags 2.13.1` (all already present). No second copy of anything. Features are
`default-features = false` plus `std`, `block2`, `MPRemoteCommandCenter`, `MPRemoteCommand`,
`MPRemoteCommandEvent`, `MPNowPlayingInfoCenter`, `MPMediaItem`; the artwork path
(`objc2-app-kit`/`objc2-av-foundation`/`objc2-core-media`) stays out.

**Cost, stated plainly:** `objc2-media-player`'s methods are all `pub unsafe fn`, so the macOS
implementation needs a **second** `#[allow(unsafe_code)]` module. The workspace lint is `deny`, not
`forbid`, and the guard's stated purpose is that a second exception cannot appear *unnoticed* — so
the guard now names **both** audited files (`rich_clipboard.rs` and `platform/media_session.rs`) and
additionally asserts that the media-session allowance sits on the `macos` submodule and that the
platform-neutral half of that file contains no `unsafe` at all. ADR-0043 records this.

**Shape.** `MediaSession::new()` returns the handle plus a `Receiver<MediaSessionEvent>`; the
platform handler only does `events.try_send(..)` and never touches GPUI. `tick` drains the receiver
into `toggle_read_aloud` / `move_read_aloud(±1, false)` / `stop_read_aloud` — the same entry points
the toolbar and the keyboard already use. `sync_media_session` then *derives* the metadata and the
playback state from the one read-aloud state machine on every pump, and both setters early-out on an
unchanged value, so a new read-aloud path cannot leave the tile stale and the steady state costs two
comparisons. Registered commands: toggle/play/pause/next/previous/stop. `Error` and `Finished` map to
`Stopped`, which releases the now playing slot instead of leaving a frozen tile.

**Verified:** `cargo check -p inkvault-app --locked --bins` clean with **zero warnings**; the four new
`media_session` tests pass. Not yet verified: anything that needs a real GUI — see §6.

### Item 2 — tab locking (in progress when this log was written)

`NavigationTab::locked` and `SessionTab::locked` (`#[serde(default)]`) are in the tree and threaded
through `open_new_tab`, `open_empty_tab`, `restore_tabs` and `sync_session_navigation`. The tree
compiles with them. Still missing: the `VaultModel` bulk operations, the context menu, the blocked
close/activate paths, the lock glyph and the reorder.

### Final state

All three items are landed except the drag reorder. The verification matrix is green: audit
`PASS=703 FAIL=0`, `cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets --locked
-- -D warnings` 0 lints, `cargo test --workspace --locked` 529 passed / 0 failed, and 8/8 new guards
proven non-vacuous by `/tmp/guard_probe50.py`.

**Item 2f (the drag reorder) is deferred, deliberately.** The field report asked for it conditionally
("если получится"), and the context menu's Move Left / Move Right ships as the complete keyboard-free
equivalent, so the reorder is reachable without it. Resuming it means:

- `TabDragState { tab_id, origin, dragging }` mirroring `TreeDragState` (`window.rs:4125`).
- `begin_tab_drag_candidate` / `update_tab_drag` (threshold `TREE_DRAG_THRESHOLD_PX`) /
  `finish_tab_drag` → `VaultModel::move_tab`.
- `on_mouse_down` / `on_mouse_move` / `on_mouse_up` on the tab strip, and suppression of tab
  activation while `dragging` is set — that last part is the real work, because the tab already has a
  click handler and a close button.
- **Not** GPUI's `on_drag`/`on_drop`: that API is unused anywhere in this workspace.

### Two traps this iteration hit, both worth remembering

1. **`gq` cannot see an untracked file.** It uses `git grep` and returns early on `rc == 1`, so it
   never reaches its plain-`grep` fallback. A guard written with `gq` against a brand-new file reports
   "not found" until the file is staged, which hides the mistake. Use `tree_grep_q -u` (or plain
   `grep` / `python3`) for new files. The non-vacuity probe is what surfaced this — it reported the
   guard as *failing on the clean tree*, which is a different failure from "the probe could not break
   it".
2. **Three guards scan a fixed line window after `fn render_context_menu`** (`gq -A35` / `-A70` /
   `-A80`). Inserting code above the lines they assert on fails them without any behaviour changing.
   The fix belongs in the code that moved, not in the guards.
