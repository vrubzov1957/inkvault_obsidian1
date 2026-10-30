# ADR-0224: Media is everything that is not a note or the vault file, and Git LFS is a setup check before a repository is offered

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 104, item 4, with the reader's follow-ups inside the same iteration
- Amends: ADR-0123 ("media in history goes through Git LFS") and iteration 85's
  `git_auto_commit_media` preference — the scope is now a complement and the default is on

## Context

Three facts met in this iteration:

1. **Media never reached LFS from a GUI launch.** `git` was resolved by absolute path, but the child's
   `PATH` was LaunchServices' `/usr/bin:/bin:/usr/sbin:/sbin`. `/usr/bin/git lfs version` therefore
   answered `git: 'lfs' is not a git command` while `git-lfs` was installed in `/opt/homebrew/bin` —
   so the app believed LFS was absent and refused every `.webp` and `.jpg` in a vault whose
   `.gitattributes` already routed pictures to the filter.
2. **The rule was an extension list**, so a `.zip`, a `.psd` or an extension nobody thought of
   travelled as an ordinary blob while `.png` did not. Two answers to the same question, decided by a
   list that could only ever be incomplete.
3. **Media was out of the timed auto-commit by default**, and the reader reported that pictures never
   got committed at all.

The reader's rule, in their words: only Markdown notes and the vault's own configuration are ordinary
Git objects; *everything else* is media, travels through Git LFS, and the auto-commit covers media by
default but always through LFS. Turning the setting off means the reader commits media manually — and
that commit also goes through LFS. The setup surface has to say what is missing, per platform, before
it offers to initialize a repository, and it must offer a deliberate "initialize without Git LFS"
path that warns that media will not be stored.

## Decision

**The rule is a complement, written as a managed `.gitattributes` block.** The block starts with
`* filter=lfs diff=lfs merge=lfs -text` and then exempts `*.md`, `.inkvault/vault.json`,
`.gitattributes` and `.gitignore` — in that order, because the **last matching pattern wins**. The
order *is* the rule, and a test pins it. `is_media_path` in `git/command.rs` is the same rule as a
predicate, so "is this worth configuring LFS for" and "is this routed to the filter" cannot disagree.
The block is rewritten as a whole by `managed_attributes`, so an older extension-list block becomes
the complement rule instead of accumulating a second contradictory line; the migration reads the
block's own end marker rather than looking ahead for any close marker, which is how a file carrying
both shapes keeps the reader's lines between them.

**The child process gets a `PATH` that can find Git's helpers.** `git_program` builds the child
`PATH` from the directory of the resolved `git` (plus Git for Windows' sibling `bin` trees), the
desktop-install directories the app already searches, and only then the inherited `PATH`. `git lfs`
and the `filter-process` Git starts for every LFS path are subcommands looked up through that
`PATH`, so resolving `git` alone was never enough.

**Media auto-commit defaults on, and it is still LFS-only.** `git_auto_commit_media` defaults to
`true`; a settings file written before the field existed reads the new default, and an explicit
`false` is stored and survives. The auto-commit configures `git lfs install --local` and the mapping
before it stages media, and when `git-lfs` is genuinely absent it commits the notes and leaves the
media in the working tree — a picture is never quietly stored as an ordinary blob, and the reader's
writing is never held hostage to a missing helper. The notice distinguishes all three outcomes
(committed, committed with media through LFS, committed with media skipped). Manually staging or
committing media goes through the same setup and refuses with a readable sentence when LFS is missing.

**The setup ladder is explicit, and it is testable.** `setup_prompt` answers, in order: install Git
(Git missing), install Git LFS (Git present, LFS absent, no repository yet), recommend initializing
(everything present). The file sidebar and the Settings → Files and links row both paint the answer.
In the LFS rung the sidebar callout names the platform's own install command and offers two controls:
**Get Git LFS**, and **Initialize without Git LFS** with the warning that such a repository keeps
notes but not media. After a without-LFS initialization the confirmation says the same thing again,
because "repository ready" on its own reads as "everything saved". InkVault never runs a global
`git lfs install`: it runs `git lfs install --local` in the vault's own repository, which is the
activation that makes this repository route media; installing the package itself is the reader's
manual step (`brew install git-lfs`, `winget install GitHub.GitLFS`, the distribution's package), and
the guidance says so.

## Consequences

- A vault with a repository but no `git-lfs` can still record notes and the vault file; media stays
  in the working tree and the reader is told which half stayed behind. Installing LFS and restarting
  makes the mapping effective; the answer is cached per process, exactly as the Git probe is.
- **`git lfs install` (global) is never required** for InkVault's repositories. The local install is
  automatic. This is the question the reader asked explicitly, and it is worth stating in the
  documentation rather than only in code.
- The managed block is written only when media is about to be staged or committed. A note-only
  commit does not rewrite `.gitattributes`.
- The compatibility cost: `git-lfs` is non-negotiable for media. A vault that must work without it
  keeps notes only. The setup surface names that trade-off before the click rather than after it.
