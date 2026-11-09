# ADR-0244: The sidebar knows `.gitignore` before it opens the menu, and the Git panel can hide media

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 109, items 5 and 8 (correction)

## Context

ADR-0239 offered both **Add to .gitignore** and **Remove from .gitignore** on every file, because the
answer to "is this path ignored?" was a Git process and the menu had to paint immediately. The result
was the reader's report: two rows, always one of them wrong, and no visible way to tell which state
the file was in. The rows were idempotent, which made the extra row harmless but not informative.

The Git changes panel had a related shape problem. It listed every changed path, including pictures,
archives and build output. ADR-0224 calls everything that is not a note media; the panel is used as a
writing queue, and a reader asked for a way to see the note-shaped half without hiding files from
`git status` itself.

## Decision

### `.gitignore` is a loaded snapshot, not a menu-time question

`GitRequest::IgnoredPaths` reads the repository's `.gitignore` on the existing Git worker and returns
the paths it names **explicitly**. `GitUiState::ignored_paths` holds that set as an `Arc<HashSet>`.
It is invisible: no row paints it, no tooltip repeats it. The context menu asks one predicate,
`tree_path_is_ignored`, and offers exactly one row:

- no rule names the path → **Add to .gitignore**;
- a rule names it → **Remove from .gitignore**.

The snapshot is requested when a repository becomes ready, when the changes panel is opened, and
after every successful ignore edit. A successful edit updates the set immediately as well, so a
second right-click agrees with the first before the reload arrives. A failed/absent file keeps the
last good snapshot rather than inventing state.

Only exact path rules are loaded. A line with `*`, `?`, `[`, `]` or a leading `!` is a pattern, not
the one row the menu is about, and removing it would be a different (and larger) decision than the
exact-line edit ADR-0239 describes. Folder rules (`notes/`) are loaded with the trailing slash
removed so the folder's own menu row answers Remove.

### The Git changes panel has a "Show media" switch

The switch is on by default. It is a display predicate, not a filter and not a Git option: when it is
off the panel keeps only `.md` and `.json` trailing change rows. The file tree and `git status` are
unaffected, so nothing is hidden from the repository; the reader is only choosing what the panel is
for.

## Consequences

- The context menu no longer lies about state, and one file has one `.gitignore` action.
- The state is one load per panel-open/edit, not one process per menu open.
- A hand-edited rule is picked up the next time the panel opens; there is no file watcher for
  `.gitignore` itself.
- A hand-written bare spelling (`draft.md`) is shown and removable as this path's rule. A broad rule
  (`media/`, `*.png`) is not shown as this path's Remove; adding the exact rule is still possible,
  and the panel will then offer to remove the exact line.
- Hiding media can leave the Commit button enabled for staged changes the list does not show. That is
  deliberate: the button commits the index, and the index has those files.

## Alternatives considered

- **Ask `git check-ignore` when the menu opens.** Correct for every pattern, but adds a process to a
  right-click and a frame of latency. The loaded exact-rule snapshot answers the menu's own edit.
- **Keep both rows and label the state.** Two rows with one disabled is still two rows of visual
  weight for one action, and the disabled one needs an explanation.
- **Persist the media switch in settings.** The request is a per-panel view preference; a schema field
  would make it a global policy. It starts on every session, which is the default the reader asked
  for.
