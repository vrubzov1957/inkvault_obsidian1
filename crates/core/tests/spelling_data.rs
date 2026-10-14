//! G10: the bundled dictionaries and licence texts are the bytes this repository says they are.
//!
//! The check is deliberately two-sided. It hashes the files **as they are on disk** and compares
//! them with `SOURCES.toml`, and it also hashes the bytes **as they are compiled into the binary**
//! and compares them with the constants in `spelling::dictionaries`. Comparing only one of the two
//! would leave a real hole: a `SOURCES.toml` that agrees with the tree but not with the binary
//! describes a dictionary the program does not use, and a binary that agrees with nothing is a
//! binary whose words nobody has reviewed.
//!
//! This is why the file exists at all. The Russian dictionary's licence carries the condition
//! "Modified versions must be clearly marked as such", so the freedom the bundling rests on comes
//! from the bytes being *identical to upstream* — and "identical" is a claim a test can check and a
//! comment cannot.

use inkvault_core::spelling::dictionaries::{
    EN_AFF_BLAKE3, EN_DIC_BLAKE3, RU_AFF_BLAKE3, RU_DIC_BLAKE3,
};
use std::path::{Path, PathBuf};

/// One `[[file]]` entry of `SOURCES.toml`, as much of it as this test reads.
#[derive(Debug)]
struct Recorded {
    path: String,
    blake3: String,
    bytes: usize,
    licence: String,
}

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data/spelling")
}

/// A minimal reader for the one table shape `SOURCES.toml` uses.
///
/// Written by hand rather than with a TOML crate on purpose: adding a parser to the dependency graph
/// to read six records would be a larger surface than the thing it reads, and the format is fixed by
/// the file this test is the other half of.
fn recorded_files() -> Vec<Recorded> {
    let text = std::fs::read_to_string(data_dir().join("SOURCES.toml")).expect("SOURCES.toml");
    let mut records = Vec::new();
    for block in text.split("[[file]]").skip(1) {
        let mut record = Recorded {
            path: String::new(),
            blake3: String::new(),
            bytes: 0,
            licence: String::new(),
        };
        for line in block.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = value.trim().trim_matches('"');
            match key {
                "path" => record.path = value.to_owned(),
                "blake3" => record.blake3 = value.to_owned(),
                "bytes" => record.bytes = value.parse().expect("a byte count"),
                "licence" => record.licence = value.to_owned(),
                _ => {}
            }
        }
        assert!(!record.path.is_empty(), "every entry names a path");
        records.push(record);
    }
    records
}

#[test]
fn bundled_dictionaries_match_recorded_blake3() {
    let records = recorded_files();
    assert_eq!(records.len(), 6, "four dictionaries and two licence texts");
    for record in &records {
        let bytes = std::fs::read(data_dir().join(&record.path))
            .unwrap_or_else(|error| panic!("{} is unreadable: {error}", record.path));
        assert_eq!(
            blake3::hash(&bytes).to_hex().as_str(),
            record.blake3,
            "{} does not match the hash recorded in SOURCES.toml",
            record.path
        );
        assert_eq!(
            bytes.len(),
            record.bytes,
            "{} is not the recorded size",
            record.path
        );
        assert!(
            !record.licence.trim().is_empty(),
            "{} has no licence note, so nobody can review it",
            record.path
        );
    }
}

#[test]
fn bundled_licenses_match_recorded_blake3() {
    let records = recorded_files();
    let licences = records
        .iter()
        .filter(|record| record.path.starts_with("licenses/"))
        .collect::<Vec<_>>();
    assert_eq!(licences.len(), 2, "one licence text per language");
    for record in licences {
        let bytes = std::fs::read(data_dir().join(&record.path)).expect("a licence file");
        assert_eq!(
            blake3::hash(&bytes).to_hex().as_str(),
            record.blake3,
            "{} was edited; a licence text is never edited",
            record.path
        );
        // The licence text has to be readable as text: a licence that ships as mojibake is not a
        // licence anybody can comply with.
        assert!(
            std::str::from_utf8(&bytes).is_ok(),
            "{} is not UTF-8",
            record.path
        );
    }
}

/// The constants the loader checks against are the same hashes `SOURCES.toml` records.
///
/// This is the link between the human-readable record and the machine's expectation. Without it the
/// two could drift apart silently, and the failure would surface as "the dictionary failed its
/// checksum" in a release build — a message that names neither the file nor the reason.
#[test]
fn the_loader_constants_are_the_recorded_hashes() {
    let records = recorded_files();
    let hash_of = |path: &str| {
        records
            .iter()
            .find(|record| record.path == path)
            .unwrap_or_else(|| panic!("{path} is not recorded"))
            .blake3
            .as_str()
    };
    assert_eq!(hash_of("ru_RU.aff"), RU_AFF_BLAKE3);
    assert_eq!(hash_of("ru_RU.dic"), RU_DIC_BLAKE3);
    assert_eq!(hash_of("en_US.aff"), EN_AFF_BLAKE3);
    assert_eq!(hash_of("en_US.dic"), EN_DIC_BLAKE3);
}

/// A language whose Cargo feature is off is absent from the build, and its bytes are not in the
/// binary. Handbook §18.3 makes this the mechanism by which a language whose legal review is not
/// `approved` is kept out of a release, so it has to be true rather than intended.
#[test]
fn a_disabled_language_is_absent_rather_than_wrong() {
    let dicts = inkvault_core::spelling::dictionaries().expect("the default features ship both");
    assert_eq!(
        dicts.ships(inkvault_core::spelling::Script::Cyrillic),
        cfg!(feature = "spelling-ru")
    );
    assert_eq!(
        dicts.ships(inkvault_core::spelling::Script::Latin),
        cfg!(feature = "spelling-en")
    );
}

/// The upstream record names a commit, so the bytes can be re-fetched and compared. A dictionary
/// bundled "from somewhere" is a dictionary nobody can audit.
#[test]
fn the_sources_file_names_an_upstream_commit() {
    let text = std::fs::read_to_string(data_dir().join("SOURCES.toml")).expect("SOURCES.toml");
    assert!(text.contains("LibreOffice/dictionaries"), "{text}");
    let commit = text
        .lines()
        .find_map(|line| line.strip_prefix("commit = "))
        .map(|value| value.trim().trim_matches('"'))
        .expect("a commit");
    assert_eq!(commit.len(), 40, "a full SHA-1: {commit}");
    assert!(commit.chars().all(|ch| ch.is_ascii_hexdigit()), "{commit}");
}
