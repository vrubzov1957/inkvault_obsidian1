//! Keyboard-layout correction, and the token classifier that guards it.
//!
//! Both were moved here from `crates/search-index/src/query_intelligence.rs` (handbook decision D21,
//! SP1) because the editor engine needs the same physical-key mapping the search box already had, and
//! `core` may not depend on `search-index`. `search-index` re-exports these names, so its own
//! behaviour and tests are unchanged; the only thing it still owns is the *query-shaped* wrapper
//! `keyboard_layout_alternative`, which has to split the query into terms first and therefore needs
//! `query::terms`.
//!
//! The mapping is physical, not phonetic: it pairs the keys of a US QWERTY layout with the keys of
//! the standard Russian layout in the order they sit on the keyboard, so `gthtdjl` becomes `перевод`
//! and `руддщ` becomes `hello`.

use super::{dictionaries::Dictionaries, token::Script};

/// How a single query token looks, in the terms the typo policy cares about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryTokenClass {
    NaturalWord,
    CodeLike,
    PathLike,
    MixedScript,
    NumberLike,
}

/// Classify one token (moved verbatim from `search-index`).
#[must_use]
pub fn classify_token(token: &str) -> QueryTokenClass {
    if token.chars().all(|ch| ch.is_ascii_digit()) {
        return QueryTokenClass::NumberLike;
    }
    if token.contains('/') || token.contains('\\') {
        return QueryTokenClass::PathLike;
    }
    let has_latin = token.chars().any(is_latin_letter);
    let has_cyrillic = token.chars().any(is_cyrillic_letter);
    if has_latin && has_cyrillic {
        return QueryTokenClass::MixedScript;
    }
    let digit_count = token.chars().filter(|ch| ch.is_ascii_digit()).count();
    let code_punctuation = token.contains('_')
        || token.contains("::")
        || token.contains('.')
        || token.contains('-')
        || token.contains('#')
        || token.contains('@');
    if code_punctuation || digit_count >= 2 {
        return QueryTokenClass::CodeLike;
    }
    if has_latin || has_cyrillic {
        QueryTokenClass::NaturalWord
    } else if digit_count > 0 {
        QueryTokenClass::NumberLike
    } else {
        QueryTokenClass::CodeLike
    }
}

/// The US QWERTY key row, in physical order.
pub const EN_KEYS: &str = "qwertyuiop[]asdfghjkl;'zxcvbnm,.`";
/// The standard Russian layout's key row, in the same physical order.
pub const RU_KEYS: &str = "йцукенгшщзхъфывапролджэячсмитьбюё";

#[must_use]
pub fn is_latin_letter(ch: char) -> bool {
    ch.is_ascii_alphabetic()
}

#[must_use]
pub fn is_cyrillic_letter(ch: char) -> bool {
    matches!(ch as u32, 0x0400..=0x052f)
}

/// Map one character through the physical key pairing, preserving its case.
#[must_use]
pub fn map_keyboard_char(ch: char, from: &str, to: &str) -> char {
    let lower = ch.to_lowercase().next().unwrap_or(ch);
    let Some(position) = from.chars().position(|candidate| candidate == lower) else {
        return ch;
    };
    let mapped = to.chars().nth(position).unwrap_or(ch);
    if ch.is_uppercase() {
        mapped.to_uppercase().next().unwrap_or(mapped)
    } else {
        mapped
    }
}

/// Remap a whole string through the physical key pairing, whichever direction applies.
///
/// Returns `None` when the string is not entirely one script or when no character changed. Characters
/// the pairing does not know (spaces, punctuation) pass through untouched, which is what lets the
/// query wrapper map a multi-term query in one go.
#[must_use]
pub fn map_keyboard_str(input: &str) -> Option<String> {
    let has_latin = input.chars().any(is_latin_letter);
    let has_cyrillic = input.chars().any(is_cyrillic_letter);
    if has_latin == has_cyrillic {
        return None;
    }
    let mut changed = false;
    let mapped = input
        .chars()
        .map(|ch| {
            let next = if has_latin {
                map_keyboard_char(ch, EN_KEYS, RU_KEYS)
            } else {
                map_keyboard_char(ch, RU_KEYS, EN_KEYS)
            };
            changed |= next != ch;
            next
        })
        .collect::<String>();
    changed.then_some(mapped)
}

/// The keyboard-layout alternative for a **single token** (handbook decision D21).
///
/// The token must belong entirely to one script, and the answer is `None` unless the remapping
/// actually changed something. Whether the other script's dictionary accepts the result is the
/// caller's business: `core` has the dictionaries, this module only knows keys.
#[must_use]
pub fn keyboard_layout_token(token: &str) -> Option<String> {
    if token.is_empty() {
        return None;
    }
    let all_latin = token.chars().all(is_latin_letter);
    let all_cyrillic = token.chars().all(is_cyrillic_letter);
    if all_latin == all_cyrillic {
        // Empty, mixed, or neither script: there is no one key pairing to apply.
        return None;
    }
    map_keyboard_str(token)
}

/// The other layout's spelling of a word that was typed in the wrong one (iteration 82, item 81.14).
///
/// This is the punto switcher's whole decision, and both halves of it are load-bearing:
///
/// * the word as typed must **not** be a word of its own script — otherwise a real English word
///   (`hello`) would be turned into the Russian letters that happen to sit under the same keys
///   (`руддщ`), which is a correction nobody asked for;
/// * the remapped form **must** be a word of the other script — otherwise a nonsense string is
///   rewritten into a different nonsense string, which is worse than leaving it alone.
///
/// A language whose Cargo feature is off is not part of the build, and this returns `None` for it
/// rather than guessing: with only one dictionary shipped there is no second opinion to have.
#[must_use]
pub fn wrong_layout_word(word: &str, dictionaries: &Dictionaries) -> Option<String> {
    let alternative = keyboard_layout_token(word)?;
    let own = script_of_word(word)?;
    let other = script_of_word(&alternative)?;
    if own == other || !dictionaries.ships(own) || !dictionaries.ships(other) {
        return None;
    }
    if dictionaries.accepts(own, word) {
        return None;
    }
    dictionaries
        .accepts(other, &alternative)
        .then_some(alternative)
}

/// The single script a word belongs to, or `None` when it is mixed or has no letters.
fn script_of_word(word: &str) -> Option<Script> {
    if word.is_empty() {
        return None;
    }
    if word.chars().all(is_latin_letter) {
        Some(Script::Latin)
    } else if word.chars().all(is_cyrillic_letter) {
        Some(Script::Cyrillic)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_mapping_is_physical_and_reversible_for_common_text() {
        assert_eq!(keyboard_layout_token("gthtdjl").as_deref(), Some("перевод"));
        assert_eq!(keyboard_layout_token("руддщ").as_deref(), Some("hello"));
        assert_eq!(keyboard_layout_token("rust::Vec"), None);
    }

    #[test]
    fn layout_mapping_preserves_case() {
        assert_eq!(keyboard_layout_token("Ghbdtn").as_deref(), Some("Привет"));
        assert_eq!(keyboard_layout_token("GHBDTN").as_deref(), Some("ПРИВЕТ"));
    }

    #[test]
    fn a_mixed_script_token_has_no_layout_alternative() {
        assert_eq!(keyboard_layout_token("приветworld"), None);
        assert_eq!(keyboard_layout_token(""), None);
    }

    #[test]
    fn characters_the_pairing_does_not_know_pass_through_untouched() {
        // A single token is letters only; a comma or a space is not part of one, which is why the
        // whole-string form is what maps a phrase.
        assert_eq!(keyboard_layout_token("ghbdtn").as_deref(), Some("привет"));
        assert_eq!(keyboard_layout_token("q,"), None);
        assert_eq!(
            map_keyboard_str("ghbdtn vbh").as_deref(),
            Some("привет мир")
        );
    }

    #[test]
    fn technical_tokens_do_not_enter_typo_policy() {
        assert_eq!(classify_token("serde_json"), QueryTokenClass::CodeLike);
        assert_eq!(classify_token("src/lib.rs"), QueryTokenClass::PathLike);
        assert_eq!(classify_token("E0502"), QueryTokenClass::CodeLike);
        assert_eq!(classify_token("архитектура"), QueryTokenClass::NaturalWord);
    }

    /// The punto switcher's decision, against the real dictionaries.
    ///
    /// Skipped rather than failed when a language is not compiled in: with one dictionary there is
    /// no second opinion to have, and a `--no-default-features` build is a supported configuration.
    #[test]
    fn a_word_typed_in_the_wrong_layout_is_converted_and_a_real_word_is_not() {
        let Ok(dictionaries) = super::super::dictionaries::dictionaries() else {
            return;
        };
        if !dictionaries.ships(Script::Latin) || !dictionaries.ships(Script::Cyrillic) {
            return;
        }
        assert_eq!(
            wrong_layout_word("ghbdtn", dictionaries).as_deref(),
            Some("привет")
        );
        assert_eq!(
            wrong_layout_word("ghbdtn vbh", dictionaries),
            None,
            "a phrase is not a token"
        );
        // A real English word stays: the keys under it spell a nonsense Russian string, and the
        // guard is that the word as typed is already a word.
        assert_eq!(wrong_layout_word("hello", dictionaries), None);
        // A word that is nonsense in both scripts is left alone.
        assert_eq!(wrong_layout_word("zzzq", dictionaries), None);
        // A word already in the right layout stays.
        assert_eq!(wrong_layout_word("привет", dictionaries), None);
        // A mixed-script token has no single key pairing to apply.
        assert_eq!(wrong_layout_word("ghbdtnпривет", dictionaries), None);
    }
}
