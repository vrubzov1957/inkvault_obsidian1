# ADR-0040: Host-owned spoken-text preparation, and one sentence-final authority

- Status: Accepted
- Date: 2026-09-23
- Supersedes: the `prepare_openai_tts_text` / `has_terminal_tts_punctuation` pass in
  `plugins/read-aloud`, which ADR-0019's provider boundary had left implicit

## Context

A field report: between the end of a paragraph and the heading that follows it, the synthesizer
produced **no pause at all**. The heading itself was rendered and spoken, but the paragraph break
had gone silent — "something erased it".

Investigating that one symptom exposed a larger problem: **the preparation of text for a TTS
provider was implemented twice, in two crates, with two different rule sets, and only one of them
ran for any given provider.**

### 1. Two authorities decided where a sentence ends

`inkvault-core::speech` projected the document into spoken text and terminated each unit:

```rust
// before
fn ensure_tts_terminal(mut text: String) -> String {
    let terminal = text
        .trim_end()
        .chars()
        .rev()
        .find(|ch| !matches!(ch, '"' | '\'' | '»' | '”' | '’' | ')' | ']' | '}'));
    if terminal.is_some_and(char::is_alphanumeric) {
        text.push('.');
    }
    text
}
```

The `read-aloud` WASM plugin then re-derived the same decision from **lines**, for one provider:

```rust
// before
fn prepare_openai_tts_text(text: &str) -> String { /* … */
    let paragraph_break = index + 1 < lines.len() && lines[index + 1].trim().is_empty();
    if explicit_break && !trimmed.is_empty() && !has_terminal_tts_punctuation(trimmed) {
        output.push('.');
    }
}
fn has_terminal_tts_punctuation(line: &str) -> bool {
    // … terminal set: '.' | '!' | '?' | '…' | ':' | ';'
}
```

The two disagreed on the *set* of marks that count as terminal (`…`, `:` and `;` terminated a line
in the plugin but not in the host), on *when* to add a mark (alphanumeric tail vs. not-already-
terminal), and on *coverage*: `openai_prepare` ran it, and the Gemini, Edge and system paths did not.
The same note therefore sounded different depending on which provider was selected. This is the same
defect class ADR-0039 recorded for scroll geometry — **a quantity two consumers need, computed twice
from two sources** — applied to text instead of pixels.

### 2. The host's terminator had two holes

**(a) It only fired on an alphanumeric tail.** `Para dash —`, `Para comma,`, `Para ellipsis…`,
`Para bullet *` and `Para paren)` all reached the provider with **no terminal mark whatsoever**. A
paragraph with no terminal mark is a paragraph the synthesizer runs straight into the next one, which
is the reported missing pause. The `…` case is worth separating: an ellipsis *is* a pause, so it is
kept; the dash, comma and bullet are not, and were silently un-terminated.

**(b) `find` skipped the closing quotes but not the whitespace in front of them.** For
`Para quote »` the reverse scan skipped `»`, then landed on the *space*, which is not alphanumeric —
so no mark was added there either. Any quoted or bracketed ending was affected whenever the source
put a space before the closer.

### 3. A unit only needed a mark if it happened to be last in its paragraph

`ensure_tts_terminal` ran per *slice*, but the invariant people actually depend on is per *unit*: a
provider chunk boundary may fall between any two units, so a chunk can end mid-clause. The guarantee
has to be "every unit ends with a mark", not "the paragraph does".

### 4. A paragraph that spoke nothing swallowed the paragraph break

`project_segments` advanced its paragraph counter only for blocks that produced characters:

```rust
let chars = normalize_spoken_chars(chars, source);
if chars.is_empty() {
    continue;               // paragraph counter unchanged
}
```

An image-only paragraph (or a line of nothing but decoration) therefore handed the *next* paragraph
the same index as the previous one — and `append_unit` joins equal paragraphs with a single space
instead of a blank line. The break, and with it the pause, disappeared.

### 5. Markdown the reading projection does not hide was spoken as symbols

The reading projection hides what the reading view renders: `**`, `~~`, backticks, a `# ` prefix, a
list bullet. It does **not** hide `__strong__` / `_em_` (there is no `_` delimiter in the
projection), `##Heading` (no space after the hashes, so the prefix is not recognised), an inline
`#tag`, or a thematic break / setext underline. A kitchen-sink probe of the spoken projection before
this change:

```
Heading one.\n\n##Heading no space.\n\nPlain bold and italic and __strong__ and _em_ and strike and code.\n\nquoted line.\n\nbullet one.\n\nnumbered A label and and WikiLink and #tag and hl. Terminal dash paragraph — Comma paragraph, Ellipsis paragraph… Colon paragraph. Semicolon paragraph.\n\n---
```

`##Heading`, `__strong__`, `_em_`, `#tag` and `---` all reached the synthesizer, which reads them as
symbols. This is the reported "#\* in the text".

## Decision

**One authority per layer, and the host owns what is said.**

1. **The host (`inkvault-core::speech`) owns *what is said*.** It is the only layer that knows the
   document structure — blocks, headings, list items, code fences, frontmatter — and the source
   ranges the highlight needs. It produces provider-ready spoken text, once, for every provider:
   paragraphs separated by a blank line, Markdown syntax gone, and a sentence-final mark at the end
   of every unit.

2. **The plugin owns *how it is said to this provider*.** Provider selection, escaping, headers,
   seeds, and the transport-level normalisation every provider needs: one line-ending convention, no
   trailing horizontal whitespace, no run of blank lines longer than one paragraph gap. It must not
   re-derive sentence or paragraph boundaries. `prepare_openai_tts_text` and
   `has_terminal_tts_punctuation` are deleted; `normalize_transport_text` replaces them and the
   contract is stated in its doc comment.

3. **`finalize_spoken_unit` is the single sentence-final authority.** It trims trailing whitespace,
   steps over the trailing run of closing quotes/brackets **and whitespace** (`spoken_significant_end`)
   to find the last significant character, then:
   - leaves the text alone if that character is already sentence-final (`.` `!` `?` `…` `。` `！` `？` `．`);
   - replaces it with `.` if it is a clause/decoration mark that would read as a stray symbol with a
     full stop merely appended (`is_spoken_droppable_tail`: `,` `;` `:` `—` `–` `-` `~` `*` `_` `•` `·`
     `/` `\` `|` `+` `=` `^` `#` `@`);
   - appends `.` otherwise.
   An ellipsis is treated as sentence-final and preserved: the requirement is the pause, not the
   character, and rewriting `I wonder…` to `I wonder.` would change what the author wrote.

4. **Every unit is finalized, not only the last of a paragraph.** A chunk boundary can fall between
   any two units, so the invariant is per unit. `spoken_slice_would_grow` tells the emitter when
   finalization will add a character, which is what keeps a slice at the `policy.max` budget inside
   `MAX_SPEECH_SEGMENT_CHARS` even when it ends in a closer rather than a letter.

5. **`strip_spoken_markdown` drops the syntax the projection shows literally.** It is deliberately
   narrower than CommonMark: speech only has to decide whether a character would be *read aloud as a
   symbol*, so a run with text on both sides is left alone.
   - a run of `-` `=` `*` `_` `~` of length ≥ 3 that is its own token → dropped (thematic break,
     setext underline);
   - `#` at the start of a token → dropped (`##Heading`, `#tag`), while `C#` and `F#` keep the hash;
   - `*` / `_` runs bounded by whitespace on the outside and text on the inside → dropped (emphasis
     delimiters), while `snake_case`, `SCREAMING_SNAKE` and `2*3` keep their punctuation.
   A unit that finalizes to the empty string is not emitted at all.

6. **A block that speaks nothing still advances the paragraph boundary.** The counter advances for
   every block that was not excluded, so the paragraph break survives an image-only paragraph.

## Consequences

- The same document now produces the same spoken text for every provider, and the only provider-
  specific text handling left is escaping and line endings. The Gemini, Edge and system paths gain the
  sentence-final guarantee they never had.
- The plugin's `local_openai_prepare_keeps_one_bounded_budget_for_both_engines` test asserted the
  plugin's invented punctuation (`Первая строка.`); it now asserts the text passes through with only
  the trailing hard-break whitespace trimmed.
- The read-aloud plugin's `dist/read-aloud.wasm` is a **gitignored build output**
  (`plugins/read-aloud/.gitignore` ignores `/dist/`), so the source change needs
  `just --justfile plugins/read-aloud/Justfile build` on the machine that runs the app. Nothing about
  the artifact is committed, and `just check` does not build plugins.
- `SpeechSegment.text` now always ends with a sentence-final mark, and every `\n\n`-separated
  paragraph inside it does too. This is a stronger contract than before and is what the plugin's
  normaliser relies on.
- The projection itself is **not** changed. Adding `_`/`__` emphasis to `project_inline` would fix the
  reading view too, but `project_delimited` requires a matching pair, so `snake_case_name` would
  render as `snakecasename` without CommonMark flanking rules. That is a rendering change with its own
  risk and its own golden fixtures, so it stays out of scope and is recorded as a known limitation.
- The Iteration-45 guard `Iteration 45 speech cleanup is provider-neutral and terminates spoken
  units` pinned `fn ensure_tts_terminal` by name, which is exactly the function this ADR replaces. It
  is **restated** to pin `fn finalize_spoken_unit`: the invariant it exists for is unchanged (a spoken
  unit ends with a sentence-final mark) and it now covers the widened, per-unit form. The frozen
  Iteration-45 ADR is not edited; this note is where the divergence is recorded.
- The `…` decision means a paragraph may end without a full stop. It still ends with a mark a
  synthesizer pauses at, which is the invariant the field report was about.
- No new dependencies, no WIT ABI change, no persisted-state change, no document-format change.

## Verification

- `crates/core/src/speech.rs` gains five tests:
  `every_paragraph_ends_with_a_pause_even_when_it_does_not_end_in_a_word`,
  `every_provider_segment_ends_with_a_pause_so_a_chunk_boundary_never_cuts_a_clause`,
  `spoken_text_never_carries_markdown_syntax_a_synthesizer_would_pronounce`,
  `markdown_syntax_inside_a_word_is_left_alone` and
  `a_block_with_nothing_to_say_still_separates_its_neighbours`.
- `plugins/read-aloud/src/lib.rs` replaces its boundary test with
  `transport_normalisation_never_invents_punctuation`.
- `scripts/source-audit.sh` gains seven guards: the single finalizer, the non-word paragraph ending,
  the markdown stripper, the silent-block paragraph advance, the plugin's transport-only contract, the
  regression tests, and the ADR/handbook/report bundle.
- Manual: read a note whose paragraphs end in a dash, a comma, a quoted phrase and a heading with no
  trailing punctuation, and confirm every paragraph break is audible; read a note containing
  `__bold__`, `_italic_`, `##Heading`, `#tag` and a `---` rule and confirm no symbol is pronounced.
