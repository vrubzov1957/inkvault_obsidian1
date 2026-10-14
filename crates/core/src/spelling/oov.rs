//! "Is this word one the dictionary does not know?" (handbook §7.3).
//!
//! Two questions live here, and they are different questions. [`is_token_shape_eligible`] is about
//! the *shape* of the token — the rules of §7.2 that the tokenizer is supposed to have already
//! applied, re-checked here because a caller can hand the engine any string it likes.
//! [`is_oov`] is about the *dictionary*: a token needs a suggestion only when neither its lowercase
//! form nor its capitalised variant is a word.

use super::candidates::capitalize;
use super::dictionaries::Dictionaries;
use super::policy::{TOKEN_MAX_CHARS, TOKEN_MIN_CHARS};
use super::token::Script;

/// True when `token` has the shape of a word the engine is willing to judge (handbook §7.2, §7.3.1).
///
/// A token must be 3–32 characters, consist only of letters of one script, and carry no combining
/// mark. Digits, `_`, a mixed alphabet and a combining mark are all boundaries rather than part of a
/// word, so a token containing one is not a token.
#[must_use]
pub fn is_token_shape_eligible(token: &str, script: Script) -> bool {
    let mut count = 0usize;
    for ch in token.chars() {
        let belongs = match script {
            Script::Latin => ch.is_ascii_alphabetic(),
            Script::Cyrillic => matches!(ch as u32, 0x0410..=0x044F | 0x0401 | 0x0451),
        };
        if !belongs {
            return false;
        }
        count += 1;
        if count > TOKEN_MAX_CHARS {
            return false;
        }
    }
    count >= TOKEN_MIN_CHARS
}

/// True when neither `lower(token)` nor its capitalised form is in the dictionary for `script`.
///
/// A language that is not part of this build answers `false` for every word, so its tokens are never
/// proposed: with no dictionary there is no evidence, and the engine does not guess (handbook §18.3).
#[must_use]
pub fn is_oov(token: &str, script: Script, dicts: &Dictionaries) -> bool {
    if !is_token_shape_eligible(token, script) {
        return false;
    }
    let lower = token.to_lowercase();
    let Some(lower_known) = dicts.membership(script, &lower) else {
        return false;
    };
    if lower_known {
        return false;
    }
    match dicts.membership(script, &capitalize(&lower)) {
        Some(capitalised_known) => !capitalised_known,
        // The language disappeared between two calls on the same dictionary set, which cannot happen;
        // treating it as "known" keeps the engine silent rather than wrong.
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_rules_reject_digits_mixed_scripts_and_short_tokens() {
        assert!(!is_token_shape_eligible("ab", Script::Latin));
        assert!(!is_token_shape_eligible("abc", Script::Cyrillic));
        assert!(!is_token_shape_eligible("a1c", Script::Latin));
        assert!(!is_token_shape_eligible("aбc", Script::Latin));
        assert!(!is_token_shape_eligible("aбc", Script::Cyrillic));
        assert!(is_token_shape_eligible("abc", Script::Latin));
        assert!(is_token_shape_eligible("через", Script::Cyrillic));
        assert!(!is_token_shape_eligible("ёж", Script::Cyrillic));
        assert!(is_token_shape_eligible("ёжик", Script::Cyrillic));
        assert!(!is_token_shape_eligible(
            &"a".repeat(TOKEN_MAX_CHARS + 1),
            Script::Latin
        ));
    }

    #[test]
    fn oov_rejects_known_word() {
        let dicts = crate::spelling::dictionaries().expect("dictionaries");
        assert!(!is_oov("through", Script::Latin, dicts));
        assert!(!is_oov("через", Script::Cyrillic, dicts));
    }

    #[test]
    fn oov_accepts_dictionary_form_capitalized() {
        let dicts = crate::spelling::dictionaries().expect("dictionaries");
        // Handbook §7.3 condition 3: the token is only out of vocabulary when the dictionary rejects
        // the lowercase form *and* its capitalised variant. `Через` is a word, so `Через` is not a
        // typo — but `Тчерез` is, because neither `тчерез` nor `Тчерез` is.
        assert!(!is_oov("Через", Script::Cyrillic, dicts));
        assert!(is_oov("Тчерез", Script::Cyrillic, dicts));
    }

    #[test]
    fn a_known_word_is_not_oov_and_a_typo_is() {
        let dicts = crate::spelling::dictionaries().expect("dictionaries");
        assert!(is_oov("throuhg", Script::Latin, dicts));
        assert!(is_oov("тчерез", Script::Cyrillic, dicts));
    }

    #[test]
    fn a_language_that_is_not_in_the_build_is_never_oov() {
        let dicts = Dictionaries::empty_for_tests();
        assert!(!is_oov("тчерез", Script::Cyrillic, &dicts));
        assert!(!is_oov("throuhg", Script::Latin, &dicts));
    }
}
