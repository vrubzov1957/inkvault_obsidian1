# InkVault — Iteration 82 report

**Status:** **PARTIAL — six of seven reports implemented with regression tests; one (note windows)
designed with its blocking facts stated and deliberately not built. The reader's corrections to the
floating sidebars (inverted reveal, missing animation, wheel leaking into the editor) are all fixed.**

Items carried over from iteration 81 (81.2, 81.10, 81.12, 81.14) plus the three new ones. Five
decision records: ADR-0110 (a delete is a commit), ADR-0111 (the reveal belongs to a hidden panel),
ADR-0112 (the spelling floor and the layout conversion), ADR-0113 (image identity and the
network-image prompt), ADR-0114 (the player is composition).

**Baseline:** clean tree at `b651d9f`. The audit was run in a separate worktree of that commit
(`git worktree add /tmp/inkvault-base HEAD`): **FAIL=14**.

**After:** fmt, clippy `-D warnings` and the full workspace test suite green (580 app + 208 core +
search-index + plugin-runtime); the audit's failure set **byte-identical to the baseline** — 14, all
pre-existing (§7). `cargo deny` is absent from the machine and is reported as not-run.

---

## 1. Floating sidebars (81.2) — ADR-0111

The reveal now belongs to a **hidden** panel: `floating_sidebars` on and the panel absent from the
body row. An enabled panel is an ordinary child of the layout and never moves — the reader's first
correction was that the logic was inverted. The offset is a tween on the frame pump
(`ease_out_quint`) with slide-in and slide-out, which was the second correction. The overlay is a
scroll boundary: wheel over it moves the panel's list and stops propagation, so the note under it
does not scroll — the third. The overlay is inset and rounded on both sides, closes only when the
pointer leaves leftward toward the content or off the top/bottom edge, and never closes because the
pointer wandered back into the window.

Item 2 of the new reports is in the same ADR: the resize band owns `ResizeLeftRight` only while it is
**painted**. The band's flags are cleared whenever the band is not painted this frame, which is what
made the cursor stick after toggling a panel away from under the pointer.

## 2. macOS spelling latency (81.10) — ADR-0112

The worker **coalesces at a floor** instead of debouncing: block for the next request, fold the queue
into the newest, keep 140 ms between passes. The first keystroke after a pause is scanned at once;
a held key costs one pass per floor instead of one `osascript` per character, which was why earlier
words waited seconds to be underlined. A pass scans the changed window and merges it into the
remembered answer, so its cost does not grow with the note; a stale answer is rebased by the edit's
length change instead of being discarded, and a range the edit straddles is dropped because the new
scan is its authority.

## 3. Git trash (81.12) — ADR-0110

A delete in a vault with a repository is one commit: `git mv` into `.inkvault/trash/`, trailers per
file, `--only` on the moved paths, rollback if the commit fails. The trash is a folder (`read_dir`),
listed newest-first, entered by **Option+click** on the file-tree or flat-list rail button; rows
offer restore (refuses an occupied path) and purge (records the removal). The 250 MB cap purges
oldest-first, whole files only.

Two defects the tests found, both data-losing: the name flattening was not injective (`a/b.md` and
`a\b.md` collided on one trash name), and an untracked note could not be trashed at all because
`git mv` refuses what is not under version control — now `fs::rename` + `git add -f`, so the copy is
tracked and invisible to `git clean`. `git log --follow` from the trashed path still reaches the
note's first commit, asserted against a real repository.

Settings shows a measured repository-size row; when `.git` > 500 MB **and** > 2× the tracked text it
states the ratio and the re-init advice, and offers no control.

## 4. Images (new 1) — ADR-0113

Local (`![](media/x.png)`), network and base64 `data:` images all paint through one decoder. A data
URI keeps the projection's content key; a file or URL is hashed from its **resolved** identity, so
the same relative string in two notes is two different pictures. A note whose first network image
appears asks once: ignore / load from the network / download into `media/` and rewrite links. The
rewrite is revision-bound — a note that changed while images downloaded gets its files but not a
silent splice, and the progress row says so before the refusal.

## 5. Punto switcher (81.14) — ADR-0112 D3

No new subsystem: `wrong_layout_word` is one rule inside the engine's proposal loop, scored at
990‰ — a level no other rule uses — and the boundary chain asks for it before the system plan, so
`ghbdtn` becomes `привет` rather than a same-script neighbour. Full platform matrix, the
word-end trigger and undo-selects-word were verified in the worklog §5.8; what is *not* implemented
(a word valid in both scripts, `eva_search2`'s heuristic) is stated there with the reason.

## 6. Read Aloud player (new 3) — ADR-0114

The floating card is gone. The player is a composition row in the editor column — 40 px, editor
width, `BG_TAB`, above the find panel and flush with it — that pushes the note instead of covering
it, occludes and stops left-press propagation like every other row of chrome. One transport control
means "carry on from here" (start / pause / resume / retry); minimise keeps playing, close stops and
removes. The row names the note it is reading, from the play plan rather than the active document,
and paints that name in the warning colour when the note is not the one in front of the reader.

## 7. Gates, and what was inherited

fmt, clippy `-D warnings`, `cargo test --workspace` green; `cargo deny` not run (tool absent). The
source audit failed 31 guards after the work; a baseline run at HEAD in a scratch worktree showed 14
of them already red — earlier iterations' debt, listed verbatim in the worklog §6. The 16 this
iteration caused were re-pinned to the new constructs with their invariants intact; two of those
re-pins exposed dropped behaviour (the player no longer naming its note; a pin that pointed at the
Read Aloud card's "Loading" label as if it were a search string) and the behaviour, not the pin, was
fixed. Final audit state: **byte-identical to the baseline**, nothing added, nothing removed.

## 8. Not built: note windows (81.13)

The vault is held by an exclusive `VaultInstanceLock` (`flock`), so a note window cannot be a second
`WorkspaceWindow` over the same vault; and the editor stack (render, shaping, pointer, scroll, find)
is written against `&WorkspaceWindow`, not against a document. Half of it — a window that renders a
note it cannot save — would be worse than none. The sequencing is in the worklog: extract a
document-sized `EditorSurface` first; the note window is then a thin shell over one path and needs no
vault lock, because it opens a path, not a vault.

---

## 9. Handover — what remains, what was never launched, and where the new code lives

Written for the developer of the next iterations. Items 81.2, 81.10, 81.12, 81.14 and the two of the
three new reports are implemented with tests and guards; item 81.13 is designed with its blocker
stated; §7 is the debt audit. Everything below is **not** done, stated as a task each.

### 9.1 Item 81.13 — notes in their own windows (the one undelivered item)

Do **not** start from a second `WorkspaceWindow`: `VaultInstanceLock` is an exclusive `flock`, so two
windows over one vault are impossible in-process, and a lock "inherited" by a note window would make
the second window of any vault fail the way a second app instance does. The work is a *split*, not a
window:

1. Extract a document-sized editor surface. The stack to move is `editor_render.rs` plus the
   shaping/pointer/scroll/find companions, all of which take `&WorkspaceWindow` today. The target is
   a struct over `Document` + `AppSettings` (+ the spellcheck/image contexts the renderer already
   consumes) that `WorkspaceWindow` then *hosts*; this is the same wrapper/panel split the sidebar
   and the right pane took this iteration (`render_sidebar_panel(floating)`,
   `render_right_pane_panel(floating)`).
2. Only then add a `NoteWindow` root: loads one path, owns that surface, an OS title bar with traffic
   lights, no sidebars and no status bar. It needs **no** vault lock, because it opens a path, not a
   vault — but it needs a rule for the file the main window also has open (the reader will expect the
   two to agree; a document-level "also open here" registry with save-through-the-owner is the
   smallest honest answer).
3. Entry point: fast double-click on a file row in the flat list or the tree (the rail button
   machinery made modifier-aware this iteration is the pattern to copy).

Shipping step 1 without step 2 is still a win — the split is testable on its own and de-risks the
rest — but shipping step 2 without step 1 is not: a window that renders a note it cannot save is
worse than none.

### 9.2 The fourteen inherited audit failures

They are listed verbatim in the worklog §6 and are **not** this iteration's regressions — the final
failure set is byte-identical to the HEAD baseline. Do not let that stand forever: they are real
guards from iterations 44–66. Tasking: either budget one iteration to close them all (several look
like the same rot — moved functions the pins were never re-pointed at), or adopt the rule that every
iteration fixes at least the guards belonging to the code it touches. Do **not** delete or weaken a
guard to make it pass; the report §7 shows the two re-pins this iteration that turned into behaviour
restorations, which is what that rule is for.

### 9.3 Verified by tests, never by hand

Every item above is covered by unit or integration tests against real repositories and real bytes,
but **the app was not launched this iteration**. Before calling this iteration done in the reader's
hands, run once and check:

* floating reveal: the tween in and out, wheel over the revealed panel moving only the panel, the
  panel staying open when the pointer returns into the window, the resize cursor clearing after a
  toggle from under the pointer;
* spelling: hold a key in a long note — earlier words must underline within the floor, not seconds;
  `ghbdtn` at a word end → `привет`;
* images: a note with a real `https://habrastorage.org/…` image, the three-way prompt, "download
  into `media/`" rewriting links, and a base64 `data:` image;
* trash: Option+click the rail entry, delete a note created seconds ago (the untracked path), delete
  a folder, restore into an occupied path (must refuse);
* the player row: minimise keeps audio, close stops, the note name warns when you switch tabs.

### 9.4 Where the new code lives, and the invariants that must survive it

* `crates/app/src/git/trash.rs` — the whole trash. Invariants: the name flattening is **injective**
  (three escaped characters, single pass); untracked notes are renamed and staged `-f`; every gesture
  is one `--only` commit with a rollback; restore never overwrites. `git/trash.rs` tests drive real
  `git` — they need `git` on PATH and are skipped silently when it is absent, so a green run on a
  machine without git proves nothing about them.
* `crates/app/src/git/test_support.rs` — the scratch-repository harness (`temp_repo` names include
  pid+nonce+counter; the git template dir lives **outside** the repo so `git status` stays clean).
  Both `command::tests` and `trash::tests` use it; do not fork it.
* `crates/app/src/image_media.rs` + `ui/window/image_prompt.rs` + the `InlineImageSource` in
  `inline_image.rs` — images. Invariants: a data URI keys on the projection, everything else on its
  **resolved** target; the extension comes from the bytes, not the URL; the link rewrite is
  revision-bound and refuses a moved note.
* `crates/app/src/spellcheck.rs` (`MIN_PASS_INTERVAL`, incremental `SpellcheckMemory`) — spelling.
  Invariant: leading-edge coalescing, never a trailing debounce; a stale answer is rebased, and a
  range the edit straddles is dropped.
* `ui/window/read_aloud.rs` (`render_read_aloud_player`) + `ui/window/settings.rs`
  (`repository_size_row`, `request_repo_size`) — the two surfaces. Settings measures on the
  background executor and must never read workspace state synchronously per frame.

### 9.5 Working conventions that decided things this iteration

* Toolchain first: `export PATH="$HOME/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH"`;
  the host `cargo` is Homebrew and shadows the pinned one. One cargo at a time per target dir.
* Before fixing audit guards after a big move, **baseline the audit in a scratch worktree at HEAD**
  — the diff of the two FAIL sets is the true regression list. This iteration's 31 failures were 17
  regressions and 14 that were not; the diff listed 16 because one regression had already been
  re-pinned when it was taken. Count from the diff, but take the diff early.
* A guard comment inside a `bash -c '...'` line must not contain an apostrophe; it closes the shell
  quote and stops the whole script parsing — which reads as "all guards broken" rather than as a
  typo.
* Docs are append-only: ADRs land as new files (`ADR-0110…0114`), the handbook was not touched, the
  changelog entry is prepended.


## 10. Correction (same day): the reader's first run found every network image failing

The reader tested the image work and reported: «в режиме сетевого отображения видим просто preview
unavailable, а при попытке скачать-кешировать пишет ошибка curl что https отключен протокол». The
error was reproduced verbatim on this machine against their test URL
(`https://habrastorage.org/r/w1560/extt/50/3f/ae/503faed5a2c345cd9bc63f5a9b3d47f2.png`).

### 10.1 The root cause: curl's `--proto` grammar, not TLS

The fetch asked curl for `--proto "=https,=http"`. In curl's grammar the `=` prefix attaches to the
**whole list**, not to individual entries — `=https,=http` makes curl parse a protocol *named*
`=http`, which invalidates the entire set, and curl answers:

```
curl: (1) Protocol "https" disabled
```

The message names the first protocol of the now-invalid set, which is exactly why it read as "HTTPS
is disabled on this machine" when the machine's curl was fine. Repeated on the shell:

* `--proto "=https,=http"` → exit 1, `Protocol "https" disabled` — the bug;
* `--proto "=https,http"` → exit 0, a valid 232×490 PNG, 89 KB — the fix;
* TTS's single forms `=https` / `=http` were always grammatical, which is why read-aloud over the
  network never showed this.

### 10.2 The fix and its pins

`crates/app/src/inline_image.rs` grew a pure `fn image_fetch_args(url: &str) -> Vec<String>` whose
doc comment explains the grammar; `fetch_remote_image` consumes it. The list is
`--silent --show-error --fail --location --noproxy * --proto =https,http --max-time 20
--connect-timeout 5 --max-filesize 32000000 --output - <url>` (URL last, as before). Both failure
messages were rewritten: exit code 1 now says "this machine's curl reports a disabled or unsupported
protocol … Network images need a curl built with TLS" instead of implying HTTPS itself is off, and
spawn failure names the platforms curl is guaranteed on (below).

The keeper test `the_image_fetch_asks_curl_for_https_and_http_in_grammar_curl_accepts` pins
`--proto =https,http`, **forbids** the `=https,=http` spelling, asserts the URL is the last
argument, and pins `--noproxy *` and `--max-filesize` so the rebuilt argument list cannot shed
them.

### 10.3 The platform guarantee (the reader's cross-platform requirement)

The reader's constraint: «мы не должны зависеть от кастомных настроек машины а должны работать из
коробки на самых базовых версиях ос». curl is the one network dependency and it is in the system
PATH by default on macOS, on Windows 10 (April 2018 update) and later, and on every mainstream
Linux distribution — no machine customization is assumed. The Windows console-window suppression
and `--noproxy *` (ambient proxies stay out) were already in place from the TTS work.

### 10.4 The rest of the network surface audited — the plugin TTS source needed nothing

The reader asked whether the rest of the network code shares the bug. A full audit found exactly
two `Command::new("curl")` sites in the codebase: `plugins/tts_host.rs` and `inline_image.rs`. The
TTS edge's `--proto "=https"` / `"=http"` are valid single-element forms (§10.1), so no change. The
plugin edge deliberately has **no `--location`**: a redirect would change *who* is contacted,
breaking the checked-origin rule — that is a design decision, not the bug. Edge TTS is WebSocket
via tungstenite, already covered by reader tests. Conclusion: the image fetch was the only site
with the broken grammar.

## 11. Second correction (same day): the flat list is notes only, and an image opens a preview tab

The reader confirmed the network-image fix works («вроде скачалось»), asked the standing
cross-platform question — answered in §10.3, and yes: curl is in the system PATH on Windows 10
(April 2018+) with the console-window suppression already in place — and asked for two more
corrections, both built in this iteration.

### 11.1 The flat list no longer shows image files

`flat_files_with_manual_order` filtered only folders out, so every image the vault scan found
sat in the flat list — a row with no body, no preview line, and nothing the two-line row could
say about it. The filter now names what the view *is*: a queue of notes
(`matches!(node.kind, VaultNodeKind::Markdown)`). Images live in the tree, which is the surface
that shows everything the scan found. The tree's own ordering is untouched. A test pins both
halves (the flat list excludes an image node; `ordered_paths` still sees it), and a guard pins
the *shape* of the filter, because the old folder-negation spelling is exactly how the leak
happened.

### 11.2 Clicking an image in the tree opens a preview tab

Single-clicking an image in the tree used to do nothing (double-click handed the file to the
system viewer, which stays). Now the click navigates like a note: a tab opens, and the editor
area paints the picture. The tab model needed no new state — a `NavigationTab` already holds a
`FileId`, and an image tab is a tab whose file is an `Image` node and whose **document is absent
by design**. That is the load-bearing decision: every surface that already guards on
`active_document` (find, spellcheck, read-aloud, minimap, the editor itself) keeps working
unchanged, because the image tab reproduces the long-tested empty-tab state everywhere except
one branch.

The one branch is `render_editor`'s no-document arm, which now asks `render_image_preview()`
before falling back to the "Open a Markdown note" placeholder. The preview:

* rides the **same** image worker and cache the editor's embedded images use — one decoder, one
  eviction policy, no second decode path — under the synthetic `image_preview_owner()`, whose
  document id (`u64::MAX`) sits outside every id the allocator can hand out, so a finished
  preview decode can never splice a row of whatever note happens to be open;
* computes the fit **at paint time** inside the canvas closure, from the bounds the frame
  actually gives the surface — centred, inset by 32 px, downscaled to fit, never upscaled. Any
  render-time estimate of the pane's size would be one frame stale, which is exactly the drift
  this project's own rules warn about;
* shows "Loading preview…" while the decode is in flight and "Preview unavailable" when it
  fails, the same cache semantics an embedded row has;
* keeps its answer in the cache between frames and tab switches, so returning to a previewed
  image does not re-read the file.

Navigation details: `navigate_to_file` accepts an image node (and refuses everything else that
is not Markdown, as before); re-clicking the image the current tab shows is a no-op, decided by
the tab itself since there is no document to ask; the spotlight recency touch is skipped for
images — a previewed picture must not write a quick-open entry nothing will read back; the tab
label shows an image's full name with extension (the extension is the one clue to what the
preview paints) while notes keep the Obsidian-style stem. A restored session whose active tab
is an image starts with no document and lands in the preview, because `ensure_note_loaded`
already refuses non-Markdown.

### 11.3 The guards

Three new audit guards, each proven non-vacuous by a mutation probe (the source mutated, the
guard observed failing, the source restored): the flat-list filter names Markdown and the
negation spelling must not return; the no-document branch must ask for the preview and the fit
must be a paint-time clamp; the preview decode must ride the shared worker under the synthetic
owner. Gates after both corrections: fmt green, clippy `-D warnings` green,
`cargo test -p inkvault-app` **583 passed, 0 failed**, source audit 889 pass / the same
14 pre-existing failures, `cargo deny` not-run (absent).
