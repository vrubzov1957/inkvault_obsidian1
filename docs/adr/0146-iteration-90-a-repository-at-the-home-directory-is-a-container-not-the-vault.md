# ADR-0146: Iteration 90 — a repository at the home directory is a container, not the vault's project

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0049

## Context

The reader reported that almost every vault on Windows answered "this vault is inside another Git
repository (`C:\Users\User`)" and one-click Git was therefore disabled everywhere. `C:\Users\User`
is the user's home directory.

Two defects composed into that one symptom.

1. **The probe's path could not be handed to Git.** `VaultRoot::open` canonicalizes the root, and on
   Windows `Path::canonicalize` returns a root-local-device ("verbatim") path, `\\?\C:\Users\User\…`.
   Git for Windows cannot use a verbatim path as a working directory or as the location of its
   configuration, so `git -C <verbatim>` did not name the vault. Git then discovered a repository
   from the **process** working directory, and a GUI app launched from Explorer or a Start-menu
   shortcut has the user's home folder as its working directory.
2. **The classification had no rule for a container.** Any ancestor counted as an inherited
   repository, so even a *correct* answer of `C:\Users\User` disabled the feature for every vault.

## Decision

**One spelling for external tools, one anchor for every call, and a home repository is not the
vault's project.**

- `platform::paths::external_tool_path` rewrites `\\?\C:\…` to `C:\…` and
  `\\?\UNC\server\share\…` to `\\server\share\…`, and returns `None` for anything else — a device
  path or a verbatim form without a plain spelling is passed through unchanged, because a wrong
  guess here would point a command at a different file. `comparable_path` applies the same
  conversion for comparisons.
- `git_command` anchors every call with `current_dir(root)` (which does accept a verbatim path)
  **and** `-C <plain spelling>`: the two spellings always name the same directory, so a call can
  never disagree with itself, and a failure to `chdir` cannot silently re-root repository discovery.
- `classify_repository` is the rule, as a pure function of three paths: `top == vault` is `Ready`;
  `top == home` is `NotRepository`; any other ancestor is `InheritedRepository`; a non-ancestor is an
  `Error`.

A repository whose worktree is the user's home folder is a container for everything the reader owns
— a dotfiles repository, or a stray `git init`. Every vault on the machine is "inside" it, and
inheriting it would let one-click commit touch files outside the vault while disabling the vault's
own history. Answering `NotRepository` is the safe outcome: the vault may initialize its own
repository, and a nested repository never writes into the home one.

## Consequences

- A vault under the home directory with a dotfiles repository at the home answers
  `NotRepository` and can initialize Git.
- A vault inside a real project still answers `InheritedRepository`, and one-click Git stays
  disabled there — that refusal is the point, not a bug.
- Pinned by `a_repository_at_the_home_directory_is_not_the_vault_repository`,
  `a_project_repository_above_the_vault_is_still_inherited` and
  `the_vault_own_repository_is_ready_and_a_foreign_root_is_an_error`.
