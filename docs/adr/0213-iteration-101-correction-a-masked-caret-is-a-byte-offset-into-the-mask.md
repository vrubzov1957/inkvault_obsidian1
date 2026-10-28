# ADR-0213: Iteration 101 correction — a masked caret is a byte offset into the mask

- Status: Accepted
- Date: 2026-10-28
- Scope: iteration 101 amendment

## Context

ADR-0208 split the wizard's field run around the caret and said the caret inside a masked line is a
character count, not a byte offset: `caret_byte_in_run` mapped the UTF-16 caret through `chars()`.

That is the right *measurement* and the wrong *unit*. The caller takes the answer as a byte offset
and slices the run the line paints:

```rust
SharedString::from(value[..caret].to_owned()),
SharedString::from(value[caret..].to_owned()),
```

The mask is one `•` per character, and `•` is three UTF-8 bytes. As soon as the password line held
one character and owned the caret, the split asked for `value[..1]` — inside the first glyph. The
process aborted before gpui could even paint the frame:

```text
thread 'main' panicked at crates/app/src/ui/window/landing.rs:1235:45:
end byte index 1 is not a char boundary; it is inside '•' (bytes 0..3 of string)
```

The typed name line never hit it because `utf8_offset_for_utf16_in_str` already returns a byte
offset into the text; only the two masked lines changed the unit.

## Decision

**The masked branch returns a byte offset into the masked run.** `MASKED_GLYPH` is now the one
constant for the glyph, used both to build the mask and to convert the character count:

```rust
line.as_str()[..caret_byte].chars().count() * MASKED_GLYPH.len()
```

**The split cannot slice through a glyph even if an offset is wrong.** `split_run` clamps the
offset to the run's end and then back to the nearest character boundary. A stale, mistyped or
mis-scaled caret moves the caret; it never aborts the frame.

Both rules are pinned twice: four unit tests in `landing.rs` cover the masked offset (Cyrillic and
an astral character), the typed offset, the boundary clamp and the empty placeholder; the iteration
101 caret guard in `scripts/source-audit.sh` checks the constant, the multiplication and the clamp,
and the guard probe has a mutation that restores the character count.

## Consequences

- A password line with any number of characters paints without panicking, and the caret sits after
  the bullets the reader has typed rather than at byte one.
- The mask and its offset are built from one constant. A future change of glyph cannot update one
  side only.
- The unit is stated in the function's contract: every caller gets a byte offset into the string it
  actually draws, masked or not.
- ADR-0208's decision about the caret's *shape* and its split around the run stands; only its
  sentence about the masked unit was wrong, and it now points here.
