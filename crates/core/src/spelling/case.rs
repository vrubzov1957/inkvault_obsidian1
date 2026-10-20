//! Case-only corrections: the sentence-initial capital (iteration 73, item 1).
//!
//! This rule is deliberately *not* part of the edit-distance machinery. The candidate generator works
//! on a lowercased token and only offers forms the dictionary accepts, so it can never produce a bare
//! capital — a case change is not an edit. The rule is therefore a separate, tiny pass that runs
//! *before* the typo path and applies to words the dictionary accepts just as much as to unknown
//! ones.
//!
//! It is a pure function of the token and the text before it, so it is unit-testable without a
//! dictionary, a window or a vault.
//!
//! **No word list lives here.** Proper-noun and brand capitalisation (`simplenote` → `Simplenote`) is
//! deliberately not implemented as a table in Rust source: a list baked into the binary is a list that
//! cannot be corrected by the reader, and the repository's own rule is that the engine holds no data a
//! user could reasonably want to change. That behaviour belongs to a data source — the platform spell
//! checker, which already knows proper nouns, or a user-editable list beside
//! `spelling-user-dictionary.json` — and is recorded as deferred in the iteration worklog.

use super::candidates::capitalize;
use super::policy::ORDERED_MARKER_MAX_DIGITS;

/// Whether a line prefix that ends where a word begins puts that word at the start of a block.
///
/// Three shapes open a block (iteration 79, item 1): nothing at all (the line has no text before the
/// word), a list marker (`*`, `-`, `+`, `1.`, `1)` and their indented forms), and — through
/// [`starts_sentence`] — a line whose text *ends* a sentence.
///
/// A marker is recognised only when it is the **whole** prefix, so `* item ` asked about the word
/// `item`'s successor is not a block start: the prefix would then be `* item`, whose marker is
/// followed by content.
#[must_use]
pub fn line_prefix_opens_block(line_prefix: &str) -> bool {
    let trimmed = line_prefix.trim();
    if trimmed.is_empty() {
        return true;
    }
    let mut chars = trimmed.chars();
    match chars.next() {
        Some('*' | '-' | '+' | '•') => chars.next().is_none(),
        Some(first) if first.is_ascii_digit() => {
            // `1.` and `1)` — at most `ORDERED_MARKER_MAX_DIGITS` digits, then one terminator, then
            // nothing. The cap is policy's, not a literal here: it is a threshold this rule consults.
            let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
            if digits > ORDERED_MARKER_MAX_DIGITS {
                return false;
            }
            let rest = &trimmed[digits..];
            matches!(rest, "." | ")")
        }
        _ => false,
    }
}

/// Whether the text before a word puts that word at the start of a sentence or a paragraph.
///
/// `before` is everything the caller has from the start of its context up to the word, and the two
/// ways it can end a sentence are checked in this order:
///
/// 1. **A line break or a list marker.** A word that opens its own line opens a block, whether the
///    line is a paragraph, a hard-wrapped line, or a bullet (iteration 79, item 1 — before that the
///    rule demanded a blank line, so a single Enter capitalized nothing). Checked *before* the
///    whitespace skip below, because a newline is also whitespace and the skip would eat it.
/// 2. **A terminator**, after skipping the whitespace and closing punctuation that may follow it, so
///    `word."` and `word. ` both read as a sentence end.
///
/// **An empty `before` answers `false`**, and that is the whole reason this function is worth
/// spelling out. The engine is handed a ≤256-byte *tail* of the document ending at the caret
/// (handbook §7.1), so the first token of a window is almost always mid-sentence; treating "the
/// context starts here" as "a sentence starts here" capitalised the first word of every window, which
/// the iteration-73 eval gate measured as a false positive on 78 % of clean windows. The one case it
/// costs is a genuine paragraph start whose preceding line is longer than the byte budget — where the
/// word simply keeps the capital it was typed with, which is a miss and not a mistake.
#[must_use]
pub fn starts_sentence(before: &str) -> bool {
    if before.trim().is_empty() {
        return false;
    }
    let line_start = before.rfind('\n').map_or(0, |index| index + 1);
    if line_prefix_opens_block(&before[line_start..]) {
        return true;
    }
    let mut rest = before;
    while let Some(ch) = rest.chars().next_back() {
        if !ch.is_whitespace() && !matches!(ch, '"' | '\'' | '»' | ')' | ']' | '”' | '’') {
            break;
        }
        rest = &rest[..rest.len() - ch.len_utf8()];
    }
    matches!(rest.chars().next_back(), Some('.' | '!' | '?' | '…'))
}

/// The sentence-initial capital for `token`, or `None` when the rule does not apply.
///
/// `dictionary_knows_lowercase` is the caller's answer to "is the lowercased token a word?" — passed
/// in rather than looked up so this module stays independent of the dictionary set. It is what keeps
/// the rule from merely capitalising a typo: a word the dictionary does not accept is left to the
/// typo path, which is the only path that can actually fix it.
#[must_use]
pub fn case_correction(
    token: &str,
    before: &str,
    dictionary_knows_lowercase: bool,
) -> Option<String> {
    let first_is_lowercase = token.chars().next().is_some_and(char::is_lowercase);
    if first_is_lowercase && dictionary_knows_lowercase && starts_sentence(before) {
        return Some(capitalize(&token.to_lowercase()));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_sentence_reads_a_terminator_and_a_paragraph_start() {
        assert!(starts_sentence("Он пришёл."));
        assert!(starts_sentence("Он пришёл. "));
        assert!(starts_sentence("Он пришёл.\n"));
        assert!(starts_sentence("Он пришёл.\n    "), "an indented next line");
        // A newline ends the sentence with no terminator at all.
        assert!(starts_sentence("Он пришёл\n"));
        assert!(starts_sentence("Правда?!"));
        assert!(starts_sentence("«Слово.»"));
        assert!(starts_sentence("(Конец.)"));
        // A terminator followed by a closing quote still ends the sentence.
        assert!(starts_sentence("Он сказал: «Да.»"));
        // Mid-sentence, and a terminator with a word after it on the same line.
        assert!(!starts_sentence("Он пришёл, "));
        assert!(!starts_sentence("Он "));
        assert!(!starts_sentence("json "));
    }

    /// The rule that keeps the eval gate's G1 green: an empty `before` is the first byte of a
    /// 256-byte tail, not the start of a sentence. Answering `true` here capitalised the first word of
    /// every window, which measured as a false positive on 78 % of clean windows.
    #[test]
    fn an_empty_context_is_not_a_sentence_start() {
        assert!(!starts_sentence(""));
        assert!(!starts_sentence("   "));
    }

    /// Iteration 79, item 1: one Enter opens a block, and so does a bullet. Before this the rule
    /// demanded a blank line, so the reader had to press Enter twice to get a capital.
    #[test]
    fn a_single_line_break_and_a_list_marker_open_a_block() {
        assert!(starts_sentence("Первая строка\n"));
        assert!(
            starts_sentence("Первая строка\n  "),
            "an indented next line"
        );
        assert!(starts_sentence("* "));
        assert!(starts_sentence("- "));
        assert!(starts_sentence("+ "));
        assert!(starts_sentence("1. "));
        assert!(starts_sentence("2) "));
        assert!(starts_sentence("* первый пункт\n* "), "a second bullet");
        assert!(starts_sentence("  * "), "a nested bullet");
        // The marker has to be the whole prefix: mid-item text is not a block start.
        assert!(!starts_sentence("* пункт "));
        assert!(!starts_sentence("2. пункт "));
        // A word mid-line on a later line is still mid-sentence.
        assert!(!starts_sentence("Первая строка\nвторая "));
    }

    #[test]
    fn a_line_prefix_is_a_block_start_only_when_it_is_empty_or_a_marker() {
        assert!(line_prefix_opens_block(""));
        assert!(line_prefix_opens_block("   "));
        assert!(line_prefix_opens_block("* "));
        assert!(line_prefix_opens_block("   - "));
        assert!(line_prefix_opens_block("12. "));
        assert!(!line_prefix_opens_block("* пункт "));
        assert!(!line_prefix_opens_block("1234. "), "four digits are text");
        assert!(!line_prefix_opens_block("слова "));
    }

    /// The rule fires only for a word the dictionary accepts, so a typo at the start of a sentence is
    /// left for the typo path rather than being merely capitalised.
    #[test]
    fn the_rule_requires_a_known_lowercase_word() {
        assert_eq!(
            case_correction("через", "Начало. ", true),
            Some("Через".to_owned())
        );
        assert_eq!(
            case_correction("through", "A break\n", true),
            Some("Through".to_owned())
        );
        assert_eq!(case_correction("через", "Начало. ", false), None);
        // Already capitalised: nothing to do.
        assert_eq!(case_correction("Через", "Начало. ", true), None);
        // Mid-sentence: nothing to do.
        assert_eq!(case_correction("через", "и ", true), None);
        // The first token of a window: nothing to do, because there is no evidence either way.
        assert_eq!(case_correction("через", "", true), None);
    }
}
