# Iteration 82 — worklog

Seven items: four carried over from iteration 81 (which delivered 2, 10, 12, 13 as partial or
design-only) and three new ones (images, the stuck resize cursor, the TTS player's composition).
The 81 report's own handover section (§18) is the tasking for the first four, and this worklog is
written against it.

Baseline: clean tree at `b651d9f` (iteration 81), only two untracked screenshots (`ink-search-current.png`,
`ink-tts-current.png`) which are reference material, not code.

## 1. Reports, as given, with a done-criterion each

| # | Report | Verifiable done-criterion |
|---|---|---|
| A (81.2) | Floating sidebars reveal the **wrong** panels: they slide out while the panel is *enabled*; they must slide out while it is *hidden* | with `floating_sidebars` on, an enabled panel is an ordinary child of the body row (no overlay); a **hidden** panel reveals as an inset rounded overlay when the pointer reaches its window edge |
| B (81.2) | No reveal animation | the overlay's offset is a tween driven by the frame pump; the panel slides from its edge and slides back out |
| C (81.2) | The wheel over the revealed panel scrolls the editor *and* the panel's list | a wheel event inside the overlay moves only the overlay's list |
| D (81.10) | macOS spelling lags 1–3 s once typing is fast (previously typed words underline late) | a pass costs the same whether the note is 2 KB or 100 KB (incremental window scan), a burst costs one pass, and a stale answer is rebased instead of discarded |
| E (81.12) | Git trash | a delete moves the note to `.inkvault/trash/<path>` with `git mv` + a `InkVault-Trash:` commit, trash mode lists it, restore/purge work, the 250 MB cap and the 500 MB warning exist |
| F (81.13) | Notes in their own windows | Option+double-click opens a window with only the editor and the OS title bar; several can be open |
| G (81.14) | Punto switcher | the fallback role is stated in code (platform matrix), word-end trigger + undo-selects-word verified, no conflict with the platform engine |
| H (new 1) | Image rendering: local, network, base64 | `![](./media/x.png)`, `![](https://…)` and `![](data:image/…;base64,…)` all paint; a note with a network image asks once what to do (ignore / network / localise into `media/`) |
| I (new 2) | The resize cursor sometimes sticks for the rest of the session | the resize cursor is owned only while the grab band is *painted*; toggling a panel away clears it |
| J (new 3) | TTS player: a floating panel independent of the note | a composition row between the editor and the status bar, editor width only, above the find panel, with stop/remove and minimise; tied to the document that is playing; the status-bar speaker reveals it |

## 2. Reconnaissance

### 2.1 The floating sidebars (A, B, C)

`mod.rs:24332` computes `floating_sidebars = settings.floating_sidebars && !editor_focus_active` and
then **removes** the panels from the body row when it is true (`:24336`, `:24344`), while
`floating_left = floating_sidebars && shell.sidebar_visible` (`:24348`) gives a sensor only to a
*visible* panel. So the preference currently means "take the panels out of the layout and reveal them
on edge hover", which is the inverse of the report: what the reader asked for is "when a panel is
hidden, the edge brings it back as a floating overlay". A panel that is enabled stays where it is.

The overlay (`render_floating_panel`, `:17040`) is `absolute` inside the body row with an 8 px inset,
rounded, bordered, shadowed — the visual part is right. It has no animation: `floating_panel` is an
`Option<FloatingSide>`, so the panel exists or it does not, and nothing tweens.

`render_sidebar` returns a zero-width `div()` when `!shell.sidebar_visible` (`:17099`), so a hidden
panel's content cannot simply be rendered into the overlay — the overlay needs the content path that
ignores the visibility flag.

The wheel: the overlay's content is `render_sidebar`, whose list handles its own wheel. The report
says both the editor and the list move, which points at the event *reaching the editor as well* —
the overlay is a sibling painted over the editor, and a scroll that the overlay's list does not
consume bubbles to the body row and then to the editor list. The fix is to make the overlay a scroll
boundary (the same `block_mouse_except_scroll` idea the resize bands use, but for scroll: the
overlay consumes wheel events that its own list did not use).

### 2.2 The stuck resize cursor (I)

`sidebar_resize_hovered` / `right_pane_resize_hovered` are set by the grab band's `on_hover`
(`:17215`, `:17331`) and are promoted to a **window-level** cursor by the root
(`:24465`). The band lives inside `render_sidebar` / `render_right_pane`; when the panel is toggled
away (or becomes a floating overlay) the band stops being painted, and GPUI does not deliver a
hover-out for an element that no longer exists. The flag therefore stays `true` and the root keeps
requesting `ResizeLeftRight` for the rest of the session — exactly the report ("1–2 times, not
reproducible on demand").

The rule the code already states elsewhere: *the painted surface is the resolved surface*. The
cursor must be owned by a band that is painted this frame, not by a flag that outlives it.

### 2.3 The macOS spelling latency (D)

`spellcheck.rs:93` is the worker: `recv` → `sleep(180 ms)` → drain to newest → `platform_spellcheck`
→ send. `platform/macos.rs:224` launches `osascript` with the whole JXA script as `-e`, and the
script scans the **whole document** from offset 0, once per language of each script run. Measured in
iteration 81: ~0.10 s fixed, ~0.2 s per 14 KB.

Two costs, and the report's new detail names the second one: *it starts fast and gets slower as
typing continues*. That is the queue. `spellcheck_worker.requests` has capacity 2; while a pass runs
(~0.3 s on a 14 KB note, ~1.4 s on 100 KB) the UI keeps retrying `try_send`, and
`apply_spellcheck_result` **discards** any answer whose revision is not the current one (`:147`).
So during continuous typing no answer is ever adopted: each pass lands one or more revisions late,
is thrown away, and the next pass starts from offset 0 again. The underline the reader sees is the
one from the last pass that happened to match — seconds old.

The fix has three parts, each of which the code can state:
1. **The scan is incremental.** The worker remembers the last `(document, source, ranges)`; on the
   next request it diffs old against new (common prefix/suffix), expands the changed span to word
   boundaries, scans only that span, and rebases the untouched ranges outside it.
2. **A stale answer is rebased, not discarded.** The result carries the source it describes; the UI
   rebases its ranges onto the current buffer with the same prefix/suffix diff, and drops only the
   ranges the difference touches. A pass can then be one keystroke behind without being worthless.
3. **The debounce is a leading-edge coalescer.** The first request after a quiet moment is scanned
   at once; requests that arrive during a pass are coalesced into one follow-up pass, with a small
   minimum interval so a held key cannot spawn a process per character.

### 2.4 Images (H)

The display map already models an image run (`VisualRun::Image { target, label, content_key }`,
`builder.rs:1482`) and the editor already paints a decoded `RenderImage` for a **standalone** image
block (`editor_render.rs:886`), keyed by content and decoded off-thread (`inline_image.rs`). What is
missing:
* `content_key` is only computed for `data:image/…` targets (`builder.rs:1425`), so a local or
  network target has no key and never reaches the decoder — the `![[embed]]` path sets
  `content_key: None` unconditionally (`:1393`);
* the decoder only understands `data:` URIs (`inline_image.rs:241`);
* nothing asks the reader what to do about a network image, and nothing can localise one.

### 2.5 The TTS player (J)

`read_aloud_panel_open` drives `render_read_aloud_launch_panel` (`read_aloud.rs:1932`), which is a
child of the window's root — an absolutely positioned floating card, independent of the note. The
find panel is the composition row the reader points at (`mod.rs:24360`, `find.rs:1487`): a child of
the root column between the body row and the status bar, so it pushes the editor and the sidebars up.

The player must be the same kind of row but **inside the editor column**, not the root: then it is
editor-width by construction and lifts only the editor. Its icons: a cross that stops and removes the
player, a horizontal line that minimises it (playback continues). And it must be tied to the
document that is playing — `read_aloud.plan.document_id` already names it.

## 3. Plan

Statuses: `not started` → `partial` → `done`.

| # | Step | Status |
|---|---|---|
| A | floating sidebars reveal a *hidden* panel; an enabled panel stays in the layout | done |
| B | the reveal is a tween on the overlay's offset | done |
| C | the overlay is a scroll boundary | done |
| D | incremental scan + rebased stale answers + leading-edge debounce | done |
| E | git trash: move + commit trailer, trash mode, restore/purge, limits | done |
| F | note windows | not started |
| G | punto switcher: platform matrix + verification | done |
| H | image rendering (local/network/base64) + the network-image prompt | done |
| I | the resize cursor answers the painted band | done |
| J | the TTS player becomes an editor-column composition row | done |

## 4. Risks / must not break

* The audit harness (`scripts/source-audit.sh`) pins *constructs*; a moved function is a guard
  failure that has to be re-pinned deliberately, never weakened.
* `cargo test --workspace` covers the five workspace crates only; the plugin crates are separate.
* One writer at a time in `target/` (two cargo runs collide at link time).
* The single-writer rule for a vault: `VaultInstanceLock` is an exclusive `flock`, so a second
  `WorkspaceWindow` over one vault is impossible in-process — a note window cannot be a second
  workspace.
* The frame budget: the floating-panel tween must not re-layout the editor.

## 5. Verification log

(filled as the work proceeds)

### 5.1 A — the reveal belongs to a hidden panel, not an enabled one

81 read item 2 as "the panels that are *on* become overlays", and the report says the opposite: the
preference is "reveal a panel when it is **hidden**". So `mod.rs:24454` now computes

```
floating_left  = floating_sidebars && !shell.sidebar_visible && !app.sidebar_visible
floating_right = floating_sidebars && !shell.right_pane_visible && !app.settings.right_pane_visible
```

and the body row keeps an *enabled* panel as an ordinary flex child. `render_sidebar` /
`render_right_pane` split into `render_*_panel(cx, floating: bool)`: the floating copy skips the
zero-width hidden answer and omits the resize band, because an overlay that is only on screen while
the pointer is near the edge must not own a resize gesture.

### 5.2 B — the tween

`Animation::new(180 ms).with_easing(ease_out_quint())` on the panel's own offset
(`FLOATING_PANEL_SLIDE_FRACTION = 0.18` of its width) plus opacity. `AnimationElement` drives its own
clock, so the reveal costs no layout: the panel is painted at the same position every frame and only
its transform changes.

### 5.3 C — the wheel over the revealed panel

The overlay container now carries `on_scroll_wheel(|_, _, cx| cx.stop_propagation())` and `.occlude()`,
and it spans the panel *plus* the insets, so the pointer crossing the 8 px gap cannot close the panel
and a wheel over the panel cannot reach the editor underneath.

### 5.4 D — spelling latency

Three causes, three fixes:

1. the 180 ms pre-pass sleep is gone; the first request after a quiet moment is scanned at once;
2. the pass is windowed (`changed_window()` = common prefix/suffix → word expansion → ±96 bytes) for
   notes over 4 KiB, with a whole-note fallback when the edit touches more than half of it;
3. a stale answer is **rebased** instead of discarded (`rebase_ranges_by_text`, four tests in
   `spellcheck::incremental_tests`), which is what makes a pass that lands one keystroke late still
   useful. `MIN_PASS_INTERVAL = 140 ms` bounds the follow-up pass, so a held key cannot spawn a
   process per character.

### 5.5 H — images

What existed: `VisualRun::Image`, a content-keyed decode cache, a worker, and a painter — all for
`data:image/…` targets only.

What changed:

* `inkvault_core::display_map::image_content_key` is now public, and it is the **one** identity
  function. The projection still computes the key for a data URI (the address *is* the content, and
  re-hashing megabytes per frame is what the key exists to prevent); a file or URL target is hashed by
  the app from its **resolved** identity, because `media/a.png` is a different file in every note.
* `resolve_image_target(target, note_dir)` turns a projection target into
  `DataUri | File(absolute) | Remote(url)`: `data:`, `http(s)://`, `file://` (percent-decoded), `~/`,
  absolute, or note-relative. It returns `None` — the plain `IMAGE · …` label — for a target whose
  extension has no decoder (`![[Some Note]]` is a transclusion, not a picture).
* The worker reads a file (size-checked before the read), or fetches a URL through `curl` with
  `--proto =https,=http --max-time 20 --connect-timeout 5 --max-filesize 32 MiB --noproxy *`. One
  HTTP path, in `inline_image`, reused by the localiser.
* `NetworkImagePolicy` (`Unset | Ignore | Load`) is stored per note in `VaultDocumentMetadata`
  (additive, `skip_serializing_if`), so the schema stays 3 and an older build ignores it.
* The prompt is a row of the **editor column, above the note** — the same composition shape as the
  find panel and the Read Aloud player, so it is the editor's width and lifts only the editor. It
  names the hostnames (bounded at two + `+N`), not just the count: "3 network images" is not a
  question a reader can answer.
* **Save into `media/`** runs off-thread (`image_media::LocaliseWorker`), writes each image into
  `<vault>/media/<stem>-<hash>.<ext>` — the extension taken from the bytes (`image::guess_format`),
  never from the URL — and returns the rewritten source, which is applied as **one transaction**
  (`replace_all_as_transaction`). A rewrite whose revision has moved is refused, and the progress row
  says so *before* the answer arrives. After a successful rewrite the note's policy is cleared: it has
  no remote targets left, so a later one must ask again.
* Fenced code blocks are not scanned (`![…](https://…)` in documentation is not an image).

Tests: 16 in `inline_image` / `image_media` / `image_prompt`, including a real temp-file decode and a
`relative_link` case that must *refuse* to walk out of the vault and back in.

### 5.6 I — the resize cursor

The hover flag is set by a hover listener and cleared by hover-out, and GPUI delivers no hover-out to
an element that stops being painted. So switching a sidebar away while the pointer sat on its band
left `sidebar_resize_hovered = true` forever, and the root kept asking for `ResizeLeftRight`. The
render now computes whether the band is *painted this frame* and clears both flags when it is not;
`set_sidebar_visible` / `set_right_pane_visible` clear them at the moment of hiding as well.

### 5.7 J — the Read Aloud player

`render_read_aloud_launch_panel` (a 642-line absolutely-positioned card, a child of the window root)
is replaced by `render_read_aloud_player`, a row of the editor column below the note: 40 px, `BG_TAB`,
`border_t_1`, flush with the find panel below it, `.occlude()`. It carries the transport cluster, the
provider chip, the preview, the 44-bucket timeline, the readout, the buffer dots, follow, render,
to-file, settings, **minimise** (keeps playing) and **close** (stop + remove). Visibility is
`read_aloud_player_visible()`: the panel is open *and* the plan names the active document, so it
follows the tab. The status-bar speaker now sets `read_aloud_panel_open` before revealing the note, so
the icon reveals the file *and* the player in one action.

### 5.8 G — the punto switcher

**Not a new subsystem.** The wrong-layout conversion is one rule inside the engine's existing
proposal loop, so it inherits everything the subsystem already had: the boundary signal, the guarded
transaction, the undo that selects the corrected word (ADR-0096), the suppression set, the
`⌥↩` gesture, and the popup.

* `layout::wrong_layout_word(word, dictionaries)` — the whole decision. The word as typed must be
  **rejected** by its own script's dictionary and the remapped form **accepted** by the other's.
  Both halves are load-bearing: without the first, a real English word becomes the Russian letters
  under the same keys; without the second, nonsense becomes different nonsense.
* `proposal.rs` asks that question right after the OOV gate and **before** the vault-frequency gate,
  scoring the change at `LAYOUT_SCORE_PERMILLE = 990` — above a case fix (950), and used by no other
  rule, which is what makes "is this proposal a layout correction" an exact question.
* `popup_state::is_layout_correction` is that question as a pure function; the boundary chain now
  reads `apply_layout_plan || apply_system_plan || apply_capitalization_plan ||
  accept_spelling_proposal`. **This is the conflict the report named**: for `ghbdtn` the system
  checker also has an opinion — a same-script edit-distance neighbour — and it used to win. Now the
  layout conversion does, and it is the only rule that jumps the queue.

**Platform matrix (what exists, per platform):**

| | system pass | bundled engine | punto |
|---|---|---|---|
| macOS | `NSSpellChecker` via `osascript -l JavaScript` (`platform/macos.rs:224`) | yes | yes |
| Windows | WinRT checker via PowerShell (`platform/windows.rs:321`) | yes | yes |
| Linux | **none** | yes (`spellbook`) | yes |

So on Linux the punto switcher is the *only* correction that fires at a boundary, and on
macOS/Windows it outranks the system pass for the one case the system pass cannot see.

**What is NOT implemented, and why:**

* **Detection of a wrong layout in a word that is a word in both scripts.** `hello` stays `hello`
  even if the reader meant `руддщ`. Nothing in the text distinguishes the two, and guessing would
  corrupt real prose; the reader's own undo is the escape hatch.
* **`eva_search2`'s detector was not taken.** Its fast wrong-language detection is a *search query*
  heuristic (script ratio + term frequency over an index); the editor already has an exact answer
  from two dictionaries, so importing a heuristic would add a second, weaker authority for the same
  question. Read, measured, not needed — which is the "only if cheap" the report asked for.
* **No settings row.** The conversion is part of autocorrection, so it rides the existing switches;
  a separate toggle would let a reader disable the correction while the popup still offered it.
* **No re-conversion of an already-converted word.** Once `привет` is in the document it is a word of
  its own script, so the rule cannot fire on it again — which is what makes a second boundary
  keystroke a no-op rather than a ping-pong.

### 5.9 E — the Git trash

**Deleting is a commit.** `git mv` into `.inkvault/trash/`, one commit per gesture, trailers
`InkVault-Trash` / `-At` / `-Name` per file, `--only` on exactly the moved paths so unrelated staged
work survives, and a rollback of the move if the commit fails. `git log --follow` from the trashed
path still walks the note's life — **verified against a real repository**, not assumed: the test
asserts the `baseline` subject is reachable from `.inkvault/trash/<name>`.

The trash is a **folder**, not a query: `list_trash` is `read_dir` plus the reversible name, so the
list cannot disagree with the repository. `.inkvault` is already in `IGNORED_DIRS`, so a trashed note
leaves the tree, the flat list, search and the index with no extra work. Entry is Option+click on
the file-tree or flat-list rail button; `SidebarPanelMode::Trash` is deliberately not pinnable by a
shell profile.

**Two defects the tests found, both of which would have lost data:**

1. **The flattening was not injective.** Three sequential `replace` calls fed each one's output into
   the next, so `a/b.md` and `a\b.md` both became `a%b.md`, and `100% sure.md` came back as
   `100/ sure.md`. Two notes with one trash name is a delete that overwrites an earlier delete. Now
   a single pass escapes exactly three characters (`%`→`%25`, `/`→`%2F`, `\`→`%5C`), and the test
   pins the four pairs the old scheme collapsed.
2. **An untracked note could not be trashed at all.** `git mv` refuses a file "not under version
   control", and a note written this morning is untracked — so the common case failed outright. The
   move now decides per file: `git mv` for tracked, `fs::rename` + `git add -f` for untracked. The
   `-f` matters: an untracked copy left in `.inkvault/trash` would appear in the reader's Git panel
   as an untracked row and `git clean` could delete it.

Also: `git mv` needs the destination directory to exist, and nothing created `.inkvault/trash/` on
the first delete — `ensure_trash_dir` now does, and the test asserts the directory is absent before
the first trash.

**Restore** refuses an occupied path (a restore that overwrote a note written since would be a
delete), recreates the parent directories, and rolls back if the commit fails. **Purge** deletes and
commits, and skips the commit when nothing is staged — "nothing to commit" is not an error the
reader should see for a copy the repository never tracked. **The cap** purges oldest-first until
the trash is inside 250 MB, whole files only.

**Settings** shows a measured row in Settings → Files and links: `.git` against the tracked
notes, and when `.git` > 500 MB **and** > 2× the live text, the ratio plus the re-init advice. It is
never a button: re-initialising throws away the history the vault was paying to keep. The
measurement is a read-only `ls-files` + directory walk on the background executor, owned by the
Settings window — the Git worker exists to serialise *writes*, and a workspace-side measurement
would have needed a cross-window notification to avoid a row that fills in on the reader's next
stray mouse move. That also let the worker round-trip (`GitRequest::DiskReport`, its result, its
state fields and its generation) be deleted rather than kept as unused machinery.

### 5.10 The audit gates — what broke and how it was re-pinned

Running `scripts/source-audit.sh` after the seven items failed **31** guards. Before fixing any of
them, the run was repeated against a scratch worktree at HEAD, which showed that **14 of the 31 were
already failing before this iteration started** — iteration-81 debt this iteration inherited, not
caused. That left **16 real regressions**, all of them the audit's pins pointing at constructs item
D, H and J legitimately moved. Each was re-pinned to the new construct with the same invariant; two
of them exposed that a *behaviour* had been dropped rather than moved, and the behaviour was
restored instead of the pin weakened:

* **The player row no longer named the file it was reading** (guard: `read-aloud-spoken-file`). The
  floating card said it in words and the row had dropped it — but the reader asked for the row to be
  tied to a note, so the note name is back, read from the play plan (never from the active document,
  because those two are exactly what can disagree) and painted as a **warning colour when the note
  is not the one in front of the reader**.
* **The sidebar search progress pin** pointed at `format!("{} Loading", …)`, which was never a
  search string — it was the Read Aloud card's preparing label that happened to live in the same
  file. The invariant "the sidebar search paints the spinner while a query is in flight" is now
  pinned where it actually lives: inside `render_global_search`, not anywhere in the module.

The mechanical re-pins, for the record: the launcher panel → `render_read_aloud_player` and its
`read-aloud-launch-*` ids → `read-aloud-player-*`; start/stop are **one** control by design, so that
guard pins the branch (`Idle | Finished` → start, otherwise toggle) rather than two ids that no
longer exist; `SPELLCHECK_DEBOUNCE` → `MIN_PASS_INTERVAL` (item D); the image identity → the
resolved-source `cache_key` plus a *restored* negative pin on the ad-hoc hash fn it replaced
(iteration 82 initially flipped that negative into a positive — exactly the vacuous direction a
guard must never be turned); `render_right_pane` → its `render_right_pane_panel(floating)` half,
the same split the sidebar took; `read-aloud-timeline-bucket` → `read-aloud-player-bucket`;
`Render file ({render_jobs})` → `Render queue`; the transform-preview guard stopped pinning the
*adjacency* of two lines and now pins the construct and its uniqueness.

**Final state: the failure set is byte-identical to the HEAD baseline** — 14 failures, all listed in
§6, none added and none removed. Every one of them predates this iteration.

## 6. Gates — final state, and the debt this iteration inherited

| gate | state |
|---|---|
| `cargo fmt --all -- --check` | green |
| `cargo clippy -p inkvault-app -p inkvault-core --all-targets -- -D warnings` | green |
| `cargo test -p inkvault-app --locked` | green (580 passed, 0 failed) |
| `cargo test -p inkvault-core --locked` | green |
| `scripts/source-audit.sh` | **14 failures — all pre-existing at HEAD**, see below |
| `cargo deny` | **not run** — the tool is absent; reported as not-run, never as passing |

The audit's 14 failures were measured against a scratch worktree at HEAD and are **byte-identical**
to this iteration's final failure set: nothing here added one, and none was fixed as a side effect.
They are earlier iterations' debt, in their own words:

* Iteration 44 docs describe the local Vox handoff and preserve the TTS ABI
* Iteration 52 right pane is resizable, host-shaped and outline-first
* Iteration 54 a wrapped match is one outline per visual row
* Iteration 55 the spelling block is resolved before the menu is sized
* Iteration 55 the sidebar name filter is a real field over the names on screen
* Iteration 55 a find hit is centred on its own row and only scrolls when it is off screen
* Iteration 58 one filter builder serves both list surfaces with distinct ids and slots
* Iteration 59 a manual scroll of the file list ends the follow
* Iteration 59 following centres the list and the reader own position survives it
* Iteration 63 an editor drag names a source-line position and its round trip is the identity
* Iteration 63 the breadcrumb toggles reading mode and a locked tab wears the accent padlock
* Iteration 64 a tab carries a persisted colour label and its ground is a wash of it
* Iteration 66 a tab context menu reveals its file in the file manager
* Iteration 66 a Git operation announces itself through the notice channel

**Item F (notes in their own windows) was not built.** The blocker is stated in §4: the vault is
guarded by an exclusive `VaultInstanceLock` (`flock`), so a second window cannot be a second
`WorkspaceWindow` over the same vault, and the editor stack (`editor_render`, shaping, pointer,
scroll, find) is written against `&WorkspaceWindow` rather than against a document — a note window
needs that stack extracted into a document-sized surface first. Doing it halfway would have shipped
a window that renders a note it cannot save, which is worse than not shipping it. The honest
sequencing is: extract `EditorSurface` over a `Document` + settings (no vault), then the note window
is a thin shell that loads one path and owns that surface — and it needs no vault lock, because it
opens a path, not a vault.


## 7. Correction (same day): the reader's first run broke every network image

The reader's test produced `preview unavailable` and, on download-attempt,
`curl: (1) Protocol "https" disabled`. Reproduced on the shell. Root cause: the image fetch asked
curl for `--proto "=https,=http"` — in curl's grammar the `=` prefix attaches to the **whole list**,
so the second element parses as a protocol *named* `=http`, invalidates the whole set, and curl
reports the first protocol of the dead set. The fix is `--proto "=https,http"` (one `=` for the
list), verified against the reader's URL (valid 232×490 PNG, 89 KB, exit 0).

* `crates/app/src/inline_image.rs`: new pure `fn image_fetch_args(url: &str)` with a doc comment on
  the grammar; both failure messages rewritten (exit 1 names the TLS-built-curl requirement; spawn
  failure names the platform guarantee). New keeper test
  `the_image_fetch_asks_curl_for_https_and_http_in_grammar_curl_accepts` pins the spelling and
  forbids `=https,=http`.
* Cross-platform constraint from the reader recorded where the code lives: curl ships in the system
  PATH on macOS, Windows 10 (April 2018+) and mainstream Linux — no machine customization assumed.
* Network-surface audit for the reader's TTS question: exactly two `Command::new("curl")` sites
  exist; TTS's single forms `=https`/`=http` were always grammatical; the plugin edge's missing
  `--location` is the checked-origin rule working as designed, not a bug; Edge TTS is WebSocket.
  No plugin change needed.
* Gates after the fix: fmt green, clippy `-D warnings` green, `cargo test -p inkvault-app --locked`
  **581 passed, 0 failed** (the gates table above was written before the new test landed; the
  correction supersedes the count, not the verdict).
* Full account in the report, §10.

## 8. Second correction (same day): flat list notes-only, image preview tab

Both reader corrections built in this iteration; full account in the report, §11.

* **Flat list** (`file_tree.rs`): `flat_files_with_manual_order` now filters
  `matches!(Markdown)` — images were rows with nothing to say. Keeper test pins exclusion *and*
  that the tree's `ordered_paths` still sees the image; guard pins the filter's shape.
* **Image tab**: tree single-click on an image navigates (`spawn_open_note`); the tab's file is
  the image node and its document is **absent by design**, so every `active_document` guard in
  the app keeps its long-tested empty-tab behaviour. `render_editor`'s no-document arm asks
  `render_image_preview()` first. The preview reuses the shared image worker/cache under
  `image_preview_owner()` (`DocumentId(u64::MAX)` — outside allocator space, so the result
  drain can never splice an editor row for it); the fit is computed in the paint closure from
  the frame's own bounds (render-time estimates are one frame stale), centred, 32 px inset,
  downscale-only `.clamp(0.01, 1.0)`. Double-click on an image still hands the file to the
  system viewer — that gesture is the "edit it elsewhere" escape.
* `navigate_to_file` accepts images (refuses all other non-Markdown as before); re-click on the
  shown image is a no-op decided by the tab; spotlight touch skipped for images; tab label shows
  the extension for images, the stem for notes; restored image tabs land in the preview because
  `ensure_note_loaded` already refuses non-Markdown.
* Three new audit guards, each proven non-vacuous by a mutation probe (mutate → guard FAILs →
  restore). No apostrophes in guard comments — the lesson from §5.10 held.
* Gates: fmt green; clippy `-D warnings` green; `cargo test -p inkvault-app --locked` **583
  passed, 0 failed**; audit 889 pass / 14 pre-existing fails (byte-identical set);
  `cargo deny` not-run (absent).
