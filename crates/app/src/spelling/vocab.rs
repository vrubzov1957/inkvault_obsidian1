//! The one adapter between the engine's [`VaultFrequency`] trait and the vault's index.
//!
//! The newtype is not decoration: `VaultFrequency` is declared in `inkvault-core` and
//! `TermFrequencyReader` is declared in `inkvault-search-index`, so neither is local to this crate
//! and a direct `impl` is rejected by the orphan rule. Handbook §8.3 names the wrapper for exactly
//! this reason.
//!
//! Nothing else in `app` may read frequencies. The engine asks a question about a *word*, never
//! about a document, and the answer travels through this type so that "where does the vault come
//! into the spelling decision" has one answer that can be read in one screen.

use inkvault_core::spelling::VaultFrequency;
use inkvault_search_index::TermFrequencyReader;

/// A vault's document frequencies, as the spelling engine asks for them.
pub struct VocabFrequency(pub TermFrequencyReader);

impl VaultFrequency for VocabFrequency {
    fn document_frequency(&self, vocab_key: &str) -> u32 {
        self.0.document_frequency(vocab_key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A reader over a path that is not a database must be an error, and the engine must never see
    /// one: the worker treats `Err` as "no frequencies at all" rather than as a frequency of zero
    /// for everything, so the two are not the same thing and this test keeps them apart.
    #[test]
    fn a_reader_over_a_non_database_is_refused_before_the_engine_sees_it() {
        let path = std::env::temp_dir().join("inkvault-spelling-vocab-not-a-db");
        std::fs::write(&path, b"not a database").expect("write");
        let opened = TermFrequencyReader::open(&path);
        let _ = std::fs::remove_file(&path);
        assert!(opened.is_err(), "a non-database is a caller mistake");
    }

    #[test]
    fn the_newtype_answers_zero_when_the_index_has_no_vocabulary() {
        // A zero-byte file is how SQLite spells "an empty database", and the reader opens read-only,
        // so it cannot create the file itself: writing it first is what makes this the case it says
        // it is (an index that exists but has no vocabulary) rather than a missing file, which is a
        // different error.
        let path = std::env::temp_dir().join("inkvault-spelling-vocab-empty.sqlite");
        std::fs::write(&path, b"").expect("write");
        let reader = TermFrequencyReader::open(&path).expect("an empty file opens as a database");
        let frequency = VocabFrequency(reader);
        assert_eq!(frequency.document_frequency("через"), 0);
        let _ = std::fs::remove_file(&path);
    }
}
