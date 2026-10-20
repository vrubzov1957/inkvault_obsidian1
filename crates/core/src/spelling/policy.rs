//! Every constant of the subsystem, in one place.
//!
//! Handbook §8.1 names this file as the single home for the numbers and §7.5 names
//! [`AUTOCORRECT_CONFIDENCE_MIN_PERMILLE`] as the *only* tunable knob. Nothing here may be
//! duplicated elsewhere in the engine: a second copy is how two decisions drift apart.
//!
//! Iteration 87 (item 10) swept the rest of the numbers that were still literals at the place that
//! consulted them — the ordered-marker digit cap, the all-caps letter floor, the scan's range cap —
//! and added [`PLATFORM_GUESS_DEPTH`], which is the *only* confidence control the platform's own
//! spell checker offers. That sweep also removed the two copies of `MAX_SUGGESTIONS` and the two
//! copies of the 2 048 range cap that lived in `app`, which this file's first paragraph already
//! forbade.

/// Largest number of tokens the correction window may span (handbook §7.1).
pub const WINDOW_MAX_TOKENS: usize = 5;

/// Longest context the window may be taken from, in bytes (handbook §7.1).
pub const WINDOW_MAX_BYTES: usize = 256;

/// Shortest token the engine will ever look at. Two-letter words are noise, not typos.
pub const TOKEN_MIN_CHARS: usize = 3;

/// Longest token the engine will ever look at.
pub const TOKEN_MAX_CHARS: usize = 32;

/// A source token seen in at least this many vault documents is a word the user means to write,
/// not a typo (decision D14).
pub const SOURCE_VAULT_DF_EXCLUDE: u32 = 2;

/// More accepted candidates than this is ambiguity, and ambiguity is never guessed (handbook §7.5).
pub const AMBIGUITY_LIMIT: usize = 2;

/// Weight of the "how many candidates survived" component, in the permille formula.
pub const WEIGHT_UNIQUE: u32 = 450;
/// Weight of the vault-frequency component.
pub const WEIGHT_FREQUENCY: u32 = 300;
/// Weight of the "what kind of edit is this" component.
pub const WEIGHT_EDIT: u32 = 250;

/// Confidence points for a structural edit: an adjacent transposition or a keyboard-layout remap.
pub const EDIT_POINTS_STRUCTURAL: u32 = 1000;
/// Confidence points for every other edit: deletion, insertion, substitution.
pub const EDIT_POINTS_OTHER: u32 = 600;

/// The one tunable constant: the score at or above which a correction is shown.
///
/// Changing it requires a calibration report and a green `spelling_eval_gate` (handbook §16.6).
/// Users do not set it (decision D25); a Settings slider is a phase-2 idea.
pub const AUTOCORRECT_CONFIDENCE_MIN_PERMILLE: u16 = 750;

/// The score a **case-only** correction carries (iteration 73, item 1).
///
/// A case fix is not a guess: the dictionary already accepts the word and only its shape is wrong, or
/// the token is a known brand. So it does not go through the confidence formula at all — there is no
/// ambiguity to resolve and no vault evidence to weigh — and it is scored at this fixed value so the
/// diagnostics overlay and `SpellingProposal::best_score` can still report it. It is above
/// [`AUTOCORRECT_CONFIDENCE_MIN_PERMILLE`] by construction, which is what makes a case fix shown
/// wherever the typo path would be.
pub const CASE_FIX_SCORE_PERMILLE: u16 = 950;

/// The score a **wrong-keyboard-layout** correction carries (iteration 82, item 81.14).
///
/// Above a case fix, because it is the strongest statement the engine can make about a word: the
/// word as typed is not a word of its own script *at all*, and the remapped form is a word of the
/// other. Nothing about it is a guess — the two facts are dictionary answers, not scores — so it does
/// not go through the confidence formula, and it must outrank any edit-distance neighbour for the
/// same token, which it does by being the only change proposed for it.
pub const LAYOUT_SCORE_PERMILLE: u16 = 990;

/// Upper bound on the per-thread token cache.
pub const TOKEN_CACHE_ENTRIES: usize = 8192;

/// Most misspelled ranges one whole-document pass may report.
///
/// One home for a number that used to have two (iteration 87, item 10): the app's worker capped its
/// own list at 2 048 and the macOS backend capped its scan at 2 048 separately, so "a document that
/// is nothing but typos cannot turn one pass into unbounded dictionary work" was enforced twice with
/// two constants that had to be kept equal by hand. The backend's cap is the one that matters — it
/// is the one that stops the dictionary work — and the worker's is the same number for the same
/// reason.
pub const SCAN_MAX_RANGES: usize = 2_048;

/// How deep into the **platform's** ranked guess list a correction may be taken from.
///
/// `NSSpellChecker` reports no confidence: `guessesForWordRange…` answers with an array ordered by
/// the platform's own preference and `correctionForWordRange…` with a single string, and neither
/// carries a score, a weight or a threshold (the whole `objc2-app-kit` binding has no such concept).
/// The only control a caller has over "how sure the platform is" is therefore **how far into that
/// ordered list it is willing to read**, which is what this constant names:
///
/// * `1` — only the platform's first choice. This is the shipped behaviour and it is what makes the
///   system plan *the platform's own autocorrection* rather than an arbitrary one of its guesses.
/// * `0` — no platform correction at all; the bundled engine's proposal is the only plan.
/// * `> 1` — a lower-ranked guess could be applied when the first is unwanted. Nothing asks for it,
///   and it is recorded here so that a future change is a value and not a quiet `.nth()`.
///
/// The Windows backend's PowerShell bridge reports its corrections in the system API's order for the
/// same reason, so this number governs both platforms.
pub const PLATFORM_GUESS_DEPTH: usize = 1;

/// Most digits an ordered-list marker may have before it is text rather than a marker.
///
/// `1.`, `12)`, `123.` open a list; `1234.` does not (iteration 87, item 10 — it was a literal `3`
/// inside the marker rule, which is a threshold the case rule consults and so belongs here).
pub const ORDERED_MARKER_MAX_DIGITS: usize = 3;

/// Fewest letters an all-caps token needs before its shape is treated as deliberate.
///
/// `IT` and `OK` are words; a two-letter run is not enough evidence that the reader meant to shout,
/// and below this the candidate takes the source's shape by its first letter only. A threshold the
/// case restoration consults, so it lives here (iteration 87, item 10).
pub const ALL_CAPS_MIN_LETTERS: usize = 2;

/// Shortest **abbreviation key** the reader's table may hold (iteration 87, item 11b).
///
/// Two, because `тп` is two and that is the whole point — a key is not a word and must not be held to
/// [`TOKEN_MIN_CHARS`]. One is excluded on purpose: `я`, `в`, `к` and `с` are words, and a table that
/// could claim them would rewrite ordinary prose.
pub const ABBREVIATION_MIN_KEY_CHARS: usize = 2;

/// Longest abbreviation key. Past this a "key" is a word, and the dictionary owns words.
pub const ABBREVIATION_MAX_KEY_CHARS: usize = 8;

/// Longest expansion one abbreviation may produce. Bounded so a hand-edited file cannot insert a
/// paragraph in place of a word.
pub const ABBREVIATION_MAX_EXPANSION_CHARS: usize = 32;

/// Most entries the abbreviation table may hold. Entries past this are dropped on load.
pub const ABBREVIATION_MAX_ENTRIES: usize = 2_000;

/// The score an **abbreviation expansion** carries (iteration 87, item 11b).
///
/// Not a guess at all: the reader wrote this pairing down. It therefore outranks every scored
/// candidate and sits just under the wrong-keyboard-layout rule, which is the one statement the
/// engine can make about a word that is not a word of its own script. It is above
/// [`AUTOCORRECT_CONFIDENCE_MIN_PERMILLE`] by construction, which is what makes an abbreviation
/// shown wherever the typo path would be.
pub const ABBREVIATION_SCORE_PERMILLE: u16 = 980;

/// How many distinct misspelled words one whole-document pass may generate candidates for
/// (handbook §7.8; matches the backend limit recorded in the foundation handbook §35.41).
pub const SCAN_SUGGESTION_WORDS: usize = 96;

/// How many corrections may be offered for one word.
///
/// One home (iteration 87, item 10): this number used to exist here *and* as a private
/// `app::spellcheck::MAX_SUGGESTIONS`, with this doc comment admitting they matched. The app crate
/// depends on this one and now reads it instead of restating it, so the menu's cap and the scan's
/// cap cannot drift. The macOS backend's per-word guess cap was a third copy and is gone too.
pub const MAX_SUGGESTIONS: usize = 10;

/// Most words the user dictionary may hold (handbook §8.8). Entries past this are dropped on save.
pub const USER_DICTIONARY_MAX_WORDS: usize = 5000;

/// The schema version written into `spelling-user-dictionary.json` (handbook §8.8).
pub const USER_DICTIONARY_SCHEMA: u32 = 1;

// The two invariants handbook §7.5 asks the compiler to hold.
const _: () = assert!(WEIGHT_UNIQUE + WEIGHT_FREQUENCY + WEIGHT_EDIT == 1000);
// Without vault evidence (`F = 0`) the best possible score is `WEIGHT_UNIQUE + WEIGHT_EDIT`, so a
// threshold strictly above that makes "no evidence, no suggestion" a property of the formula rather
// than of a runtime branch. This is decision D6, and it is what keeps a fresh vault silent.
const _: () = assert!(AUTOCORRECT_CONFIDENCE_MIN_PERMILLE as u32 > WEIGHT_UNIQUE + WEIGHT_EDIT);
// A suggestion can never need more than the whole scale.
const _: () = assert!(AUTOCORRECT_CONFIDENCE_MIN_PERMILLE <= 1000);
// A depth of zero means "never take the platform's correction", which is a legitimate setting and
// therefore *not* asserted against; what is asserted is that the scan still has a bound at all and
// that a ranked list can hold at least the one entry a depth of one reads.
const _: () = assert!(SCAN_MAX_RANGES > 0);
const _: () = assert!(MAX_SUGGESTIONS >= 1);
const _: () = assert!(ORDERED_MARKER_MAX_DIGITS >= 1);
const _: () = assert!(ALL_CAPS_MIN_LETTERS >= 2);
// An abbreviation is a statement, not a score: it must clear the threshold the typo path uses.
const _: () = assert!(ABBREVIATION_SCORE_PERMILLE > AUTOCORRECT_CONFIDENCE_MIN_PERMILLE);
// A key is shorter than a token by design, and never a single letter.
const _: () = assert!(ABBREVIATION_MIN_KEY_CHARS >= 2);
const _: () = assert!(ABBREVIATION_MAX_KEY_CHARS >= ABBREVIATION_MIN_KEY_CHARS);

#[cfg(test)]
mod tests {
    use super::*;

    /// Iteration 87, item 10. The values are pinned because two of them are *behaviour*: the
    /// platform-guess depth decides which of the system checker's guesses becomes an autocorrection,
    /// and the range cap decides how much dictionary work one pass may cost. A change to either is a
    /// change the reader can feel, so it has to be a deliberate edit to this test rather than a
    /// silent one to a constant.
    #[test]
    fn the_shipped_thresholds_are_the_ones_that_were_measured() {
        assert_eq!(PLATFORM_GUESS_DEPTH, 1, "the platform's own first choice");
        assert_eq!(SCAN_MAX_RANGES, 2_048);
        assert_eq!(MAX_SUGGESTIONS, 10);
        assert_eq!(ORDERED_MARKER_MAX_DIGITS, 3);
        assert_eq!(ALL_CAPS_MIN_LETTERS, 2);
        assert_eq!(AUTOCORRECT_CONFIDENCE_MIN_PERMILLE, 750);
    }

    /// The three numbers that used to be stated twice in `app` are stated once. A reader can check
    /// this by grep — the audit harness does — but the relationship that matters is here: the depth
    /// cannot be larger than the list a correction is read from, or the plan would silently never
    /// appear.
    ///
    /// Both claims are `const` assertions: a runtime `assert!` over two constants is a tautology
    /// (clippy says so too), and the relationship is stronger checked at every compile than at
    /// every test run.
    #[test]
    fn a_guess_depth_beyond_the_ranked_list_would_silence_the_plan() {
        const {
            assert!(
                PLATFORM_GUESS_DEPTH <= MAX_SUGGESTIONS,
                "a depth past the end of the platform's list means no system plan at all"
            );
            assert!(
                SCAN_SUGGESTION_WORDS <= SCAN_MAX_RANGES,
                "a pass cannot ask about more words than it can report ranges for"
            );
        }
    }
}
