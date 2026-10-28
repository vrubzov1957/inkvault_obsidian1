# ADR-0205: An encrypted Move asks the tree, not the system picker

- Status: Accepted
- Date: 2026-10-27
- Scope: iteration 100

## Context

Move in a plain vault asks the operating system for a destination folder and resolves the answer
back to a `VaultRelativePath` by stripping the vault root from it. That works because a plain vault's
directories *are* the logical folders.

In a Cryptomator container they are not. A directory on disk is named by ciphertext, its depth is
flattened into the `d/` tree, and a long logical name is shortened into a `.c9s` file. A native path
chosen by the system picker therefore names something the user never sees, and translating it into a
logical path would be a guess. Iteration 99 refused Move in encrypted vaults for exactly that reason,
with a notice that the in-app picker did not exist yet.

## Decision

For `VaultStorageKind::CryptomatorV8`, `begin_move` opens `MovePickerState` over the *current tree
snapshot* instead of the system picker: the vault root plus every node whose kind is `Folder`,
sorted by logical path, indented by depth. The picker refuses the item's own folder, itself, and any
descendant (`path_is_within`), and confirming calls `finish_move_to_folder`.

`finish_move_to_folder` is the single commit point for both pickers: the native path is resolved to a
logical destination first and then handed to the same function, so a plain Move and an encrypted Move
share the validation, the already-there check and the storage call. The move itself goes through
`VaultStorage::rename_or_move`, never through `std::fs`.

## Consequences

Move works in an encrypted vault without ever naming a ciphertext directory, and the two pickers
cannot drift because only their *source of the destination* differs.

The picker lists folders from the snapshot the window already holds, so a folder created in another
client a moment ago appears after the next reconcile rather than immediately. That is the same
staleness the tree itself has, and it is visible rather than silently wrong.

Pinned by the audit guard *Iteration 100 the encrypted Move asks the tree and both pickers commit
through one function*.
