# ADR-0174: Iteration 93 — a vault that gains a repository starts with an hourly auto-commit, and the temporary workspace asks for nothing

- Status: Accepted
- Date: 2026-10-22
- Keeps: the session default (`auto_commit_minutes: 0`, off) for a vault that already had a
  repository when it was opened.

## Context

Two related gaps around Git on a vault that did not have it:

1. A reader who pressed **Initialize Git** got a repository and no commits, because the auto-commit
   timer ships off. The promise of the button is history, and history that only starts when someone
   remembers to press Commit is not what the reader expects. Switching the timer on for *every* vault
   would instead change the behaviour of a vault that arrived with a repository the reader already
   manages themselves.
2. The temporary system workspace (`Temporary-files`) was offered the same treatment as a real vault:
   the file list asked to initialize a repository, and its rows followed the two-line preference. It
   is a staging area for files that live elsewhere — versioning it records a copy operation, not a
   thought.

## Decision

**An init sets the hourly timer on; the temporary workspace is never versioned by default and never asked.**

- The Git probe records *why* it ran (`RepoProbeOrigin`), so `GitResult::RepoState` knows whether the
  repository became ready because of our own `InitRepo` or because of the startup probe. Only the
  init origin sets `auto_commit_minutes = 60` when it was off, and it persists the setting.
- The temporary workspace is excluded from both halves: its sidebar never offers initialization, and
  its Git state is never rewritten. A reader who *does* want a repository there has the Settings →
  Files and links row, which goes through the same `GitRequest::InitRepo` path so there is exactly one
  writer of the Git state and of the interval.
- When Git itself is absent, that row says so and names the download page rather than offering an
  action that cannot work.
- The temporary workspace's file list is one-line, decided in the resolver next to the existing rule
  that it has no profile, so a surface cannot paint a two-line row for it by reading a preference the
  workspace does not have.

## Consequences

- A reader who initializes a vault gets hourly commits without another step, and can change the
  interval immediately after. A vault that already had a repository keeps whatever the reader had
  configured — the app does not second-guess an existing arrangement.
- The temporary workspace keeps its character: files pass through it, history lives where the notes
  live. Its Git row in Settings is the deliberate escape hatch, so the rule is a default and not a
  wall.
- Pinned by the resolver test for one-line rows and by the interval rule test for the init path.
