//! The engine's invariants, checked against generated input (handbook §15.2).
//!
//! Every property here is stated over an *arbitrary* string or token rather than over the handbook's
//! worked examples, because the examples are already pinned by unit tests and what they cannot show
//! is the case nobody thought of: a combining mark at a window edge, a token that is exactly the
//! budget, a candidate that happens to be reachable two ways at once.
//!
//! The DL-1 reference implementation lives here and is written from the definition, not shared with
//! the engine: a reference that calls the thing it is checking proves nothing. Handbook §15.2 asks
//! for exactly that, and for it to cost no new dependency.

use inkvault_core::{
    DocumentId, SourceOffset,
    markdown::non_prose_ranges,
    spelling::{
        Script, SpellingInput, TableFrequency, TokenCache, UserDictionary, VaultFrequency,
        candidates, dictionaries, extract_window, policy, propose, score_permille,
    },
};
use proptest::prelude::*;
use std::ops::Range;

fn dicts() -> &'static inkvault_core::spelling::Dictionaries {
    dictionaries().expect("the default feature set ships both languages")
}

/// A frequency source over an explicit table, so the properties do not need a vault.
struct Frequencies(Vec<(String, u32)>);

impl VaultFrequency for Frequencies {
    fn document_frequency(&self, vocab_key: &str) -> u32 {
        self.0
            .iter()
            .find(|(key, _)| key == vocab_key)
            .map_or(0, |(_, value)| *value)
    }
}

/// Optimal string alignment distance: Damerau–Levenshtein restricted to adjacent transpositions.
///
/// This is the definition the generator claims to implement, so this is the function it has to agree
/// with. Written over `char` vectors rather than bytes because the engine's alphabet is a set of
/// letters, not a set of bytes.
fn reference_dl(left: &str, right: &str) -> usize {
    let a: Vec<char> = left.chars().collect();
    let b: Vec<char> = right.chars().collect();
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, value) in d[0].iter_mut().enumerate() {
        *value = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = best;
        }
    }
    d[a.len()][b.len()]
}

/// Text that can contain a word, a separator, a newline and a non-letter, in any arrangement.
fn arbitrary_text() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            Just("через ".to_owned()),
            Just("тчерез".to_owned()),
            Just("json".to_owned()),
            Just("Through".to_owned()),
            Just("\n".to_owned()),
            Just("`code`".to_owned()),
            Just("ёжик".to_owned()),
            Just("-".to_owned()),
            Just("  ".to_owned()),
            Just("😀".to_owned()),
            Just("е\u{0301}".to_owned()),
        ],
        0..8,
    )
    .prop_map(|parts| parts.concat())
}

/// A short token in one of the two scripts.
fn arbitrary_token() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            Just('а'),
            Just('б'),
            Just('ё'),
            Just('я'),
            Just('a'),
            Just('z'),
            Just('q'),
            Just('ю'),
        ],
        1..10,
    )
    .prop_map(|chars| chars.into_iter().collect::<String>())
}

proptest! {
    /// Handbook §15.2, first bullet: the window never splits a UTF-8 scalar.
    #[test]
    fn extract_window_never_splits_a_utf8_scalar(text in arbitrary_text()) {
        if let Some(window) = extract_window(&text) {
            prop_assert!(text.is_char_boundary(window.range.start), "{text:?}");
            prop_assert!(text.is_char_boundary(window.range.end), "{text:?}");
            for token in &window.tokens {
                prop_assert!(text.is_char_boundary(token.range.start), "{text:?}");
                prop_assert!(text.is_char_boundary(token.range.end), "{text:?}");
                prop_assert!(token.range.start < token.range.end, "{text:?}");
                prop_assert!(
                    window.range.start <= token.range.start && token.range.end <= window.range.end,
                    "a token outside its window: {text:?}"
                );
            }
        }
    }

    /// Handbook §15.2, second bullet: at most `WINDOW_MAX_TOKENS` tokens, all of one script.
    #[test]
    fn a_window_holds_at_most_five_tokens_of_one_script(text in arbitrary_text()) {
        if let Some(window) = extract_window(&text) {
            prop_assert!(window.tokens.len() <= policy::WINDOW_MAX_TOKENS);
            prop_assert!(!window.tokens.is_empty());
            prop_assert!(
                window.tokens.iter().all(|token| token.script == window.tokens[0].script),
                "a window crossed the script boundary: {text:?}"
            );
            prop_assert!(
                window.range.len() <= policy::WINDOW_MAX_BYTES,
                "the window exceeded the byte budget: {text:?}"
            );
        }
    }

    /// Handbook §15.2, third bullet: every candidate is one edit away, or a layout remap.
    ///
    /// The second half is not a loophole: the keyboard-layout alternative is generated by a physical
    /// key mapping (decision D21), and `gjlh` is nowhere near `порт` by edit distance. What the
    /// property pins is that nothing *else* sneaks into the list.
    #[test]
    fn every_candidate_is_one_edit_or_one_layout_remap_away(token in arbitrary_token()) {
        let script = if token.chars().all(|ch| ch.is_ascii_alphabetic()) {
            Script::Latin
        } else {
            Script::Cyrillic
        };
        let word = token.to_lowercase();
        let layout = inkvault_core::spelling::keyboard_layout_token(&word);
        for candidate in candidates::candidates_for(&token, script, dicts()) {
            let form = candidate.form.to_lowercase();
            let one_edit = reference_dl(&word, &form) == 1;
            let layout_remap = layout.as_deref() == Some(form.as_str());
            prop_assert!(
                one_edit || layout_remap,
                "{token:?} -> {:?} is neither one edit ({}) nor the layout alternative ({:?})",
                candidate.form,
                reference_dl(&word, &form),
                layout
            );
        }
    }

    /// Handbook §15.2, fourth bullet: `apply_case` is idempotent.
    #[test]
    fn apply_case_is_idempotent(source in arbitrary_token(), form in arbitrary_token()) {
        let once = candidates::apply_case(&source, &form);
        let twice = candidates::apply_case(&source, &once);
        prop_assert_eq!(once, twice);
    }

    /// Handbook §15.2, fifth bullet: no change lands inside a non-prose range.
    ///
    /// Built as a real Markdown document with a code span around a word the engine would otherwise
    /// correct, so the exclusion is doing work rather than being trivially true.
    #[test]
    fn no_change_crosses_a_non_prose_range(padding in proptest::collection::vec(Just('x'), 0..12)) {
        let filler = padding.into_iter().collect::<String>();
        let source = format!("{filler}`тчерез` и тчерез ");
        let excluded = non_prose_ranges(&source);
        let frequency = Frequencies(vec![("через".to_owned(), 20)]);
        let mut cache = TokenCache::new();
        let input = SpellingInput {
            context: &source,
            context_base: SourceOffset(0),
            excluded: &excluded,
        };
        if let Some(proposal) = propose(
            &input,
            dicts(),
            &mut cache,
            &UserDictionary::new(),
            &frequency,
            &inkvault_core::spelling::Abbreviations::new(),
        ) {
            for change in &proposal.changes {
                prop_assert!(
                    !excluded.iter().any(|block| {
                        block.start.0 < change.range.end.0 && change.range.start.0 < block.end.0
                    }),
                    "a change landed inside `{source}`'s code span"
                );
                prop_assert!(
                    source.get(change.range.start.0..change.range.end.0) == Some(change.from.as_str()),
                    "the change does not describe the text it replaces"
                );
            }
        }
    }

    /// Handbook §15.2, sixth and seventh bullets: `corrected` is `original` with the changes
    /// applied, and the changes are sorted and disjoint.
    #[test]
    fn a_proposal_is_its_changes_applied_to_its_original(text in arbitrary_text()) {
        let frequency = Frequencies(vec![
            ("через".to_owned(), 20),
            ("the".to_owned(), 20),
            ("through".to_owned(), 20),
        ]);
        let mut cache = TokenCache::new();
        let input = SpellingInput {
            context: &text,
            context_base: SourceOffset(0),
            excluded: &[],
        };
        if let Some(proposal) = propose(
            &input,
            dicts(),
            &mut cache,
            &UserDictionary::new(),
            &frequency,
            &inkvault_core::spelling::Abbreviations::new(),
        ) {
            prop_assert!(!proposal.changes.is_empty());

            let mut rebuilt = String::new();
            let mut at = 0usize;
            let mut previous_end = 0usize;
            for (index, change) in proposal.changes.iter().enumerate() {
                let start = change.range.start.0 - proposal.window.start.0;
                let end = change.range.end.0 - proposal.window.start.0;
                prop_assert!(start <= end, "an inverted change range");
                if index > 0 {
                    prop_assert!(start >= previous_end, "changes overlap or are unsorted");
                }
                previous_end = end;
                rebuilt.push_str(&proposal.original[at..start]);
                rebuilt.push_str(&change.to);
                at = end;
            }
            rebuilt.push_str(&proposal.original[at..]);
            prop_assert_eq!(rebuilt, proposal.corrected);

            // And the window's original really is the document's text over the window.
            prop_assert_eq!(
                text.get(proposal.window.start.0..proposal.window.end.0),
                Some(proposal.original.as_str())
            );
        }
    }

    /// Handbook §15.2, eighth bullet: the score never falls as the vault evidence grows.
    #[test]
    fn score_is_monotone_in_document_frequency(
        lower in 0u32..40,
        extra in 1u32..40,
        unique in prop_oneof![Just(true), Just(false)],
        structural in prop_oneof![Just(true), Just(false)],
    ) {
        let ambiguity = if unique {
            inkvault_core::spelling::Ambiguity::Unique
        } else {
            inkvault_core::spelling::Ambiguity::Pair
        };
        let edit = if structural {
            inkvault_core::spelling::EditKind::Structural
        } else {
            inkvault_core::spelling::EditKind::Other
        };
        let lower_score = score_permille(ambiguity, lower, edit);
        let higher_score = score_permille(ambiguity, lower + extra, edit);
        prop_assert!(
            higher_score >= lower_score,
            "{lower} -> {lower_score} but {} -> {higher_score}",
            lower + extra
        );
    }

    /// Handbook §15.2, ninth bullet and decision D6: with no vault evidence nothing reaches the
    /// threshold, whatever else is true.
    #[test]
    fn no_vault_evidence_never_reaches_the_threshold(
        unique in prop_oneof![Just(true), Just(false)],
        structural in prop_oneof![Just(true), Just(false)],
    ) {
        let ambiguity = if unique {
            inkvault_core::spelling::Ambiguity::Unique
        } else {
            inkvault_core::spelling::Ambiguity::Pair
        };
        let edit = if structural {
            inkvault_core::spelling::EditKind::Structural
        } else {
            inkvault_core::spelling::EditKind::Other
        };
        prop_assert!(
            score_permille(ambiguity, 0, edit) < policy::AUTOCORRECT_CONFIDENCE_MIN_PERMILLE
        );
    }

    /// A proposal's window never leaves the context it was computed from, and never exceeds the
    /// budget. A window that pointed outside the text would be a correction of somebody else's text.
    #[test]
    fn a_window_stays_inside_the_context_it_was_read_from(text in arbitrary_text()) {
        if let Some(window) = extract_window(&text) {
            prop_assert!(window.range.end <= text.len());
            prop_assert!(window.range.len() <= policy::WINDOW_MAX_BYTES);
            prop_assert!(window.range.start <= window.range.end);
        }
    }
}

/// The reference implementation agrees with the generator on the one case both describe exactly: a
/// token and a candidate the generator produced. If the reference were wrong the property above
/// would pass vacuously, so this checks it against a hand-written table.
#[test]
fn the_reference_distance_agrees_with_the_definition_on_hand_written_pairs() {
    assert_eq!(reference_dl("через", "через"), 0);
    assert_eq!(reference_dl("тчерез", "через"), 1);
    assert_eq!(reference_dl("через", "черезз"), 1);
    assert_eq!(reference_dl("через", "чорез"), 1, "one substitution");
    assert_eq!(reference_dl("recieve", "receive"), 1, "one transposition");
    assert_eq!(reference_dl("form", "from"), 1, "one transposition");
    // Looks like one substitution at a glance and is not: `ceive`→`lieve` is a substitution *and* a
    // transposition. The pair is here precisely because a hand-written table is only as good as the
    // person who wrote it — which is the argument for pinning the reference instead of trusting it.
    assert_eq!(reference_dl("receive", "relieve"), 2);
    assert_eq!(reference_dl("через", "через  "), 2);
    assert_eq!(reference_dl("", "a"), 1);
    assert_eq!(reference_dl("", ""), 0);
}

/// The two entry points share one cache and one policy, so a scan of a document and a proposal for
/// one of its boundaries have to agree about which words are misspelled.
#[test]
fn a_scan_and_a_proposal_agree_about_the_same_word() {
    // No trailing `\n`: the context the popup sends is the line up to the boundary, and a hard break
    // ends it. A context that ended in one would have no window at all, so it is not a case the two
    // entry points can disagree about — it is a case that never reaches `propose`.
    let text = "Он долджны прийти.";
    let frequency = TableFrequency::from_pairs([("должны", 4)]);
    let mut cache = TokenCache::new();
    let scan = inkvault_core::spelling::scan_document(
        text,
        &[],
        dicts(),
        &mut cache,
        &UserDictionary::new(),
        Some(&frequency),
    );
    assert_eq!(scan.misspelled.len(), 1);
    let flagged = &text[scan.misspelled[0].clone()];
    assert_eq!(flagged, "долджны");

    let mut cache = TokenCache::new();
    let input = SpellingInput {
        context: text,
        context_base: SourceOffset(0),
        excluded: &[],
    };
    let proposal = propose(
        &input,
        dicts(),
        &mut cache,
        &UserDictionary::new(),
        &frequency,
        &inkvault_core::spelling::Abbreviations::new(),
    )
    .expect("the same word is corrected");
    assert_eq!(proposal.changes[0].from, flagged);
}

/// A document id is part of the state's key, so the type has to be usable as one. Kept here rather
/// than in `core` because it is a property of the app's key, not of the engine.
#[test]
fn a_document_id_is_usable_as_a_map_key() {
    let mut seen = std::collections::HashSet::new();
    seen.insert((DocumentId(1), "тчерез".to_owned()));
    assert!(seen.contains(&(DocumentId(1), "тчерез".to_owned())));
    assert!(!seen.contains(&(DocumentId(2), "тчерез".to_owned())));
}

/// `Range<SourceOffset>` is the shape every range in the subsystem uses; a helper that silently
/// reorders one would make every overlap test wrong in the same direction.
#[test]
fn a_range_is_half_open_so_touching_ranges_do_not_overlap() {
    let left: Range<SourceOffset> = SourceOffset(0)..SourceOffset(10);
    let right: Range<SourceOffset> = SourceOffset(10)..SourceOffset(20);
    assert!(!(left.start.0 < right.end.0 && right.start.0 < left.end.0));
}
