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

/// Whether the text before a word puts that word at the start of a sentence or a paragraph.
///
/// `before` is everything the caller has from the start of its context up to the word, and the two
/// ways it can end a sentence are checked in this order:
///
/// 1. **A line break.** A newline ends a sentence even when nothing terminates it, because the next
///    line is a new paragraph. Checked *before* the whitespace skip below, because a newline is also
///    whitespace and the skip would eat the very thing being looked for.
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
    let mut rest = before;
    let mut saw_break = false;
    while let Some(ch) = rest.chars().next_back() {
        if ch == '\n' {
            saw_break = true;
        } else if !ch.is_whitespace() && !matches!(ch, '"' | '\'' | '»' | ')' | ']' | '”' | '’')
        {
            break;
        }
        rest = &rest[..rest.len() - ch.len_utf8()];
    }
    saw_break || matches!(rest.chars().next_back(), Some('.' | '!' | '?' | '…'))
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
