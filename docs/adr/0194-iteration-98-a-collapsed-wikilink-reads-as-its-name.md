# ADR-0194: Iteration 98 — a collapsed wikilink reads as its name and resolves from both roots

- Status: Accepted
- Date: 2026-10-27

## Context

Item 2 asks for a file-tree row that inserts a file into the open note as a wikilink, and for the
link to *read* the way Obsidian draws it: when the brackets are hidden, only the note's **name** is
visible, not the folder that carries it. The reader followed up by asking that a link work whether it
names a path relative to the note or a path from the vault root — the two ways Obsidian itself writes
one.

The projection had a gap on the first point: `project_wikilink` drew the whole target text for a link
with no alias, so `[[folder/Untitled 50]]` read as `folder/Untitled 50` with the brackets gone. And
`resolve_wikilink` had a gap on the second: it tried a note-relative path and then a global *stem*
match, so a root-relative path like `a/b/Note` named nothing — the stem of `a/b/Note.md` is `Note`,
which is not equal to the string `a/b/Note`.

## Decision

**Collapsed, a wikilink is its name; written, it may be reached from the note or from the vault.**

- In `project_wikilink`, when the markers are hidden and the link has no alias, the folder prefix
  (everything up to the last `/`) and a trailing `.md` are emitted as `VisualRun::Hidden`, and only
  the name is a `Text` run. The bytes stay addressable, so a click on the name lands on the link and
  `Cmd`/`Ctrl`+click still navigates; touching any part of the construct reveals it in full.
- `resolve_wikilink` gains a **vault-root-relative** branch between the note-relative one and the
  global stem match: a plain path with no `..` is looked up from the root. A bare name is not tried
  there (it has no folder to walk), and the stem match remains the last resort.

The menu rows that write such a link are `insert_tree_node_into_active_note` (an image becomes a lone
`![[…]]` embed so the picture renders; any other file becomes `[[name]]`) and `copy_tree_relative_path`.

**A link also says so before the click, and the click follows it.** The reader reported both halves
missing: no hand over an internal link, and `Cmd`+click did nothing.

The first attempt answered the question with the **projection** — "is this byte inside a
`TextStyleId::Link` run" — and that was wrong for the one pixel that matters. A pointer on the first
glyph of a collapsed wikilink maps through `visible_byte_to_source`, which answers with the end of the
run the byte sits at, so the offset lands on the hidden `[[` rather than on the name. The run-style
test said "no link" exactly where the reader aims first.

So the hand and the click now ask **one function**, `links::openable_link_at` — the same predicate the
click path uses — applied to the **block's own slice of the source**. One block per mouse move, not
the whole note: a wikilink cannot span two blocks, so a block-scoped scan finds what a document-wide
one would, without turning hovering into a document scan. `openable_link_at` also excludes an embed:
`![[picture.png]]` draws a file and is not something a click can go to, so neither the hand nor the
click treats it as a link.

The cursor itself has to be set **per row**. In gpui the innermost hovered element's cursor request
wins, and every editor row sets its own `IBeam`; a `PointingHand` on the surface above them was never
even consulted. `render_editor_block` therefore takes a `text_cursor`, and the caller passes
`PointingHand` for the one block the pointer found a link in (`EditorViewState::pointer_over_link_block`).

## Consequences

- The inserted path is **note-relative**, which is the form the reader can move with its folder; a
  root-relative path a hand wrote is now also accepted, so neither form is a dead end.
- A collapsed name is no longer selectable *from its left edge across the prefix* — the prefix is a
  hidden run, so a drag anchored in it anchors on the name. The brackets already had this property.
- The two new resolution forms are pinned by `links::tests`; the display by the golden tests in
  `crates/core/tests/display_map_golden.rs`.
- The hand follows the *last painted frame's* rows, so it can be one frame late after a fast scroll.
  That is invisible for a cursor, and the alternative — hit-testing inside the paint path — is the
  thing the captured-rows design exists to avoid.
- The two paths now agree by construction rather than by inspection: `offset_is_link` and
  `open_link_at` both call `openable_link_at`, and `editor_pointer`'s tests pin that a collapsed
  wikilink answers "link" at both the name's first byte and its middle, and that an embed answers
  "not a link".
