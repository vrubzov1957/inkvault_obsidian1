//! System spell checking through `NSSpellChecker`, in this process.
//!
//! Until iteration 84 the macOS backend wrote the text to a temporary file and ran
//! `/usr/bin/osascript -l JavaScript` with a JXA script that imported AppKit and drove the same
//! checker. Measured on the reader's machine, that launch alone costs **331 ms** before a single
//! word is examined — so the incremental scan added in iteration 82 could not make the pass faster,
//! because the floor was never the scan. This module removes the launch: the checker is a shared
//! AppKit object, the call is synchronous, and a pass costs a dictionary lookup.
//!
//! The algorithm is the JXA bridge's, deliberately unchanged, because the reader's notes are mixed
//! Russian and English and the rules that make that work are not obvious:
//!
//! * AppKit's whole-document automatic language identification settles on one dominant language,
//!   which flags every word of the other script. It is turned off.
//! * The text is partitioned into runs of one Unicode script, and each run is checked against every
//!   installed dictionary for that script.
//! * A token counts as misspelled only where **every** dictionary for the run agrees — the
//!   intersection, not the union.
//! * Corrections are fetched per distinct flagged word, deduplicated and bounded, because the
//!   right-click menu sizes itself from them before it is built.
//!
//! Ranges stay in UTF-16 code units, which is what `SpellcheckScan` documents and what the worker
//! converts to source offsets — `NSSpellChecker` speaks nothing else.
//!
//! This is the third module in the workspace allowed to use `unsafe` (ADR-0043, ADR-0115). The
//! allowance is a single FFI boundary: every `unsafe` expression here is a call into the `objc2`
//! bindings this workspace already links, and no pointer outlives the statement that made it.

#![allow(unsafe_code)]

use crate::spellcheck::SpellcheckScan;
use inkvault_core::spelling::{MAX_SUGGESTIONS, SCAN_MAX_RANGES, SCAN_SUGGESTION_WORDS};
use objc2_app_kit::NSSpellChecker;
use objc2_foundation::{NSArray, NSRange, NSString};
use std::ptr;

// The three caps this module used to state for itself are `SCAN_MAX_RANGES`,
// `SCAN_SUGGESTION_WORDS` and `MAX_SUGGESTIONS` from `inkvault_core::spelling::policy` (iteration
// 87, item 10). They were three of five copies of three numbers — the worker and the app's own
// suggestion list held the other two — and the reason they must be one number is the same in every
// module: "a document that is nothing but typos cannot turn one pass into unbounded dictionary
// work" is a property of the *pass*, not of the layer that happens to enforce it.

/// The Unicode script a run of text is written in, which is what selects the dictionaries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Script {
    Cyrillic,
    Latin,
}

/// One whole-document pass, inside an autorelease pool.
///
/// The pool is **here**, at the FFI boundary, and not in the worker loop that calls it, for two
/// reasons. Every AppKit call this thread will ever make goes through this module, so a pool at this
/// edge covers all of them including calls added later; and the worker also does pure-Rust work (the
/// incremental window, the claim filter, the offset conversion) that has nothing to release, so a pool
/// around the whole pass would hold every object of that work alive for no reason.
///
/// Without it the pass leaks: `NSSpellChecker` autoreleases the strings, arrays, XPC client contexts
/// and semaphores it makes, and a `std::thread` has no pool to drain them — they wait for a thread that
/// lives as long as the application. Measured on the reader's machine after three days: 1 122 651
/// `NSTaggedPointerStringCStringContainer`, 19 503 `NSXPCSpellServerClientContext` and 4 162
/// undrained pool blocks (`docs/working/inkvault-iteration-108-worklog-leak-audit.md` §4). `objc2::rc::autoreleasepool` is a
/// safe wrapper — it adds no `unsafe` to this module's audited allowance (ADR-0043, ADR-0115), and the
/// rule that a background AppKit call owns a pool at this boundary is ADR-0236.
pub(super) fn scan(text: &str) -> Result<SpellcheckScan, String> {
    objc2::rc::autoreleasepool(|_pool| scan_in_pool(text))
}

fn scan_in_pool(text: &str) -> Result<SpellcheckScan, String> {
    if text.is_empty() {
        return Ok(SpellcheckScan::default());
    }
    let checker = NSSpellChecker::sharedSpellChecker();
    // One dominant language for the whole document is exactly what a mixed-script note cannot use.
    checker.setAutomaticallyIdentifiesLanguages(false);

    let preferred = strings(&checker.userPreferredLanguages());
    let available = strings(&checker.availableLanguages());
    if available.is_empty() {
        return Err("macOS reports no installed spell-check languages".into());
    }

    // UTF-16 is the checker's own unit, and the ranges it answers with are indices into this array.
    let units = text.encode_utf16().collect::<Vec<_>>();
    let mut ranges = Vec::new();
    for (start, end, script) in script_runs(&units) {
        if ranges.len() >= SCAN_MAX_RANGES {
            break;
        }
        let mut agreed: Option<Vec<(usize, usize)>> = None;
        for language in languages_for_script(script, &preferred, &available) {
            let Some(found) = check_run(&checker, &units, start, end, &language) else {
                continue;
            };
            agreed = Some(match agreed {
                None => found,
                Some(previous) => previous
                    .into_iter()
                    .filter(|range| found.contains(range))
                    .collect(),
            });
            if agreed.as_ref().is_some_and(Vec::is_empty) {
                break;
            }
        }
        for (location, length) in agreed.unwrap_or_default() {
            if ranges.len() >= SCAN_MAX_RANGES {
                break;
            }
            ranges.push(location..location.saturating_add(length));
        }
    }

    let suggestions = document_suggestions(&checker, &units, &ranges, &preferred, &available);
    Ok(SpellcheckScan {
        ranges,
        suggestions,
    })
}

/// One run against one dictionary, as absolute UTF-16 ranges into the whole document.
///
/// `None` means the checker refused the language (`setLanguage` answers `false` for a dictionary
/// the system does not have), which is not a misspelling and must not be intersected as one.
fn check_run(
    checker: &NSSpellChecker,
    units: &[u16],
    start: usize,
    end: usize,
    language: &str,
) -> Option<Vec<(usize, usize)>> {
    let language = NSString::from_str(language);
    if !checker.setLanguage(&language) {
        return None;
    }
    let segment_text = String::from_utf16_lossy(units.get(start..end)?);
    if segment_text.is_empty() {
        return Some(Vec::new());
    }
    let segment = NSString::from_str(&segment_text);
    let length = segment.length();
    let mut found = Vec::new();
    let mut offset = 0usize;
    while offset < length && found.len() < SCAN_MAX_RANGES {
        // The only unsafe call in this function: the last argument is an out-parameter for the word
        // count, and passing null is what the bridge did too. No pointer is retained.
        let range = unsafe {
            checker.checkSpellingOfString_startingAt_language_wrap_inSpellDocumentWithTag_wordCount(
                &segment,
                offset as isize,
                Some(&language),
                false,
                0,
                ptr::null_mut(),
            )
        };
        // The same stop condition the bridge used: a zero-length answer, or one that does not
        // advance past the offset that produced it, would spin forever.
        if range.length == 0 || range.location < offset || range.location >= length {
            break;
        }
        found.push((start + range.location, range.length));
        offset = range.location + range.length;
    }
    Some(found)
}

/// Corrections for the words this pass flagged, one entry per distinct word.
fn document_suggestions(
    checker: &NSSpellChecker,
    units: &[u16],
    ranges: &[std::ops::Range<usize>],
    preferred: &[String],
    available: &[String],
) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for range in ranges {
        if out.len() >= SCAN_SUGGESTION_WORDS {
            break;
        }
        let Some(word) = units
            .get(range.start..range.end)
            .and_then(|slice| String::from_utf16(slice).ok())
        else {
            continue;
        };
        if word.is_empty() || out.iter().any(|(seen, _)| seen == &word) {
            continue;
        }
        let guesses = guesses_for_word(checker, &word, preferred, available);
        out.push((word, guesses));
    }
    out
}

fn guesses_for_word(
    checker: &NSSpellChecker,
    word: &str,
    preferred: &[String],
    available: &[String],
) -> Vec<String> {
    let script = word
        .encode_utf16()
        .next()
        .and_then(script_of_unit)
        .unwrap_or(Script::Latin);
    let native_word = NSString::from_str(word);
    let range = NSRange {
        location: 0,
        length: word.encode_utf16().count(),
    };
    let mut out = Vec::new();
    for language in languages_for_script(script, preferred, available) {
        let language = NSString::from_str(&language);
        let Some(guesses) = checker.guessesForWordRange_inString_language_inSpellDocumentWithTag(
            range,
            &native_word,
            Some(&language),
            0,
        ) else {
            continue;
        };
        for guess in strings(&guesses) {
            if !guess.is_empty() && !out.contains(&guess) {
                out.push(guess);
            }
            if out.len() >= MAX_SUGGESTIONS {
                return out;
            }
        }
    }
    out
}

/// The document split into runs of one script, in UTF-16 offsets.
fn script_runs(units: &[u16]) -> Vec<(usize, usize, Script)> {
    let mut runs = Vec::new();
    let mut active: Option<(Script, usize)> = None;
    for (index, unit) in units.iter().enumerate() {
        let Some(script) = script_of_unit(*unit) else {
            continue;
        };
        match active {
            None => active = Some((script, index)),
            Some((current, start)) if current != script => {
                runs.push((start, index, current));
                active = Some((script, index));
            }
            Some(_) => {}
        }
    }
    if let Some((script, start)) = active {
        runs.push((start, units.len(), script));
    }
    runs
}

fn script_of_unit(unit: u16) -> Option<Script> {
    match unit {
        0x0400..=0x052F | 0x2DE0..=0x2DFF | 0xA640..=0xA69F => Some(Script::Cyrillic),
        0x0041..=0x005A | 0x0061..=0x007A | 0x00C0..=0x024F | 0x1E00..=0x1EFF => {
            Some(Script::Latin)
        }
        _ => None,
    }
}

/// The installed dictionaries that can judge a run of this script, best first.
///
/// The user's preferred languages win; the installed list is the fallback, because a system can
/// prefer a language it has no dictionary for.
fn languages_for_script(script: Script, preferred: &[String], available: &[String]) -> Vec<String> {
    let matches = |language: &String| {
        let cyrillic = is_cyrillic_language(language);
        (script == Script::Cyrillic) == cyrillic
    };
    let preferred_matches = preferred
        .iter()
        .filter(|l| matches(l))
        .cloned()
        .collect::<Vec<_>>();
    let source = if preferred_matches.is_empty() {
        available
            .iter()
            .filter(|l| matches(l))
            .cloned()
            .collect::<Vec<_>>()
    } else {
        preferred_matches
    };
    let mut out: Vec<String> = Vec::with_capacity(source.len());
    for language in source {
        if !out.contains(&language) {
            out.push(language);
        }
    }
    out
}

fn is_cyrillic_language(tag: &str) -> bool {
    let primary = tag
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(
        primary.as_str(),
        "ru" | "uk" | "be" | "bg" | "mk" | "sr" | "kk" | "ky" | "tt" | "mn"
    )
}

fn strings(array: &NSArray<NSString>) -> Vec<String> {
    (0..array.count())
        .map(|index| array.objectAtIndex(index).to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_runs_split_at_the_script_change() {
        let units = "привет hello мир".encode_utf16().collect::<Vec<_>>();
        let runs = script_runs(&units);
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0].2, Script::Cyrillic);
        assert_eq!(runs[1].2, Script::Latin);
        assert_eq!(runs[2].2, Script::Cyrillic);
        // The runs must cover the script-bearing characters without overlapping.
        assert!(runs[0].0 < runs[0].1 && runs[0].1 <= runs[1].0);
        assert!(runs[1].1 <= runs[2].0);
    }

    #[test]
    fn a_cyrillic_dictionary_is_not_offered_to_latin_text() {
        let preferred = vec!["en-US".to_owned(), "ru-RU".to_owned()];
        assert_eq!(
            languages_for_script(Script::Cyrillic, &preferred, &[]),
            vec!["ru-RU".to_owned()]
        );
        assert_eq!(
            languages_for_script(Script::Latin, &preferred, &[]),
            vec!["en-US".to_owned()]
        );
    }

    /// The real thing, through AppKit: a misspelling is found and a correct word is not.
    ///
    /// This is the test the JXA bridge could never have: it exercises the FFI boundary itself, so a
    /// wrong method, a wrong range unit or a checker that refuses the language fails here instead of
    /// silently underlining nothing.
    /// The shared checker is only meaningful when the host has a working spell service. The GitHub
    /// macOS runner reports installed languages but flags nothing, not even `привт`; a probe that
    /// returns no ranges there is the environment, not a regression. `CI` is the only place this is
    /// accepted, so the test still runs — and fails on a real miss — on a developer machine.
    fn runner_has_no_spell_service(probe: &str) -> bool {
        if std::env::var_os("CI").is_none() {
            return false;
        }
        let empty = scan(probe).is_ok_and(|scan| scan.ranges.is_empty());
        if empty {
            eprintln!(
                "skipping: this CI host's system spell service flags no misspelling in {probe:?}"
            );
        }
        empty
    }

    #[test]
    fn the_shared_checker_flags_a_typo_and_accepts_a_word() {
        if runner_has_no_spell_service("привт") {
            return;
        }
        let clean = scan("привет мир").expect("the shared checker answers");
        assert!(clean.ranges.is_empty(), "no typo here: {:?}", clean.ranges);

        let typo = scan("привт мир").expect("the shared checker answers");
        assert_eq!(typo.ranges.len(), 1, "exactly one typo: {:?}", typo.ranges);
        assert!(
            !typo.suggestions.is_empty(),
            "the flagged word must come back with corrections"
        );
    }
}
