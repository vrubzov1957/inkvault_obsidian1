//! The app's half of the spelling subsystem (handbook §8.4, SP4).
//!
//! Three things live here and nothing else does:
//!
//! * [`worker`] — the `inkvault-spelling` thread, its command and event types, and the one place
//!   that touches the bundled dictionaries and the frequency reader;
//! * [`popup_state`] — the popup's decision table as pure functions, testable without a window;
//! * [`vocab`] — the newtype that lets the engine ask the index a question without `app` writing
//!   SQL.
//!
//! The foreground state itself is in `crate::models::spelling_state`, and the drawn popup is in
//! `crate::ui::spelling_popup`. Splitting it this way is what keeps the window's own wiring inside
//! the budget handbook rule S20 sets: the window gathers facts and calls these, and holds no
//! decision of its own.

pub mod popup_state;
pub mod vocab;
pub mod worker;

// SP5 — the Linux highlight pass — is deferred out of iteration 72 (see the worklog and the report):
// it is the only part of the subsystem that is not on the macOS/Windows path, and shipping a
// declaration for it here would leave a `mod` pointing at a file that does not exist. It arrives as
// `linux_scan` behind `#[cfg(target_os = "linux")]` together with its own UTF-16 conversion test.

pub use popup_state::ProposalDisposition;
pub use worker::{
    ProposedAnswer, SpellingCommand, SpellingWorker, apply_status, save_user_dictionary,
};

use inkvault_core::spelling::UserDictionary;
use std::{collections::BTreeSet, path::PathBuf};

/// Where the reader's own words are kept (handbook §8.8).
///
/// In the OS configuration directory and never in a vault: the list is a preference about the
/// reader's language, not a note, and putting it in a vault would sync it into every clone of that
/// vault and let a note's content decide what the spell-checker accepts.
#[must_use]
pub fn user_dictionary_path() -> Option<PathBuf> {
    inkvault_core::session::config_dir().map(|dir| dir.join("spelling-user-dictionary.json"))
}

/// Where the reader's abbreviation table is kept (iteration 87, item 11b).
///
/// Beside the user dictionary and on the same terms: it is a preference about the reader's language,
/// it is a file the reader edits by hand, and nothing in the app writes it after the first launch
/// seeds it. An abbreviation is the reader telling the engine what a token *means* — `тп` → `т.п.` —
/// which is why it is data and not code, and why the table's home is the same directory the ignored
/// words live in.
#[must_use]
pub fn abbreviations_path() -> Option<PathBuf> {
    inkvault_core::session::config_dir().map(|dir| dir.join("spelling-abbreviations.tsv"))
}

/// The user dictionary as the settings field shows it: one word per line.
#[must_use]
pub fn user_dictionary_lines() -> String {
    let Some(path) = user_dictionary_path() else {
        return String::new();
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return String::new();
    };
    UserDictionary::from_json(&text)
        .map(|dictionary| dictionary.to_lines())
        .unwrap_or_default()
}

/// The dictionary as it stands on disk.
#[must_use]
pub fn user_dictionary() -> UserDictionary {
    UserDictionary::from_lines(&user_dictionary_lines())
}

/// The words the reader has claimed, in the shape the spell-check pass needs to skip them.
///
/// Lowercased by [`UserDictionary`] on the way in, so the pass's own lowercasing meets it exactly.
#[must_use]
pub fn claimed_words() -> BTreeSet<String> {
    user_dictionary().words().map(str::to_owned).collect()
}

/// What [`add_to_user_dictionary`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DictionaryAdd {
    /// The word is new, and it is on disk.
    Added,
    /// The word was already claimed. Nothing was written.
    AlreadyKnown,
    /// The word is not a shape this dictionary stores, so it cannot be claimed this way.
    NotAWord,
}

/// Claim `word` for the reader: put it in the user dictionary and save.
///
/// The dictionary is read from disk and written back as a whole rather than appended to, because the
/// file is the same one the Settings field edits and the two surfaces must not disagree about what
/// is in it.
///
/// A word the dictionary refuses — shorter than three characters, a mixed alphabet, digits
/// (handbook §7.2) — is reported as [`DictionaryAdd::NotAWord`] rather than reported as done, so the
/// caller can say so instead of leaving the underline to disappear on its own.
pub fn add_to_user_dictionary(word: &str) -> Result<DictionaryAdd, String> {
    let mut dictionary = user_dictionary();
    if dictionary.insert(word) {
        save_user_dictionary(&dictionary)?;
        return Ok(DictionaryAdd::Added);
    }
    Ok(if dictionary.contains_lower(&word.to_lowercase()) {
        DictionaryAdd::AlreadyKnown
    } else {
        DictionaryAdd::NotAWord
    })
}

/// Forget `word`, and save.
///
/// Returns `true` when the dictionary actually lost something, so the caller can tell "removed" from
/// "was never there" without reading the file again.
pub fn remove_from_user_dictionary(word: &str) -> Result<bool, String> {
    let dictionary = user_dictionary();
    let kept = dictionary
        .words()
        .filter(|existing| **existing != word.to_lowercase())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if kept.len() == dictionary.len() {
        return Ok(false);
    }
    let mut rebuilt = UserDictionary::new();
    for entry in kept {
        rebuilt.insert(&entry);
    }
    save_user_dictionary(&rebuilt)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_user_dictionary_lives_outside_any_vault() {
        let path = user_dictionary_path().expect("a configuration directory");
        assert_eq!(
            path.file_name().and_then(|name| name.to_str()),
            Some("spelling-user-dictionary.json")
        );
        assert!(
            !path.to_string_lossy().contains("/vault"),
            "the dictionary must not be a vault file: {path:?}"
        );
    }
}
