//! Every constant of the subsystem, in one place.
//!
//! Handbook §8.1 names this file as the single home for the numbers and §7.5 names
//! [`AUTOCORRECT_CONFIDENCE_MIN_PERMILLE`] as the *only* tunable knob. Nothing here may be
//! duplicated elsewhere in the engine: a second copy is how two decisions drift apart.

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

/// How many distinct misspelled words one whole-document pass may generate candidates for
/// (handbook §7.8; matches the backend limit recorded in the foundation handbook §35.41).
pub const SCAN_SUGGESTION_WORDS: usize = 96;

/// How many corrections may be offered for one word. Matches `app::spellcheck::MAX_SUGGESTIONS`.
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
