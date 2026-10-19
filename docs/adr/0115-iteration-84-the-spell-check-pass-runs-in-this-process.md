# ADR-0115 — Iteration 84: the spell-check pass runs in this process

**Status:** accepted

**Supersedes:** the `osascript -l JavaScript` spell-check bridge introduced in iteration 81
(`platform::macos::spellcheck_scan` spawning a JXA script over a temporary file). The bridge survives
as the fallback, not as the default.

It also replaces one sentence of ADR-0043, quoted so the replaced rule is not lost:

> "The workspace has a second audited `unsafe_code` exception, and the guard names both files."

That is now a **third** audited exception, and the guard names three files. ADR-0043's policy — one
inner attribute on one module, the allowance bounded to the FFI boundary, and the guard pinning it by
path — is unchanged; only the count and the path list are superseded.

---

## Context

The reader, twice:

> "спелл-чекер не стал быстрее работать чем было (до 80й итерации примерно)"

Iteration 82 made the *scan* incremental — only the changed window is re-checked and the ranges
outside it are rebased. The reader felt nothing. The reason is measurable: on this machine

```
/usr/bin/osascript -l JavaScript -e 'ObjC.import("AppKit"); …'   →  331 ms
```

before a single word is examined. Every pass paid that. The incremental scan was optimising a part of
the pass that was never the cost.

The bridge existed for one reason: reaching `NSSpellChecker` without writing `unsafe`. Iterations 38
and 50 had already established that this workspace does write small, audited `unsafe` blocks where
the platform API demands it (ADR-0043), and the AppKit bindings were already a dependency for the
pasteboard reader.

## Decision

**D1 — the pass is a call, not a process.** `crates/app/src/platform/macos_spellcheck.rs` drives
`NSSpellChecker::sharedSpellChecker()` in-process through the `objc2-app-kit` bindings. A pass now
costs a dictionary lookup; the measured 331 ms floor is gone, and the three unit tests — including
one that drives the real AppKit checker — complete in 0.15 s together.

**D2 — the algorithm is the bridge's, unchanged, because it encodes a hard-won fact.** AppKit's
whole-document language identification settles on one dominant language and flags every word of the
other script, so it is turned off; the text is partitioned into runs of one Unicode script; each run
is checked against every installed dictionary for that script; a token counts as misspelled only
where **every** dictionary for the run agrees. The reader's notes are mixed Russian and English, and
this intersection rule is the difference between "works" and "underlines half the note".

**D3 — ranges stay UTF-16 code units.** That is `NSSpellChecker`'s own unit and what
`SpellcheckScan` already documents; the worker converts to source offsets. A byte range here would be
a second, wrong conversion in a place that has no way to detect it.

**D4 — this is the workspace's third `unsafe` exception, and it is one expression.** The checker's
scan entry point takes an out-parameter for the word count; passing null is what the bridge did too.
No pointer outlives the statement. `scripts/source-audit.sh` pins the exception by path and asserts
that the file contains exactly one `unsafe {` and none of `transmute`, `mem::forget`, `as *mut`,
`as *const`, `from_raw_parts` — so widening it fails the audit rather than passing review.

**D5 — the bridge stays, and is the fallback only.** A system whose shared checker answers with no
installed languages, or whose bindings lack the symbol, still gets a correct (slow) answer. The
in-process path is tried first and a refusal is logged at `warn` before falling back, so a silent
regression to the slow path is visible in the log instead of being felt as "still slow".

## Alternatives considered

* **Keep the bridge and cache harder.** Rejected: the cache cannot remove a fixed cost paid once per
  pass, and iteration 82's incremental scan already removed the variable part.
* **`NSTextCheckingClient` / `UITextChecker`.** Wrong platform, or wrong lifetime (it is a text-view
  client, not a scanner).
* **A Rust spell-check crate (`hunspell` bindings, `zspell`).** Rejected: it would ignore the user's
  installed dictionaries and their preferred-language list, which is the whole reason to ask the
  system.
* **A long-lived helper process speaking a pipe protocol.** Rejected: it reintroduces a process, a
  protocol, a crash surface and a lifetime to manage, to avoid one audited `unsafe` call.

## Consequences

* A pass is now cheap enough that the debounce, not the launch, is the visible latency.
* The workspace has a third `unsafe` module; the audit guard and ADR-0043's policy are updated
  together, not separately.
* `objc2-app-kit` gains the `NSSpellChecker` feature (and its `objc2-foundation` prerequisites
  `NSArray`/`NSRange` are now named directly rather than inherited by feature unification).
