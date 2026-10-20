//! The two entry points: [`propose`] for the popup and [`scan_document`] for the Linux highlight pass.
//!
//! Both are pure functions of their arguments. Vault frequencies arrive through [`VaultFrequency`] —
//! the only door between this module tree and the vault (rule S4) — and non-prose exclusions arrive
//! as precomputed absolute ranges, so `core` never has to know what Markdown is.

use super::abbreviations::Abbreviations;
use super::cache::{Candidate, EditKind, TokenCache};
use super::candidates::capitalize;
use super::case;
use super::dictionaries::Dictionaries;
use super::layout;
use super::oov::is_token_shape_eligible;
use super::policy::{
    ABBREVIATION_SCORE_PERMILLE, AUTOCORRECT_CONFIDENCE_MIN_PERMILLE, CASE_FIX_SCORE_PERMILLE,
    LAYOUT_SCORE_PERMILLE, MAX_SUGGESTIONS, SCAN_SUGGESTION_WORDS, SOURCE_VAULT_DF_EXCLUDE,
};
use super::score::{Ambiguity, score_permille};
use super::token::{extract_window, scan_tokens};
use super::user_dict::UserDictionary;
use crate::SourceOffset;
use std::ops::Range;

/// How many vault documents contain a word (handbook §8.1).
///
/// The engine never asks "which documents" and never sees a word it did not already have from the
/// user's own text: `document_frequency` is the whole of the interface on purpose.
pub trait VaultFrequency {
    /// Zero means "unknown, or not present" — the two are deliberately the same answer, because a
    /// missing index must not produce a suggestion (handbook §7.9).
    fn document_frequency(&self, vocab_key: &str) -> u32;
}

/// A vault with nothing in it, for tests and for the eval harness.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoVaultFrequency;

impl VaultFrequency for NoVaultFrequency {
    fn document_frequency(&self, _vocab_key: &str) -> u32 {
        0
    }
}

/// A frequency source backed by a fixed table, for tests.
#[derive(Clone, Debug, Default)]
pub struct TableFrequency(pub Vec<(String, u32)>);

impl TableFrequency {
    #[must_use]
    pub fn from_pairs<const N: usize>(pairs: [(&str, u32); N]) -> Self {
        Self(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        )
    }
}

impl VaultFrequency for TableFrequency {
    fn document_frequency(&self, vocab_key: &str) -> u32 {
        self.0
            .iter()
            .find(|(key, _)| key == vocab_key)
            .map_or(0, |(_, value)| *value)
    }
}

/// The key a word is looked up under in the vault (handbook §7.2).
///
/// Handbook §7.2 specified "lowercase, then `ё` → `е`" on the assumption that FTS5's `unicode61
/// remove_diacritics 2` folds the two on the way in, and it named the fallback: if it does not, the
/// key changes in this one place. It does not — `notes_fts` holds `ежик` and `ёжик` as two distinct
/// terms (measured in `search-index/tests/term_frequency.rs`, and the same fact the engine relies on
/// for decision D14). So the key lowercases only, and a word's frequency is the frequency of the
/// spelling the reader actually wrote. Under-counting is the safe direction here: less evidence means
/// fewer suggestions, never a wrong one.
#[must_use]
pub fn vocab_key(token: &str) -> String {
    token.to_lowercase()
}

/// Everything the engine needs to judge one boundary (handbook §8.1).
pub struct SpellingInput<'a> {
    /// The line's text up to and including the boundary that was just typed, at most 256 bytes.
    pub context: &'a str,
    /// The absolute offset of `context[0]`.
    pub context_base: SourceOffset,
    /// Absolute non-prose ranges: code, links, frontmatter, wikilinks.
    pub excluded: &'a [Range<SourceOffset>],
}

/// One accepted correction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenChange {
    pub range: Range<SourceOffset>,
    /// The exact source text at `range` when the proposal was made. This is the guard.
    pub from: String,
    pub to: String,
    pub score_permille: u16,
    pub edit: EditKind,
}

/// A phrase-level correction the popup can show and the editor can apply in one transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpellingProposal {
    pub window: Range<SourceOffset>,
    /// The window's text at the moment of the request. Re-checked before showing and before applying.
    pub original: String,
    /// The window's text with every change applied. For display only.
    pub corrected: String,
    /// Sorted by position, never overlapping, never empty.
    pub changes: Vec<TokenChange>,
}

impl SpellingProposal {
    /// Drop the changes whose word the reader dismissed, and rebuild `corrected`.
    ///
    /// `suppressed` is asked about the **lowercased** source word, which is how the session store is
    /// keyed (handbook §5.2.3). Returns `None` when nothing is left, because a popup with no changes
    /// is not a popup.
    #[must_use]
    pub fn without_suppressed(self, suppressed: &dyn Fn(&str) -> bool) -> Option<Self> {
        let original = self.original;
        let window = self.window;
        let changes = self
            .changes
            .into_iter()
            .filter(|change| !suppressed(&change.from.to_lowercase()))
            .collect::<Vec<_>>();
        if changes.is_empty() {
            return None;
        }
        let corrected = rebuild(&original, &changes, window.start.0);
        Some(Self {
            window,
            original,
            corrected,
            changes,
        })
    }

    /// The longest change's score, for the diagnostics overlay.
    #[must_use]
    pub fn best_score(&self) -> u16 {
        self.changes
            .iter()
            .map(|change| change.score_permille)
            .max()
            .unwrap_or(0)
    }
}

/// Read the window ending at `input.context`'s boundary and decide what to offer (handbook §7.6–7.7).
///
/// Returns `None` in every case where there is nothing to show, which is the overwhelmingly common
/// one: no window, no out-of-vocabulary token, no candidate, a tie, or a score below the threshold.
///
/// `abbreviations` is the reader's own key→expansion table (iteration 87, item 11b). Pass
/// [`Abbreviations::new`] when there is none — an empty table costs one hash miss per token.
#[must_use]
pub fn propose(
    input: &SpellingInput<'_>,
    dicts: &Dictionaries,
    cache: &mut TokenCache,
    user: &UserDictionary,
    freq: &dyn VaultFrequency,
    abbreviations: &Abbreviations,
) -> Option<SpellingProposal> {
    propose_with_threshold(
        input,
        dicts,
        cache,
        user,
        freq,
        abbreviations,
        AUTOCORRECT_CONFIDENCE_MIN_PERMILLE,
    )
}

/// [`propose`] with an explicit threshold, for the calibration sweep (handbook §16.5).
///
/// The threshold is a parameter here and a constant everywhere else on purpose: the sweep has to
/// run the *same* engine at several thresholds to have anything to compare, and giving the engine a
/// second, configurable entry point that the program never calls is the only way to do that without
/// making the shipped threshold a runtime value. Nothing outside `examples/spelling_eval.rs` and
/// `tests/spelling_eval_gate.rs` calls this.
#[must_use]
pub fn propose_with_threshold(
    input: &SpellingInput<'_>,
    dicts: &Dictionaries,
    cache: &mut TokenCache,
    user: &UserDictionary,
    freq: &dyn VaultFrequency,
    abbreviations: &Abbreviations,
    threshold: u16,
) -> Option<SpellingProposal> {
    let window = extract_window(input.context)?;
    let mut changes = Vec::new();

    for token in &window.tokens {
        let text = &input.context[token.range.clone()];
        let start = input.context_base.0 + token.range.start;
        let end = input.context_base.0 + token.range.end;
        if intersects(&(start..end), input.excluded) {
            continue;
        }
        // The reader's **claim** outranks the reader's **table** (iteration 87, item 11b). A word in
        // the user dictionary is a word they have said is spelled the way they want, so it is left
        // alone even when an abbreviation maps it — otherwise adding `смс` to the dictionary would be
        // a way to stop it being expanded, and it would not work. This is the one check that has to
        // move ahead of the shape gate with the abbreviation rule, because a claim on a short word
        // must hold as well.
        //
        // A key *shorter* than a word (`тп`) cannot be claimed at all: the dictionary's own shape
        // rule refuses it, and the way to stop a short-key expansion is to delete the line from the
        // table — which is exactly what the table is for.
        //
        // `Cow`, because the overwhelmingly common token is already lowercase and this runs once per
        // token of every window: `to_lowercase` allocates, and the previous code paid for it after
        // the shape gate had already thrown most runs away.
        let lower: std::borrow::Cow<'_, str> = if text.chars().any(char::is_uppercase) {
            std::borrow::Cow::Owned(text.to_lowercase())
        } else {
            std::borrow::Cow::Borrowed(text)
        };
        if user.contains_lower(&lower) {
            continue;
        }
        // A reader-owned abbreviation comes next, and **before the shape gate**. That order is the
        // fix: `тп` is two letters, `is_token_shape_eligible` rejects every run shorter than
        // `TOKEN_MIN_CHARS`, and so the typo path never saw the word at all — which is why the
        // reader's `тп` was "ignored" while `топ` and `типа` were offered from the edit-distance
        // neighbourhood. The short-token rule is right for a *word*; the reader's table is the one
        // thing that makes a short run mean something.
        if let Some(expansion) = abbreviations.expand_lower(&lower) {
            if !expansion.is_empty() && expansion != text {
                changes.push(TokenChange {
                    range: SourceOffset(start)..SourceOffset(end),
                    from: text.to_owned(),
                    to: expansion.to_owned(),
                    score_permille: ABBREVIATION_SCORE_PERMILLE,
                    edit: EditKind::Other,
                });
            }
            continue;
        }
        if !is_token_shape_eligible(text, token.script) {
            continue;
        }
        let facts = cache.get_or_compute(text, token.script, dicts);
        // A case-only fix comes first (iteration 73, item 1): a brand's canonical spelling, or the
        // capital a sentence-initial word needs. It applies to words the dictionary *accepts* as well
        // as to unknown ones — which is why it is checked before the `oov_by_dictionary` gate below,
        // which would otherwise skip every known word before this rule was ever asked.
        if let Some(fixed) = case::case_correction(
            text,
            &input.context[..token.range.start],
            !facts.oov_by_dictionary,
        ) {
            changes.push(TokenChange {
                range: SourceOffset(start)..SourceOffset(end),
                from: text.to_owned(),
                to: fixed,
                score_permille: CASE_FIX_SCORE_PERMILLE,
                edit: EditKind::Other,
            });
            continue;
        }
        if !facts.oov_by_dictionary {
            continue;
        }
        // A word typed in the wrong keyboard layout (iteration 82, item 81.14). This runs before the
        // vault-frequency gate on purpose: "the reader has typed this shape in two notes before" is
        // evidence about a *spelling*, and a word that is not a word of its own script at all is
        // stronger evidence about the *layout*. The dictionary already answered both halves — the
        // word as typed is rejected, the remapped form is accepted — so nothing here is a guess.
        if let Some(alternative) = layout::wrong_layout_word(text, dicts) {
            changes.push(TokenChange {
                range: SourceOffset(start)..SourceOffset(end),
                from: text.to_owned(),
                to: alternative,
                score_permille: LAYOUT_SCORE_PERMILLE,
                edit: EditKind::Other,
            });
            continue;
        }
        // A word the reader uses in two or more notes is a word they mean (decision D14).
        if freq.document_frequency(&vocab_key(text)) >= SOURCE_VAULT_DF_EXCLUDE {
            continue;
        }
        let Some(ambiguity) = Ambiguity::from_candidate_count(facts.candidates.len()) else {
            continue;
        };
        let Some((winner, score)) = winner(facts.candidates.iter(), ambiguity, freq) else {
            continue;
        };
        if score < threshold {
            continue;
        }
        changes.push(TokenChange {
            range: SourceOffset(start)..SourceOffset(end),
            from: text.to_owned(),
            to: sentence_shaped(text, &input.context[..token.range.start], &winner.form),
            score_permille: score,
            edit: winner.edit,
        });
    }

    if changes.is_empty() {
        return None;
    }
    let original = input.context[window.range.clone()].to_owned();
    let window_start = input.context_base.0 + window.range.start;
    let corrected = rebuild(&original, &changes, window_start);
    Some(SpellingProposal {
        window: SourceOffset(window_start)..SourceOffset(input.context_base.0 + window.range.end),
        original,
        corrected,
        changes,
    })
}

/// The typo correction in the shape the sentence asks for (iteration 87, item 11a).
///
/// The candidate generator restores the **source token's** shape (`apply_case`): a lowercase token
/// yields a lowercase form, which is right mid-sentence and wrong at the start of one. The case rule
/// in [`super::case`] capitalises a correctly-spelled sentence-initial word, and until this function
/// existed a *typo* there was corrected to lowercase — so the reader saw "sometimes it capitalises
/// and sometimes it does not, mostly at the start of a line", and the difference was whether the word
/// happened to be in the dictionary.
///
/// Two conditions, both necessary:
///
/// * the token is written in lowercase — an all-caps or capitalised token has already had its shape
///   restored by `apply_case`, and capitalising again would flatten `ТЧЕРЕЗ` to `Через`;
/// * [`case::starts_sentence`] says the token opens a sentence or a block. It answers `false` for an
///   empty context, which is the first token of a 256-byte window — that is what keeps the rule from
///   capitalising the first word of every window (the false positive the iteration-73 gate measured
///   at 78 % of clean windows).
fn sentence_shaped(token: &str, before: &str, form: &str) -> String {
    let lowercase_token = token.chars().next().is_some_and(char::is_lowercase);
    if lowercase_token && case::starts_sentence(before) {
        return capitalize(form);
    }
    form.to_owned()
}

/// The strictly best-scoring candidate, or `None` when two of them tie for the maximum.
///
/// Ties are not broken by order: the engine does not guess (handbook §7.5).
fn winner<'a>(
    candidates: impl Iterator<Item = &'a Candidate>,
    ambiguity: Ambiguity,
    freq: &dyn VaultFrequency,
) -> Option<(&'a Candidate, u16)> {
    let mut best: Option<(&'a Candidate, u16)> = None;
    let mut tied = false;
    for candidate in candidates {
        let score = score_permille(
            ambiguity,
            freq.document_frequency(&vocab_key(&candidate.form)),
            candidate.edit,
        );
        match best {
            None => best = Some((candidate, score)),
            Some((_, best_score)) if score > best_score => {
                best = Some((candidate, score));
                tied = false;
            }
            Some((_, best_score)) if score == best_score => tied = true,
            Some(_) => {}
        }
    }
    (!tied).then_some(best).flatten()
}

/// Rebuild a window's text from `original` and a sorted, non-overlapping set of changes.
fn rebuild(original: &str, changes: &[TokenChange], window_start: usize) -> String {
    let mut out = String::with_capacity(original.len());
    let mut at = 0usize;
    for change in changes {
        let start = change.range.start.0.saturating_sub(window_start);
        let end = change.range.end.0.saturating_sub(window_start);
        out.push_str(&original[at..start]);
        out.push_str(&change.to);
        at = end;
    }
    out.push_str(&original[at..]);
    out
}

fn intersects(range: &Range<usize>, excluded: &[Range<SourceOffset>]) -> bool {
    excluded
        .iter()
        .any(|block| block.start.0 < range.end && range.start < block.end.0)
}

/// One whole-document pass (handbook §7.8): the misspelled ranges and the corrections for them.
///
/// The window rule does not apply here — every token of either script is judged on its own — and the
/// vault-frequency exclusion does not either, because a highlight is a statement about the
/// dictionary, not about the reader's vocabulary. Frequencies are used only to *order* the
/// corrections.
#[derive(Debug, Default)]
pub struct ScanResult {
    /// Misspelled ranges, in UTF-8 bytes into the text that was scanned.
    pub misspelled: Vec<Range<usize>>,
    /// Corrections keyed by the lowercased word. An empty list is an answer: the word has none.
    pub suggestions: Vec<(String, Vec<String>)>,
}

/// Scan a whole document (handbook §7.8).
#[must_use]
pub fn scan_document(
    text: &str,
    excluded: &[Range<usize>],
    dicts: &Dictionaries,
    cache: &mut TokenCache,
    user: &UserDictionary,
    freq: Option<&dyn VaultFrequency>,
) -> ScanResult {
    let mut misspelled = Vec::new();
    let mut flagged: Vec<(String, &str, crate::spelling::Script)> = Vec::new();

    for token in scan_tokens(text) {
        if intersects_usize(&token.range, excluded) {
            continue;
        }
        let word = &text[token.range.clone()];
        let lower = word.to_lowercase();
        if user.contains_lower(&lower) {
            continue;
        }
        let facts = cache.get_or_compute(word, token.script, dicts);
        if !facts.oov_by_dictionary {
            continue;
        }
        misspelled.push(token.range.clone());
        if flagged.len() < SCAN_SUGGESTION_WORDS
            && !flagged.iter().any(|(existing, _, _)| existing == &lower)
        {
            flagged.push((lower, word, token.script));
        }
    }

    let mut suggestions = Vec::with_capacity(flagged.len());
    for (lower, word, script) in flagged {
        let mut forms = cache
            .get_or_compute(word, script, dicts)
            .candidates
            .iter()
            .map(|candidate| candidate.form.clone())
            .collect::<Vec<_>>();
        if let Some(freq) = freq {
            forms.sort_by(|left, right| {
                freq.document_frequency(&vocab_key(right))
                    .cmp(&freq.document_frequency(&vocab_key(left)))
                    .then_with(|| left.cmp(right))
            });
        } else {
            forms.sort();
        }
        forms.truncate(MAX_SUGGESTIONS);
        suggestions.push((lower, forms));
    }

    ScanResult {
        misspelled,
        suggestions,
    }
}

fn intersects_usize(range: &Range<usize>, excluded: &[Range<usize>]) -> bool {
    excluded
        .iter()
        .any(|block| block.start < range.end && range.start < block.end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spelling::dictionaries;
    use crate::spelling::policy::AUTOCORRECT_CONFIDENCE_MIN_PERMILLE;

    fn dicts() -> &'static Dictionaries {
        dictionaries().expect("dictionaries")
    }

    fn context_input<'a>(context: &'a str) -> SpellingInput<'a> {
        SpellingInput {
            context,
            context_base: SourceOffset(0),
            excluded: &[],
        }
    }

    fn propose_with(
        context: &str,
        user: &UserDictionary,
        freq: &dyn VaultFrequency,
    ) -> Option<SpellingProposal> {
        propose_with_table(context, user, freq, &Abbreviations::new())
    }

    fn propose_with_table(
        context: &str,
        user: &UserDictionary,
        freq: &dyn VaultFrequency,
        abbreviations: &Abbreviations,
    ) -> Option<SpellingProposal> {
        let mut cache = TokenCache::new();
        propose(
            &context_input(context),
            dicts(),
            &mut cache,
            user,
            freq,
            abbreviations,
        )
    }

    /// The handbook's own worked example (§5.1, §18): the flagship behaviour of the feature.
    #[test]
    fn the_worked_example_produces_the_expected_phrase_correction() {
        let freq = TableFrequency::from_pairs([("через", 20)]);
        let proposal = propose_with("Я использую json тчерез ", &UserDictionary::new(), &freq)
            .expect("`через` is one deletion away and used in 20 notes");
        assert_eq!(proposal.original, "тчерез");
        assert_eq!(proposal.corrected, "через");
        assert_eq!(proposal.changes.len(), 1);
        assert_eq!(proposal.changes[0].from, "тчерез");
        assert_eq!(proposal.changes[0].to, "через");
        assert_eq!(proposal.changes[0].score_permille, 900);
        // "Я использую json тчерез " is 40 bytes; the window is the trailing Cyrillic word only,
        // because `json` is the other script.
        assert_eq!(proposal.window, SourceOffset(27)..SourceOffset(39));
    }

    #[test]
    fn single_candidate_with_vault_frequency_three_reaches_threshold() {
        let freq = TableFrequency::from_pairs([("через", 3)]);
        let proposal = propose_with("тчерез ", &UserDictionary::new(), &freq).expect("shown");
        assert_eq!(proposal.changes[0].score_permille, 750);
        assert!(proposal.changes[0].score_permille >= AUTOCORRECT_CONFIDENCE_MIN_PERMILLE);
    }

    #[test]
    fn single_candidate_without_vault_evidence_never_reaches_threshold() {
        let proposal = propose_with("тчерез ", &UserDictionary::new(), &NoVaultFrequency);
        assert!(
            proposal.is_none(),
            "decision D6: no evidence, no suggestion"
        );
    }

    #[test]
    fn oov_skips_token_present_in_user_dictionary() {
        let freq = TableFrequency::from_pairs([("через", 20)]);
        let user = UserDictionary::from_lines("тчерез");
        assert!(propose_with("тчерез ", &user, &freq).is_none());
    }

    #[test]
    fn oov_skips_token_with_vault_frequency_two() {
        let freq = TableFrequency::from_pairs([("через", 20), ("тчерез", 2)]);
        assert!(propose_with("тчерез ", &UserDictionary::new(), &freq).is_none());
    }

    /// Iteration 87, item 11b. The reader's table is consulted **before** the shape gate, and the two
    /// halves of that sentence are two tests: without a table the word is invisible, with one it wins
    /// over the edit-distance neighbourhood the reader was being offered instead.
    #[test]
    fn a_reader_abbreviation_is_reached_before_the_shape_gate() {
        let table = Abbreviations::from_text("тп\tт.п.\n");
        let freq = TableFrequency::from_pairs([("топ", 20)]);
        // `тп` is two letters, so `is_token_shape_eligible` rejects it and the typo path never runs:
        // that is why the reader saw `тп` "ignored". Nothing at all is offered.
        assert!(
            propose_with("тп ", &UserDictionary::new(), &freq).is_none(),
            "a two-letter run is not a token, so the engine has nothing to say about it"
        );
        // With the reader's table the same two letters produce the expansion, and its score is the
        // abbreviation's own rather than anything the neighbourhood computed.
        let proposal = propose_with_table("тп ", &UserDictionary::new(), &freq, &table)
            .expect("the table knows the word");
        assert_eq!(proposal.changes.len(), 1);
        assert_eq!(proposal.changes[0].from, "тп");
        assert_eq!(proposal.changes[0].to, "т.п.");
        assert_eq!(
            proposal.changes[0].score_permille,
            crate::spelling::policy::ABBREVIATION_SCORE_PERMILLE
        );
        assert_eq!(proposal.corrected, "т.п.");
    }

    /// The table is keyed case-insensitively and the expansion is inserted as written, because the
    /// reader wrote it: no case restoration is applied to `т.п.`.
    #[test]
    fn an_abbreviation_expands_whatever_the_token_case_and_keeps_the_written_form() {
        let table = Abbreviations::from_text("тп\tт.п.\n");
        let freq = NoVaultFrequency;
        for context in ["Тп ", "ТП "] {
            let proposal = propose_with_table(context, &UserDictionary::new(), &freq, &table)
                .expect("the table knows the word in either case");
            assert_eq!(proposal.changes[0].to, "т.п.");
        }
    }

    /// A word the reader claimed is claimed for the abbreviation rule too: the user dictionary is
    /// consulted before it, so adding `смс` to the dictionary silences the expansion rather than
    /// fighting it. (A key *shorter* than the dictionary's own minimum — `тп` — cannot be claimed at
    /// all; deleting its line from the table is the way to stop that one, which is what the table's
    /// file is for.)
    #[test]
    fn a_claimed_abbreviation_is_left_alone() {
        let table = Abbreviations::from_text("смс\tСМС\n");
        let user = UserDictionary::from_lines("смс");
        assert_eq!(user.len(), 1, "the claim is stored");
        assert!(
            propose_with_table("смс ", &user, &NoVaultFrequency, &table).is_none(),
            "a claimed word is never corrected, whatever a table says"
        );
        // And the same token without the claim is expanded.
        let proposal =
            propose_with_table("смс ", &UserDictionary::new(), &NoVaultFrequency, &table)
                .expect("the table knows the word");
        assert_eq!(proposal.changes[0].to, "СМС");
    }

    /// The typo path keeps its own behaviour when the table is empty, which is what makes the new
    /// rule additive rather than a rewrite of the engine.
    #[test]
    fn an_empty_table_leaves_the_typo_path_alone() {
        let freq = TableFrequency::from_pairs([("через", 20)]);
        let with_table = propose_with_table(
            "тчерез ",
            &UserDictionary::new(),
            &freq,
            &Abbreviations::new(),
        )
        .expect("shown");
        let without = propose_with("тчерез ", &UserDictionary::new(), &freq).expect("shown");
        assert_eq!(with_table, without);
    }

    /// Iteration 87, item 11a. A typo at the start of a line arrives with the capital the reader's
    /// own text demands, and a typo mid-sentence does not — the two halves of the same rule, because
    /// a rule that only ever capitalises would be as wrong as the one that never did.
    #[test]
    fn a_typo_at_a_block_start_gets_the_capital_and_one_mid_sentence_does_not() {
        let freq = TableFrequency::from_pairs([("через", 20)]);
        // A list item: the marker opens a block, so the word after it is sentence-initial.
        let proposal = propose_with("* тчерез ", &UserDictionary::new(), &freq).expect("shown");
        assert_eq!(proposal.changes[0].from, "тчерез");
        assert_eq!(
            proposal.changes[0].to, "Через",
            "a corrected word at the start of a line keeps the line's capital"
        );
        // The same typo after a terminator.
        let proposal =
            propose_with("Начало. тчерез ", &UserDictionary::new(), &freq).expect("shown");
        assert_eq!(proposal.changes[0].to, "Через");
        // Mid-sentence it stays lowercase, which is what `apply_case` already did.
        let proposal =
            propose_with("Я использую тчерез ", &UserDictionary::new(), &freq).expect("shown");
        assert_eq!(proposal.changes[0].to, "через");
    }

    /// The shape rule itself, on its own: two conditions, and each one alone must be enough to say
    /// no. Driven directly because the interesting inputs are the ones the engine rarely produces.
    #[test]
    fn the_sentence_shape_applies_only_to_a_lowercase_token_at_a_block_start() {
        assert_eq!(sentence_shaped("тчерез", "* ", "через"), "Через");
        assert_eq!(sentence_shaped("тчерез", "Я ", "через"), "через");
        // An empty context is the first token of a 256-byte window, not a sentence start.
        assert_eq!(sentence_shaped("тчерез", "", "через"), "через");
        // An all-caps token already had its shape restored by `apply_case`; capitalising again would
        // flatten it.
        assert_eq!(sentence_shaped("ТЧЕРЕЗ", "* ", "ЧЕРЕЗ"), "ЧЕРЕЗ");
        // A capitalised token is left alone rather than lowercased.
        assert_eq!(sentence_shaped("Тчерез", "* ", "Через"), "Через");
    }

    #[test]
    fn pair_ambiguity_requires_strict_winner_by_score() {
        // The rule itself, on a pair the engine cannot resolve by counting: a strict maximum wins,
        // an equal maximum is left alone rather than broken by order.
        let pair = Ambiguity::Pair;
        let mixed = [
            Candidate {
                form: "alpha".into(),
                edit: EditKind::Structural,
            },
            Candidate {
                form: "bravo".into(),
                edit: EditKind::Other,
            },
        ];
        let freq = TableFrequency::from_pairs([("alpha", 7)]);
        let won = winner(mixed.iter(), pair, &freq).expect("a strict winner");
        assert_eq!(won.0.form, "alpha");
        assert_eq!(won.1, 700);

        let even = [
            Candidate {
                form: "alpha".into(),
                edit: EditKind::Other,
            },
            Candidate {
                form: "bravo".into(),
                edit: EditKind::Other,
            },
        ];
        assert!(
            winner(even.iter(), pair, &NoVaultFrequency).is_none(),
            "an equal maximum must not be broken by order"
        );

        // A third candidate is not scored at all (handbook §7.5).
        assert_eq!(Ambiguity::from_candidate_count(3), None);

        // And the same rule through `propose`, on a real pair: `recieve` has exactly two accepted
        // candidates, `receive` (one transposition) and `relieve` (one substitution). Only strong
        // evidence for the structural one makes the pair resolvable.
        let freq = TableFrequency::from_pairs([("receive", 15)]);
        let proposal = propose_with("recieve ", &UserDictionary::new(), &freq).expect("shown");
        assert_eq!(proposal.corrected, "receive");
        assert_eq!(proposal.changes[0].edit, EditKind::Structural);
        assert_eq!(proposal.changes[0].score_permille, 775);
        // With no evidence at all the pair is unresolvable and nothing is offered.
        assert!(propose_with("recieve ", &UserDictionary::new(), &NoVaultFrequency).is_none());
    }

    #[test]
    fn more_than_two_candidates_yields_no_suggestion() {
        // `hte` has thirteen accepted candidates, so the engine has nothing to say about it even
        // when one of them is the obviously right word.
        let freq = TableFrequency::from_pairs([("the", 15), ("he", 15)]);
        assert!(propose_with("hte ", &UserDictionary::new(), &freq).is_none());
    }

    #[test]
    fn a_change_inside_an_excluded_range_is_never_offered() {
        let freq = TableFrequency::from_pairs([("через", 20)]);
        let mut cache = TokenCache::new();
        let excluded = [SourceOffset(0)..SourceOffset(7)];
        let input = SpellingInput {
            context: "тчерез ",
            context_base: SourceOffset(0),
            excluded: &excluded,
        };
        assert!(
            propose(
                &input,
                dicts(),
                &mut cache,
                &UserDictionary::new(),
                &freq,
                &Abbreviations::new(),
            )
            .is_none(),
            "handbook G5: nothing is offered inside a non-prose range"
        );
    }

    #[test]
    fn a_short_token_in_the_window_is_context_but_is_not_checked() {
        // `тчерез-то` is one window of two tokens; `то` is too short to be judged, so it stays in the
        // window's text without ever being scored, and the correction covers the whole window.
        let freq = TableFrequency::from_pairs([("через", 20)]);
        let proposal = propose_with("тчерез-то ", &UserDictionary::new(), &freq).expect("shown");
        assert_eq!(proposal.original, "тчерез-то");
        assert_eq!(proposal.corrected, "через-то");
        assert_eq!(proposal.changes.len(), 1);
        assert_eq!(proposal.changes[0].from, "тчерез");
    }

    #[test]
    fn suppressed_changes_are_dropped_and_corrected_is_rebuilt() {
        let freq = TableFrequency::from_pairs([("через", 20)]);
        let proposal = propose_with("тчерез ", &UserDictionary::new(), &freq).expect("shown");
        assert!(
            proposal
                .clone()
                .without_suppressed(&|word| word == "тчерез")
                .is_none(),
            "suppressing the only change leaves no popup"
        );
        let kept = proposal
            .without_suppressed(&|word| word == "something-else")
            .expect("nothing was suppressed");
        assert_eq!(kept.corrected, "через");
    }

    #[test]
    fn a_proposal_is_deterministic_across_cache_states() {
        let freq = TableFrequency::from_pairs([("через", 20)]);
        let cold = {
            let mut cache = TokenCache::new();
            propose(
                &context_input("тчерез "),
                dicts(),
                &mut cache,
                &UserDictionary::new(),
                &freq,
                &Abbreviations::new(),
            )
        };
        let warm = {
            let mut cache = TokenCache::new();
            // Fill the cache with unrelated work first.
            cache.get_or_compute("долджны", crate::spelling::Script::Cyrillic, dicts());
            cache.get_or_compute("тчерез", crate::spelling::Script::Cyrillic, dicts());
            propose(
                &context_input("тчерез "),
                dicts(),
                &mut cache,
                &UserDictionary::new(),
                &freq,
                &Abbreviations::new(),
            )
        };
        assert_eq!(cold, warm);
    }

    #[test]
    fn scan_document_flags_out_of_vocabulary_tokens_and_offers_corrections() {
        let text = "Он долджны прийти.\n\n`тчерез` is code.\n";
        let excluded = crate::markdown::non_prose_ranges(text);
        let mut cache = TokenCache::new();
        let freq = TableFrequency::from_pairs([("должны", 4)]);
        let scan = scan_document(
            text,
            &excluded
                .iter()
                .map(|range| range.start.0..range.end.0)
                .collect::<Vec<_>>(),
            dicts(),
            &mut cache,
            &UserDictionary::new(),
            Some(&freq),
        );
        let flagged = scan
            .misspelled
            .iter()
            .map(|range| &text[range.clone()])
            .collect::<Vec<_>>();
        assert!(flagged.contains(&"долджны"), "{flagged:?}");
        assert!(
            !flagged.contains(&"тчерез"),
            "a word inside inline code is not flagged: {flagged:?}"
        );
        let (word, forms) = scan
            .suggestions
            .iter()
            .find(|(word, _)| word == "долджны")
            .expect("the flagged word is answered");
        assert_eq!(word, "долджны");
        assert_eq!(forms.first().map(String::as_str), Some("должны"));
    }

    #[test]
    fn scan_document_answers_every_flagged_word_even_with_nothing_to_offer() {
        let text = "скролл\n";
        let mut cache = TokenCache::new();
        let scan = scan_document(text, &[], dicts(), &mut cache, &UserDictionary::new(), None);
        assert_eq!(scan.misspelled.len(), 1);
        assert_eq!(
            scan.suggestions.len(),
            1,
            "an empty list is an answer, not an omission"
        );
    }

    #[test]
    fn vocab_key_lowercases_and_leaves_yo_alone() {
        assert_eq!(vocab_key("Ёжик"), "ёжик");
        assert_eq!(vocab_key("ЧЕРЕЗ"), "через");
        assert_eq!(vocab_key("Through"), "through");
        assert_eq!(vocab_key("ежик"), "ежик");
        // The two spellings are two keys, because the index stores them as two terms.
        assert_ne!(vocab_key("ежик"), vocab_key("ёжик"));
    }
}
