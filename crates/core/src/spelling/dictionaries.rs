//! The one module in the whole workspace that calls `spellbook` (handbook rule S2), and the one
//! place where the bundled dictionaries are loaded.
//!
//! Loading is a `OnceLock` holding the *result*, so a failed load is a permanent, observable state
//! rather than a retry loop: handbook §20.3 forbids automatic retry for an irreversible condition.
//! That global is the subsystem's only piece of shared state and it is immutable after
//! initialisation (rule S3, handbook §9.6), which is why it is a documented exception to the
//! "no global mutable state" rule rather than a violation of it.
//!
//! Loading is also deliberately *not* done on the UI thread: `Dictionary::new` parses a 3.5 MB word
//! list, which takes tens to hundreds of milliseconds. `app` calls [`dictionaries`] from the
//! `inkvault-spelling` worker thread only, and reads [`status`] — which never blocks — from the UI.

use super::token::Script;
use crate::spelling::policy::TOKEN_MAX_CHARS;
use std::sync::OnceLock;

/// BLAKE3 of the bundled files, as recorded in `crates/core/data/spelling/SOURCES.toml`.
///
/// `crates/core/tests/spelling_data.rs` checks these constants against the embedded bytes *and*
/// against the hashes written in `SOURCES.toml`, so the human-readable record and the machine's
/// expectation cannot drift apart without a test failing.
pub const RU_AFF_BLAKE3: &str = "678217d4e75db72ddd2964e82977b0a5566c715ac982fe7fc1f5bf7f0734dd2f";
pub const RU_DIC_BLAKE3: &str = "fc665054353ac60e20f0e6e463a118d729bd76ddae412a6f3d0390a2ccd981c5";
pub const EN_AFF_BLAKE3: &str = "77a6095abf5f7bb99a636ced5b759298fe5dbe491cfa416353dac81196ee1376";
pub const EN_DIC_BLAKE3: &str = "7ee7bf8fbfac076cd61c04a513ed3ab7f8e2617532423c9f75b6366b006ecdaf";

#[cfg(feature = "spelling-ru")]
const RU_AFF: &[u8] = include_bytes!("../../data/spelling/ru_RU.aff");
#[cfg(feature = "spelling-ru")]
const RU_DIC: &[u8] = include_bytes!("../../data/spelling/ru_RU.dic");
#[cfg(feature = "spelling-en")]
const EN_AFF: &[u8] = include_bytes!("../../data/spelling/en_US.aff");
#[cfg(feature = "spelling-en")]
const EN_DIC: &[u8] = include_bytes!("../../data/spelling/en_US.dic");

/// Why a dictionary could not be used. Both variants are terminal (handbook §12.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DictionaryError {
    /// The embedded bytes do not hash to the recorded BLAKE3. The binary is not the one this source
    /// describes, so nothing about it is trusted.
    Checksum { lang: &'static str },
    /// The checksum matched but `spellbook` could not compile the affix/word pair.
    Parse { lang: &'static str, message: String },
}

impl std::fmt::Display for DictionaryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Checksum { lang } => write!(f, "{lang} dictionary failed its checksum"),
            Self::Parse { lang, message } => {
                write!(f, "{lang} dictionary did not compile: {message}")
            }
        }
    }
}

impl std::error::Error for DictionaryError {}

/// What the UI is allowed to know about the dictionaries (handbook §8.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DictionaryStatus {
    /// Not initialised yet. Requests are not sent while this is the answer.
    Loading,
    /// Ready. The fingerprint names the exact byte set that was loaded.
    Ready { fingerprint: String },
    /// Terminal failure.
    Failed(DictionaryError),
}

/// The loaded dictionaries. A language whose Cargo feature is off is `None` (handbook §18.3), and a
/// `None` language reports no membership rather than a negative one.
pub struct Dictionaries {
    ru: Option<spellbook::Dictionary>,
    en: Option<spellbook::Dictionary>,
}

impl Dictionaries {
    /// A dictionary set with no languages, for tests that only exercise cache mechanics.
    #[cfg(test)]
    pub(crate) fn empty_for_tests() -> Self {
        Self { ru: None, en: None }
    }

    /// Whether `word` is a word of `script`'s language.
    ///
    /// `None` means the language is not part of this build at all; the caller must then leave the
    /// token alone rather than treat it as misspelled.
    #[must_use]
    pub fn membership(&self, script: Script, word: &str) -> Option<bool> {
        match script {
            Script::Latin => self.en.as_ref().map(|dict| dict.check(word)),
            Script::Cyrillic => self.ru.as_ref().map(|dict| dict.check(word)),
        }
    }

    /// [`Self::membership`] with "unavailable" folded into "accepted", i.e. "do not touch it".
    #[must_use]
    pub fn accepts(&self, script: Script, word: &str) -> bool {
        self.membership(script, word).unwrap_or(true)
    }

    /// Whether the language for `script` is compiled into this build.
    #[must_use]
    pub fn ships(&self, script: Script) -> bool {
        match script {
            Script::Latin => self.en.is_some(),
            Script::Cyrillic => self.ru.is_some(),
        }
    }

    /// The corrections `spellbook` itself would offer, capped by the caller.
    ///
    /// Phase 1 does not use this for the popup — the DL-1 generator with a `check` filter is the
    /// contract (decision D1) — but the Linux highlight pass uses it as a last resort for a word the
    /// generator found nothing for.
    #[must_use]
    pub fn suggestions(&self, script: Script, word: &str, limit: usize) -> Vec<String> {
        let dict = match script {
            Script::Latin => self.en.as_ref(),
            Script::Cyrillic => self.ru.as_ref(),
        };
        let Some(dict) = dict else {
            return Vec::new();
        };
        let mut out = Vec::new();
        dict.suggest(word, &mut out);
        out.retain(|candidate| {
            !candidate.is_empty()
                && candidate != word
                && candidate.chars().count() <= TOKEN_MAX_CHARS
                && script_matches(script, candidate)
        });
        out.truncate(limit);
        out
    }
}

/// True when every character of `word` belongs to `script`.
///
/// Used to keep a correction from crossing languages: a Cyrillic dictionary must not answer for a
/// Latin word, and `spellbook`'s own `suggest` does not know that.
#[must_use]
pub fn script_matches(script: Script, word: &str) -> bool {
    !word.is_empty()
        && word.chars().all(|ch| match script {
            Script::Latin => ch.is_ascii_alphabetic(),
            Script::Cyrillic => matches!(ch as u32, 0x0410..=0x044F | 0x0401 | 0x0451),
        })
}

static DICTIONARIES: OnceLock<Result<Dictionaries, DictionaryError>> = OnceLock::new();

/// The loaded dictionaries, initialising on first use. **Blocks** until the first initialisation
/// finishes, so it must only be called from a worker thread.
pub fn dictionaries() -> Result<&'static Dictionaries, &'static DictionaryError> {
    DICTIONARIES.get_or_init(load).as_ref()
}

/// Non-blocking status for the UI (handbook §8.1).
#[must_use]
pub fn status() -> DictionaryStatus {
    match DICTIONARIES.get() {
        None => DictionaryStatus::Loading,
        Some(Ok(dictionaries)) => DictionaryStatus::Ready {
            fingerprint: fingerprint(dictionaries),
        },
        Some(Err(error)) => DictionaryStatus::Failed(error.clone()),
    }
}

/// The BLAKE3 of the loaded dictionary byte set, as lowercase hex.
///
/// The hash covers each language's `aff` followed by its `dic`, prefixed by a tag, in a fixed order
/// (Russian then English). Because it is taken over the *bytes that were actually verified*, two
/// builds that ship different languages cannot report the same fingerprint.
#[must_use]
pub fn fingerprint(dictionaries: &Dictionaries) -> String {
    let mut hasher = blake3::Hasher::new();
    if dictionaries.ru.is_some() {
        hasher.update(b"ru_RU.aff");
        #[cfg(feature = "spelling-ru")]
        hasher.update(RU_AFF);
        hasher.update(b"ru_RU.dic");
        #[cfg(feature = "spelling-ru")]
        hasher.update(RU_DIC);
    }
    if dictionaries.en.is_some() {
        hasher.update(b"en_US.aff");
        #[cfg(feature = "spelling-en")]
        hasher.update(EN_AFF);
        hasher.update(b"en_US.dic");
        #[cfg(feature = "spelling-en")]
        hasher.update(EN_DIC);
    }
    hasher.finalize().to_hex().to_string()
}

fn load() -> Result<Dictionaries, DictionaryError> {
    #[cfg(feature = "spelling-ru")]
    let ru = Some(compile(
        "ru_RU",
        RU_AFF,
        RU_DIC,
        RU_AFF_BLAKE3,
        RU_DIC_BLAKE3,
    )?);
    #[cfg(not(feature = "spelling-ru"))]
    let ru = None;

    #[cfg(feature = "spelling-en")]
    let en = Some(compile(
        "en_US",
        EN_AFF,
        EN_DIC,
        EN_AFF_BLAKE3,
        EN_DIC_BLAKE3,
    )?);
    #[cfg(not(feature = "spelling-en"))]
    let en = None;

    Ok(Dictionaries { ru, en })
}

/// Verify one language's bytes and compile them.
///
/// `spellbook::Dictionary::new` is the documented constructor for the default hasher, and it takes
/// the affix and word-list files as `&str` — which is why the checksum is checked first: a corrupted
/// byte would otherwise surface as a confusing parse error instead of "the binary is wrong".
#[cfg(any(feature = "spelling-ru", feature = "spelling-en"))]
fn compile(
    lang: &'static str,
    aff: &'static [u8],
    dic: &'static [u8],
    aff_hash: &str,
    dic_hash: &str,
) -> Result<spellbook::Dictionary, DictionaryError> {
    if blake3::hash(aff).to_hex().as_str() != aff_hash
        || blake3::hash(dic).to_hex().as_str() != dic_hash
    {
        return Err(DictionaryError::Checksum { lang });
    }
    let aff = utf8(aff, lang)?;
    let dic = utf8(dic, lang)?;
    spellbook::Dictionary::new(aff, dic).map_err(|error| DictionaryError::Parse {
        lang,
        message: error.to_string(),
    })
}

#[cfg(any(feature = "spelling-ru", feature = "spelling-en"))]
fn utf8(bytes: &'static [u8], lang: &'static str) -> Result<&'static str, DictionaryError> {
    // A byte-order mark is not part of the dictionary grammar; strip it rather than fail on it, the
    // way `spellbook`'s own loader does.
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    std::str::from_utf8(bytes).map_err(|error| DictionaryError::Parse {
        lang,
        message: format!("not UTF-8: {error}"),
    })
}

// `Dictionaries` is shared by every thread of the subsystem through the `OnceLock`, so both markers
// are load-bearing: without them the `OnceLock` would not compile, and the failure would be a
// confusing one at the use site instead of here.
const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Dictionaries>();
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bundled_dictionary_accepts_its_own_words_and_rejects_a_typo() {
        let Ok(dicts) = dictionaries() else {
            panic!("the default feature set ships both languages");
        };
        assert_eq!(dicts.membership(Script::Latin, "through"), Some(true));
        assert_eq!(dicts.membership(Script::Latin, "throuhg"), Some(false));
        assert_eq!(dicts.membership(Script::Cyrillic, "через"), Some(true));
        assert_eq!(dicts.membership(Script::Cyrillic, "тчерез"), Some(false));
    }

    #[test]
    fn a_capitalised_form_of_a_known_word_is_accepted_by_the_dictionary_itself() {
        let dicts = dictionaries().expect("dictionaries");
        // The engine checks the lowercase form *and* its capitalised variant (handbook §7.3), but the
        // dictionary already accepts a leading capital for an ordinary word.
        assert_eq!(dicts.membership(Script::Cyrillic, "Через"), Some(true));
    }

    #[test]
    fn the_status_is_ready_once_loaded_and_the_fingerprint_is_stable() {
        let dicts = dictionaries().expect("dictionaries");
        let expected = fingerprint(dicts);
        let DictionaryStatus::Ready { fingerprint } = status() else {
            panic!("loading has happened by now");
        };
        assert_eq!(fingerprint, expected);
        assert_eq!(fingerprint.len(), 64);
    }

    #[test]
    fn suggestions_stay_inside_the_script() {
        let dicts = dictionaries().expect("dictionaries");
        for candidate in dicts.suggestions(Script::Cyrillic, "тчерез", 10) {
            assert!(
                script_matches(Script::Cyrillic, &candidate),
                "{candidate} crossed the script boundary"
            );
        }
    }
}
