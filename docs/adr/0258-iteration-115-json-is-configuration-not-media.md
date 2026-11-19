# ADR-0258: JSON is configuration, not media

**Status:** accepted
**Date:** 2026-11-19
**Iteration:** 115

## Context

The timed auto-commit was described as "notes and the vault's own configuration". `AutoCommitScope::NotesAndConfig`
implemented that literally: `is_note_path` accepted `.md`, `auto_commit_keeps` named
`.inkvault/vault.json` explicitly, and `is_media_path` treated every other path as media. The managed
`.gitattributes` block routed everything except `*.md`, `vault.json`, `.gitattributes` and
`.gitignore` through Git LFS.

The result was the reported "only one JSON is committed". A vault imported from Obsidian keeps its
settings in `.obsidian/*.json`; a helper keeps its configuration in a `.json` file; a theme is JSON.
Under the default scope none of them reached history, and with Git LFS absent the media branch skipped
them as well. Meanwhile the Source Control panel already classifies `.json` with the notes
(`is_note_or_json`), so the panel and the timer disagreed about what the same file was.

## Decision

A `.json` path is **configuration**, in the same class as `.inkvault/vault.json`:

- `auto_commit_keeps` returns `true` for it under `AutoCommitScope::NotesAndConfig`;
- `is_media_path` returns `false` for it, so it never needs Git LFS;
- the managed `.gitattributes` block exempts `*.json` immediately after `*.md`.

Everything that is not a note, not JSON and not a repository control file remains media and follows
the reader's `git_auto_commit_media` choice, through LFS. OS junk is still never committed.

## Alternatives

- **Only `.inkvault/vault.json`**: rejected; that is the behaviour the reader reported as broken.
- **Only `.inkvault/**/*.json`**: rejected; the imported `.obsidian/*.json` is the same kind of
  configuration and the panel already treats it as note-shaped.
- **A configurable JSON allow-list**: rejected; a list that can only be incomplete is what iteration
  104 removed for media, and it would leave the next JSON file uncommitted for a year.

## Consequences

- Easier: a cloned vault carries the configuration that makes it behave the same; JSON no longer
  depends on `git-lfs` being installed.
- Harder or more costly: a `.json` that really is large binary-ish data (a big exported dataset) now
  goes into ordinary Git objects by default. The reader can still keep it out with `.gitignore`; the
  rule is stated, not silent.
- Must be maintained: `is_json_path` is the one predicate for all three rules, and the command tests
  cover a JSON change under the default scope and a picture remaining uncommitted beside it.
