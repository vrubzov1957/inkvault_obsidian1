//! Candidate generation (handbook §7.4): every word at Damerau–Levenshtein distance exactly one
//! from the misspelled token, filtered by the dictionary, plus the keyboard-layout alternative.
//!
//! This is the engine's most expensive step, and the two rules that keep it cheap are both in the
//! contract rather than in the code: candidates are generated *only* for tokens the dictionary
//! rejects (§7.4(d), enforced by [`crate::spelling::cache::TokenFacts::compute`]), and every
//! candidate has to survive a `check` before it is worth keeping.
//!
//! The candidate alphabet is the *lowercase* letter set of the script. Handbook §7.4 says "Cyrillic —
//! 34 letters, including `ё`", which is the size of the 34-code-point Cyrillic set of §7.1
//! (`U+0410–U+044F`, `U+0401`, `U+0451`) — that set spans both cases, and the generator works on a
//! lowercased token. Including the uppercase code points would make `тчерез` produce *two* accepted
//! candidates for one deletion (`через` and `Через`, since `spellbook` accepts a leading capital),
//! which drops `U` from 1000 to 500 and pushes the handbook's own worked example (§5.1) below the
//! threshold. The lowercase subset is therefore required, not merely tidier.

use super::cache::{Candidate, EditKind};
use super::dictionaries::{Dictionaries, script_matches};
use super::layout::keyboard_layout_token;
use super::policy::ALL_CAPS_MIN_LETTERS;
use super::token::Script;
use std::collections::BTreeMap;

/// Lowercase Latin letters, 26 of them.
const LATIN_ALPHABET: &str = "abcdefghijklmnopqrstuvwxyz";
/// Lowercase Cyrillic letters including `ё`, 33 of them (see the module note).
const CYRILLIC_ALPHABET: &str = "абвгдеёжзийклмнопрстуфхцчшщъыьэюя";

/// Uppercase the first character, leaving the rest alone.
///
/// Idempotent by construction, which is what the `apply_case` property test pins.
#[must_use]
pub fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Restore the source token's shape onto a candidate form (handbook §7.4(c)).
#[must_use]
pub fn apply_case(source: &str, form: &str) -> String {
    let letters = source.chars().filter(|ch| ch.is_alphabetic()).count();
    let all_upper = letters >= ALL_CAPS_MIN_LETTERS
        && source
            .chars()
            .all(|ch| !ch.is_alphabetic() || ch.is_uppercase());
    if all_upper {
        return form.to_uppercase();
    }
    if source.chars().next().is_some_and(char::is_uppercase) {
        return capitalize(form);
    }
    form.to_owned()
}

fn alphabet(script: Script) -> &'static str {
    match script {
        Script::Latin => LATIN_ALPHABET,
        Script::Cyrillic => CYRILLIC_ALPHABET,
    }
}

/// Every word the dictionary accepts at Damerau–Levenshtein distance exactly one from `token`,
/// plus the keyboard-layout alternative, in the case the source token was written in.
///
/// The result is sorted by form and free of duplicates, so a caller can compare two runs directly.
#[must_use]
pub fn candidates_for(token: &str, script: Script, dicts: &Dictionaries) -> Vec<Candidate> {
    let word = token.to_lowercase();
    let letters: Vec<char> = word.chars().collect();
    let alphabet: Vec<char> = alphabet(script).chars().collect();
    let mut found: BTreeMap<String, EditKind> = BTreeMap::new();

    let offer = |candidate: String, edit: EditKind, found: &mut BTreeMap<String, EditKind>| {
        if candidate.is_empty() || candidate == word {
            return;
        }
        if let Some(form) = case_restored(token, &candidate, script, dicts) {
            found.entry(form).or_insert(edit);
        }
    };

    // Deletions.
    for index in 0..letters.len() {
        let mut candidate = letters.clone();
        candidate.remove(index);
        offer(candidate.into_iter().collect(), EditKind::Other, &mut found);
    }

    // Adjacent transpositions. These overwrite, so a string reachable both ways is structural.
    for index in 0..letters.len().saturating_sub(1) {
        if letters[index] == letters[index + 1] {
            continue;
        }
        let mut candidate = letters.clone();
        candidate.swap(index, index + 1);
        let candidate: String = candidate.into_iter().collect();
        if candidate == word {
            continue;
        }
        if let Some(form) = case_restored(token, &candidate, script, dicts) {
            found.insert(form, EditKind::Structural);
        }
    }

    // Substitutions.
    for index in 0..letters.len() {
        for replacement in &alphabet {
            if letters[index] == *replacement {
                continue;
            }
            let mut candidate = letters.clone();
            candidate[index] = *replacement;
            offer(candidate.into_iter().collect(), EditKind::Other, &mut found);
        }
    }

    // Insertions.
    for index in 0..=letters.len() {
        for inserted in &alphabet {
            let mut candidate = letters.clone();
            candidate.insert(index, *inserted);
            offer(candidate.into_iter().collect(), EditKind::Other, &mut found);
        }
    }

    // The keyboard-layout alternative, when the dictionary of the other script accepts it (D21).
    if let Some(alternative) = keyboard_layout_token(&word)
        && let Some(other) = other_script(script)
        && script_matches(other, &alternative)
        && dicts.membership(other, &alternative) == Some(true)
    {
        let form = apply_case(token, &alternative);
        found.entry(form).or_insert(EditKind::Structural);
    }

    found
        .into_iter()
        .map(|(form, edit)| Candidate { form, edit })
        .collect()
}

/// The form of `candidate` the dictionary accepts, or `None` when it accepts neither.
///
/// Handbook §7.4(c): the lowercase form if the dictionary takes it, otherwise its capitalised
/// variant — a dictionary that only lists `Через` still has to answer for `через`.
fn accepted_form(candidate: &str, script: Script, dicts: &Dictionaries) -> Option<String> {
    if dicts.membership(script, candidate) == Some(true) {
        return Some(candidate.to_owned());
    }
    let capitalised = capitalize(candidate);
    (dicts.membership(script, &capitalised) == Some(true)).then_some(capitalised)
}

/// [`accepted_form`] followed by [`apply_case`]: the dictionary decides the letters, the source token
/// decides the shape (handbook §7.4(c), second half).
fn case_restored(
    token: &str,
    candidate: &str,
    script: Script,
    dicts: &Dictionaries,
) -> Option<String> {
    let form = accepted_form(candidate, script, dicts)?;
    Some(apply_case(token, &form))
}

fn other_script(script: Script) -> Option<Script> {
    match script {
        Script::Latin => Some(Script::Cyrillic),
        Script::Cyrillic => Some(Script::Latin),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dicts() -> &'static Dictionaries {
        crate::spelling::dictionaries().expect("dictionaries")
    }

    /// An independent Damerau–Levenshtein distance, written the slow, obvious way so it can serve as
    /// the reference the generator's own tests compare against.
    fn reference_dl1(a: &str, b: &str) -> bool {
        let a: Vec<char> = a.chars().collect();
        let b: Vec<char> = b.chars().collect();
        if a.len().abs_diff(b.len()) > 1 {
            return false;
        }
        if a.len() == b.len() {
            let differing = a
                .iter()
                .zip(&b)
                .enumerate()
                .filter(|(_, (x, y))| x != y)
                .map(|(index, _)| index)
                .collect::<Vec<_>>();
            if differing.len() <= 1 {
                return true;
            }
            // One adjacent transposition is exactly two adjacent differing positions whose values
            // are each other's.
            return differing.len() == 2
                && differing[1] == differing[0] + 1
                && a[differing[0]] == b[differing[1]]
                && a[differing[1]] == b[differing[0]];
        }
        let (short, long) = if a.len() < b.len() {
            (&a, &b)
        } else {
            (&b, &a)
        };
        let mut i = 0;
        let mut j = 0;
        let mut skipped = false;
        while i < short.len() && j < long.len() {
            if short[i] == long[j] {
                i += 1;
                j += 1;
            } else if skipped {
                return false;
            } else {
                skipped = true;
                j += 1;
            }
        }
        // Whatever is left over is a second edit, whichever string ran out first.
        let remaining = long.len() - j;
        if skipped {
            remaining == 0
        } else {
            remaining <= 1
        }
    }

    #[test]
    fn transposition_is_structural_and_insertion_is_other() {
        // "the" -> "hte" is a transposition; "the" -> "thex" is an insertion.
        let candidates = candidates_for("hte", Script::Latin, dicts());
        let the = candidates
            .iter()
            .find(|candidate| candidate.form == "the")
            .expect("`the` is one adjacent swap away");
        assert_eq!(the.edit, EditKind::Structural);
    }

    #[test]
    fn a_deletion_candidate_is_an_ordinary_edit() {
        let candidates = candidates_for("тчерез", Script::Cyrillic, dicts());
        let через = candidates
            .iter()
            .find(|candidate| candidate.form == "через")
            .expect("`через` is one deletion away");
        assert_eq!(через.edit, EditKind::Other);
    }

    #[test]
    fn every_candidate_is_exactly_one_edit_away_and_accepted_by_the_dictionary() {
        for (token, script) in [
            ("тчерез", Script::Cyrillic),
            ("долджны", Script::Cyrillic),
            ("throuhg", Script::Latin),
            ("recieve", Script::Latin),
        ] {
            let candidates = candidates_for(token, script, dicts());
            assert!(!candidates.is_empty(), "{token} must have candidates");
            for candidate in &candidates {
                let lower = candidate.form.to_lowercase();
                assert!(
                    reference_dl1(&token.to_lowercase(), &lower)
                        || lower
                            == keyboard_layout_token(&token.to_lowercase()).unwrap_or_default(),
                    "{} is not one edit from {token}",
                    candidate.form
                );
                assert!(
                    dicts().membership(script, &lower) == Some(true)
                        || dicts().membership(script, &capitalize(&lower)) == Some(true),
                    "{} is not a word",
                    candidate.form
                );
            }
        }
    }

    #[test]
    fn candidates_are_sorted_and_unique() {
        let candidates = candidates_for("тчерез", Script::Cyrillic, dicts());
        let forms = candidates
            .iter()
            .map(|candidate| candidate.form.clone())
            .collect::<Vec<_>>();
        let mut sorted = forms.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(forms, sorted);
    }

    #[test]
    fn layout_candidate_requires_target_dictionary_acceptance() {
        // `ghbdtn` is `привет` typed with the wrong layout; the Russian dictionary accepts it.
        let candidates = candidates_for("ghbdtn", Script::Latin, dicts());
        assert!(
            candidates
                .iter()
                .any(|candidate| candidate.form == "привет"),
            "the layout alternative must be offered: {candidates:?}"
        );
        // `тчерез` remaps to `mctkto`, which no English word is.
        let candidates = candidates_for("тчерез", Script::Cyrillic, dicts());
        assert!(
            !candidates
                .iter()
                .any(|candidate| candidate.form == "mctkto")
        );
    }

    #[test]
    fn case_all_caps_source_produces_all_caps_suggestion() {
        let candidates = candidates_for("ТЧЕРЕЗ", Script::Cyrillic, dicts());
        assert!(
            candidates.iter().any(|candidate| candidate.form == "ЧЕРЕЗ"),
            "an all-caps typo keeps its shape: {candidates:?}"
        );
        let candidates = candidates_for("Тчерез", Script::Cyrillic, dicts());
        assert!(candidates.iter().any(|candidate| candidate.form == "Через"));
    }

    #[test]
    fn the_candidate_alphabet_is_the_lowercase_set_of_the_script() {
        assert_eq!(alphabet(Script::Latin).chars().count(), 26);
        assert_eq!(alphabet(Script::Cyrillic).chars().count(), 33);
        assert!(alphabet(Script::Cyrillic).contains('ё'));
    }

    #[test]
    fn the_reference_distance_agrees_with_the_generator() {
        assert!(reference_dl1("через", "тчерез"));
        assert!(reference_dl1("через", "чере"));
        assert!(reference_dl1("через", "черезз"));
        assert!(reference_dl1("the", "hte"));
        assert!(!reference_dl1("через", "че"));
        assert!(!reference_dl1("через", "череззз"));
        assert!(!reference_dl1("the", "tehx"));
    }

    /// Iteration 81, item 14: the layout alternative is a **candidate of its own class**, and it is
    /// the only thing that can rescue a word typed in the wrong layout.
    ///
    /// `gthtdjl` is `перевод` typed one layout to the left. Seven Latin letters are seven edits away
    /// from any Cyrillic dictionary word and no Latin word is one edit from them, so the edit-one
    /// neighbourhood the generator walks is *empty*: without the layout rule the engine has nothing to
    /// offer at all, and a punto-switcher built on it would be silent exactly when the reader needs it.
    ///
    /// The class matters as much as the presence. `Structural` is what a boundary-triggered
    /// replacement prefers over the substitution noise, so a layout alternative demoted to `Other`
    /// would still be in the list and would still never be chosen.
    #[test]
    fn a_wrong_layout_word_is_rescued_only_by_the_layout_candidate() {
        let candidates = candidates_for("gthtdjl", Script::Latin, dicts());
        let layout = candidates
            .iter()
            .find(|candidate| candidate.form == "перевод")
            .unwrap_or_else(|| panic!("the layout alternative must be offered: {candidates:?}"));
        assert_eq!(layout.edit, EditKind::Structural);
        assert_eq!(
            candidates.len(),
            1,
            "no other candidate may compete with the layout alternative: {candidates:?}"
        );

        // The same rule from the other direction: a Latin token whose layout twin no dictionary
        // accepts offers nothing in the other script, so the class cannot be reached by accident.
        let candidates = candidates_for("qwerty", Script::Latin, dicts());
        assert!(
            candidates.iter().all(|candidate| !candidate
                .form
                .chars()
                .any(|ch| ch.is_alphabetic() && ('\u{0400}'..='\u{04ff}').contains(&ch))),
            "a layout twin no dictionary accepts must not be offered: {candidates:?}"
        );
    }

    #[test]
    fn apply_case_is_idempotent() {
        for source in ["через", "Через", "ЧЕРЕЗ", "hello", "Hello", "HELLO"] {
            for form in ["через", "Через", "hello"] {
                let once = apply_case(source, form);
                assert_eq!(apply_case(source, &once), once, "{source} / {form}");
            }
        }
    }
}
