//! The user dictionary: the words the reader has said are spelled the way they want (handbook §8.8,
//! decision D16).
//!
//! It lives in the OS configuration directory, never in the vault, and it is deliberately *not* a
//! modification of the bundled `.dic`: the Russian dictionary's licence only stays free of the
//! "mark modified versions" obligation while its bytes are untouched (handbook §18.1).
//!
//! The file is JSON with a schema number. A file written by a *newer* build is refused rather than
//! rewritten, so an older build cannot silently destroy words it does not understand (handbook §21.3).

use super::oov::is_token_shape_eligible;
use super::policy::{USER_DICTIONARY_MAX_WORDS, USER_DICTIONARY_SCHEMA};
use super::token::Script;
use serde::Deserialize;
use std::collections::BTreeSet;

/// Why the file could not be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserDictError {
    /// The file was written by a build that knows a schema this one does not. The caller starts with
    /// an empty dictionary and writes a warning *without* the file's contents.
    UnsupportedSchema { schema: u32 },
    /// The bytes are not the JSON this schema describes.
    Malformed { message: String },
}

impl std::fmt::Display for UserDictError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedSchema { schema } => {
                write!(
                    f,
                    "spelling user dictionary schema {schema} is newer than this build"
                )
            }
            Self::Malformed { message } => {
                write!(f, "spelling user dictionary is unreadable: {message}")
            }
        }
    }
}

impl std::error::Error for UserDictError {}

#[derive(Deserialize)]
struct RawDictionary {
    schema: Option<u32>,
    #[serde(default)]
    words: Vec<String>,
}

/// An ordered set of lowercase words the engine must never propose a correction for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UserDictionary {
    words: BTreeSet<String>,
}

impl UserDictionary {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// True when `lower` — already lowercased by the caller — is a word the reader has claimed.
    #[must_use]
    pub fn contains_lower(&self, lower: &str) -> bool {
        self.words.contains(lower)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.words.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// The words, in sorted order.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        self.words.iter().map(String::as_str)
    }

    /// Add `raw` to the dictionary.
    ///
    /// Returns `true` only when the dictionary actually gained a word — so `false` covers both "it
    /// was already there" and "this is not a shape the dictionary stores" (handbook §7.2: too short,
    /// a mixed alphabet, digits). Both leave the dictionary unchanged, and a caller that needs to
    /// tell them apart asks [`Self::contains_lower`] afterwards.
    ///
    /// Refuses to grow past [`USER_DICTIONARY_MAX_WORDS`] rather than evicting: the cap is the
    /// reader's own list staying bounded, and silent eviction would make a removal look like a bug.
    pub fn insert(&mut self, raw: &str) -> bool {
        let Some(word) = normalize(raw) else {
            return false;
        };
        if !self.words.contains(&word) && self.words.len() >= USER_DICTIONARY_MAX_WORDS {
            return false;
        }
        self.words.insert(word)
    }

    /// Parse schema 1 (handbook §8.8).
    pub fn from_json(text: &str) -> Result<Self, UserDictError> {
        let raw: RawDictionary =
            serde_json::from_str(text).map_err(|error| UserDictError::Malformed {
                message: error.to_string(),
            })?;
        if let Some(schema) = raw.schema
            && schema > USER_DICTIONARY_SCHEMA
        {
            return Err(UserDictError::UnsupportedSchema { schema });
        }
        Ok(Self::from_words(raw.words))
    }

    /// Serialize schema 1. Deterministic: the words come out sorted.
    #[must_use]
    pub fn to_json(&self) -> String {
        let words = self.words.iter().cloned().collect::<Vec<_>>();
        serde_json::json!({ "schema": USER_DICTIONARY_SCHEMA, "words": words }).to_string()
    }

    /// Parse the multi-line "Ignored words" field of Settings: one word per line.
    #[must_use]
    pub fn from_lines(lines: &str) -> Self {
        Self::from_words(lines.lines().map(str::to_owned).collect())
    }

    /// The same words as a multi-line field, one per line.
    #[must_use]
    pub fn to_lines(&self) -> String {
        self.words
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Normalise a raw list: trim, lowercase, drop anything that is not a token, deduplicate, cap.
    fn from_words(raw: Vec<String>) -> Self {
        let mut words = BTreeSet::new();
        for entry in raw {
            let Some(word) = normalize(&entry) else {
                continue;
            };
            words.insert(word);
            if words.len() >= USER_DICTIONARY_MAX_WORDS {
                break;
            }
        }
        Self { words }
    }
}

/// Fold one raw entry to its stored form, or `None` when it is not a word the engine could propose
/// for anyway (handbook §7.2: digits, a mixed alphabet, combining marks, or a length outside 3–32).
fn normalize(raw: &str) -> Option<String> {
    let word = raw.trim().to_lowercase();
    if word.is_empty() {
        return None;
    }
    let script = if word.chars().all(|ch| ch.is_ascii_alphabetic()) {
        Script::Latin
    } else if word
        .chars()
        .all(|ch| matches!(ch as u32, 0x0410..=0x044F | 0x0401 | 0x0451))
    {
        Script::Cyrillic
    } else {
        return None;
    };
    is_token_shape_eligible(&word, script).then_some(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserting_a_word_grows_the_dictionary_once() {
        let mut dictionary = UserDictionary::new();
        assert!(dictionary.insert(" Крейт "), "a new word is added");
        assert_eq!(dictionary.words().collect::<Vec<_>>(), ["крейт"]);
        assert!(
            !dictionary.insert("крейт"),
            "the same word again leaves it unchanged"
        );
        assert_eq!(dictionary.len(), 1);
    }

    #[test]
    fn an_entry_that_is_not_a_token_is_not_inserted() {
        let mut dictionary = UserDictionary::new();
        assert!(!dictionary.insert("ab"), "too short");
        assert!(!dictionary.insert("1234"), "digits");
        assert!(!dictionary.insert("x_y"), "mixed");
        assert!(dictionary.is_empty());
        assert!(
            !dictionary.contains_lower("ab"),
            "a refused word is not silently held"
        );
    }

    #[test]
    fn a_full_dictionary_refuses_to_grow_rather_than_evicting() {
        let mut dictionary = UserDictionary::from_lines(
            &(0..USER_DICTIONARY_MAX_WORDS)
                .map(|index| format!("word{}", to_letters(index)))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        assert_eq!(dictionary.len(), USER_DICTIONARY_MAX_WORDS);
        assert!(
            !dictionary.insert("zzzz"),
            "at the cap a new word is refused"
        );
        assert_eq!(
            dictionary.len(),
            USER_DICTIONARY_MAX_WORDS,
            "nothing was evicted"
        );
    }

    #[test]
    fn a_saved_dictionary_round_trips() {
        let dictionary = UserDictionary::from_lines("json\n Крейт \nчерез\n");
        assert_eq!(
            dictionary.words().collect::<Vec<_>>(),
            ["json", "крейт", "через"]
        );
        let reparsed = UserDictionary::from_json(&dictionary.to_json()).expect("round trip");
        assert_eq!(reparsed, dictionary);
    }

    #[test]
    fn entries_that_are_not_tokens_are_dropped() {
        let dictionary = UserDictionary::from_lines("ab\njson\nx_y\n1234\nпривет\nab\n");
        assert_eq!(dictionary.words().collect::<Vec<_>>(), ["json", "привет"]);
    }

    #[test]
    fn a_newer_schema_is_refused_rather_than_rewritten() {
        let error = UserDictionary::from_json(r#"{"schema":2,"words":["json"]}"#)
            .expect_err("a newer schema is refused");
        assert_eq!(error, UserDictError::UnsupportedSchema { schema: 2 });
    }

    #[test]
    fn a_file_without_a_schema_is_read_as_schema_one() {
        let dictionary = UserDictionary::from_json(r#"{"words":["json"]}"#).expect("legacy file");
        assert_eq!(dictionary.words().collect::<Vec<_>>(), ["json"]);
    }

    #[test]
    fn unknown_fields_are_ignored() {
        let dictionary =
            UserDictionary::from_json(r#"{"schema":1,"words":["json"],"note":"later"}"#)
                .expect("forward-compatible");
        assert_eq!(dictionary.len(), 1);
    }

    #[test]
    fn garbage_is_a_malformed_error_not_a_panic() {
        assert!(matches!(
            UserDictionary::from_json("not json"),
            Err(UserDictError::Malformed { .. })
        ));
    }

    #[test]
    fn the_dictionary_is_capped() {
        let lines = (0..USER_DICTIONARY_MAX_WORDS + 50)
            .map(|index| format!("word{index:05}"))
            .collect::<Vec<_>>()
            .join("\n");
        // `word00000` contains digits, so every entry is dropped; the cap is exercised by a
        // letter-only list instead.
        assert!(UserDictionary::from_lines(&lines).is_empty());

        let lines = (0..USER_DICTIONARY_MAX_WORDS + 50)
            .map(|index| format!("word{}", to_letters(index)))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            UserDictionary::from_lines(&lines).len(),
            USER_DICTIONARY_MAX_WORDS
        );
    }

    fn to_letters(mut value: usize) -> String {
        let mut out = String::new();
        loop {
            out.push(char::from(b'a' + (value % 26) as u8));
            value /= 26;
            if value == 0 {
                return out;
            }
        }
    }
}
