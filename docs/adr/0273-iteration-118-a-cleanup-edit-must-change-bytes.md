# ADR-0273: a cleanup edit must change bytes, and one thematic break spelling survives

**Status:** accepted
**Date:** 2026-12-04
**Iteration:** 118 (items 2 and 4)

## Context

The reader previewed a cleanup of a file whose lines already ended with CommonMark's two-space hard
break. The preview highlighted two trailing-space runs as changes, and Apply answered “Plugin
transform produced no source change”. The cleanup's trailing-whitespace rule had emitted `"  " -> "  "`
for each run: a structurally valid edit whose replacement is the bytes it replaces.
`apply_batch_as_transaction` correctly refuses to call a source rebuild a change, so the preview and
Apply disagreed.

Separately, the renderer now draws any run of three or more `-`/`*`/`_` as a thematic break, so the
cleanup should not leave `----`, `***` and `---` as three spellings of one line.

## Decision

**Drop no-op edits in `canonicalize_edits`, and canonicalise every `Event::Rule` marker run to `---`.**
`canonicalize_edits` takes the source, so the no-op test is exact: `source[range] == replacement` is
not an edit. It runs before `coalesce_edit_batches`, so a no-op can never be copied into a transport
batch. The rule's `Event::Rule` arm rewrites only the marker run, preserving indentation, a blockquote
prefix and any trailing whitespace that other rules own; the cleanup's own output is therefore
idempotent, and a document whose only candidates were already canonical produces zero edits.

Both cleanup modes unify the spelling, because both already normalise list markers and indentation.

## Consequences

- The preview and Apply agree: no changed rows means no plan, and a plan never rebuilds the source
  unchanged.
- `----`, `***`, `___` and `- - -` become `---`; a `---` break stays byte-identical.
- The existing “thematic breaks are left byte-identical” test was replaced by the unification test,
  and a new test pins the already-clean hard break as zero edits.
