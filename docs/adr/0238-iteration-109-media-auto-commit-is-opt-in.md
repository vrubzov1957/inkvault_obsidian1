# ADR-0238: Media joins automatic commits only when asked

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 109, item 4

## Context

Iteration 104 introduced automatic Git commits and, with them, `git_auto_commit_media: true`. The
reasoning was that a vault's pictures are as much part of a note as its text, and that a reader who
had turned automatic commits on had already said "record my work".

That default is wrong for the case the setting exists for. Media is committed through Git LFS, and a
single screenshot or PDF can be tens of megabytes. A reader who enabled automatic commits to get a
safety net for Markdown found that the first paste of a screen recording silently pushed a large LFS
object into every automatic commit — and, if a remote is configured, into their quota. The switch was
opt-out in name only: it was buried in Settings → Git and on unless found.

## Decision

`AppSettings::git_auto_commit_media` defaults to `false`.

- Notes, the vault file and other small text continue to be committed automatically.
- Media is still tracked by Git LFS; it simply waits for the reader's commit unless they turn the
  switch on.
- A settings file that already contains `true` keeps it: the change is a default, not a migration.
  A settings file that omits the field reads `false`, which is exactly what the missing field means.
- The settings copy now says "Off by default", and the audit pins the default so it cannot drift back
  silently.

## Consequences

- Enabling automatic commits no longer has a hidden bandwidth/disk cost.
- A reader who wants pictures in every automatic commit flips one switch; nothing else changes.
- The `gix`/LFS path and the commit cadence are untouched: this decision is only about which paths
  are included.

## Alternatives considered

- **Keep it on and warn once.** A warning is still a decision made after the large object has been
  staged; and the warning would fire on every vault for a choice most readers never want.
- **Default on for small media only.** The size threshold would have to be explained, and the result
  is a commit whose contents depend on a byte count rather than on the reader's intent.
