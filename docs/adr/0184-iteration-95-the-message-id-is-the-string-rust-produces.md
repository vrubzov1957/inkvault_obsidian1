# ADR-0184: Iteration 95 — the message id is the string Rust produces, not the source text

- Status: Accepted
- Date: 2026-10-24
- Amends: [ADR-0180](0180-iteration-94-the-message-id-is-the-english-text.md)

## Context

ADR-0180 made the English text the message id, and `scripts/i18n_catalog.py` the audit over it. The
audit's inventory is a regular expression over the source:

```python
TR_LITERAL = re.compile(r'(?<![A-Za-z0-9_])(?:tr|tr_args)\(\s*"((?:[^"\\]|\\.)*)"')
```

Two ordinary Rust literals break this, and both break it **silently**:

- **A wrapped string.** `"… the flat list, \` + newline + `the Git changes list …"` is one string at
  runtime: Rust drops the newline and the next line's indentation. The pattern's `.` does not match a
  newline unless `re.S` is passed, so the pattern fails to match at the opening quote, skips forward
  and finds nothing. The id is not recorded *wrongly*; it is not recorded at all. Six such ids were in
  the source while `--coverage` reported 100 %.
- **An escaped quote.** `\"` matches the pattern (as `\\.`), and the captured group keeps the
  backslash. The recorded key is `say \"hi\"`; the string handed to `tr` at runtime is `say "hi"`. The
  catalog holds a key no call site can look up, the check reports no dead key because the key *is* in
  the source, coverage reports the id as translated, and the label reads English forever.

Both are the failure mode the guard exists to catch, hidden inside the guard. An assertion weaker than
the invariant its message names is vacuous, and a pattern narrower than the language it scans is the
same defect one level down.

The same defect reached the translator handoff: `scripts/i18n_task.py` scans with the same pattern, so
the payload it exported contained the encoded ids. A translator would have returned a complete
translation for keys nothing looks up — accepted, written to the catalog, and never displayed.

## Decision

**`message_ids()` records the string Rust produces: the pattern crosses newlines and the body is
decoded.**

- `TR_LITERAL` gains `re.S`.
- `rust_id(body)` applies the two escapes a message id can hold — the line continuation collapses to
  nothing (Rust drops the newline and the following indentation, and keeps whatever preceded the
  backslash), and `\"` becomes `"`. It is deliberately not a general Rust unescaper: a
  half-implemented one would be worse than a documented limit, and no id in this workspace uses
  `\n`, `\t` or `\u{…}`.
- `scripts/i18n_task.py::source_map` goes through the same function, so the exported payload and the
  catalog's inventory are the same set by construction rather than by coincidence. The audit's handoff
  guard compares the two, and it is what caught this.

Rejected alternatives:

- **Banning multi-line ids** (an audit rule that a `tr` literal must fit on one line). It would
  forbid a formatting choice the project makes everywhere else, and the six ids involved are long
  sentences whose wrapping is what keeps them readable.
- **Decoding only in the catalog and not in the handoff.** Two inventories that agree today and drift
  the moment either is edited; the handoff guard exists precisely to compare them.
- **A full Rust literal parser.** A dependency or a hundred lines of edge cases (`\x41`, `\u{1F600}`,
  raw strings, byte strings) to cover escapes no message id uses. The limit is documented in the
  function and asserted by the probe.

## Consequences

- `--coverage` went from 594 ids to 600 the moment the pattern was fixed, with no source change: the
  six were always there. That number is the measure of what the guard was missing.
- A new audit guard, *Iteration 95 the catalog extractor records the string Rust produces*, is a
  known-answer probe over a synthetic snippet: a wrapped literal, an escaped quote, a plain body, and
  a `findall` that must cross a newline. It was mutated both ways before it was accepted — with
  `rust_id` reduced to the identity the first assertion fails, and with the pattern back to
  non-DOTALL the last one fails — so it is not vacuous.
- A message id containing `\"` now round-trips, so a label may quote something. The one message that
  does (`Unknown profile '{id}'; running as Standard.`) uses single quotes because nesting a second
  pair reads worse, not because the double form is broken.
- ADR-0180's rule is unchanged: the id is still the English text. What changed is the reader of that
  text, and this record exists because a guard's precision is a decision, not an implementation detail.
