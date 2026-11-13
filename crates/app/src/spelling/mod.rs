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

/// The active vault's own dictionary (iteration 112, item 10).
///
/// Plain text, one word per line, inside the vault's own `.inkvault` directory — beside
/// `vault.json`, so it is versioned with the notes it belongs to. Deliberately not JSON: this is a
/// file a reader may open and append to in any editor, and the line format is what makes that safe.
#[must_use]
pub fn vault_dictionary_path(vault_root: &std::path::Path) -> PathBuf {
    vault_root.join(".inkvault").join("spelling.txt")
}

/// The vault dictionary as text, empty when the file does not exist yet.
#[must_use]
pub fn vault_dictionary_lines(vault_root: &std::path::Path) -> String {
    std::fs::read_to_string(vault_dictionary_path(vault_root)).unwrap_or_default()
}

/// The vault dictionary as a [`UserDictionary`].
#[must_use]
pub fn vault_dictionary(vault_root: &std::path::Path) -> UserDictionary {
    UserDictionary::from_lines(&vault_dictionary_lines(vault_root))
}

/// Write the vault dictionary atomically, creating `.inkvault` when this is its first word.
fn save_vault_dictionary(
    vault_root: &std::path::Path,
    dictionary: &UserDictionary,
) -> Result<(), String> {
    let path = vault_dictionary_path(vault_root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    inkvault_core::save::worker::write_copy_atomic(&path, dictionary.to_lines().as_bytes())
}

/// Claim `word` in the vault dictionary and save it.
pub fn add_to_vault_dictionary(
    vault_root: &std::path::Path,
    word: &str,
) -> Result<DictionaryAdd, String> {
    let mut dictionary = vault_dictionary(vault_root);
    if dictionary.insert(word) {
        save_vault_dictionary(vault_root, &dictionary)?;
        return Ok(DictionaryAdd::Added);
    }
    Ok(if dictionary.contains_lower(&word.to_lowercase()) {
        DictionaryAdd::AlreadyKnown
    } else {
        DictionaryAdd::NotAWord
    })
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

/// The words the pass must skip, including the vault's own when the reader enabled them.
///
/// `None` for the root means "no vault" (the landing window, a test): only the user-wide list is
/// claimed. With the option off the vault file is not even read, so a large vault dictionary costs
/// nothing until it is asked for (iteration 112, item 10).
#[must_use]
pub fn claimed_words_with_vault(
    vault_root: Option<&std::path::Path>,
    enabled: bool,
) -> BTreeSet<String> {
    let mut words = claimed_words();
    if enabled && let Some(root) = vault_root {
        words.extend(vault_dictionary(root).words().map(str::to_owned));
    }
    words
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

    /// A throwaway vault root. Removed on drop even when a test fails, so a red run leaves no
    /// spelling.txt behind in the temp folder.
    struct TempVault(std::path::PathBuf);

    impl TempVault {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir()
                .join(format!("inkvault-spelling-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).expect("temp vault root");
            Self(root)
        }
    }

    impl Drop for TempVault {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_vault_dictionary_is_a_plain_list_under_the_vault_config_folder() {
        let vault = TempVault::new("path");
        assert_eq!(
            vault_dictionary_path(&vault.0),
            vault.0.join(".inkvault").join("spelling.txt")
        );
        assert_eq!(
            vault_dictionary_lines(&vault.0),
            "",
            "missing file is an empty list"
        );
    }

    #[test]
    fn adding_a_word_writes_the_vault_file_and_is_idempotent() {
        let vault = TempVault::new("add");
        assert_eq!(
            add_to_vault_dictionary(&vault.0, "vaultdictionarytestword").expect("add"),
            DictionaryAdd::Added
        );
        assert_eq!(
            add_to_vault_dictionary(&vault.0, "VaultDictionaryTestWord").expect("add again"),
            DictionaryAdd::AlreadyKnown,
            "the list is case-insensitive, like the user-wide one"
        );
        let lines = vault_dictionary_lines(&vault.0);
        assert_eq!(
            lines.lines().collect::<Vec<_>>(),
            vec!["vaultdictionarytestword"]
        );
    }

    #[test]
    fn the_vault_words_are_claimed_only_when_the_option_is_on() {
        let vault = TempVault::new("claimed");
        add_to_vault_dictionary(&vault.0, "vaultdictionarytestword").expect("add");
        assert!(
            !claimed_words_with_vault(Some(&vault.0), false).contains("vaultdictionarytestword"),
            "with the option off the vault file is not read"
        );
        assert!(claimed_words_with_vault(Some(&vault.0), true).contains("vaultdictionarytestword"));
        assert!(!claimed_words_with_vault(None, true).contains("vaultdictionarytestword"));
    }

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
