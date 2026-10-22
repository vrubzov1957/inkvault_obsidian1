//! Foreground spelling state: what the popup is showing, what it is waiting for, and what the
//! reader has already waved away.
//!
//! Handbook §8.4 keeps this file free of GPUI types on purpose. Everything here is a plain value
//! that can be built and driven from a unit test with no window, no text system and no renderer —
//! which is what makes the popup's decision table (§8.5) and its accept algorithm (§8.6) testable
//! at all. The window owns an instance of [`SpellingState`]; the transitions over it live in
//! `crate::spelling::popup_state`, and the accept path lives here because it is the state's own
//! operation.

use inkvault_core::{
    DocumentId, SourceOffset,
    document::{EditOutcome, EditorAdapter, GuardedEdit, RangedEditError},
    spelling::{DictionaryStatus, SpellingProposal},
};
use std::collections::{HashSet, VecDeque};
use std::ops::Range;

/// How many departed corrections the veto keeps.
///
/// A bound, not a promise: the editor's undo stack is deeper than this, so a reader who undoes past
/// the thirty-second correction of a sitting can still reach one this state has forgotten — and then
/// the deferred apply lands it again, exactly as before. The number is chosen so that is a session's
/// worth of corrections rather than a handful: the records are four small strings each, and a
/// correction that leaves this stack is memory of an act the reader is very unlikely to undo.
pub const DEPARTED_CAPACITY: usize = 32;

/// A correction the reader can still take back as one unit (ADR-0090).
///
/// Iteration 73 moved the subsystem from "offer, then wait for approval" to autocorrect: the
/// correction lands when the reader types the boundary, and the popup that is left on screen is the
/// *undo* affordance. That needs one fact a [`SpellingProposal`] cannot carry — where the corrected
/// text sits **now** — because the proposal's window describes the text as it was before the
/// transaction ran.
///
/// The proposal itself is *not* kept: its window names a range in a document that no longer exists,
/// and carrying it would leave two ranges for the same correction, one of them always wrong. What is
/// kept is the four things the two gestures actually need — where it is, what it was, what it is, and
/// which words to suppress if the reader waves it away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppliedCorrection {
    pub document_id: DocumentId,
    /// The range the corrected **window** occupies now. The transaction replaces the proposal's whole
    /// window, so this is `window.start .. window.start + corrected.len()` — see [`window_edits`]
    /// for why the window and not the changed tokens. The revert edits exactly this range.
    pub range: Range<SourceOffset>,
    /// The ranges the **changed words** occupy now — the temporary mark's own ranges (ADR-0090,
    /// second revision). The underline the reader sees covers the word that changed and nothing
    /// else; the window's unchanged words are part of the revert but never part of the mark.
    pub marks: Vec<Range<SourceOffset>>,
    /// The window's text as it was, and as it is. Both are whole windows, not single tokens: the
    /// revert is one guarded edit over the whole thing, so the guard pins the unchanged words too.
    pub original: String,
    pub corrected: String,
    /// The words the correction put there, joined by a single space — the whole of what the popup
    /// draws. Computed here rather than in the popup because the proposal it comes from is not kept,
    /// and because the render path must not be able to disagree with what was applied.
    pub replacement: String,
    /// The source words the correction replaced, lowercased — the form the suppression set is keyed
    /// by (handbook §5.2.3). Collected here because the proposal they came from is not kept.
    pub suppressed_words: Vec<String>,
}

/// What happened when the reader asked for the applied correction to be taken back.
///
/// Separate from [`AcceptOutcome`] rather than sharing it: a revert produces no *new* correction, so
/// the `applied` record an accept carries would be meaningless here.
#[derive(Clone, Debug)]
pub enum RevertOutcome {
    /// The inverse transaction landed. The caller runs its ordinary post-edit pipeline.
    Reverted {
        document_id: DocumentId,
        outcome: Box<EditOutcome>,
    },
    /// There was nothing applied to take back, or the text was already back.
    NoOp,
    /// The revert was refused, and the record was dropped. The refusals are [`AcceptRefusal`]'s,
    /// because they are the same refusals — the same document guard, the same staleness check, the
    /// same editor locks.
    Refused(AcceptRefusal),
}

/// A correction the **system spell checker** offers for the word under the caret (ADR-0090, second
/// revision).
///
/// The system pass — NSSpellChecker on macOS, the WinRT checker on Windows — already scans every
/// revision and reports, beside the misspelled ranges, its own ranked corrections for each flagged
/// word. That list *is* what Simplenote's autocorrect is made of, so the plan popup and the
/// boundary apply read it rather than re-deriving a proposal: the plan shown while the reader types
/// a flagged word is the system's top correction for it.
///
/// Plain data, like everything else in this file: the window derives it from the pass's own answer,
/// and the accept path here turns it into one guarded, undoable transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemPlan {
    pub document_id: DocumentId,
    /// The flagged word's range, as the pass reported it (already rebased through later edits).
    pub range: Range<SourceOffset>,
    /// The word as it is in the document right now — the accept's guard reads this back.
    pub word: String,
    /// The system's top correction for it.
    pub suggestion: String,
}

/// A proposal the popup is currently showing.
///
/// The core's [`SpellingProposal`] deliberately does not carry a document: the engine is
/// document-agnostic, and a proposal is a statement about text, not about a file. The popup, on the
/// other hand, must be able to answer "is this still the document I computed it for" — handbook
/// §8.6 refuses the accept when `editor.document_id != p.document_id` — so the identity is attached
/// here, at the layer that has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownProposal {
    pub document_id: DocumentId,
    pub proposal: SpellingProposal,
}

/// A request the worker has not answered yet. At most one per session, and never together with
/// [`SpellingState::shown`] (handbook §8.5, invariant).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingRequest {
    pub request_id: u64,
    pub document_id: DocumentId,
    pub window: Range<SourceOffset>,
}

/// What happened when the reader asked for the shown correction to be applied.
///
/// Not `PartialEq`: the accepted arm carries the editor's own [`EditOutcome`], which holds a rope
/// delta, and giving that type an equality nobody needs would be a worse trade than a test that
/// matches on the variant it expects.
#[derive(Clone, Debug)]
pub enum AcceptOutcome {
    /// The transaction landed. The caller runs its ordinary post-edit pipeline **before** recording
    /// [`AcceptOutcome::Accepted::applied`] in [`SpellingState::applied`] — see the note on
    /// [`SpellingState::accept`].
    Accepted {
        document_id: DocumentId,
        outcome: Box<EditOutcome>,
        changes: usize,
        /// Where the correction landed, for the caller to remember once the pipeline has run.
        applied: AppliedCorrection,
    },
    /// The popup was already gone.
    NoOp,
    /// The correction was refused, and the popup was hidden.
    Refused(AcceptRefusal),
}

/// Why an accept was refused (handbook §8.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcceptRefusal {
    /// The editor is not editable right now: read-only, reading mode, a historical preview, a code
    /// language, an unsupported encoding, or an open IME composition.
    Policy,
    /// The active document is no longer the one the proposal was computed for.
    Document,
    /// The window no longer spells what the proposal was computed from.
    Stale,
    /// The transaction itself failed. Every one of these is a bug in the caller, not a reader
    /// mistake, which is why they are logged at `error` rather than surfaced as a notice.
    Internal(RangedEditError),
}

/// The word the reader waved away while it was still being typed (ADR-0093).
///
/// `Escape` over a plan suppresses the plan's own words; `Escape` with **nothing** on screen — a
/// short or correct word the pass has not flagged, or one still mid-typing — must mean the same
/// thing: this word is the reader's own, custom, and no recommendation is wanted for it. The word
/// is not finished, though, so what is remembered is its **start**: the one fact that survives the
/// word growing keystroke by keystroke. The record converts to an ordinary string suppression
/// when the word's boundary lands and clears when the reader's caret leaves the word behind or an
/// edit removes characters (a rewrite is a new word).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DismissedWord {
    pub document_id: DocumentId,
    /// Where the dismissed word begins, in the document's source bytes.
    pub word_start: SourceOffset,
}

/// The subsystem's foreground state (handbook §8.4).
pub struct SpellingState {
    /// A mirror of the engine's `OnceLock`, kept here because the UI must be able to read it
    /// without blocking on a 3.5 MB dictionary parse.
    pub status: DictionaryStatus,
    pub next_request_id: u64,
    pub pending: Option<PendingRequest>,
    pub shown: Option<ShownProposal>,
    /// The last correction that landed and can still be taken back (ADR-0090). At most one: a new
    /// boundary supersedes it, because the reader's attention has moved on and an undo affordance
    /// for the word before last is a surface with no reader.
    ///
    /// This is the **mark**: the correction whose underline the reader can still see, and the one
    /// `Escape` takes back out. It is dropped the moment the caret leaves it.
    pub applied: Option<AppliedCorrection>,
    /// The corrections whose mark the caret has left (iteration 87, item 4; a **stack** since
    /// iteration 91's second correction) — **memory, not a mark**.
    ///
    /// `applied` used to be both, and that was the bug: `on_caret` dropped it as soon as the caret
    /// moved more than `CARET_SLACK_BYTES` past the correction, and `cmd+z` a moment later then
    /// found nothing to veto. The undo still reverted the correction, but no word was suppressed, so
    /// the pass that was already in flight — ADR-0092's deferred apply — landed it again, and only
    /// the second `cmd+z` stuck.
    ///
    /// The two jobs are genuinely different. The mark is *presentation* and belongs where the eye is;
    /// the veto is *memory* of what the reader was last told, and `cmd+z` can arrive from anywhere.
    /// Keeping the record here rather than suppressing on the way out matters too: leaving a
    /// correction is **not** a rejection (ADR-0093 D1), so the word must stay correctable — it just
    /// has to be recognisable if the reader undoes it.
    ///
    /// It was one slot until iteration 91's second correction, on the argument that "undo is
    /// last-in-first-out, so the correction an undo can reach is the most recent one". That argument
    /// is wrong in the case the reader reported: a **newer** correction lands while an older one is
    /// still in the undo stack, the caret leaves the newer one, and the older record is evicted —
    /// after which the undo reaches the older correction with nothing to recognise it. Newest first,
    /// bounded by [`DEPARTED_CAPACITY`].
    pub departed: VecDeque<AppliedCorrection>,
    /// `(document, lowercased source word)` for every change the reader has dismissed this session
    /// (handbook §5.2.3). Session-scoped on purpose: it is a statement about this sitting, not a
    /// durable preference — a word added to the user dictionary is the durable form of the same
    /// wish.
    pub suppressed: HashSet<(DocumentId, String)>,
    /// The word the reader dismissed while it was still being typed (ADR-0093) — at most one. The
    /// record guards the growing word against plans that derive from its **start**, and converts
    /// to a string suppression when the word's boundary lands.
    pub dismissed: Option<DismissedWord>,
}

impl Default for SpellingState {
    fn default() -> Self {
        Self {
            status: DictionaryStatus::Loading,
            next_request_id: 0,
            pending: None,
            shown: None,
            applied: None,
            departed: VecDeque::new(),
            suppressed: HashSet::new(),
            dismissed: None,
        }
    }
}

impl SpellingState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether a request may be sent at all: the dictionaries must be loaded and healthy, the
    /// setting must be on, and the reader must not be mid-composition (handbook §8.5).
    #[must_use]
    pub fn accepts_requests(&self, enabled: bool) -> bool {
        enabled && matches!(self.status, DictionaryStatus::Ready { .. })
    }

    /// Whether the reader has already dismissed this word in this document.
    ///
    /// Linear rather than a borrowed-key lookup: the set holds one entry per dismissal in a
    /// sitting, so it is small by construction, and a scan keeps the key type honest — a
    /// `Borrow`-based lookup would need the `(DocumentId, String)` pair to be constructible from a
    /// borrowed `&str`, which it is not.
    #[must_use]
    pub fn is_suppressed(&self, document_id: DocumentId, lower_word: &str) -> bool {
        self.suppressed
            .iter()
            .any(|(id, word)| *id == document_id && word == lower_word)
    }

    /// Apply the shown proposal as one undoable transaction (handbook §8.6, ADR-0090).
    ///
    /// The state's half of the algorithm is here; the caller supplies the two facts only the window
    /// knows — which document is active, and whether the editor is editable right now — and runs
    /// the post-edit pipeline on success. The popup is hidden on **every** path, including the
    /// refusals, because a popup that survives its own failed accept is a popup that lies.
    ///
    /// The applied record comes back in the outcome rather than being stored here, and that is
    /// deliberate: the post-edit pipeline runs `on_edit`, which drops an applied record whose range
    /// the edit touched — and *this* edit is the one that created it. The caller stores it after the
    /// pipeline, which is the only order in which the record survives its own creation.
    pub fn accept(
        &mut self,
        active_document: Option<DocumentId>,
        editable: bool,
        editor: &mut EditorAdapter,
    ) -> AcceptOutcome {
        let Some(shown) = self.shown.take() else {
            return AcceptOutcome::NoOp;
        };
        if !editable || editor.is_composing() {
            return AcceptOutcome::Refused(AcceptRefusal::Policy);
        }
        if active_document != Some(shown.document_id) {
            return AcceptOutcome::Refused(AcceptRefusal::Document);
        }
        let proposal = &shown.proposal;
        if editor
            .slice(proposal.window.start.0..proposal.window.end.0)
            .as_deref()
            != Some(proposal.original.as_str())
        {
            return AcceptOutcome::Refused(AcceptRefusal::Stale);
        }
        let edits = window_edits(proposal);
        let changes = proposal.changes.len();
        let applied = AppliedCorrection {
            document_id: shown.document_id,
            // Exact, not estimated: `window_edits` guarantees the transaction's span *is* the
            // window, so the corrected text starts where the window starts.
            range: SourceOffset(proposal.window.start.0)
                ..SourceOffset(proposal.window.start.0 + proposal.corrected.len()),
            marks: changed_token_ranges(proposal),
            original: proposal.original.clone(),
            corrected: proposal.corrected.clone(),
            replacement: replacement_label(proposal),
            suppressed_words: proposal
                .changes
                .iter()
                .map(|change| change.from.to_lowercase())
                .collect(),
        };
        match editor.apply_ranged_edits_as_transaction(&edits) {
            Ok(Some(outcome)) => AcceptOutcome::Accepted {
                document_id: shown.document_id,
                outcome: Box::new(outcome),
                changes,
                applied,
            },
            // Every guard matched and nothing moved: the correction is already in the text. Not an
            // error, and not an edit either — the popup closes and the document is untouched.
            Ok(None) => AcceptOutcome::NoOp,
            Err(error) => AcceptOutcome::Refused(AcceptRefusal::Internal(error)),
        }
    }

    /// Apply the **system checker's** correction for one word, as one undoable transaction (ADR-0090,
    /// second revision).
    ///
    /// The mirror of [`Self::accept`] for a plan that came off the system pass rather than off the
    /// engine: the guards are the same (editable, the right document, the range still spelling the
    /// word it was read from), the transaction is one guarded edit, and the applied record carries
    /// the changed word — and only it — as the temporary mark. The caret is preserved by the
    /// transaction, so applying after the reader typed the boundary does not yank it back into the
    /// word.
    pub fn accept_system(
        &mut self,
        active_document: Option<DocumentId>,
        editable: bool,
        editor: &mut EditorAdapter,
        plan: SystemPlan,
    ) -> AcceptOutcome {
        if !editable || editor.is_composing() {
            return AcceptOutcome::Refused(AcceptRefusal::Policy);
        }
        if active_document != Some(plan.document_id) {
            return AcceptOutcome::Refused(AcceptRefusal::Document);
        }
        if editor
            .slice(plan.range.start.0..plan.range.end.0)
            .as_deref()
            != Some(plan.word.as_str())
        {
            return AcceptOutcome::Refused(AcceptRefusal::Stale);
        }
        let applied = AppliedCorrection {
            document_id: plan.document_id,
            range: SourceOffset(plan.range.start.0)
                ..SourceOffset(plan.range.start.0 + plan.suggestion.len()),
            marks: vec![
                SourceOffset(plan.range.start.0)
                    ..SourceOffset(plan.range.start.0 + plan.suggestion.len()),
            ],
            original: plan.word.clone(),
            corrected: plan.suggestion.clone(),
            replacement: plan.suggestion.clone(),
            suppressed_words: vec![plan.word.to_lowercase()],
        };
        match editor.apply_ranged_edits_as_transaction(&[GuardedEdit {
            range: plan.range.clone(),
            expected: plan.word,
            replacement: applied.corrected.clone(),
        }]) {
            Ok(Some(outcome)) => AcceptOutcome::Accepted {
                document_id: plan.document_id,
                outcome: Box::new(outcome),
                changes: 1,
                applied,
            },
            Ok(None) => AcceptOutcome::NoOp,
            Err(error) => AcceptOutcome::Refused(AcceptRefusal::Internal(error)),
        }
    }

    /// Take the applied correction back out, as one undoable transaction (ADR-0090).
    ///
    /// The mirror of [`Self::accept`], and deliberately its mirror rather than `editor.undo()`: the
    /// reader may have typed since, and an undo would take *their* keystrokes with it. The revert is
    /// a guarded edit like any other — the range must still spell the correction — so a document
    /// that moved under it is refused instead of overwritten.
    ///
    /// **The words are suppressed here, not by the caller** (iteration 91, item 5). Taking a
    /// correction back out is a rejection, exactly as `cmd+z` is (ADR-0093), and the one record that
    /// names the words is consumed by this call — so the post-edit pipeline's `on_edit`, which is
    /// where every *other* route records the veto, finds nothing left to suppress. Without this the
    /// next boundary keystroke re-derives the same correction and lands it again: the report was
    /// "undo reverts it and then it comes back a second later", and the second press of `cmd+z` that
    /// the reader then needs is the same defect seen from the keyboard.
    ///
    /// A **refusal** is not a rejection, so the record is put back on the two refusals that leave it
    /// meaningful. Losing it was a second, quieter defect: a revert refused because an IME
    /// composition was open left the reader with no record at all, and no way back from the
    /// correction by either `escape` or `cmd+z`.
    pub fn revert(
        &mut self,
        active_document: Option<DocumentId>,
        editable: bool,
        editor: &mut EditorAdapter,
    ) -> RevertOutcome {
        let Some(applied) = self.applied.take() else {
            return RevertOutcome::NoOp;
        };
        if !editable || editor.is_composing() {
            self.applied = Some(applied);
            return RevertOutcome::Refused(AcceptRefusal::Policy);
        }
        if active_document != Some(applied.document_id) {
            self.applied = Some(applied);
            return RevertOutcome::Refused(AcceptRefusal::Document);
        }
        if editor
            .slice(applied.range.start.0..applied.range.end.0)
            .as_deref()
            != Some(applied.corrected.as_str())
        {
            return RevertOutcome::Refused(AcceptRefusal::Stale);
        }
        let edits = [GuardedEdit {
            range: applied.range.clone(),
            expected: applied.corrected.clone(),
            replacement: applied.original.clone(),
        }];
        match editor.apply_ranged_edits_as_transaction(&edits) {
            Ok(Some(outcome)) => {
                for word in &applied.suppressed_words {
                    self.suppressed.insert((applied.document_id, word.clone()));
                }
                RevertOutcome::Reverted {
                    document_id: applied.document_id,
                    outcome: Box::new(outcome),
                }
            }
            // Nothing moved, so nothing was taken back out: the record goes back rather than being
            // lost to a no-op.
            Ok(None) => {
                self.applied = Some(applied);
                RevertOutcome::NoOp
            }
            Err(error) => RevertOutcome::Refused(AcceptRefusal::Internal(error)),
        }
    }
}

/// The ranges the **changed tokens** occupy once the correction has landed (ADR-0090, second
/// revision).
///
/// Each change replaces `from` with `to`, so every earlier change shifts the ones behind it by the
/// difference. Walking the changes in order and accumulating that difference gives each changed
/// token's post-edit span without re-deriving the transaction's own arithmetic — the same shape the
/// underline in the editor is drawn from, so the mark cannot be wider than what actually changed.
#[must_use]
fn changed_token_ranges(proposal: &SpellingProposal) -> Vec<Range<SourceOffset>> {
    let mut marks = Vec::with_capacity(proposal.changes.len());
    let mut delta: isize = 0;
    for change in &proposal.changes {
        let start = change.range.start.0 as isize + delta;
        let end = start + change.to.len() as isize;
        if end > start {
            marks.push(SourceOffset(start.max(0) as usize)..SourceOffset(end as usize));
        }
        delta += change.to.len() as isize - change.from.len() as isize;
    }
    marks
}

/// `word` with its first **letter** uppercased — leading decoration (`«`, `"`, `(`) rides along
/// untouched, the rest of the word is unchanged (ADR-0091, ADR-0092).
///
/// Shared by the capitalization rule and the deferred boundary apply. The pass keys its
/// suggestions by the *lowercased* word, but the reader — or the capitalization rule itself — may
/// have capitalized the word since the pass ran, and a correction must keep their case.
#[must_use]
pub(crate) fn with_initial_capital(word: &str) -> String {
    // The leading run of non-alphanumeric characters is decoration: everything before the first
    // letter or digit.
    let decor = word
        .char_indices()
        .take_while(|(_, character)| !character.is_alphanumeric())
        .map(|(index, character)| index + character.len_utf8())
        .last()
        .unwrap_or(0);
    let mut capitalized = String::with_capacity(word.len() + 2);
    capitalized.push_str(&word[..decor]);
    let mut characters = word[decor..].chars();
    if let Some(first) = characters.next() {
        capitalized.extend(first.to_uppercase());
    }
    capitalized.push_str(characters.as_str());
    capitalized
}

/// Whether the word that starts at `word_start` opens a sentence (ADR-0091, revised by ADR-0099).
///
/// One rule, and now two callers: the boundary pass asks it to decide whether to capitalise the word
/// it has just closed, and the platform-correction path asks it to decide whether the suggestion it
/// is about to land must carry a capital (iteration 91, item 6). Two copies of this question would be
/// two answers to "is this the start of a sentence", and the reader would see one of them applied and
/// the other not — which is exactly the defect item 6 names.
///
/// Everything it reads lies in `source[..word_start]`, so it says nothing about the word itself and
/// nothing about what follows it:
///
/// - the word opens its own line, or the line's text before it is nothing but a list marker
///   ([`inkvault_core::spelling::line_prefix_opens_block`]) — one Enter is enough, and a bullet or a
///   numbered marker counts too;
/// - or the text before it, with a run of *closing* quotes and brackets stripped, ends a sentence
///   (`. ! ? …`), with no digit before the punctuation, because `2.` is a list marker or a decimal.
///
/// The first bullet runs first and wins, which is the one place the two readings of `2.` meet: at
/// the start of a line it is a numbered marker and opens a block, and after a word it is a decimal
/// and does not open a sentence. Answering it any other way would make this predicate contradict
/// [`inkvault_core::spelling::line_prefix_opens_block`], which the capitalisation pass has always
/// asked.
///
/// `false` for an offset that is not a character boundary, rather than a panic: this is asked from a
/// projection over text the reader is still typing into.
#[must_use]
pub fn word_opens_sentence(source: &str, word_start: usize) -> bool {
    let Some(before) = source.get(..word_start) else {
        return false;
    };
    // What the word follows: whitespace stripped, then a run of *closing* quotes and brackets
    // stripped (an opening quote is word decoration, not context).
    let mut context = before.trim_end();
    while let Some(last) = context.chars().last() {
        if !matches!(last, '»' | '"' | '\'' | ')' | ']' | '}' | '’' | '”') {
            break;
        }
        context = &context[..context.len() - last.len_utf8()];
    }
    // The prefix is the line's text before the word, so a marker has to be the whole of it: `* item`
    // asked about a word later in the item is not a block start.
    let line_start = before.rfind('\n').map_or(0, |index| index + 1);
    inkvault_core::spelling::line_prefix_opens_block(&before[line_start..])
        || match context.chars().last() {
            None => true,
            Some('.') | Some('!') | Some('?') | Some('…') => {
                // `2.` is a list marker or a decimal, not a sentence end.
                !context
                    .chars()
                    .rev()
                    .nth(1)
                    .is_some_and(|character| character.is_ascii_digit())
            }
            _ => false,
        }
}

/// The suggestion a landed correction must carry, with the case the reader is owed
/// (iteration 91, item 6).
///
/// Two reasons to capitalise, and they are **one** function so the boundary's own rule and the
/// platform's correction cannot disagree:
///
/// - the reader capitalised the word, and a correction must keep their case;
/// - or the word opens a sentence, which the platform does not know. `потмо` at the start of a
///   sentence comes back from the checker as `потом`, and the capitalisation rule never runs for it,
///   because a landed system correction short-circuits `after_spelling_edit`'s chain. Applying the
///   rule *inside* the correction is what makes the two rules work together instead of one silently
///   cancelling the other: one edit, one undo entry, and the reader sees `Потом`.
///
/// Already-capitalised suggestions pass through [`with_initial_capital`] unchanged, so asking this
/// twice is the same as asking it once.
#[must_use]
pub(crate) fn suggestion_with_owed_case(
    suggestion: &str,
    word: &str,
    opens_sentence: bool,
) -> String {
    if opens_sentence || word.chars().next().is_some_and(char::is_uppercase) {
        with_initial_capital(suggestion)
    } else {
        suggestion.to_owned()
    }
}

/// The word the boundary just closed, capitalized — when it opens a sentence or a paragraph
/// (ADR-0091, revised by ADR-0099).
///
/// The platform checkers flag misspellings and rank corrections; **sentence capitalization is not a
/// misspelling**, so no pass offers it and the boundary used to apply nothing for it. This rule is
/// the local answer, and it is deliberately narrow:
///
/// - the word is the run of non-whitespace immediately before the boundary keystroke — empty when
///   the boundary doubles a separator, which capitalizes nothing. Leading decoration (`«`, `"`,
///   `(`) is part of the word: the plan replaces the whole run and capitalizes the first *letter*
///   behind it, so «делать becomes «Делать in one edit;
/// - that first letter must be lowercase: digits and punctuation are not a sentence, and a word
///   that is already capitalized is a name or an acronym far more often than a mistake;
/// - what precedes the word must open a sentence. Two questions are asked, and the first one is
///   [`inkvault_core::spelling::line_prefix_opens_block`]: does the word open its own line, or does
///   the line's text before it consist only of a list marker (`*`, `-`, `+`, `•`, `1.`, `1)`)? A
///   single newline is enough — a line that follows a line of prose starts a new sentence, and this
///   is the rule the underline pass has always used (iteration 79, item 1). Failing that, the
///   preceding text must end a sentence: `. ! ? …` after a run of closing quotes and brackets, with
///   no digit before the punctuation, because `2.` is a decimal rather than a sentence end;
/// - the word must not sit inside a non-prose range: code, link targets and their kin are never
///   sentences.
///
/// Known narrownesses, accepted: an abbreviation with a spaced period («и т. д. потом»)
/// capitalizes «потом» exactly as the platform autocorrect does. Both this and a reader who
/// simply minds the rule have `cmd+z` and the popup's close button behind it.
///
/// The answer comes back in [`SystemPlan`] form so the boundary path can land it with the system
/// checker's own machinery: one guarded edit, one undo entry, the capitalized word as the
/// temporary mark.
#[must_use]
pub fn capitalization_plan(
    document_id: DocumentId,
    source: &str,
    boundary: usize,
    excluded: &[Range<SourceOffset>],
) -> Option<SystemPlan> {
    let boundary = boundary.min(source.len());
    let before = source.get(..boundary)?;
    // The word the separator closed: the run of non-whitespace immediately before it. `last` of
    // the reversed, whitespace-terminated walk is the run's own start; nothing at all means the
    // boundary doubled a separator and there is no word to capitalize.
    let word_start = before
        .char_indices()
        .rev()
        .take_while(|(_, character)| !character.is_whitespace())
        .map(|(index, _)| index)
        .last()?;
    let word = source.get(word_start..boundary)?;
    // Leading decoration is capitalized behind: everything up to the first letter or digit.
    let decor = word
        .char_indices()
        .take_while(|(_, character)| !character.is_alphanumeric())
        .map(|(index, character)| index + character.len_utf8())
        .last()
        .unwrap_or(0);
    let first = word[decor..].chars().next()?;
    if !first.is_alphabetic() || !first.is_lowercase() {
        return None;
    }
    if excluded
        .iter()
        .any(|range| range.start.0 < boundary && word_start < range.end.0)
    {
        return None;
    }
    // What the word follows is [`word_opens_sentence`]'s question, asked once here and once by the
    // platform-correction path, so the two can never disagree about where a sentence begins.
    if !word_opens_sentence(source, word_start) {
        return None;
    }
    Some(SystemPlan {
        document_id,
        range: SourceOffset(word_start)..SourceOffset(boundary),
        word: word.to_owned(),
        suggestion: with_initial_capital(word),
    })
}

/// The one line the popup draws: the words the correction put there, and nothing else (ADR-0090).
///
/// Only the changed tokens, joined by a single space. The reader asked for this surface to name what
/// changed rather than to repeat the sentence it changed inside — the sentence is on screen directly
/// above it, and repeating it is what made the old popup three lines tall.
///
/// A change whose replacement is empty (a token the engine deleted) contributes nothing; a proposal
/// with no changes at all is never applied (handbook §5.2), so the empty string here is unreachable
/// in practice and harmless if it is not.
#[must_use]
pub(crate) fn replacement_label(proposal: &SpellingProposal) -> String {
    proposal
        .changes
        .iter()
        .map(|change| change.to.as_str())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The guarded edits that rewrite a proposal's **whole window** (ADR-0090).
///
/// The unchanged stretches are included as identity edits on purpose, and so are the empty ones at
/// the two ends. `apply_ranged_edits_as_transaction` works over `first.start..last.end`, so pinning
/// an edit to each end of the window makes that span exactly the window — which is what lets
/// [`SpellingState::accept`] answer "where does the corrected text sit now" as
/// `window.start + corrected.len()` instead of re-deriving the transaction's own arithmetic in a
/// second place. A second implementation of that arithmetic is a second place for it to be wrong.
///
/// The identity edits buy a stronger guard for free: the transaction now pins the whole window, so a
/// correction can no longer land on text that changed outside the token it corrects. The window is at
/// most 256 bytes (handbook §7.1), so the extra region is a few words — the highlight inside it is
/// recomputed by the next spell-check pass, and everything outside it survives untouched, which is
/// the property `apply_batch_as_transaction` could not give (handbook §8.2, decision D12).
fn window_edits(proposal: &SpellingProposal) -> Vec<GuardedEdit> {
    let base = proposal.window.start.0;
    let original = proposal.original.as_str();
    let unchanged = |start: usize, end: usize| GuardedEdit {
        range: SourceOffset(start)..SourceOffset(end),
        expected: original
            .get(start.saturating_sub(base)..end.saturating_sub(base))
            .unwrap_or_default()
            .to_owned(),
        replacement: original
            .get(start.saturating_sub(base)..end.saturating_sub(base))
            .unwrap_or_default()
            .to_owned(),
    };
    let mut edits = Vec::with_capacity(proposal.changes.len() * 2 + 1);
    let mut at = base;
    for change in &proposal.changes {
        // Zero-length when the change starts where the previous one ended, which is the ordinary
        // case. It is still pushed: its job is to hold the *start* of the span down.
        if change.range.start.0 >= at {
            edits.push(unchanged(at, change.range.start.0));
        }
        edits.push(GuardedEdit {
            range: change.range.clone(),
            expected: change.from.clone(),
            replacement: change.to.clone(),
        });
        at = change.range.end.0.max(at);
    }
    if proposal.window.end.0 >= at {
        edits.push(unchanged(at, proposal.window.end.0));
    }
    edits
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::spelling::{EditKind, TokenChange};

    fn proposal_at(source: &str, from: &str, to: &str) -> (EditorAdapter, ShownProposal) {
        let editor = EditorAdapter::new(source);
        let start = source.find(from).expect("the fixture contains the word");
        let change = TokenChange {
            range: SourceOffset(start)..SourceOffset(start + from.len()),
            from: from.to_owned(),
            to: to.to_owned(),
            score_permille: 900,
            edit: EditKind::Other,
        };
        let proposal = SpellingProposal {
            window: change.range.clone(),
            original: from.to_owned(),
            corrected: to.to_owned(),
            changes: vec![change],
        };
        (
            editor,
            ShownProposal {
                document_id: DocumentId(7),
                proposal,
            },
        )
    }

    #[test]
    fn accepting_a_live_proposal_edits_the_document_and_reports_the_change_count() {
        let (mut editor, shown) = proposal_at("Я использую json тчерез ", "тчерез", "через");
        let mut state = SpellingState::new();
        state.shown = Some(shown);
        match state.accept(Some(DocumentId(7)), true, &mut editor) {
            AcceptOutcome::Accepted {
                document_id,
                changes,
                ..
            } => {
                assert_eq!(document_id, DocumentId(7));
                assert_eq!(changes, 1);
            }
            other => panic!("expected an accept, got {other:?}"),
        }
        assert_eq!(editor.source(), "Я использую json через ");
        assert!(state.shown.is_none(), "the popup is hidden by the accept");
    }

    #[test]
    fn a_refused_accept_hides_the_popup_and_leaves_the_document_alone() {
        let (mut editor, shown) = proposal_at("Я использую json тчерез ", "тчерез", "через");
        let mut state = SpellingState::new();
        state.shown = Some(shown);
        assert!(matches!(
            state.accept(Some(DocumentId(7)), false, &mut editor),
            AcceptOutcome::Refused(AcceptRefusal::Policy)
        ));
        assert_eq!(editor.source(), "Я использую json тчерез ");
        assert!(state.shown.is_none());
    }

    #[test]
    fn a_proposal_for_another_document_is_refused_rather_than_applied_elsewhere() {
        let (mut editor, shown) = proposal_at("тчерез ", "тчерез", "через");
        let mut state = SpellingState::new();
        state.shown = Some(shown);
        assert!(matches!(
            state.accept(Some(DocumentId(8)), true, &mut editor),
            AcceptOutcome::Refused(AcceptRefusal::Document)
        ));
        assert_eq!(editor.source(), "тчерез ");
    }

    /// The record of a landed system correction, at `range` in `corrected`'s place.
    fn landed_correction(
        range: Range<SourceOffset>,
        original: &str,
        corrected: &str,
    ) -> AppliedCorrection {
        AppliedCorrection {
            document_id: DocumentId(7),
            range: range.clone(),
            marks: vec![range],
            original: original.to_owned(),
            corrected: corrected.to_owned(),
            replacement: corrected.to_owned(),
            suppressed_words: vec![original.to_lowercase()],
        }
    }

    /// Iteration 91, item 5: a correction taken back out must not be landed again a second later.
    ///
    /// `revert` **consumes** the record that names the words, so the post-edit pipeline's `on_edit` —
    /// where every other veto is recorded — finds nothing to suppress. The words therefore have to
    /// go into the suppression set here, or the next boundary keystroke re-derives the same
    /// correction and lands it: "undo reverts it and then it comes back", and the second `cmd+z` the
    /// reader then needs.
    ///
    /// The second half is the quieter defect in the same function: it took the record before it
    /// asked whether it could act, so a refusal lost it and left the reader with no way back from
    /// the correction by `escape` or `cmd+z`.
    #[test]
    fn a_reverted_correction_suppresses_its_word_and_a_refusal_keeps_the_record() {
        // «я через » — «через» is five two-byte letters at 3..13.
        let mut editor = EditorAdapter::new("я через ");
        let mut state = SpellingState::new();
        state.applied = Some(landed_correction(
            SourceOffset(3)..SourceOffset(13),
            "тчерез",
            "через",
        ));
        assert!(!state.is_suppressed(DocumentId(7), "тчерез"));
        match state.revert(Some(DocumentId(7)), true, &mut editor) {
            RevertOutcome::Reverted { .. } => {}
            other => panic!("expected a revert, got {other:?}"),
        }
        assert_eq!(editor.source(), "я тчерез ");
        assert!(state.applied.is_none(), "the record is consumed");
        assert!(
            state.is_suppressed(DocumentId(7), "тчерез"),
            "the words are suppressed by the revert itself, or the next boundary lands it again"
        );
        assert!(
            !state.is_suppressed(DocumentId(8), "тчерез"),
            "and only for the document it happened in"
        );

        // A refusal is not a rejection: nothing was taken back out, so the record stays.
        let mut editor = EditorAdapter::new("я через ");
        let mut state = SpellingState::new();
        state.applied = Some(landed_correction(
            SourceOffset(3)..SourceOffset(13),
            "тчерез",
            "через",
        ));
        assert!(matches!(
            state.revert(Some(DocumentId(7)), false, &mut editor),
            RevertOutcome::Refused(AcceptRefusal::Policy)
        ));
        assert!(
            state.applied.is_some(),
            "a refused revert may not swallow the record"
        );
        assert!(!state.is_suppressed(DocumentId(7), "тчерез"));
        assert_eq!(editor.source(), "я через ", "and it changed nothing");
    }

    #[test]
    fn a_window_that_no_longer_spells_the_original_is_refused() {
        let (mut editor, shown) = proposal_at("тчерез ", "тчерез", "через");
        let mut state = SpellingState::new();
        state.shown = Some(shown);
        // The reader typed over the window after the proposal was made.
        editor.replace(0..12, "через ").expect("replace");
        assert!(matches!(
            state.accept(Some(DocumentId(7)), true, &mut editor),
            AcceptOutcome::Refused(AcceptRefusal::Stale)
        ));
    }

    #[test]
    fn an_open_composition_refuses_the_accept_without_committing_it() {
        let (mut editor, shown) = proposal_at("тчерез ", "тчерез", "через");
        editor
            .replace_composing(0..0, "й")
            .expect("a composition opens");
        assert!(editor.is_composing());
        let mut state = SpellingState::new();
        state.shown = Some(shown);
        assert!(matches!(
            state.accept(Some(DocumentId(7)), true, &mut editor),
            AcceptOutcome::Refused(AcceptRefusal::Policy)
        ));
        assert!(
            editor.is_composing(),
            "a refused correction must not silently finish the reader's IME session"
        );
    }

    #[test]
    fn an_accept_with_no_popup_is_a_no_op() {
        let mut editor = EditorAdapter::new("тчерез ");
        let mut state = SpellingState::new();
        assert!(matches!(
            state.accept(Some(DocumentId(7)), true, &mut editor),
            AcceptOutcome::NoOp
        ));
    }

    #[test]
    fn requests_are_only_accepted_once_the_dictionaries_are_ready() {
        let mut state = SpellingState::new();
        assert!(!state.accepts_requests(true), "loading is not ready");
        state.status = DictionaryStatus::Ready {
            fingerprint: "abc".into(),
        };
        assert!(state.accepts_requests(true));
        assert!(!state.accepts_requests(false), "the setting still gates it");
    }

    #[test]
    fn suppression_is_scoped_to_one_document() {
        let mut state = SpellingState::new();
        state
            .suppressed
            .insert((DocumentId(1), "тчерез".to_owned()));
        assert!(state.is_suppressed(DocumentId(1), "тчерез"));
        assert!(!state.is_suppressed(DocumentId(2), "тчерез"));
        assert!(!state.is_suppressed(DocumentId(1), "через"));
    }

    /// A proposal whose window is wider than the token it changes. This is the shape the multi-word
    /// look-back produces, and the shape that tells "the applied range is the window" apart from
    /// "the applied range is the changed token".
    fn proposal_over_window(
        source: &str,
        window: Range<usize>,
        change: Range<usize>,
        from: &str,
        to: &str,
    ) -> (EditorAdapter, ShownProposal) {
        let editor = EditorAdapter::new(source);
        let original = source[window.clone()].to_owned();
        let mut corrected = original.clone();
        corrected.replace_range(change.start - window.start..change.end - window.start, to);
        let proposal = SpellingProposal {
            window: SourceOffset(window.start)..SourceOffset(window.end),
            original,
            corrected,
            changes: vec![TokenChange {
                range: SourceOffset(change.start)..SourceOffset(change.end),
                from: from.to_owned(),
                to: to.to_owned(),
                score_permille: 900,
                edit: EditKind::Other,
            }],
        };
        (
            editor,
            ShownProposal {
                document_id: DocumentId(7),
                proposal,
            },
        )
    }

    /// The identity edits hold both ends of the window down, so the transaction's span is the window
    /// and not the changed token. Without them a two-token window would report the wrong range.
    ///
    /// The offsets are **bytes**: «через тчерез » is 10 bytes of window prefix, then the 12-byte
    /// token, then a trailing space, so the window is `0..23` and the change is `11..23`.
    #[test]
    fn the_window_edits_pin_both_ends_of_the_window() {
        let (_, shown) = proposal_over_window("через тчерез ", 0..23, 11..23, "тчерез", "через");
        let edits = window_edits(&shown.proposal);
        assert_eq!(
            edits.first().map(|edit| edit.range.start.0),
            Some(0),
            "the span has to start at the window, not at the changed token"
        );
        assert_eq!(edits.last().map(|edit| edit.range.end.0), Some(23));
        assert_eq!(edits.len(), 3, "unchanged, changed, unchanged");
        assert!(
            edits[0].expected == edits[0].replacement,
            "the first edit is an identity edit and must not rewrite anything"
        );
    }

    /// ADR-0090: the applied record names the whole window, so the revert can put the whole window
    /// back — including the unchanged words, which is what makes the guard on the revert exact.
    #[test]
    fn the_applied_record_names_the_whole_window_and_the_revert_puts_it_back() {
        let (mut editor, shown) =
            proposal_over_window("через тчерез ", 0..23, 11..23, "тчерез", "через");
        let mut state = SpellingState::new();
        state.shown = Some(shown);
        let applied = match state.accept(Some(DocumentId(7)), true, &mut editor) {
            AcceptOutcome::Accepted { applied, .. } => applied,
            other => panic!("expected an accept, got {other:?}"),
        };
        assert_eq!(editor.source(), "через через ");
        assert_eq!(
            applied.range,
            SourceOffset(0)..SourceOffset(21),
            "the corrected window is «через через», 21 bytes"
        );
        assert_eq!(
            applied.marks,
            vec![SourceOffset(11)..SourceOffset(21)],
            "the mark covers only the word that changed («тчерез» at 11..23 became «через», 10 bytes)"
        );
        assert_eq!(applied.corrected, "через через");
        assert_eq!(applied.original, "через тчерез");
        assert_eq!(applied.replacement, "через");

        state.applied = Some(applied);
        assert!(matches!(
            state.revert(Some(DocumentId(7)), true, &mut editor),
            RevertOutcome::Reverted { .. }
        ));
        assert_eq!(editor.source(), "через тчерез ");
        assert!(
            state.applied.is_none(),
            "a reverted correction is no longer undoable"
        );
    }

    /// The record is handed back rather than stored, because the post-edit pipeline runs `on_edit`
    /// and this very edit would otherwise drop the record it created.
    #[test]
    fn the_accept_hands_the_record_back_instead_of_storing_it() {
        let (mut editor, shown) = proposal_at("тчерез ", "тчерез", "через");
        let mut state = SpellingState::new();
        state.shown = Some(shown);
        assert!(matches!(
            state.accept(Some(DocumentId(7)), true, &mut editor),
            AcceptOutcome::Accepted { .. }
        ));
        assert!(state.applied.is_none());
    }

    /// ADR-0090, second revision: the system checker's plan lands as its own undo entry, keeps the
    /// boundary the reader typed, leaves the caret after it, and marks only the word.
    #[test]
    fn the_system_plan_lands_as_one_undo_entry_and_leaves_the_readers_space() {
        let mut editor = EditorAdapter::new("делаь ");
        // The reader has already typed the boundary, so the caret sits after the space
        // («делаь» is ten bytes, plus the space).
        editor.set_cursor(SourceOffset(11), false).expect("caret");
        let mut state = SpellingState::new();
        let plan = SystemPlan {
            document_id: DocumentId(7),
            range: SourceOffset(0)..SourceOffset(10),
            word: "делаь".to_owned(),
            suggestion: "делать".to_owned(),
        };
        let applied = match state.accept_system(Some(DocumentId(7)), true, &mut editor, plan) {
            AcceptOutcome::Accepted { applied, .. } => applied,
            other => panic!("expected an accept, got {other:?}"),
        };
        assert_eq!(editor.source(), "делать ");
        assert_eq!(
            editor.cursor_offset(),
            SourceOffset(13),
            "the caret stays after the reader's space"
        );
        assert_eq!(applied.range, SourceOffset(0)..SourceOffset(12));
        assert_eq!(
            applied.marks,
            vec![SourceOffset(0)..SourceOffset(12)],
            "the mark is the word, and only the word"
        );
        assert_eq!(applied.replacement, "делать");
        // One undo takes the replacement and nothing else: the space is the reader's.
        state.applied = Some(applied);
        assert!(editor.undo());
        assert_eq!(editor.source(), "делаь ");
        assert!(!editor.undo(), "one plan, one undo entry");
    }

    /// The system plan is guarded exactly like the engine's: a range that no longer spells the word
    /// it was read from is refused rather than overwritten.
    #[test]
    fn a_system_plan_whose_word_moved_is_refused() {
        let mut editor = EditorAdapter::new("делать ");
        let mut state = SpellingState::new();
        let plan = SystemPlan {
            document_id: DocumentId(7),
            range: SourceOffset(0)..SourceOffset(10),
            word: "делаь".to_owned(),
            suggestion: "делать".to_owned(),
        };
        assert!(matches!(
            state.accept_system(Some(DocumentId(7)), true, &mut editor, plan),
            AcceptOutcome::Refused(AcceptRefusal::Stale)
        ));
        assert_eq!(editor.source(), "делать ");
    }

    /// The revert is guarded by the correction's own text, so a document that moved under it is
    /// refused instead of having whatever moved into the range overwritten.
    #[test]
    fn a_revert_refuses_a_range_that_no_longer_spells_the_correction() {
        let (mut editor, shown) = proposal_at("тчерез ", "тчерез", "через");
        let mut state = SpellingState::new();
        state.shown = Some(shown);
        let applied = match state.accept(Some(DocumentId(7)), true, &mut editor) {
            AcceptOutcome::Accepted { applied, .. } => applied,
            other => panic!("expected an accept, got {other:?}"),
        };
        // The 10-byte corrected word, replaced by a different 10-byte one.
        editor.replace(0..10, "черес").expect("replace");
        state.applied = Some(applied);
        assert!(matches!(
            state.revert(Some(DocumentId(7)), true, &mut editor),
            RevertOutcome::Refused(AcceptRefusal::Stale)
        ));
        assert_eq!(editor.source(), "черес ");
    }

    /// A revert with nothing applied is a no-op, and a refused revert does not leave the record
    /// behind claiming it can still be taken back.
    #[test]
    fn a_revert_with_nothing_applied_is_a_no_op() {
        let mut editor = EditorAdapter::new("тчерез ");
        let mut state = SpellingState::new();
        assert!(matches!(
            state.revert(Some(DocumentId(7)), true, &mut editor),
            RevertOutcome::NoOp
        ));
    }

    /// A locked editor refuses the revert for the same reason it refuses the accept.
    ///
    /// The record **stays**, and that is a rule change (iteration 91, item 5). It used to be dropped
    /// on the reasoning that "a popup that survives its own failed gesture is a popup that lies" —
    /// but the popup is `shown`, not the record, and the record is the reader's only way back from
    /// the correction by either `escape` or `cmd+z`. Dropping it on a refusal caused by an open IME
    /// composition left the correction permanently undoable-only-by-hand *and* left nothing to
    /// suppress, so the next boundary keystroke could land it again: the same defect the suppression
    /// above answers, reached by a different door. A refusal is not a rejection.
    #[test]
    fn a_locked_editor_refuses_the_revert_and_keeps_the_record() {
        let (mut editor, shown) = proposal_at("тчерез ", "тчерез", "через");
        let mut state = SpellingState::new();
        state.shown = Some(shown);
        let applied = match state.accept(Some(DocumentId(7)), true, &mut editor) {
            AcceptOutcome::Accepted { applied, .. } => applied,
            other => panic!("expected an accept, got {other:?}"),
        };
        state.applied = Some(applied);
        assert!(matches!(
            state.revert(Some(DocumentId(7)), false, &mut editor),
            RevertOutcome::Refused(AcceptRefusal::Policy)
        ));
        assert_eq!(editor.source(), "через ");
        assert!(
            state.applied.is_some(),
            "a refused revert leaves the record where it was"
        );
    }

    /// ADR-0091: the word a boundary closed right after a sentence end gets capitalized, as one
    /// guarded whole-word plan the boundary path can land with the system machinery.
    #[test]
    fn the_word_after_a_sentence_is_capitalized_on_its_boundary() {
        // «стоп. » is 4 Cyrillic letters (8 bytes) + «.» (1) + « » (1) = 10 bytes; «делать» is
        // 12 bytes at 10..22.
        let plan = capitalization_plan(DocumentId(7), "стоп. делать", 22, &[])
            .expect("a sentence-opening word");
        assert_eq!(plan.range, SourceOffset(10)..SourceOffset(22));
        assert_eq!(plan.word, "делать");
        assert_eq!(plan.suggestion, "Делать");
    }

    #[test]
    fn the_first_word_of_the_document_a_line_and_a_paragraph_is_capitalized() {
        let plan = capitalization_plan(DocumentId(7), "заметка", 14, &[])
            .expect("the document's first word");
        assert_eq!(plan.suggestion, "Заметка");

        // «первый абзац» is 23 bytes, \n\n ends at 25, «вторая» is 25..37.
        let plan = capitalization_plan(DocumentId(7), "первый абзац\n\nвторая", 37, &[])
            .expect("a paragraph-opening word");
        assert_eq!(plan.suggestion, "Вторая");

        // One Enter is a block start too (iteration 79, item 1; ADR-0099). «первая строка» is 25
        // bytes, \n ends at 26, «вторая» is 26..38.
        let plan = capitalization_plan(DocumentId(7), "первая строка\nвторая", 38, &[])
            .expect("a word that opens its own line");
        assert_eq!(plan.suggestion, "Вторая");
        assert_eq!(plan.range, SourceOffset(26)..SourceOffset(38));
    }

    /// Iteration 79, item 1: a bullet is a block start, so the item's first word takes a capital.
    /// ADR-0091 deliberately excluded markers because `2.` is also a decimal; ADR-0099 replaces that
    /// rule — a marker that is the *whole* line prefix is a list, never a number in a sentence.
    #[test]
    fn the_first_word_of_a_list_item_is_capitalized() {
        // «- » is 2 bytes; «слово» is 10 bytes at 2..12.
        let plan =
            capitalization_plan(DocumentId(7), "- слово", 12, &[]).expect("a bullet opens a block");
        assert_eq!(plan.suggestion, "Слово");
        assert_eq!(plan.range, SourceOffset(2)..SourceOffset(12));

        // «2. » is 3 bytes; «пункт» is 10 bytes at 3..13.
        let plan = capitalization_plan(DocumentId(7), "2. пункт", 13, &[])
            .expect("a numbered item opens a block");
        assert_eq!(plan.suggestion, "Пункт");

        // A marker has to be the whole prefix: a later word inside the item is mid-sentence.
        assert!(
            capitalization_plan(DocumentId(7), "* первый пункт", 24, &[]).is_none(),
            "the item's second word is not a sentence start"
        );
    }

    #[test]
    fn a_word_mid_sentence_is_left_alone() {
        // «как» closes after «мир », which ends in a letter.
        assert!(
            capitalization_plan(DocumentId(7), "привет мир как", 26, &[]).is_none(),
            "a word that does not open a sentence is the reader's own casing"
        );
    }

    #[test]
    fn an_opening_quote_a_digit_word_and_an_already_capitalized_word_are_left_alone() {
        // An already-capitalized word, a digit word and a punctuation word are left alone.
        assert!(capitalization_plan(DocumentId(7), "Стоп. Делать", 22, &[]).is_none());
        assert!(capitalization_plan(DocumentId(7), "Стоп. 2024", 14, &[]).is_none());
        // A doubled separator closed no word at all.
        assert!(capitalization_plan(DocumentId(7), "стоп.  ", 11, &[]).is_none());
    }

    #[test]
    fn a_word_behind_a_quote_run_after_a_sentence_is_capitalized() {
        // «он сказал. » is 4 + 1 + 12 + 1 + 1 = 19 bytes, ««» at 19..21, «делать» at 21..33.
        // The opening quote is word decoration: the plan replaces the whole run and capitalizes
        // the letter behind it.
        let plan = capitalization_plan(DocumentId(7), "он сказал. «делать", 33, &[])
            .expect("the quote does not hide the sentence end");
        assert_eq!(plan.range, SourceOffset(19)..SourceOffset(33));
        assert_eq!(plan.word, "«делать");
        assert_eq!(plan.suggestion, "«Делать");
    }

    #[test]
    fn a_word_inside_a_non_prose_range_is_left_alone() {
        // «делать» at 10..22, wholly inside the excluded range.
        let excluded = [SourceOffset(5)..SourceOffset(30)];
        assert!(
            capitalization_plan(DocumentId(7), "стоп. делать", 22, &excluded).is_none(),
            "code and its kin are never sentences"
        );
    }

    /// Iteration 91, item 6: a platform correction and the sentence rule must compose, not compete.
    ///
    /// The checker does not know about sentences, so its suggestion for a sentence-opening word
    /// arrives lowercase. The capitalisation rule would fix that — but it runs *after* the system
    /// plan in `after_spelling_edit`'s chain, and a landed correction short-circuits the chain, so it
    /// never runs. The capital therefore has to be part of the correction itself: one edit, one undo
    /// entry, `Потом` rather than `потом`.
    #[test]
    fn a_landed_correction_carries_the_capital_the_sentence_rule_owes_it() {
        assert_eq!(
            suggestion_with_owed_case("потом", "потмо", true),
            "Потом",
            "a sentence-opening word keeps the capital the platform dropped"
        );
        assert_eq!(
            suggestion_with_owed_case("потом", "потмо", false),
            "потом",
            "mid-sentence, the platform's own case stands"
        );
        assert_eq!(
            suggestion_with_owed_case("потом", "Потмо", false),
            "Потом",
            "a reader who capitalised the word keeps their case"
        );
        assert_eq!(
            suggestion_with_owed_case("«потом", "«потмо", true),
            "«Потом",
            "decoration rides along, and the capital lands on the first letter behind it"
        );
        assert_eq!(
            suggestion_with_owed_case("Потом", "потмо", true),
            "Потом",
            "asking twice is the same as asking once"
        );
    }

    /// The shared predicate both callers now ask, so "where does a sentence begin" has one answer.
    ///
    /// Every offset here is the start of the word, in bytes: Cyrillic is two bytes a letter, so
    /// `стоп. делать` puts the word at 10 and `2. пункт` puts it at 3.
    #[test]
    fn a_word_opens_a_sentence_after_a_period_a_line_or_a_marker() {
        assert!(
            word_opens_sentence("стоп. делать", 10),
            "a period before the word opens a sentence"
        );
        assert!(
            !word_opens_sentence("и делать", 3),
            "a word mid-sentence does not"
        );
        assert!(
            word_opens_sentence("первая строка\nвторая", 26),
            "one Enter is a block start"
        );
        assert!(word_opens_sentence("- слово", 2), "a bullet opens a block");
        assert!(
            !word_opens_sentence("* первый пункт", 9),
            "a marker has to be the whole of the line before the word"
        );
        // `2.` is two different things depending on where it stands, and the two rules that meet
        // here already disagreed about it before this predicate existed. After a word it is a
        // decimal or an enumeration, and the capitalisation rule has never treated it as a
        // sentence end — that is what the digit guard is for. At the start of a line it is a
        // numbered list marker, which `line_prefix_opens_block` has always called a block start,
        // and this predicate must not be the one place that contradicts it.
        assert!(
            !word_opens_sentence("строка 2. пункт", 16),
            "a digit before the period is a decimal or an enumeration, not a sentence end"
        );
        assert!(
            word_opens_sentence("2. пункт", 3),
            "the same marker at the start of a line is a list marker, which opens a block"
        );
        assert!(
            word_opens_sentence("он сказал. «делать", 19),
            "the closing quote is context, and the opening one rides on the word"
        );
        assert!(
            !word_opens_sentence("стоп. делать", 7),
            "an offset inside a character is not a sentence, and not a panic"
        );
    }

    /// ADR-0092: the deferred apply keeps the reader's case — the pass keys by the lowercased
    /// word, but the word may have been capitalized since it ran. Decoration rides along.
    #[test]
    fn the_initial_capital_skips_decoration_and_keeps_an_existing_one() {
        assert_eq!(with_initial_capital("делать"), "Делать");
        assert_eq!(with_initial_capital("«делать"), "«Делать");
        assert_eq!(
            with_initial_capital("Делать"),
            "Делать",
            "already capitalized"
        );
        assert_eq!(
            with_initial_capital("2024"),
            "2024",
            "nothing to capitalize"
        );
        assert_eq!(with_initial_capital(""), "");
    }
}
