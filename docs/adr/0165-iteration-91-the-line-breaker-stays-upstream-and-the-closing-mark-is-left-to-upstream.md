# ADR-0165: Iteration 91 — the line breaker stays upstream, and the closing mark is left where upstream puts it

- Status: Accepted
- Date: 2026-10-21
- Supersedes: ADR-0161 ("the line breaker is vendored, and a closing mark is glued to its word"),
  whose decision clause read: "**The crate is vendored, and exactly one condition changes.** —
  `vendor/gpui/` carries GPUI 0.2.2 byte-identical except one condition in
  `src/text_system/line_wrapper.rs`: a non-word character that **follows a word character** is no
  longer a break candidate … `Cargo.toml` wires it with `[patch.crates-io] gpui = { path =
  "vendor/gpui" }`".

## Context

ADR-0161 was accepted and executed inside iteration 91: `vendor/gpui/` carried the patched crate and
`Cargo.toml` the `[patch.crates-io]` wiring. Reading the trade again with the reader changed the
answer. The defect ADR-0161 fixed is real but narrow — a closing mark that happens to be the
character which overflows a wrapped row starts the next row alone — and the price of fixing it at
the wrapper was a permanently vendored dependency: ~142 files carried in the repository, a manual
merge on every GPUI bump, and a second predicate in `crates/core/src/display_map/table.rs`
(`longest_unbreakable_token`) that would have to move in step with the patch or the tables'
min-content widths stop matching where the wrapper actually breaks.

The reader's verdict, in the same iteration: a detached quote on overflow is **acceptable upstream
behaviour**, and the vendoring is not worth the carrying cost — the caret-visibility defect repaired
in the same round (ADR-0163) was the one that mattered, and it is fixed entirely in InkVault's own
`reveal_active_caret`, with no dependency on the patched wrapper.

## Decision

**The line breaker stays upstream. The vendored copy and its wiring are removed.**

- `vendor/` is deleted, and `[patch.crates-io]` is removed from `Cargo.toml`; `gpui = "=0.2.2"`
  resolves to the registry crate again, with its `source` and `checksum` restored in `Cargo.lock`.
- The closing-mark behaviour is the upstream one and is accepted as such. The analysis that produced
  the patch — the exact `wrap_line` condition, why no public API reaches it, and the two options once
  considered — is preserved in the iteration-91 report (§7) and in ADR-0161, which remain as history.
- The audit guard *the vendored line breaker glues a closing mark to its word* is rewritten to the
  reversed rule: it now fails if the vendored tree or the patch section ever comes back unnoticed.

## Consequences

- A closing quote can still start a wrapped row on its own. This is GPUI's break policy for every
  non-word character, and the reader has accepted it deliberately rather than by oversight.
- No mirror maintenance: `longest_unbreakable_token` in `table.rs` stays accurate against the
  unpatched wrapper, and no second predicate has to track a fork.
- Reopening this decision means re-reading ADR-0161 and report §7 — the work of diagnosing the
  defect is done and recorded, so a future iteration that chooses to vendor starts from the analysis,
  not from zero. The bump procedure it described is gone with `vendor/README.md`.
