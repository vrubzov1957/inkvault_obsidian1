# ADR-0051: Iteration 54 correction — the tab-lock row names the state in both halves

- Status: Accepted
- Date: 2026-10-02
- Supersedes: the **illustrative code line** in **ADR-0045 §3**, quoted: *"`checked_row("context-tab-lock",
  if locked { "Locked" } else { "Lock" }, locked)`."* Only that sample is superseded; the rule the same
  section states in prose — *"Both halves change, not just the one the report named — "Lock" next to a
  tick is the same contradiction as "Unlock" next to a tick"* — is what this record **implements**, and it
  stands. Nothing else from ADR-0045 is touched. This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only `35.38`
  amendment section.

## Context

This is not one of the four find/replace reports. It was found by the iteration-54 gate: the source audit
came back `FAIL=1` on a guard that had been failing on the **clean tree**, and the guard turned out to be
**self-contradictory** rather than vacuous.

The guard is `scripts/source-audit.sh`, *"Iteration 52 tab lock menu names the state the tab is in"*. It
slices the `checked_row(` call that owns `"context-tab-lock"`, strips comment lines, and then asserts:

```python
assert "if locked { \"Locked\" } else { \"Lock\" }" in code, code
assert "\"Unlock\"" not in code, "the action label must be gone"
assert "\"Lock\"" not in code, "the action label must be gone"
```

The first assertion requires the literal `else { "Lock" }` to be **present**; the third requires the
literal `"Lock"` to be **absent**. No code can satisfy both. The committed baseline is exactly that code:
`HEAD:crates/app/src/ui/window.rs` contains `if locked { "Locked" } else { "Lock" }`, so the guard fails
there too — the iteration-53 report records `PASS=722 FAIL=0`, which the committed tree cannot produce,
so this guard was added or edited after that run and never executed against the tree it pins.

## The defect

ADR-0045 §3 states the rule in prose and then shows a line of code, and the two disagree.

- **The prose is the rule.** *"Both halves change, not just the one the report named"* — the report named
  the locked half, so the unlocked half changes as well. *"`"Lock"` next to a tick is the same
  contradiction as `"Unlock"` next to a tick"* — the word `Lock` is named as a contradiction, i.e. as an
  action label. Under that rule the unlocked state is `"Unlocked"`.
- **The sample changes one half.** `if locked { "Locked" } else { "Lock" }` leaves the unlocked label as
  the action word the prose just rejected.

`window.rs` was written from the sample, so the application has contradicted its own record since
iteration 52 — and the guard, written from the prose, has said so since it was written. The one-word
disagreement is between the record's prose and its illustration, not between two defensible designs: a
checkmark row that renders the truth must not label one of its halves with the command that would change
it.

## Decision

1. **The prose is normative and the sample was a typo.** `window.rs` now reads
   `if locked { "Locked" } else { "Unlocked" }`. Both halves of the pair are state names, which is what
   ADR-0045 §3 and the ADR-0043 rule it cites require.
2. **The guard asserts the corrected expression.** Its first assertion moves to the new literal, and the
   two *"the action label must be gone"* assertions are kept verbatim — they are the regression catchers
   and they were right all along.
3. **A guard that fails on the clean tree is a defect in the guard or in the code, never a pass.** It is
   reported as such rather than being counted as a probe failure, which is the same rule the mutation
   harness already applies (`BROKEN` is not `VACUOUS`).

## Consequences

- **Nothing else pinned the label.** No test, no other guard and no documentation names `"Lock"`,
  `"Locked"` or `"Unlocked"` for this row; the string existed in exactly one place in `crates/`, so the
  correction has no downstream surface.
- **The row is user-visible text**, and no GUI run is possible in this environment, so the corrected pair
  is verified by source and by the guard only. It is listed under *Known limitations* in the iteration-54
  report.
- **The audit is now honest about this guard.** Before this record the guard could not pass; after it,
  the guard's failure mode is the regression it was written for.
