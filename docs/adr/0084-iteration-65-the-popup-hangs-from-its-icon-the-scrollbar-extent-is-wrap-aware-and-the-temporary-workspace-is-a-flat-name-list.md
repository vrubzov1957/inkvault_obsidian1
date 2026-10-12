# ADR-0084 — Iteration 65: the Git-history popup hangs from its icon, a numbered-marker link is annotated once, the editor scrollbar's visible extent is wrap-aware, the managed Temporary-files workspace is a flat name-only view, and a rename only moves a name forward

**Status:** accepted

**Supersedes:** five clauses, quoted.

1. The iteration-15 rule that the editor scrollbar's stable unit **must not read the minimap snapshot**,
   pinned by the guard `scrollbar uses stable thumb extent plus fractional current-item position`:

   > `assert "minimap_snapshot" not in units and "visual_row_count" not in units`

   What stands: the thumb's extent is a **whole-document, per-revision** quantity, never a per-frame
   measurement, and the observed extent is never what sizes it. What is superseded is that the only
   allowed estimate must ignore the one document-wide source of the wrap factor.

2. ADR-0010 §"New folders and new unsourced mirrors are allowed in Temporary files":

   > "New folders and new unsourced mirrors are allowed in Temporary files. A new note is immediately a
   > durable empty opaque Markdown mirror with no external source. Ordinary mirror rename/trash remains
   > disabled because the opaque filename is identity-managed; …"

   New Note stays (superseded only for **New Folder**): the reader has removed folder creation, rename,
   move and trash from that workspace's menu, and this record makes that the rule.

3. The implicit placement rule that the Git-history popup starts **below** the tab strip (its `top` used to
   add `TABBAR_HEIGHT`). It now starts at the top bar, overlapping the strip.

4. The implicit rule that a drag in the tree **auto-enabled Manual sort** for a sibling reorder (the tail of
   `finish_tree_drag` reached `tree_sort = TreeSortMode::Manual` from any drop). A tree drag now enables Manual
   only when Manual is already on; the flat-list drag still enables it.

5. The implicit rule that a drop onto a folder in the tree was a **reorder** (it mapped to the same
   `move_manual_path_before` action a sibling drop used). A drop onto a folder is now a **move**.

## Context

Four field reports after iteration 64 (`git-window.png` supplies the evidence for the first).

**1. The popup is detached from its icon.** `render_git_history_popup` anchored with
`top(NORMAL_TOPBAR_HEIGHT + TABBAR_HEIGHT + GAP)`, so it began a whole tab row below the Git icon in the top
bar. The reference it must reproduce (Sublime Text 4 on macOS) hangs a menu *from its control* and lets it
cover the chrome beneath; the reader's own clarification is exact: «на картинке просто ниже табов а по y, а
должен перекрывать табы, на равне с ними по y, а ближе к пользователю по z». The popup already paints last
in the shell's overlay order, so the z-order was already right; only the `top` term was wrong.

**2. A numeric-marker link label is duplicated.** The cleanup rewrites a link as `"{label} [{number}]"`. When
the label is *itself* a numbered citation marker — `[[1](url1), [2](url2), …]`, a rendered citation list —
the result is `1 [1]`, which says the same number twice: the report's `[1 [1], 2 [2], 3 [3], 4 [4]]`. Markdown
has no cross-reference standard (the CommonMark discussion concludes none was agreed); its own convention for
a numbered reference is a **reference-style link**, where the inline part is the marker and the target is
defined once. A marker label is therefore the annotation already, and must not be wrapped in a second one.

**3. The scrollbar's visible extent ignores wrapping.** The editor counts the scrollbar in **source lines**
(`map.source_line_count`) but sized the viewport with the **unwrapped** row pitch
(`editor_scrollbar_row_height`), i.e. it treated one row as one source line
(`visible_units = viewport_height / estimated_row`). A source line the editor soft-wraps paints several rows,
so a viewport shows *fewer* source lines than it has rows: the extent was too large, `(total − visible)` too
small, and the thumb's progress ran ahead of the content and moved unevenly — worst exactly where the reader
reported it, on long paragraphs that wrap many times. The minimap band and the thumb share that progress
(ADR-0072), so both were wrong together, which is the "linked pointer" the reader described.

**4. The Temporary-files workspace shows the wrong name, the wrong view and the wrong verbs.** In the managed
external workspace a mirror's file name is opaque and identity-managed; its *virtual* `display_name` is the
reader's name for it (ADR-0010 §"display_name … is authoritative for filename presentation and
filename-search surfaces"). The tree already shows and filters that name; the **flat list** showed the
opaque stem and filtered on `node.name`, so search missed the reader's own name. The workspace also opened on
the tree, whose hierarchy is identity-managed and which has no virtual-name mapping to offer, and its rows
and menu offered `…`, New Folder, Rename, Move and Trash — none of which fit a mirror.

## Decision

**1. The popup hangs from its icon.** `popup_top = NORMAL_TOPBAR_HEIGHT + GIT_HISTORY_POPUP_GAP`, with no
tab-strip term. It overlaps the strip and paints over it; the right anchor is unchanged (the Git icon's own
right edge).

**2. A numbered marker is the annotation.** New `is_numbered_reference_label(label)` recognises a bare
all-ASCII-digit label (and a bracketed one). Such a label is emitted **verbatim**, not re-wrapped as `[n]`.
Emitting `[n]` was rejected: a bare `[1]` after a literal `[` re-forms `[[1]…]]`, and an InkVault note parses
`[[…]]` as a **wikilink**, so the second pass would corrupt the document — the marker stays exactly as the
author wrote it, and the destination still moves to the Links appendix.

**3. The scrollbar's visible extent is wrap-aware, and still stable.** `wrap_aware_visible_units(total_units,
viewport_visual_rows, total_visual_rows)` scales the viewport's row count by the document's own wrap ratio,
`total_units / total_visual_rows`. Both numbers come from one per-revision source: the minimap snapshot's
`source_line_count` and `visual_row_count`. The snapshot is trusted only when
`snapshot.source_line_count == map.source_line_count`; otherwise the old bound is the fallback. The ratio is
document-wide, so the extent does not move while the reader scrolls — the constraint the superseded clause
existed to protect. Both mapping directions already call `editor_scrollbar_units`, so the drag's round trip
(ADR-0074/0076) is preserved by construction.

**4. The managed workspace is a flat name-only view.** One predicate, `is_temporary_workspace()`, and one map,
`external_entry_statuses()`, serve the tree and the flat list. The flat list resolves each row's name through
`flat_node_display_name` (the virtual name for a mirror, the stem otherwise) and filters on that same painted
name. The workspace **defaults to the flat list**; `show_file_tree` **shows the shared notice** instead of
switching; the flat row's hover affordance is a **cross that closes the mirror** through the existing
`request_remove_external_entry` transaction (with its unsaved-edit prompt); and the context menu withholds
**New Folder, Rename, Move…, Move to Trash** while keeping New Note and Reveal.

**5. A created file is revealed in the file list.** `AppEvent::ItemCreated` already selected the new node
and (for a note) opened it, but it never moved the sidebar list. A fresh file sorts to the top of its folder
(or of the whole list), which is exactly where the reader cannot tell whether the gesture worked — the
report: «создаем файл, он оказывается вверху и не поймем создан или нет». The handler now arms the same
reveal the follow mode uses — **centred** — but deliberately **not** gated on
`sidebar_follow_active_file`: "show me that the file I asked for exists" is part of the create gesture, not a
mode the reader opted into. It expands the tree ancestors for the new path, and is armed only while a file
list (tree or flat) is actually on screen, so a queued reveal cannot linger and fire on a later, unrelated
mode switch.

**6. A nested create starts a preselected rename.** `ItemCreated` gains `begin_rename: bool`, set by
`spawn_create_with_parent` to `parent.is_some()`: the sidebar's context menu always names a parent, a global
create (Cmd+N, a toolbar button) never does. When it is true the handler calls `begin_rename_on` and then
selects the whole name (cursor at the end, anchor at zero), so the reader's first keystroke replaces the
default name rather than being appended to it. A managed mirror is skipped — its name is owned by its original
path — and a root create keeps the caret in the body, which is where a writer expects to type.

**7. A drag means the gesture of the view it happens in.** In `finish_tree_drag` a drop on a **folder** in the
tree begins the shared `FileOperationKind::Move` (the same operation the context menu's "Move…" uses, so the
dirty-save gate and reconcile are shared); a drop on a **sibling** is a Manual-sort reorder and no longer
switches the sort mode on by itself — it says so and returns. The **flat list** drag still enables Manual,
because a drag there *is* the reorder. A same-parent drop is a no-op and a folder into itself or a descendant
shows the existing notice.

**8. A name only moves forward.** A new `PendingRenamePreview` is armed at the single point a rename is
dispatched (the plain and the Git path alike) and renders the name the reader typed on the sidebar row and on
the editor's virtual title. It is retired only when a snapshot that actually carries the **destination path**
replaces the tree — not on any reconcile, because a watcher reconcile that arrives first still holds the old
path and retiring on it would reintroduce the jump — and also on `OperationSucceeded`/`OperationFailed`, so a
rejected rename shows the real name again. It is display-only: it mutates neither the tree, a document path
nor the filesystem ahead of the operation itself.

## Consequences

* A popup that starts at the top bar covers part of the tab strip. That is the requested behaviour and the
  reference's: the popup is nearer the reader than the chrome it overlaps.
* `[1](url)` inside a citation list collapses to `1`, and the appendix still lists the destination. A marker
  whose number differs from the generated one is left as the author wrote it rather than swapped, because the
  marker is the author's statement and the appendix is the generated one.
* On a wrapping note the thumb is shorter and its progress slower than before — it now tracks the content.
  On a note that never wraps the arithmetic is unchanged (the ratio is 1). When no matching snapshot exists
  (the minimap is off, or the snapshot is for another revision) the previous bound is used, so the fix is
  never worse than the status quo.
* The managed workspace can no longer create a folder. A mirror is organised by adding other mirrors, and a
  new mirror is created with New Note.
* The four path operations are withheld, not disabled: a menu row that cannot act reads as a bug.
* Creating a file while the sidebar is hidden arms no reveal, so it cannot scroll a list the reader is not
  looking at; the "Created …" notice is still the confirmation there.
* A context-menu create now opens a rename the reader did not explicitly ask for; it is preselected, so
  Enter or Escape immediately accepts the default or discards it.
* In the tree a drag can no longer change the sort mode as a side effect. A reader who wants to reorder
  siblings in the tree enables Manual first; the flat list is unchanged.
* Dropping onto a folder moves; the moved node may take a moment to appear at its destination, but its name no
  longer jumps back to the old one in the meantime. While the preview is armed the sidebar filter still matches
  the old name and a row can transiently appear twice — one-frame states that the reconcile resolves.

## Verification

* `cargo test -p inkvault-markdown-cleanup` — the new
  `a_numeric_marker_label_is_not_duplicated_in_the_annotation` (and the idempotency check inside it).
* `the_visible_source_lines_account_for_wrapping` pins the wrap arithmetic: unwrapped is unchanged, 4x wrap
  scales down, and the extent is clamped to `[1, total]`.
* New guards `Iteration 65 …` (popup top, the marker helper, the wrap-aware extent and its snapshot gate, the
  four Temporary-files behaviours, the menu gate, the created-file reveal, the preselected rename, the tree
  drag's move-versus-reorder rule and the flat list's Manual enable, the destination-gated in-flight rename
  preview, and the bundling of this record), and the iteration-15 guard re-pinned to the new rule (the stable
  extent is the wrap ratio; the observed extent is still not consulted).
