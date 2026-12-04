# ADR-0277: the tree-or-flat choice can belong to the vault, behind a setting

**Status:** accepted
**Date:** 2026-12-04
**Iteration:** 118 (item 8)

## Context

`AppSettings::sidebar_flat_files` remembers one Files view for the whole application. Switching
vaults therefore carries the last view across, which is correct for a reader who thinks of the view as
a workspace preference and wrong for one whose vaults have different shapes: a folder tree for a
project, a flat list for a notes dump.

The request was to investigate a per-vault memory and implement it only if it is cheap, with an
option. The window already restores the view from one boolean and `VaultSession` is already persisted
beside every vault, so the change is one optional field, one setting, and one read rule.

## Decision

**Add `VaultSession::sidebar_flat_files: Option<bool>` and
`AppSettings::remember_sidebar_view_per_vault: bool`, default off.** Both are additive serde fields,
so an older settings or session file keeps the old behaviour.

- Off: every read and write goes to `AppSettings::sidebar_flat_files`, exactly as iteration 117 did.
- On: `preferred_sidebar_flat_files()` reads the vault's `Some(value)`, falling back to the app-wide
  flag for a vault that has never recorded one. `remember_sidebar_file_view` writes the session and
  marks it dirty.
- Turning the setting on adopts the view currently on screen if the vault has no value; turning it off
  copies the current view back to the app-wide flag so the next vault does not reopen on a stale
  choice.

The construction path, the detour return from Git/trash and the settings adoption all use the same
`preferred_sidebar_flat_files` helper, so there is one read rule.

## Consequences

- Default behaviour is byte-identical to iteration 117; no migration and no new required field.
- A vault reopens in its own last view on every launch once it has recorded one.
- A vault with no stored choice behaves like the app-wide flag, which is also the fallback when the
  option is turned off.
- The Temporary-files workspace keeps its forced flat view; the option does not override it.
