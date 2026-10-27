# ADR-0203: The passphrase prompt owns the clipboard, and the note behind it takes nothing

- Status: Accepted
- Date: 2026-10-27
- Scope: iteration 100

## Context

The unlock prompt and the logical Move picker are modal surfaces, but they are not separate
windows: they are children of the workspace element, painted last, and they track the workspace's
focus handle so that platform text input reaches the workspace entity.

gpui resolves a chord in two steps, and the order is fixed in `Window::dispatch_key_event`:

1. `dispatch_tree.dispatch_key` matches the keymap and dispatches the bound action on the focused
   node — for this window, the workspace entity;
2. only if no binding matched does the `KeyDown` reach the element handlers (`on_key_down`) and then
   the platform input handler.

So `Cmd+V` while the prompt is open never reaches `on_key_down` and is never text input: it is the
`Paste` action, dispatched on the workspace, and `WorkspaceWindow::on_paste` pasted into the note
behind the dialog. `Cmd+A` selected the whole note, `Cmd+C` copied the note, `Cmd+X` cut it, and
`Cmd+B` wrapped its selection in bold. Measured by reading the dispatch path in gpui 0.2.2 and by
the arms already present in `on_copy`/`on_paste` for every other field in the shell.

## Decision

One predicate answers for both dialogs — `WorkspaceWindow::encrypted_dialog_owns_keyboard()` — and
every action that would read or write the note asks it first:

- `Paste` and `PastePlainText` deliver the clipboard to the prompt through
  `paste_into_unlock_prompt`, because a password manager filling the field is required behaviour
  (handbook §11.2). With the Move picker open, which takes no text, they do nothing.
- `SelectAll` selects the password line through `select_all_in_unlock_prompt`.
- `Copy` and `Cut` are refused while either dialog is open. A password line is deliberately not
  copyable: the clipboard is outside everything the vault protects and InkVault cannot clear it
  afterwards. Refusing also removes the previous behaviour, which was to copy the note.
- `Undo`, `Redo` and every Markdown formatting command (`formatting_targets_editor`) are refused,
  because they rewrite the note behind a dialog the reader cannot see.
- The landing screen, which has no editor, answers the same chords for the create wizard: paste and
  select-all reach the active line, copy and cut are allowed for the vault name and refused for
  either password line.

## Consequences

A pasted passphrase lands in the prompt, which is what the wizard promises, and no chord silently
edits the document behind a modal surface. The rule is one predicate rather than seven independent
decisions, so a new action that touches the note has one place to ask.

The cost is that `Cmd+C` in the prompt is a no-op rather than a copy of the field. That is the
intended trade: a password on the system clipboard outlives the vault, and v1 has no clipboard
clearing.

Pinned by the audit guard *Iteration 100 a modal vault dialog owns the clipboard and the note behind
it takes nothing*, which asserts the routing per handler and the order of the branches, and by the
`SecretLine` tests that pin what the prompt does with a pasted line break, a select-all and a
selection.
