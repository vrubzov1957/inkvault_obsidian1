# ADR-0166: Iteration 92 — Git is resolved once, and its absence is a sidebar state

- Status: Accepted
- Date: 2026-10-22

## Context

The app shells out to Git, but a reader without Git used to see the consequence only as a failed
command. That made an external program look like a hidden system requirement. Two ordinary installs
have no Git on the launch `PATH`: a fresh Windows install, and every macOS GUI launch (LaunchServices
starts applications with `/usr/bin:/bin:/usr/sbin:/sbin`, while Homebrew lives in
`/opt/homebrew/bin`).

The reader asked for three things: the app must still start, every Git surface must say what is
missing and what to install, and the notice must be calm enough to live in the sidebar rather than
as a warning banner over the note.

## Decision

**The executable is resolved once per process, and "no Git" is a first-class repository state.**

- `git_binary()` asks `INKVAULT_GIT`, then the bare `git` name, then the platform install locations
  (`Program Files`/`Program Files (x86)`, `%LOCALAPPDATA%\Programs\Git`, Scoop, Chocolatey;
  `/opt/homebrew/bin`, `/usr/local/bin`, `/opt/local/bin`, `/usr/bin`). The first candidate that
  answers `git --version` with a line beginning `git version` is adopted; everything is cached.
- A missing answer becomes `GitBinary::Missing { searched }`, not an error and not a second launch
  attempt. `probe_repo` returns `GitRepoState::Missing` before any command is spawned.
- The one reader-facing sentence is `git_missing_guidance()`: Git is needed for history, diffs and
  commits; install it, then restart InkVault. The download URL is the platform-specific
  `git_download_url()`.
- The notice lives in the file sidebar, in the same slot and colours as the other repository
  callouts (`render_git_sidebar_callout`). It has `Download Git` and `Hide`; `Hide` is session-scoped.
  The editor column no longer gets a top-of-note alert: it clipped its own actions at narrow widths
  and competed with the document for width.

## Consequences

- A session without Git starts, opens, edits and saves. Git-specific controls explain themselves;
  no console window opens and no `.git` is created implicitly.
- A Git that exists outside the GUI `PATH` is still found, so the fix does not depend on a reader
  editing environment variables.
- Installing Git while the app runs requires a restart because the executable answer is cached for
  the process. That is why the guidance says restart rather than offering a Retry that would usually
  be a no-op.
- The runtime no-Git state was exercised with a temporary local resolver bypass: Windows restores
  `ProgramFiles` for every child process, so an environment-only launch on this host cannot hide the
  installed Git. The bypass was removed before the gate run; the shipped resolver was separately
  verified to find `C:\Program Files\Git\cmd\git.exe` with a stripped `PATH`.
