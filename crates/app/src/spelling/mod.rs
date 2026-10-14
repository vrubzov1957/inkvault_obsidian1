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
use std::path::PathBuf;

/// Where the reader's own words are kept (handbook §8.8).
///
/// In the OS configuration directory and never in the vault: the list is a preference about the
/// reader's language, not a note, and putting it in a vault would sync it into every clone of that
/// vault and let a note's content decide what the spell-checker accepts.
#[must_use]
pub fn user_dictionary_path() -> Option<PathBuf> {
    inkvault_core::session::config_dir().map(|dir| dir.join("spelling-user-dictionary.json"))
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
