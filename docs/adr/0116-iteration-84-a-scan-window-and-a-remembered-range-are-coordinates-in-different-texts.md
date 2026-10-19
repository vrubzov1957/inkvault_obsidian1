# ADR-0116 — Iteration 84: a scan window and a remembered range are coordinates in different texts

**Status:** accepted

**Supersedes:** the coordinate handling inside `SpellcheckMemory::merge` as introduced in iteration
82 — specifically the rule "ranges entirely after the window move by the window's length change",
which was stated in one text's coordinates and evaluated in another's.

---

## Context

The reader:

> "каждый раз происходит когда пытаемся удалить текст из заметки"

Two crash reports, both `SIGABRT` on the main thread. The binary is built with `strip = "symbols"`,
so the addresses are unresolvable; running the installed binary from a terminal prints what the
`.app` discards:

```
thread 'main' panicked at gpui-0.2.2/src/platform/mac/text_system.rs:448:57:
end byte index 29 is not a char boundary; it is inside 'н' (bytes 28..30 of string)
fatal runtime error: failed to initiate panic, error 3, aborting
```

`text_system.rs:448` is GPUI's `layout_line`:

```rust
let text = &text[ix_converter.utf8_ix..][..run.len];
```

`TextRun::len` is a **byte** count. `advance_to_utf8_ix` floors the *start* to a character boundary,
so the end is the only thing that can be wrong — and it is our run length.

### The mechanism

`SpellcheckMemory` keeps `self.ranges`, which are coordinates in the text **before** the edit, and
computes `window` from `changed_window(&new_source)`, which is in coordinates of the text **after**
it. `merge` compared them directly:

```rust
} else if range.start.0 >= window.end {     // old-space range vs new-space window end
```

For a deletion `delta` is negative, so `window.end` is `delta` bytes *smaller* than the position it
corresponds to in the old text. Ranges whose old start lay in `[window.end, window.end - delta)` —
ranges the window had just re-scanned — therefore looked like "entirely after the window" and were
**shifted by `delta` instead of dropped**. Delete one ASCII byte in front of Cyrillic text and every
later range moves by −1; in a run of two-byte characters every odd offset is inside a character. The
next render hands GPUI a run ending at 29 inside `'н'`. That is the panic above, and it is why the
report says "every time".

The rarer "opening another note" crash is the same class with a different trigger: an answer for a
document whose text had moved, rebased through the same window.

## Decision

**D1 — the two spaces have distinct types.** `ScanWindow` is a struct, not a `Range<usize>`. It
cannot be built from a remembered range and a remembered range cannot be passed where a window is
expected; `ScanWindow::before(delta)` is the **only** way to reach the remembered text's coordinates,
and it is called once, at the top of `merge`. The class of mistake that produced the panic — comparing
a value from one space against a value from the other — is now a compile error at the call site
rather than an abort three frames later.

**D2 — the shift is guarded where it happens.** `delta` is arithmetic on byte offsets, so the one
place a wrong value can still produce something the text cannot express is the shift itself. A
shifted range is kept only if it is non-empty, within the new text, and lands on character
boundaries; otherwise it is dropped. A range that is not a substring of the text is not a misspelling
of anything.

**D3 — composition snaps, and takes the text rather than its length.**
`editor_block::push_composed_highlights` now receives `&str` instead of `len: usize`. A length cannot
be repaired; a `&str` can be snapped, and every boundary goes through `floor_char_boundary` /
`ceil_char_boundary`. The type of the argument is the compiler's share of this invariant.

**D4 — shaping asserts it in debug and enforces it in release.**
`editor_shaped_text_runs` floors and ceils every run boundary, then, under
`#[cfg(debug_assertions)]`, asserts that every boundary is a character boundary and that the runs
cover the row exactly. A regression therefore fails the test suite with a file and a line instead of
reaching GPUI, where the cost of being wrong is `abort()`, not a wrong colour.

**D5 — the three layers are all kept.** D1 fixes the origin, D3 the composition, D4 the last mile.
Any one of them alone would have prevented this crash; keeping all three is deliberate, because they
fail differently: D1 is a compile error, D3 is a silent correction, D4 is a loud one.

## Alternatives considered

* **Clamp in the shaping layer only.** Rejected as the sole fix: it hides the defect, and a range that
  is silently clamped underlines the wrong characters for as long as the note is open.
* **`BeforeEdit`/`AfterEdit` newtypes on every offset.** Considered and not taken. It would be
  stronger in principle, but `SourceOffset` is the app-wide type for text coordinates and a second
  one would ripple through the editor; the conversion is now a single explicit call whose result is
  the only thing compared, and the arithmetic hazard — the actual defect — is guarded where it
  happens. The typed window buys the compile-time catch at the point the bug occurred for a fraction
  of the churn.
* **Turn the incremental pass off.** Rejected: it removes a real optimisation to avoid fixing a bug
  in it, and the pass is what makes the checker usable on a long note.

## Consequences

* Deleting text no longer aborts the process, in any script.
* `merge` has one coordinate conversion instead of an implicit assumption.
* A decoration range that is not aligned in the current text can no longer reach GPUI: it is snapped
  at composition and asserted at shaping.
* The regression is covered by
  `spellcheck::a_range_the_window_rescanned_is_dropped_not_shifted`,
  `editor_block::a_decoration_that_splits_a_character_is_snapped_to_it`, and the shaping assertion.
