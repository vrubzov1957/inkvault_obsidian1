# InkVault — Iteration 65 report

**Date:** 2026-10-12
**Status:** SUCCESS

Baseline: iteration 64 committed as `134df95` ("fix(ui): measure the command chooser's chrome in the same
unit as its text so the header wrap cannot grow past the dialog", ADR-0083). Tree clean apart from the
untracked `git-window.png` the reader supplied as the evidence for item 1. Audit `PASS=832 FAIL=0`, 21 suites
/ 643 tests.

Four field reports. One decision record records them: **ADR-0084** ("the popup hangs from its icon, the
scrollbar extent is wrap-aware, and the Temporary-files workspace is a flat name-only view"). It supersedes
three clauses: the iteration-14/15 rule that the editor scrollbar's units must not read the minimap snapshot;
ADR-0010's "New folders … are allowed in Temporary files" (for New Folder); and the implicit rule that the
Git popup starts below the tab strip. The working map — every code location, the mechanism of each item, the
status board — is `docs/working/inkvault-iteration-65-worklog.md`.

## Что сделано

### 1. The Git-history popup hangs from its icon — reader item 1

`render_git_history_popup` anchored with `top(NORMAL_TOPBAR_HEIGHT + TABBAR_HEIGHT + GAP)`, so it began a
whole tab row below the Git icon in the top bar; the reader's `git-window.png` shows it detached, over the
editor. The popup already paints last in the shell's overlay order, so the z-order was already right — only
the `top` term was wrong. It is now `NORMAL_TOPBAR_HEIGHT + GIT_HISTORY_POPUP_GAP`, with no tab-strip term, so
it overlaps the strip and covers it. The right anchor is unchanged (the Git icon's own right edge). The reader
asked for exactly this in their own words: «должен перекрывать табы, на равне с ними по y, а ближе к
пользователю по z».

### 2. A numbered-marker link label is annotated once — reader item 2

The markdown-cleanup plugin rewrote a link as `"{label} [{number}]"`. When the label is itself a numbered
citation marker — the report's `[[1](url1), [2](url2), …]` — the result was `1 [1]`, the same number twice.
New `is_numbered_reference_label(label)` recognises a bare all-ASCII-digit label (or a bracketed one), and
such a label is emitted **verbatim**. Re-wrapping it as `[n]` was deliberately rejected: a bare `[1]` after a
literal `[` re-forms `[[1]…]]`, and an InkVault note parses `[[…]]` as a **wikilink**, so the second pass
would corrupt the document. The reader's document now becomes `[1, 2, 3, 4]` with the destinations in the
Links appendix, and a second cleanup pass is a byte-for-byte no-op.

Markdown has no cross-reference standard (the CommonMark discussion concludes none was agreed); its own
convention for a numbered reference is a reference-style link, where the inline part is the marker and the
target is defined once. A marker label *is* that annotation, so it is not duplicated.

### 3. The editor scrollbar's visible extent is wrap-aware — reader item 3

The editor counts the scrollbar in **source lines**, but sized the viewport with the **unwrapped** row pitch —
treating one row as one source line (`visible_units = viewport_height / estimated_row`). A source line the
editor soft-wraps paints several rows, so a viewport shows *fewer* source lines than it has rows: the extent
was too large, `(total − visible)` too small, and the thumb's progress ran ahead of the content and moved
unevenly — worst exactly where the reader reported it, on long paragraphs that wrap many times. The minimap
band and the thumb share that progress (ADR-0072), so they were wrong together, which is the "linked pointer"
the reader named.

New `wrap_aware_visible_units(total_units, viewport_visual_rows, total_visual_rows)` scales the viewport's row
count by the document's own wrap ratio, `total_units / total_visual_rows`. Both numbers come from one
per-revision source — the minimap snapshot's `source_line_count` and `visual_row_count` — trusted only when
`snapshot.source_line_count == map.source_line_count`; otherwise the previous bound is used. The ratio is
document-wide, so the extent does not move while the reader scrolls (the constraint the superseded clause
existed to protect). Both mapping directions already call `editor_scrollbar_units`, so the drag's round trip
(ADR-0074/0076) is preserved by construction.

### 4. The managed Temporary-files workspace is a flat name-only view — reader item 4

One predicate, `is_temporary_workspace()`, and one map, `external_entry_statuses()`, now serve the tree and
the flat list:

* **the flat list maps and filters the virtual name.** `flat_node_display_name` resolves a row's name from the
  external entry's `display_name` (the reader's name for a mirror), and the flat filter matches that painted
  name — not the opaque stem it used before. The tree already did this; the flat list now agrees with it.
* **the tree is unavailable there.** `show_file_tree` shows the shared notice ("The file tree view is not
  available in Temporary files mode.") instead of switching, and the workspace **defaults to the flat list**
  (`sidebar_panel_mode` is chosen from `external_workspace.is_some()`), so the tree view cannot appear. The
  rail's tree control stays pressable only to say so — a silently dead button reads as a bug.
* **a row's hover affordance closes the mirror.** The flat row's `…` is replaced, for a managed entry, by a
  cross that runs the existing `request_remove_external_entry` transaction — the same one the tree's status
  dot runs, with its unsaved-edit prompt and its export-or-discard choice. Right-click still opens the menu.
* **the context menu withholds the path operations.** New Folder, Rename, Move… and Move to Trash are gated on
  `external_workspace.is_none()`; New Note and Reveal stay.

## Follow-up requests A–E (delivered in the same iteration)

Five requests arrived after the four reports; all five are in this iteration.

**A — a created file is revealed in the list.** A fresh file sorts to the top of its folder (or of the whole
list), which is exactly where the reader cannot tell whether the gesture worked. `AppEvent::ItemCreated` now
arms the same reveal the follow mode uses — **centred** — but deliberately **not** gated on
`sidebar_follow_active_file`: "show me that the file I asked for exists" is part of the create gesture, not a
mode the reader opted into. It expands the tree ancestors for the new path and is armed only while a file list
is on screen, so a queued reveal cannot linger.

**B — a context-menu create starts a preselected rename.** `ItemCreated` carries a new `begin_rename` flag,
true only for a **nested** create (`spawn_create_with_parent` sets `parent.is_some()`). A root create (Cmd+N, a
toolbar button) and the external-import path pass `false` and keep the caret in the body. When it is true the
handler calls `begin_rename_on` and then sets `selection_anchor = Some(0)` with the cursor at the end, so the
whole name is selected and one keystroke replaces the default — the old name is not left to backspace over.
The managed workspace is skipped: a mirror's name is owned by its original path.

**C — a tree drag no longer auto-enables Manual sort.** Dragging a row onto a **sibling** in the tree is a
manual-sort action, and switching the sort mode as a side effect of a drag is a surprise; the tree now shows
`"Drag onto a folder to move; enable Manual sort to reorder"` and returns. The **flat list** still enables
Manual on a drag — that is the view where a drag is a reorder. The legacy guard that pins "Manual file order
enabled" is untouched because the flat path still reaches it.

**D — a drag onto a folder in the tree moves the file.** Dropping onto a folder now begins the shared move
(`FileOperationKind::Move`), the same operation the context menu's "Move…" uses, so the dirty-save gate and
the reconcile path are shared rather than duplicated. A same-parent drop is a no-op; dropping a folder into
itself or a descendant shows the existing notice.

**E — a rename no longer flickers back to the old name.** A rename is asynchronous: `commit_rename` clears the
editing field the instant the operation starts, but the vault only carries the new path when that operation's
reconcile arrives — an event-loop turn of real filesystem work later. In that gap the sidebar row and the
editor's virtual title fell back to the **old** path (`path_for_file` still returned it), so the name briefly
jumped back before the new one appeared. New `PendingRenamePreview` is armed at the single point where a rename
is dispatched (plain and Git alike) and renders the typed name on both surfaces — the row and the title — until
a snapshot that actually contains the **destination path** replaces the tree. It retires in the same frame the
real snapshot takes over, and also on `OperationSucceeded`/`OperationFailed` so a rejected rename shows the real
(old) name again. It is display-only: nothing here mutates the tree, a document path or the filesystem ahead of
the operation. Retiring only when the destination is present is the whole point — a watcher reconcile that
arrives first still holds the old path, and retiring on it would reintroduce the jump.

## Изменённые/новые файлы

| Path | What and why |
|---|---|
| `crates/app/src/ui/window.rs` | Item 1: `popup_top` loses its `TABBAR_HEIGHT` term. Item 3: `wrap_aware_visible_units` + the wrap-aware extent in `editor_scrollbar_units` (snapshot gated on a matching source-line count) + a new unit test. Item 4: `is_temporary_workspace`, `external_entry_statuses`, `flat_node_display_name`; the tree uses the shared map; the flat list maps and filters the virtual name and closes a mirror from a cross; `show_file_tree` shows the notice; the default mode; the context-menu gate. A–E: the `ItemCreated` reveal and preselected rename; `finish_tree_drag`'s drag-onto-a-folder move and its non-automatic Manual gate; `PendingRenamePreview` and its three render seams. |
| `crates/app/src/app_events.rs` | Item B: `ItemCreated` gains `begin_rename: bool`. |
| `crates/markdown-cleanup/src/lib.rs` | Item 2: `is_numbered_reference_label` and the collapse rule in the `Tag::Link` arm, plus the `a_numeric_marker_label_is_not_duplicated_in_the_annotation` test. |
| `scripts/source-audit.sh` | Two iteration-14/15 guards re-pinned to the new wrap-aware rule (the extent stays whole-document; the observed extent is still not consulted), the Iteration-63 round-trip guard's extent assertion re-pinned to the new form, the Iteration-55 sidebar-filter guard re-pinned to the virtual-name filter, and **nine** new `Iteration 65` guards (A–E included). |
| `docs/adr/0084-*.md`, `docs/adr/README.md` | The decision record and its index entry. |
| `docs/working/inkvault-iteration-65-worklog.md` | The working map (new). |
| `docs/iteration_reports/inkvault-iteration-65-report.md` | This report. |

No dependency was added, removed or upgraded; `Cargo.lock` is untouched.

## Важные архитектурные решения

1. **A menu hangs from its control, and covers the chrome beneath it.** The popup's `top` is the top bar's
   height plus a gap, with no tab-strip term. A popup that starts below the strip travels the reader's eye
   down a whole row and reads as detached from its icon.
2. **A marker is the annotation.** A link label that is already a numbered citation marker is emitted as the
   author wrote it. Re-wrapping it in `[n]` was rejected because it re-forms `[[…]]`, which this editor parses
   as a wikilink — a "fix" that would corrupt the second pass.
3. **A stable extent must count the unit it is stated in.** The thumb counts source lines, so its visible
   height must be the source lines a viewport shows — the row count scaled by the document-wide wrap ratio —
   not the row count standing in for source lines. The ratio is whole-document and per-revision, so the
   extent stays still during a scroll; the observed extent is still never what sizes it.
4. **A workspace with virtual names is a name list.** The managed Temporary-files workspace shows and filters
   the *virtual* name everywhere, is a flat list by default, and offers only the verbs a mirror can honour.
   The tree, whose hierarchy is identity-managed, is unavailable there and says so rather than going silent.
5. **A create shows its result, and a nested create names it.** The created node is revealed (centred) in
   whichever list is on screen, because "where did it go" is part of the create gesture and not a mode the
   reader opted into. A create from the context menu — which always names a parent — starts a rename with the
   whole name selected, so the reader's one keystroke replaces the default; a global create keeps the caret in
   the body, which is where a writer expects to type.
6. **A drag means the gesture of the view it happens in.** In the tree a drop on a **folder** is a **move** (the
   hierarchy is the point); a drop on a sibling is a reorder and stays inert until Manual sort is chosen, so a
   drag never silently changes the sort mode. In the flat list a drag is a reorder and still enables Manual.
7. **A name only moves forward.** While a rename's filesystem operation is in flight the sidebar row and the
   editor title keep showing the name the reader typed, and that optimistic name is retired only when a
   snapshot that actually carries the **destination path** replaces the tree — not on any reconcile, because a
   watcher reconcile that arrives first still holds the old path and retiring on it would reintroduce the jump.

## Checks

| Command | Result |
|---|---|
| `cargo check -p inkvault-app --locked` | **passed** — 0 errors |
| `cargo fmt --all --check` | **passed** — EXIT=0, no diff |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** — EXIT=0, no warnings |
| `cargo test -p inkvault-markdown-cleanup --locked` | **passed** — 32 passed / 0 failed (the item-2 proof) |
| `cargo test --workspace --locked` | **passed** — EXIT=0, 21 suites, **645 passed / 0 failed** (643 before; +2: the marker test and the wrap test) |
| `bash ./scripts/source-audit.sh` | **passed** — `PASS=842 FAIL=0` (EXIT=0) |
| `python3 guard_probe.py scripts/source-audit.sh ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-65.json --root .` | **passed** — `non-vacuous 10/10` (EXIT=0) |
| `cargo deny check` | **not-run** — `cargo deny` is not installed in this environment |

`cargo deny` is reported as `not-run`, never as passing, because the binary is absent — that is the
standing rule for this repo. The guard probe **was** run this pass: all ten `Iteration 65` guards were
mutated once each and every one failed on its own mutation and passed again after the tree was restored,
so the new guards are proven non-vacuous rather than assumed.

**Re-pinned guards** (not weakened). Four legacy guards pinned a rule this iteration deliberately replaces, so
each was re-pinned to the new truth:

| Guard | Was | Now |
|---|---|---|
| `editor scrollbar thumb fraction is stable across measured-row churn` | `minimap_snapshot`/`visual_row_count` must **not** appear in the units | `wrap_aware_visible_units` must appear; the extent is the document-wide ratio, not a per-frame measurement |
| `scrollbar uses stable thumb extent plus fractional current-item position` | the same absence assertions | the same new assertion; the source-line count and `within_item` parts stand |
| `Iteration 63 an editor drag names a source-line position and its round trip is the identity` | pinned the extent line `visible_units = viewport_height / estimated_row …` | pins the new `viewport_visual_rows` line, the `wrap_aware_visible_units(` call, and the no-snapshot fallback |
| `Iteration 55 the sidebar name filter is a real field over the names on screen` | pinned `node.name.to_lowercase().contains(&filter)` | pins `flat_node_display_name(&external_entries, node)` with the lower-case contains |

The Iteration-63 guard's **intent** — the extent is never a per-frame measured height — is preserved: the wrap
ratio is whole-document and per-revision, so the thumb cannot resize as the painted band changes (ADR-0065).

**Ten new guards** (`Iteration 65`): the popup's `top` and the absence of a tab-strip term in its body; the
marker helper and its test; the wrap-aware extent and its snapshot gate; the four Temporary-files behaviours
(the predicate, the map, the virtual name, the close cross, the notice, the default mode); the context-menu
gate; the bundling of ADR-0084 and this report; and the five follow-ups — the created-file reveal (A), the
preselected rename (B), the tree drag's move-versus-reorder rule and the flat list's Manual enable (C+D), and
the in-flight rename preview and its destination-gated retirement (E). The A guard anchors on the handler's own
destructuring text, because three `send_blocking` sites construct the same event and the first one precedes the
handler.

## Точные команды build / run / manual verify

```sh
cargo build --release -p inkvault-app          # build the app
cargo run  -p inkvault-app                     # run it against a vault

# The gates
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash ./scripts/source-audit.sh
```

Manual verification of the four items:

1. **Git popup** — open a note with Git history. The popup starts at the top bar and overlaps the tab strip,
   covering it; its right edge is the Git icon's right edge. Compare against `git-window.png`: the popup is no
   longer a tab row lower.
2. **Cleanup markers** — clean a document whose links look like
   `[[1](url1), [2](url2), [3](url3), [4](url4)]`. The markers become `[1, 2, 3, 4]` with a `Links:` appendix,
   **not** `[1 [1], 2 [2], …]`. Clean it a second time and confirm nothing changes.
3. **Scrollbar on a wrapping note** — open a note with long paragraphs that wrap many times. Scroll: the thumb
   and the minimap band stay together and track the content instead of running ahead and jerking. Compare a
   note that never wraps: the thumb behaves exactly as before.
4. **Temporary files** — open an external file (Temporary files). The sidebar opens on the flat list; each row
   shows the file's real name, not a mirror UUID, and the top filter finds it by that name. Click the tree
   (folder) rail icon: a notice says the tree view is unavailable and the view does not change. Right-click a
   row: the menu has **New Note** and **Reveal in File Manager**, but no New Folder, Rename, Move or Move to
   Trash. Hover a row: a cross appears on the right; click it and the mirror closes (with the save prompt if
   it has unsaved edits).
5. **Created-file reveal (A)** — with the sidebar showing, press Cmd+N (or a create button): the new note's row
   is revealed, centred, in whichever list is on screen, and its folder's ancestors are opened in the tree.
6. **Context-menu create renames (B)** — right-click a folder and choose New Note (or New Folder): the new item
   appears with **its whole name selected** and the sidebar's rename field focused; type one character and press
   Enter — the name is replaced, not appended to.
7. **Tree drag (C/D)** — drag a file onto a **folder** in the tree: it moves into that folder. Drag a file onto
   a **sibling** when the tree is not in Manual sort: a notice says to enable Manual to reorder and the sort
   mode does not change. Switch the tree to Manual and drag again: the row reorders.
8. **Rename does not flicker (E)** — rename a note from the sidebar (F2) or from the editor's virtual title and
   press Enter on a slow disk. The row and the title show the **new** name immediately and never flash the old
   one back before the vault settles.

## Известные ограничения

* **Item 3 is a verified first step, not the full unification.** The thumb and the band now agree on the
  *extent*, which is where the reported error lived. The two frames still differ in *position* by design: the
  minimap band's start is the wrap-mapped visual row of the viewport's top source unit, while the thumb is
  placed from the scrollbar's source-line progress. Unifying those two into one visual-row authority is a
  larger migration (it must move `editor_scrollbar_target_offset`'s inverse with it) and is recorded as the
  next step, not done here. **The runtime proof is the reader's hand** — no automated test in this repo can
  press a scrollbar.
* When no minimap snapshot matches the current revision (the minimap is off, or the snapshot is for another
  revision) the previous unwrapped bound is used, so the fix is never worse than the status quo — but it also
  does not help there. The minimap is the only document-wide source of the wrap factor that exists today.
* The Git popup now covers part of the tab strip while it is open, which is the requested behaviour; a reader
  who wants to see the covered tab closes the popup.
* A numbered-marker label whose number differs from the generated one is emitted as the author wrote it, and
  the appendix is generated in first-appearance order — the two can disagree if the author's numbers were not
  in first-appearance order. That is preferable to swapping the author's marker for a different number.
* The in-flight rename preview is display-only and short-lived. While it is armed the sidebar's **filter** still
  matches the old name, and if a watcher reconcile lands the destination before the operation's own reconcile
  the row can transiently appear twice; both are one-frame states in the window between the commit and the
  reconcile, and the reconcile resolves them.
* The Temporary-files workspace can no longer create a folder; a mirror is organised by adding other mirrors.
* `cargo deny` was **not run** in this environment.

## Что важно следующей итерации

1. **Unify the two position frames (item 3).** Make the scrollbar's progress wrap-mapped, the same frame the
   minimap band already uses, and move `editor_scrollbar_target_offset`'s inverse with it so the drag round trip
   stays the identity. This needs a frame-time trace of a wheel burst over a wrapped note before and after — the
   same measurement ADR-0074 and iteration 64 asked for. Do not change the position path without one.
2. **A guard probe for the re-pinned guards.** The ten `Iteration 65` guards are proven non-vacuous
   (`cases.iteration-65.json`, `non-vacuous 10/10`), but the **four re-pinned** legacy guards were not
   re-probed after their re-pin. Add cases for them before the next change to the same files.
3. **`cargo deny`** remains not-run; install it or record the host limitation again next iteration.
4. The same virtual-name mapping may be missing elsewhere in the managed workspace (breadcrumbs, the document
   menu, the search-preview row). This iteration fixed the flat list, which was the report; the others are
   worth an audit.
