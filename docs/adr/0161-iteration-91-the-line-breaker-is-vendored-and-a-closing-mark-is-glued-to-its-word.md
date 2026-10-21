# ADR-0161: Iteration 91 — the line breaker is vendored, and a closing mark is glued to its word

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0094 (the painted surface is the resolved surface), ADR-0118 (dependencies are
  judged on measured cost against the committed lock)

## Context

The reader, twice: closing quotes wrap onto the next row *detached from the word they close* — and
the same paragraph that wrapped correctly loses a quote to its own row after a few characters are
deleted earlier in the line.

The wrapping the editor shows is GPUI's. Rows paint either a `ShapedLine` shaped with `None` (no
wrap, taken only when the row already fits) or a `StyledText` on `.whitespace_normal()`, and the
latter resolves through `TextSystem::shape_text` → `LineLayoutCache::layout_wrapped_line` →
`LineWrapper::wrap_line`. There `is_word_char` splits the alphabet in two, and the non-word half
offers a break opportunity **before itself** unconditionally:

```rust
if c != ' ' && first_non_whitespace_ix.is_some() {
    last_candidate_ix = ix;   // break BEFORE this character
```

A closing mark — `»`, `”`, `)`, `…` — is a non-word character, so when it happens to be the
character that overflows the row, the wrapper breaks before it and the mark starts the next row
alone. Whether it does depends only on where the overflow lands, which is why the same paragraph
changes its mind when earlier text is deleted. No public GPUI API can change the break set:
`shape_text` builds its own fragments, `TextLayout::wrap_boundaries()` is a getter, and
`LineWrapper::wrap_line` is a fixed policy.

## Decision

**The crate is vendored, and exactly one condition changes.**

- `vendor/gpui/` carries GPUI 0.2.2 byte-identical except one condition in
  `src/text_system/line_wrapper.rs`: a non-word character that **follows a word character** is no
  longer a break candidate — `слово»`, `(word)` and `word.` wrap as one run. The CJK case is
  untouched, because there the preceding character is not a word character either, so
  `你好世界` still breaks between any two ideographs.
- `Cargo.toml` wires it with `[patch.crates-io] gpui = { path = "vendor/gpui" }` and
  `exclude = ["vendor/gpui"]` in `[workspace]`: a path dependency and not a member, so it stays out
  of `cargo fmt --all`, the workspace lints, `cargo test --workspace` and the source audit — all of
  which describe InkVault's own code.
- `vendor/README.md` records the provenance, the reasoning and the bump procedure, including the
  exit condition: if upstream ever fixes the break set properly, the directory and the patch section
  are deleted rather than carried forward.

## Consequences

- The defect is fixed at the only layer that owns it, for every surface that wraps text (editor
  rich rows, overlays, previews), not patched around in one painter.
- A version bump of GPUI is now a manual merge of one condition. That cost is accepted and
  documented rather than discovered; the audit guard *the vendored line breaker glues a closing mark
  to its word* fails if the condition is lost in a bump.
- The vendored tree is third-party code: it is excluded from the workspace gates on purpose, and its
  two pre-existing `float_literal_f32_fallback` warnings are upstream's, not ours.
