# ADR-0236: A background thread that touches AppKit owns an autorelease pool at the FFI boundary

- Status: Accepted
- Date: 2026-11-08
- Scope: iteration 108, from `docs/working/inkvault-iteration-108-worklog-leak-audit.md` §4
- Supersedes: nothing. It extends the `unsafe` allowance of ADR-0043 and ADR-0115 for
  `crates/app/src/platform/macos_spellcheck.rs` — the allowance is unchanged, because
  `objc2::rc::autoreleasepool` is a safe wrapper and adds no `unsafe` expression.

## Context

Since iteration 84 the macOS spell checker runs **in this process**: `NSSpellChecker::sharedSpellChecker`
plus `checkSpellingOfString…` and `guessesForWordRange…` through `objc2`. The pass runs on a plain
`std::thread` (`inkvault-spellcheck`), and a `std::thread` has no autorelease pool.

Every Objective-C object AppKit autoreleases in that pass — the `NSString` buffers behind
`UTF8String`, the `NSArray`s of languages and guesses, the XPC spell-server client and its semaphore —
waits for a pool that never drains, on a thread that lives as long as the application. Measured by the
reader after three days (`heap` on PID 1240):

| Count | Class |
|---:|---|
| 1 122 651 | `NSTaggedPointerStringCStringContainer` |
| 347 122 | `NSMutableArray` |
| 19 550 | `__NSXPCInterfaceProxy_NSXPCSpellServer` |
| 19 503 | `NSXPCSpellServerClientContext` |
| 4 162 | `@autoreleasepool content` |

A search of the workspace for `autoreleasepool` returned **zero** matches. The counters line up with
one spell-check pass every ~13 seconds over three days — that is, one leaked XPC client per pass.

## Decision

`macos_spellcheck::scan` runs its whole body inside `objc2::rc::autoreleasepool`, and the body moved
into a private `scan_in_pool`.

The pool goes **at the FFI boundary**, not in the worker loop:

* every AppKit call this thread will ever make goes through this module, so a pool here covers the
  calls added later without anyone remembering to add one;
* the worker also does pure-Rust work (the incremental window, the claimed-word filter, UTF-16 → source
  offset conversion) that has nothing to release, and a pool around the whole pass would hold every
  object of that work alive for no reason;
* the fallback JXA bridge spawns a process and touches no Objective-C object in this process, so it
  needs nothing.

`autoreleasepool` is a safe `objc2` wrapper (`for<'pool> F: AutoreleaseSafe + FnOnce(AutoreleasePool<'pool>) -> T`),
so this module's audited `unsafe` allowance is unchanged: the single `unsafe` expression remains the
`checkSpellingOfString…` call with its out-parameter.

## Consequences

* A pass releases what it allocated when the pass ends. The three counters above become "at most one
  pass's worth" instead of "one per pass since launch".
* The same rule now applies to any future AppKit use from a background thread in this module. The
  audit's other candidates (`NSWorkspace` in `platform/macos.rs`, the font catalog) were checked: the
  font catalog does not use AppKit, and `platform/macos.rs`'s remaining AppKit use is the JXA bridge,
  which is a separate process.
* A test that calls `scan` from a test thread is now inside a pool too, which is what the existing
  `the_shared_checker_flags_a_typo_and_accepts_a_word` test wants.

## Alternatives considered

* **Wrap `worker_loop`'s body in a pool.** Rejected: it also holds the Rust-only work, and it is the
  wrong layer — a future AppKit call from another module on the same thread would not be covered.
* **Create and drain a pool per AppKit call.** Rejected: the calls share objects (a language array is
  used by several checks), so per-call pools would release objects the pass is still reading.
* **Move spell checking to a thread with a run loop / an `NSThread`.** Rejected: a run loop is not a
  pool, and it would add an AppKit-owned thread to the process for one synchronous dictionary lookup.
