# ADR-0145: Iteration 90 — every Git launch is one program that hides the console

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0057

## Context

The reader reported an empty terminal window appearing for about a second at every launch on
Windows, immediately followed by the app's "initializing Git" callout. A release build of InkVault
is a **GUI-subsystem** process: it owns no console, and when it starts a console program without
`CREATE_NO_WINDOW` the system allocates one for the child, paints it and tears it down when the
child exits. That is the flash.

`git/command.rs` already had one constructor with the flag, and every long-lived Git operation used
it. Three launches did not:

- `probe_repo`'s `git --version`, which runs at workspace construction (`GitRequest::ProbeRepo`) and
  is therefore the **first process the app ever spawns** — the reported flash;
- `git_lfs_available`'s `git lfs version`, which fires on the first media commit;
- the repository probe's own repository call, which took the same environment but its own copy of it.

The pattern that produced the gap is the defect: the flag was applied *per call site*, so a new call
site is a new opportunity to forget it, and the one that forgot it was the one that runs first.

## Decision

**Git is started in exactly one place, and that place carries everything a Git launch needs.**

`git_program()` builds the command, applies `CREATE_NO_WINDOW` through
`platform::hide_console_window`, and sets the environment the app depends on (`GIT_TERMINAL_PROMPT`
off so a background operation can never block on a prompt, `GIT_LITERAL_PATHSPECS` on because the app
passes vault-relative paths, `LC_ALL=C` so the probe can recognise Git's own sentence). `git_command`
adds the repository anchor on top of it (ADR-0146).

`every_git_launch_goes_through_the_console_hiding_constructor` counts the literal
`Command::new("git")` in the module and fails if there is more than one, so the next call site
cannot quietly bypass the constructor; it also asserts that the constructor calls
`hide_console_window`.

## Consequences

- No console window appears at startup or at the first media commit.
- A second Git launch site is a build failure, not a review comment.
- The environment is one statement rather than three copies, so a variable added for one operation
  is present for all of them.
