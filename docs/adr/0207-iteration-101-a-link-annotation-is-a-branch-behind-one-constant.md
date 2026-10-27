# ADR-0207: A link annotation is a branch behind one constant, and its appendix rule is generated text

- Status: Accepted
- Date: 2026-10-28
- Scope: iteration 101

## Context

The Markdown-cleanup plugin rewrote every public inline link into a numbered marker and collected the
destinations into a `Links:` appendix at the end of the note. The reader asked for two changes: the
generated block has to be separated from their own prose by a `---` rule, and the rewrite itself has
to stop for now — the code stays, but links are to remain where the author wrote them, and the
feature may come back later.

Deleting the rewrite was not an option: it is a rule the plugin has tests for, and a future iteration
may want it back. Leaving it half-off was worse: the appendix writer, the inline rewrite and the
`[ref]:`-definition deletion are one feature. Deleting a definition while the reference-style link
that points at it is still a reference leaves a document that renders as literal text — a document
broken by a disabled feature.

## Decision

The rewrite is one branch, switched by one constant:

```rust
pub const LINK_ANNOTATIONS_ENABLED: bool = false;
```

`cleanup(source, mode)` — the production entry point — calls `cleanup_with(source, mode,
LINK_ANNOTATIONS_ENABLED)`. The switch is a **parameter**, not a field read where the rules live, so
the branch it disables is still a branch the tests can reach: the tests call `cleanup_with(source,
mode, true)` through an `annotated()` helper, and two runs on one source differ in nothing else.

Everything that exists only to serve the rewrite sits inside the same branch: the inline rewrite
itself, and `collect_reference_definition_deletions`. The local-link rule (`is_local_or_non_routable_url`)
is a different rule and stays on — it keeps an operational address next to the sentence that names
it, and it is not an annotation.

The appendix is written by one function, `links_appendix`, which emits `---`, a blank line, the
`Links:` heading and one hard-broken line per destination. The rule is `APPENDIX_RULE`, the plugin's
own output, and it is never run back through the cleanup.

The plugin's `CleanupWarning` message is chosen by the same switch, so a run that no longer rewrites
public links does not tell the host to review a diff for a rewrite it did not make.

## Consequences

With the switch off, a public link keeps its destination, no appendix is appended, and a `[ref]:`
definition survives because the link that points at it is still a reference. The plugin is a
whitespace, list-marker, base64 and local-link cleanup.

Turning it back on is one constant and one set of test assertions to delete on purpose: the
`off` assertions in `the_disabled_annotation_branch_still_rewrites_and_lists_links` and
`a_reference_style_link_keeps_its_definition_while_the_branch_is_off` are what the next iteration
has to remove deliberately rather than discover by accident.

The appendix's `---` rule therefore does not appear in any note today; it appears the moment the
branch is re-enabled, and it is pinned by the tests that drive the branch directly.

Pinned by the audit guard *Iteration 101 the link annotation branch is off behind one constant and
its appendix rule is generated*.
