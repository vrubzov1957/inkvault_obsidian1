# ADR-0240: `Cmd/Ctrl+K` is a window chord, not a keymap binding

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 109, item 6

## Context

The reader asked for `Cmd/Ctrl+K` followed by `Cmd/Ctrl+L` to lowercase the selection and
`Cmd/Ctrl+U` to uppercase it, while "any other chord still runs". GPUI's keymap resolves one
keystroke (or one declared chord) to one action. A prefix that must survive between two keystrokes
could be declared as a two-stroke binding, but then:

- the prefix alone would be a binding, so every `Cmd/Ctrl+K` would be swallowed even when the reader
  wanted it for something else;
- the key would be unreachable to text surfaces that are not the editor;
- a binding that loses its continuation has no place to put the state.

## Decision

The chord lives in `on_key_down`, after every text surface has declined the key, as one bit of
window state: `pending_chord: bool`.

- `is_chord_prefix` matches `Cmd/Ctrl+K` with no Alt/Shift. It sets the bit, stops propagation and
  returns. It does nothing else and shows nothing.
- While the bit is set, the next keystroke is tested with `chord_case_transform`:
  - `Cmd/Ctrl+L` → lowercase; `Cmd/Ctrl+U` → uppercase; both with no Alt/Shift.
  - Escape clears the bit and is consumed.
  - Anything else clears the bit and **falls through** to its ordinary meaning. Typing a letter after
    an accidental prefix inserts the letter; it is not lost.
- The transform is one `apply_batch_as_transaction` over the selection, so one Undo restores the
  original case and the selection.
- No selection means no change: the chord acts on chosen text, never on the word under the caret.

## Consequences

- The chord is local to the focused window and cannot fire from a menu or a global shortcut.
- The prefix has no visible feedback. A hint would need a status-bar slot and a timer; the reader's
  requirement was that nothing is interrupted, and a silent prefix is the smallest interruption.
- Because the bit is checked before the editor's own handling but after the text surfaces, a
  `Cmd/Ctrl+K` typed into a find field stays a find-field keystroke.

## Alternatives considered

- **A keymap chord `cmd-k cmd-l`.** Cannot express "and otherwise do nothing, then let the key
  through"; also moves the decision out of the window that owns the selection.
- **Transform on `Cmd/Ctrl+K` alone with a popup menu.** Adds a menu for two operations and makes the
  prefix visible, which is more UI than the feature needs.
