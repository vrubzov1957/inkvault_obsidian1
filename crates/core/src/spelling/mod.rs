//! The spelling engine: window extraction, dictionary membership, edit-distance-1 candidates,
//! keyboard-layout candidates, the confidence formula and the two entry points
//! ([`propose`] for the popup, [`scan_document`] for the Linux highlight pass).
//!
//! Pure Rust by construction, and the boundary is enforced rather than merely intended
//! (handbook rule S1): this module tree must not import `gpui`, `rusqlite`, `tree_sitter*`, and it
//! must not read anything from the vault. Vault frequencies arrive through the
//! [`VaultFrequency`] trait, and non-prose exclusions arrive as precomputed ranges. The only
//! dependency it does take is `spellbook`, and only from [`dictionaries`] (rule S2).
//!
//! The engine is deterministic (handbook §7.10): no clocks, no randomness, no iteration over a
//! `HashMap` in a way that can reach a result, and no dependence on [`cache::TokenCache`] state —
//! the cache only stores facts that the dictionary already fixed.

pub mod abbreviations;
pub mod cache;
pub mod candidates;
pub mod case;
pub mod dictionaries;
pub mod layout;
pub mod oov;
pub mod policy;
pub mod proposal;
pub mod score;
pub mod token;
pub mod user_dict;

pub use abbreviations::{Abbreviations, SEED as ABBREVIATION_SEED};
pub use cache::{Candidate, EditKind, TokenCache, TokenFacts};
pub use candidates::capitalize;
pub use case::{case_correction, line_prefix_opens_block, starts_sentence};
pub use dictionaries::{
    Dictionaries, DictionaryError, DictionaryStatus, dictionaries, fingerprint, status,
};
pub use layout::{QueryTokenClass, classify_token, keyboard_layout_token, wrong_layout_word};
pub use oov::is_oov;
pub use policy::{
    ABBREVIATION_MAX_ENTRIES, ABBREVIATION_MAX_EXPANSION_CHARS, ABBREVIATION_MAX_KEY_CHARS,
    ABBREVIATION_MIN_KEY_CHARS, ABBREVIATION_SCORE_PERMILLE, ALL_CAPS_MIN_LETTERS, AMBIGUITY_LIMIT,
    AUTOCORRECT_CONFIDENCE_MIN_PERMILLE, CASE_FIX_SCORE_PERMILLE, EDIT_POINTS_OTHER,
    EDIT_POINTS_STRUCTURAL, LAYOUT_SCORE_PERMILLE, MAX_SUGGESTIONS, ORDERED_MARKER_MAX_DIGITS,
    PLATFORM_GUESS_DEPTH, SCAN_MAX_RANGES, SCAN_SUGGESTION_WORDS, SOURCE_VAULT_DF_EXCLUDE,
    TOKEN_CACHE_ENTRIES, TOKEN_MAX_CHARS, TOKEN_MIN_CHARS, WEIGHT_EDIT, WEIGHT_FREQUENCY,
    WEIGHT_UNIQUE, WINDOW_MAX_BYTES, WINDOW_MAX_TOKENS,
};
pub use proposal::{
    NoVaultFrequency, ScanResult, SpellingInput, SpellingProposal, TableFrequency, TokenChange,
    VaultFrequency, propose, propose_with_threshold, scan_document, vocab_key,
};
pub use score::{Ambiguity, frequency_points, score_permille};
pub use token::{Script, Token, Window, extract_window, scan_tokens};
pub use user_dict::{UserDictError, UserDictionary};
