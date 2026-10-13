# ADR-0086 — Iteration 66: a mirror's status is one legend, and its mark becomes the cross of its own colour

**Status:** accepted

**Supersedes:** two implicit rules, quoted.

1. The implicit rule that the managed workspace's status dot and the tree's status dot are **two**
   legends, each written inline where it is painted. The tree's copy read:

   > `ExternalFileStatus::Synced => ICON_MUTED,`
   > `ExternalFileStatus::Dirty | ExternalFileStatus::Unsourced => SUCCESS,`
   > `ExternalFileStatus::MissingOriginal | ExternalFileStatus::MissingCache | ExternalFileStatus::Conflict => ERROR,`

   What stands: a mirror's status has one colour, and it is the same colour wherever the mirror is
   listed. What is superseded is that `Dirty` and `Unsourced` share it: they are different news.
   `Unsourced` means there is nothing outside the vault to be in step with; `Dirty` means there is,
   and it has not seen the mirror's changes. The legend is now one function, and it separates them.

2. The implicit rule that the flat row's mirror control is a **hover affordance**: invisible until the
   row is hovered, and always grey.

   > `.invisible()` … `.group_hover(hover_group.clone(), |style| style.visible())`
   > `.text_color(ICON_MUTED)`

   What stands: the control is the only way to close a mirror, and the press must be reachable. What
   is superseded is that it carries no status and waits for the pointer. In the managed workspace the
   status *is* the information the reader came for; a mark that appears only once the pointer is
   already on the row answers nothing, and a grey cross on a red row says the wrong thing.

## Context

The managed Temporary-files workspace has no file tree — a mirror's name is virtual and its hierarchy
is identity-managed, so the flat name list is the view that actually maps the reader's names (ADR-0084,
iteration 65). That list is therefore where a mirror's health has to be legible, and it was the one
surface that showed nothing: a row said *what* the file is called and nothing about whether the
external file still existed, had moved on, or was in step.

The reader's report, with the legend they expect:

> «зелёный кружок — это файла нет в зеркале нигде; красный кружок — файл оригинальный отсутствует
> (линк есть что зеркалируем а самого файла нет); серый кружок — файл есть и есть изменения; только
> серый крестик — файл внешнего зеркала полностью соответствует внешнему … при наведении мышки ровно
> на кружочек он должен превращаться в крестик соответствующего цвета … чтобы добиться поведения как
> в sublime text macos»

Four marks, and a reference behaviour: Sublime's tab, where a modified buffer shows a dot, an unmodified
one shows the close cross, and hovering the dot gives the cross.

## Decision

**One legend, one control, always visible.**

`external_status_color(status)` is the only place a mirror's colour is written:

| Status | Mark | Meaning |
|---|---|---|
| `Unsourced` | **green dot** | the mirror has no external source anywhere |
| `Dirty` | **grey dot** | the mirror holds changes the external file has not seen |
| `MissingOriginal`, `MissingCache`, `Conflict` | **red dot** | something the mirror names is gone, or both sides moved |
| `Synced` | **grey cross, no dot** | the mirror matches the external file exactly |

`external_status_has_dot(status)` is the only place the dot/no-dot rule is written: `Synced` is the
absence of news, so its slot holds the affordance alone. That is exactly Sublime's tab.

`external_status_control(id, status, path, weak)` is the only place the mark is drawn, and both the
tree and the flat list call it. It is **always visible** — never `invisible()`, never gated on a row
hover — and it declares its own hover group over its own 18 px slot, so the pointer has to be on the
mark for the mark to change. Under that pointer the dot fades out and the cross fades in, and the cross
carries **the status colour**, not a fixed grey: the mark the reader is looking at is the mark they are
about to press. Pressing it is the existing `request_remove_external_entry` — a `Synced` mirror is
removed outright, anything else opens the Save / Don't Save / Cancel prompt that already asks which
side is being mirrored.

## Consequences

* In the managed workspace a row now says three things at once: the virtual name, the folder, and the
  mirror's health. That is the whole reason the tree was not needed there.
* `Dirty` changes colour, from green to grey. Nothing visible changes today, because the only previous
  consumer of that legend was the tree's copy — and the tree is refused in the one workspace where
  `external_entries` is non-empty (`show_file_tree`), so that copy could never paint. Two legends for
  an unreachable surface is exactly the drift one shared function removes.
* The flat row's `…` menu is still what a **non**-managed row shows; only a row with a mirror gets the
  status control. In an ordinary vault the flat list is unchanged.
* The control is a press target that is present without a hover, so a `Synced` row shows a dimmed grey
  cross at rest. That is the Sublime shape the reader asked for, and it is the same target the row
  already had — it is simply no longer hidden.
* The `Synced` case asks no question, because there is nothing to lose: the mirror and the external
  file agree, so removing the mirror loses no text. A `Dirty`, `Unsourced` or red row keeps the
  existing export-or-discard transaction, which is where "save it first?" is asked.
* No dependency was added, removed or upgraded.

## Verification

* New guard `Iteration 66 a mirror shows its status as a dot that becomes the cross of its own colour`:
  the four-state legend and each of its colours, the `Synced`-has-no-dot rule, the control's own chain
  carrying no `invisible`, the dot's `group_hover` fading to `0.0`, the cross's arriving at `1.0`, the
  cross wearing `status_color`, the press being `request_remove_external_entry`, both `render_flat_files`
  and `render_tree` calling the one function, and the **absence** of the old inline legend, its
  `external-status-dot-` id and `ICON_MUTED.with_alpha(0.0)`.
* Two legacy guards were **re-pinned**, not weakened: `Iteration 24 managed status dot is left of label
  and explicit discard never deletes original` (it pinned the inline `external_status_control` local and
  its 6 px-in-18 px sizes; it now pins the tree splicing the shared mark **before** the label, and the
  sizes inside the shared control — the previously conditional `.child(label)` assertion is replaced by
  a real one) and `Iteration 65 the managed Temporary-files workspace maps virtual names and is a flat
  name-only view` (it pinned `flat-file-close-`; the flat row's control id is now `flat-file-status-`).
  Both rules' intent is preserved: the mark is left of the label, the press is the discard transaction,
  and the flat list is the managed workspace's view.
