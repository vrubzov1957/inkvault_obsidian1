# ADR-0209: One predicate names the surface that owns the keyboard

- Status: Accepted
- Date: 2026-10-28
- Scope: iteration 101

## Context

Two reports this iteration are the same shape: a surface that is *above* another one and does not
know it.

* The Cmd+P palette was open and the in-file find bar kept taking the typing. `find_accepts_platform_input`
  required `find.open && find.input_focused`, and opening the find bar writes `search.input_focused =
  false` — so the find field stayed focused and took the text while the palette was the only surface
  the reader could see. `search_accepts_platform_input` had the mirror-image mistake: it required
  `search.input_focused`, which the Spotlight overlay never sets, because for the overlay *being open
  is being focused*.
* `Escape` did not close the fullscreen image viewer. The correction popup carries the `SpellingPopup`
  key context on the editor, and gpui matches a keymap binding **before** it dispatches `KeyDown` — so
  a context armed over the lightbox took `Escape` (and `Alt+Enter`) away from it. Iteration 81 fixed
  exactly this for the palette, with a `search.mode == SearchMode::Spotlight` clause; the lightbox was
  the second surface to need the same sentence, and a third would have been a third clause.

## Decision

One predicate, `overlay_owns_keyboard()`, lists every surface that `on_key_down` answers **before**
the editor: the two modal vault dialogs, the lightbox, the rename decision prompt, the plugin chooser
and its transform preview, the context menu, the font picker, the settings pane, the rail's overflow
popup, the vault switcher, the rename lane, the two search surfaces, the find bar and every filter
field. A new surface is a line in that list, not a new clause at each call site.

Three consumers ask it: the editor's key-down branches, the editor's platform text input, and
`spelling_keys_armed` — which is what the correction popup's key context is attached under. The
predicate is asked **first** in `spelling_keys_armed`, before the plan check, because an armed
context over an overlay is precisely the failure.

`search_accepts_platform_input()` becomes `search_captures_keyboard()`, and
`find_accepts_platform_input()` gains `&& self.search.mode != SearchMode::Spotlight`. Every routing
site — the key-down branches, the platform input handler, the paste and copy paths, the caret — asks
those two predicates instead of re-deriving `open && focused`.

## Consequences

With both surfaces open, the palette owns the typing, the arrows and `Enter`, and the find bar keeps
its text, its match set and its routing for the editor but shows no caret.

`Escape` closes the lightbox even while a spelling plan is on screen behind it; the plan is still
there when the viewer closes, and the next `Escape` dismisses it.

A surface added above the editor that is *not* added to the list is a fresh report. That is the cost
of one list, and it is the same cost the list already paid for the palette.

Pinned by the audit guards *Iteration 101 the palette owns the keyboard over the in-file find bar*
and *Iteration 101 one predicate names the surface above the editor and the correction popup asks it*.
