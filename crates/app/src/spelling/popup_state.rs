//! The popup's decision table, as pure functions over [`SpellingState`] (handbook §8.5).
//!
//! Every transition is a function that takes the state and the facts and returns what changed. No
//! GPUI type appears here, and no clock is read, so the whole table can be driven from a unit test
//! without a window — which is the only way a twelve-row state machine stays honest.
//!
//! The invariant the table protects is stated once and checked in tests: **`shown` and `pending`
//! are never both set**, and there is at most one pending request.

use crate::models::spelling_state::AppliedCorrection;
use crate::models::spelling_state::DEPARTED_CAPACITY;
use crate::models::{DismissedWord, PendingRequest, ShownProposal, SpellingState};
use inkvault_core::{
    DocumentId, SourceOffset,
    document::EditorAdapter,
    spelling::{LAYOUT_SCORE_PERMILLE, SpellingProposal, WINDOW_MAX_BYTES, extract_window},
};
use std::ops::Range;

/// How far past the end of the window the caret may sit before the popup closes (handbook §8.5).
///
/// Four bytes is "the reader has moved on": the boundary character that triggered the proposal plus
/// a little slack for a combining mark or a trailing punctuation run. Anything stricter would close
/// the popup while the reader is still finishing the word's punctuation.
pub const CARET_SLACK_BYTES: usize = 4;

/// How far past a flagged word's end the caret may sit and still be closing **that** word
/// (ADR-0091), when the separator run stays on the word's own line.
///
/// Four bytes is the widest boundary a same-line keystroke can leave: Tab's indent unit is four
/// spaces, an em dash is three bytes (and is usually preceded by a space), and a comma plus a space
/// is two. A same-line reference problem (the deferred apply of ADR-0092) needs this much room —
/// the reader typed `word — ` before the pass answered.
pub const BOUNDARY_SLACK_BYTES: usize = 4;

/// Whether `tail` — the separator run between a flagged word's end and the caret — is the boundary
/// that just closed **this** word (ADR-0091, corrected in iteration 90 item 3).
///
/// The old rule was the byte budget above and nothing else, and that admitted too much: two line
/// breaks are two bytes, so a word two paragraphs above the caret was still "the word the boundary
/// just closed" and the reader's rejected word was replaced after `Enter Enter` (or `Space Enter`).
///
/// A line break is therefore terminal, and it is terminal as a *whole run*:
///
/// * a single `\n` (or CRLF) is the boundary itself — pressing `Enter` at the end of a word closes
///   it, and a correction may land there;
/// * any tail that contains a line break plus anything else — `" \n"`, `"\n\n"`, `"\n "` — is the
///   reader moving on. The word was already closed by the earlier separator (and had its chance), and
///   a new paragraph is not a place to land a correction from the previous one;
/// * a tail with no line break keeps the same-line budget, so punctuation and Tab's indent unit still
///   work exactly as ADR-0092 measured them.
///
/// The caller already requires the tail to contain no letter or digit, so this cannot reach a
/// different word typed after this one.
#[must_use]
pub fn closing_tail_is_one_boundary(tail: &str) -> bool {
    if tail.is_empty() {
        return false;
    }
    if tail.contains(['\n', '\r']) {
        return tail == "\n" || tail == "\r\n";
    }
    tail.len() <= BOUNDARY_SLACK_BYTES
}

/// The flagged word the caret sits just past — the word a boundary closed (ADR-0092).
///
/// `ranges` are the pass's misspelled ranges in the **current** document's byte space, `source`
/// the document's text as it stands now, `caret` where the reader is. The word is the range the
/// caret has just left: the caret at or past the word's end, at most one boundary insertion of
/// slack behind it, and **only separators** between the word and the caret — a tail with a letter
/// or a digit in it is a different word, not this word's boundary. A separator is any character
/// that is not a letter or a digit ([`is_word_separator`], iteration 75): the space still
/// qualifies, and so does the comma, the bracket, the dash — every keystroke that closes a word
/// without being one.
///
/// `separator_required` is the deferred apply's stricter form. The caret exactly at the word's end
/// is the *typing* state — the reader may still be writing the word, and that is the popup's
/// moment, not the apply's — so a correction may land on its own only when at least one separator
/// was actually typed.
///
/// The separator run is [`closing_tail_is_one_boundary`]: a line break ends the word's radius, so a
/// correction can never reach across a paragraph break, while the same-line cases ADR-0092 measured
/// (punctuation, Tab's indent unit) keep their budget.
#[must_use]
pub fn closed_word_range(
    ranges: &[Range<SourceOffset>],
    caret: SourceOffset,
    source: &str,
    separator_required: bool,
) -> Option<Range<SourceOffset>> {
    ranges
        .iter()
        .find(|range| {
            if caret.0 <= range.start.0 {
                return false;
            }
            let Some(tail) = source.get(range.end.0..caret.0) else {
                return false;
            };
            if !tail.chars().all(is_word_separator) {
                return false;
            }
            if tail.is_empty() {
                return !separator_required;
            }
            closing_tail_is_one_boundary(tail)
        })
        .cloned()
}

/// A character that can sit inside a word.
///
/// Letters and digits, plus the three joiners a spell checker treats as intra-word: the ASCII
/// apostrophe, the typographic apostrophe and the hyphen. The platform scan
/// (`crate::spellcheck::is_word_char`) has always used exactly this set, and the popup used
/// `!is_alphanumeric` — so `ии-агент` was one word to the recommendation and two words to the
/// dismissal. `Escape` then suppressed `агент` while the plan's key was `ии-агент`, the keys never
/// matched, and the rejected plan came back (iteration 102, item 3).
///
/// A hyphen only joins when it is *between* letters, which is why a run also has to contain at
/// least one alphanumeric character before it can name a word: a lone list bullet is not a word.
#[must_use]
fn is_word_character(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '\'' | '’' | '-')
}

/// A character that closes a word without being part of one (iteration 75, ADR-0095).
///
/// Everything that is not a word character: the space, the tab, the newline, and every punctuation
/// mark, bracket and quote outside [`is_word_character`]. Handbook §7.1 enumerated a narrower
/// boundary set; the reader asked for the wider one, and the wider one contains it — every
/// character the old list named is still a separator here, so no behaviour is lost, only gained.
#[must_use]
fn is_word_separator(character: char) -> bool {
    !is_word_character(character)
}

/// Whether `run` holds something a dictionary could spell.
fn run_has_a_word(run: &str) -> bool {
    run.chars().any(char::is_alphanumeric)
}

/// The word inside the restored window that undo should select (iteration 75, ADR-0096).
///
/// The reader took a correction back out with `cmd+z`; the text is the record's `original` again,
/// and the selection should land on the word that changed — not on the whole window, which in a
/// multi-word proposal still holds the unchanged words, and not past it. The answer is the first
/// alphanumeric run of `original` whose lowercase form is one of `suppressed_words` (the
/// correction's own source words, lowercased — the same form the suppression set is keyed by), so
/// case rides along and the changed word is found even when it is not the window's first.
///
/// When no run matches — a capitalization plan's word carries leading decoration («делать, whose
/// letter run is «делать» but whose suppressed word is the whole ««делать»») — the whole window
/// is the answer: selecting it is honest, and the reader asked for the restored word, which with
/// its decoration *is* the window. Byte offsets into `original`, so the caller adds the window's
/// own start.
#[must_use]
pub fn reverted_word_range(original: &str, suppressed_words: &[String]) -> Range<usize> {
    let mut index = 0;
    while let Some(character) = original[index..].chars().next() {
        if is_word_separator(character) {
            index += character.len_utf8();
            continue;
        }
        let start = index;
        let mut end = index + character.len_utf8();
        while let Some(next) = original[end..].chars().next() {
            if is_word_separator(next) {
                break;
            }
            end += next.len_utf8();
        }
        let word = &original[start..end];
        if run_has_a_word(word)
            && suppressed_words
                .iter()
                .any(|known| *known == word.to_lowercase())
        {
            return start..end;
        }
        index = end;
    }
    0..original.len()
}

/// Whether this proposal's answer is a **wrong-keyboard-layout** correction (iteration 82, 81.14).
///
/// Asked at the boundary, where three plans compete, and asked as an exact question rather than a
/// score comparison: the engine scores a layout correction at
/// [`LAYOUT_SCORE_PERMILLE`](inkvault_core::spelling::LAYOUT_SCORE_PERMILLE) and nothing else does,
/// so "does this proposal contain one" is a fact about which rule produced it.
///
/// It is a *pure* function of the proposal because that is what makes the priority rule testable
/// without a window: the caller's question is "did the engine convert a layout", not "is the
/// document still the one this describes" — the accept path owns the guards.
#[must_use]
pub fn is_layout_correction(proposal: &SpellingProposal) -> bool {
    proposal
        .changes
        .iter()
        .any(|change| change.score_permille == LAYOUT_SCORE_PERMILLE)
}

/// What the engine said, and what the popup did with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposalDisposition {
    /// The proposal is on screen.
    Shown,
    /// The answer was not for the request that is outstanding, or the window moved under it.
    Stale,
    /// There was nothing to show — no candidate at all, or every change was suppressed.
    Empty,
}

/// The ≤256-byte tail of the text ending at `caret`, and the absolute offset it starts at.
///
/// Returns `None` unless the caret sits **immediately after a letter** — the reader is in the middle
/// of typing a word, which is when the plan popup must be live (ADR-0090, second revision). This is
/// read out of the engine's own window extraction rather than re-derived here: the window ends at the
/// last letter, so a tail whose window reaches its own end ends at the letter under the caret, and
/// one whose window stops short has a separator between the two — a boundary, where nothing is asked
/// because the boundary is where a shown plan is *applied*.
///
/// Only the last [`WINDOW_MAX_BYTES`] bytes are ever read, so the cost is O(256) and not O(line) —
/// and a hard break needs no special case, because `extract_window` treats `\n` as one and stops
/// there on its own. The budget boundary may land inside a multi-byte character, which is why the
/// start walks forward until the rope accepts the range; that is at most three steps.
#[must_use]
pub fn typing_context(
    editor: &EditorAdapter,
    caret: SourceOffset,
) -> Option<(String, SourceOffset)> {
    let end = caret.0.min(editor.len());
    let mut start = end.saturating_sub(WINDOW_MAX_BYTES);
    while start < end {
        let Some(tail) = editor.slice(start..end) else {
            start += 1;
            continue;
        };
        let window = extract_window(&tail)?;
        if window.range.end != tail.len() {
            // The caret is after a separator: a boundary, not a word in progress.
            return None;
        }
        return Some((tail, SourceOffset(start)));
    }
    None
}

/// The absolute range of the exclusions that matter for a context at `context_base..context_end`.
///
/// The engine asks about a word, so only the blocks that intersect the ≤256 bytes it was given can
/// change its answer. Narrowing here is what keeps the command small and the worker's per-token
/// check a scan over a handful of ranges rather than over the document's whole code surface.
#[must_use]
pub fn exclusions_in(
    exclusions: &[Range<SourceOffset>],
    context: Range<SourceOffset>,
) -> Vec<Range<SourceOffset>> {
    exclusions
        .iter()
        .filter(|block| overlaps(block, &context))
        .cloned()
        .collect()
}

/// The facts a boundary has to satisfy before a request is worth sending (handbook §5.5, §8.5).
///
/// Gathered by the window, decided here — the same split as the rest of this file, and the reason
/// `no_request_while_ime_composing` and `no_request_in_read_only_or_code_document` are tests over a
/// plain value rather than a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestPolicy {
    /// The reader has the popup switched on.
    pub enabled: bool,
    /// The dictionaries loaded and the fingerprint was verified.
    pub ready: bool,
    /// Reading mode, read-only mode, a historical preview, a code language and an open composition
    /// are all folded into this one flag by the caller, which is the only party that can see them.
    pub editable: bool,
    /// An IME marked-text session is open. Checked separately from `editable` because the two hide
    /// the popup for different reasons and the diagnostics distinguish them.
    pub composing: bool,
    /// Characters the edit removed. Anything but zero is not a boundary insertion.
    pub removed_chars: usize,
    /// Characters the edit inserted, counted as **characters**: a Cyrillic letter is two bytes and
    /// one character, and a rule written in bytes would reject every Russian keystroke.
    pub inserted_chars: usize,
}

impl RequestPolicy {
    /// Whether a request may be sent (handbook §8.5, row 1).
    #[must_use]
    pub fn may_request(&self) -> bool {
        self.enabled
            && self.ready
            && self.editable
            && !self.composing
            && self.removed_chars == 0
            && self.inserted_chars == 1
    }

    /// Whether the popup must be closed rather than merely not re-asked (handbook §5.5).
    ///
    /// Separate from [`Self::may_request`] on purpose. A paste or a backspace is a reason not to
    /// *ask*; it is not a reason to take down a popup that is already on screen, because the
    /// proposal's own window guard decides that. The four conditions here are the ones under which
    /// nothing may be shown at all.
    #[must_use]
    pub fn hides_popup(&self) -> bool {
        !self.enabled || !self.ready || !self.editable || self.composing
    }
}

/// A boundary was inserted: open a request, or replace the one in flight (handbook §8.5).
///
/// Returns the id to send. The previous `pending` is discarded rather than cancelled — the worker
/// coalesces by document anyway, and an answer for a retired id is dropped by
/// [`apply_proposal`] rather than applied to newer text.
pub fn begin_request(
    state: &mut SpellingState,
    document_id: DocumentId,
    window: Range<SourceOffset>,
) -> u64 {
    // `shown` and `pending` are mutually exclusive, so opening a request closes the popup.
    state.shown = None;
    // A new boundary retires the mark (ADR-0090): the underline belongs where the eye is, and the
    // reader who has typed past a correction should not still see it marked.
    //
    // It is **retired, not dropped** (iteration 92, item 2). Dropping it here was the last route to
    // the reader's oldest defect: the first keystroke after a correction opens a request for the next
    // word, and that keystroke used to erase the only record naming the correction. `cmd+z` several
    // presses later then reverted the correction with nothing to recognise it, nothing was
    // suppressed, and the pass already in flight (ADR-0092) landed it again — "it reverts, then
    // applies itself, and only the second press sticks". The memory exists for exactly this: `cmd+z`
    // can reach a correction from anywhere (ADR-0130), so the record goes where `on_caret` puts one
    // whose underline the caret has left.
    retire_applied(state);
    state.next_request_id = state.next_request_id.wrapping_add(1);
    let request_id = state.next_request_id;
    state.pending = Some(PendingRequest {
        request_id,
        document_id,
        window,
    });
    request_id
}

/// An answer arrived from `inkvault-spelling` (handbook §8.5).
///
/// `current_window` is the document's text over the proposal's own window as it stands *now* — the
/// caller reads exactly that range rather than the whole note, because this runs on the keystroke
/// path and the question is about at most 256 bytes. The proposal is only shown if the window still
/// spells what the engine read, which is the same guard the accept path applies; a proposal that
/// would be refused on accept is not worth showing.
pub fn apply_proposal(
    state: &mut SpellingState,
    request_id: u64,
    document_id: DocumentId,
    proposal: Option<SpellingProposal>,
    current_window: Option<&str>,
) -> ProposalDisposition {
    let Some(pending) = state.pending.as_ref() else {
        return ProposalDisposition::Stale;
    };
    if pending.request_id != request_id || pending.document_id != document_id {
        return ProposalDisposition::Stale;
    }
    state.pending = None;
    let Some(proposal) = proposal else {
        return ProposalDisposition::Empty;
    };
    if current_window != Some(proposal.original.as_str()) {
        return ProposalDisposition::Stale;
    }
    let Some(filtered) =
        proposal.without_suppressed(&|word| state.is_suppressed(document_id, word))
    else {
        return ProposalDisposition::Empty;
    };
    state.shown = Some(ShownProposal {
        document_id,
        proposal: filtered,
    });
    ProposalDisposition::Shown
}

/// An edit landed. Closes the popup when the edit touched its window (handbook §8.5).
///
/// Returns whether anything changed. An edit elsewhere in the document leaves the popup alone: its
/// window still spells what it spelled, so the correction is still exactly as valid as it was.
///
/// The applied correction is judged the same way and against its **own** range — the one the text
/// occupies now, not the window it came from. An edit that reaches into it means the reader has
/// already overwritten what was corrected — and that is a **veto** (ADR-0093): `cmd+z` above all,
/// but equally the reader rewriting the corrected word by hand. Its words join the suppression
/// set, so no pass can re-apply what the reader took back out. (AppKit behaves the same: a
/// reverted substitution is a rejected one.) The caret merely *leaving* the correction is not a
/// veto — the reader moved on, and the correction stands.
///
/// A removal also clears the dismissed-word record (ADR-0093): a rewrite is a new word.
pub fn on_edit(state: &mut SpellingState, old_range: &Range<SourceOffset>) -> bool {
    let mut changed = false;
    if let Some(shown) = state.shown.as_ref()
        && overlaps(old_range, &shown.proposal.window)
    {
        state.shown = None;
        changed = true;
    }
    if let Some(applied) = state.applied.as_ref()
        && overlaps(old_range, &applied.range)
    {
        for word in &applied.suppressed_words {
            state.suppressed.insert((applied.document_id, word.clone()));
        }
        state.applied = None;
        changed = true;
    }
    // The departed records are memory of the same correction, so an edit that rewrites *one* is the
    // same veto — and it must be taken out of the memory too, or a later `cmd+z` would find a record
    // whose text no longer spells the correction and could only fail closed (iteration 87, item 4).
    // Every record is examined, not just the newest: the stack holds one entry per correction the
    // reader has left, and an edit can land on any of them.
    if state
        .departed
        .iter()
        .any(|record| overlaps(old_range, &record.range))
    {
        for record in state
            .departed
            .iter()
            .filter(|record| overlaps(old_range, &record.range))
        {
            for word in &record.suppressed_words {
                state.suppressed.insert((record.document_id, word.clone()));
            }
        }
        state
            .departed
            .retain(|record| !overlaps(old_range, &record.range));
        changed = true;
    }
    if old_range.start != old_range.end && state.dismissed.take().is_some() {
        changed = true;
    }
    changed
}

/// Where an undo-able correction is being kept (iteration 87, item 4; indexed since iteration 91).
///
/// The two places answer two different questions about the same correction: [`Self::Mark`] is the one
/// the reader can still see and `Escape` can take back out, [`Self::Departed`] is the memory of one
/// whose caret has moved on. An undo consults both — in that order, because when both exist the mark
/// is the newer — and the veto needs to know which one it answered from in order to clear exactly
/// that one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CorrectionSlot {
    Mark,
    /// An entry of [`SpellingState::departed`], newest first.
    Departed(usize),
}

/// Every correction an undo could have taken back, in the order the undo would reach them.
///
/// The one place the two places are ordered, so the veto and its tests cannot disagree about which
/// record answers first. All of them are offered rather than just the newest, because the newest
/// record need not be the one the undo reached: a correction that landed later in the document sits
/// at the front of the memory while the undo is still working backwards through an earlier one, and
/// the reader's report — "it reverts, then applies itself again, and only the second press sticks" —
/// is exactly that record being invisible.
#[must_use]
pub fn corrections_for_veto(
    state: &SpellingState,
    document_id: DocumentId,
) -> Vec<(CorrectionSlot, AppliedCorrection)> {
    let mut candidates = Vec::with_capacity(1 + state.departed.len());
    if let Some(applied) = state.applied.as_ref()
        && applied.document_id == document_id
    {
        candidates.push((CorrectionSlot::Mark, applied.clone()));
    }
    candidates.extend(
        state
            .departed
            .iter()
            .enumerate()
            .filter(|(_, record)| record.document_id == document_id)
            .map(|(index, record)| (CorrectionSlot::Departed(index), record.clone())),
    );
    candidates
}

/// Empty the slot [`corrections_for_veto`] answered from.
pub fn take_correction(
    state: &mut SpellingState,
    slot: CorrectionSlot,
) -> Option<AppliedCorrection> {
    match slot {
        CorrectionSlot::Mark => state.applied.take(),
        CorrectionSlot::Departed(index) => state.departed.remove(index),
    }
}

/// Forget a shown plan whose window the edit `range` overlaps.
///
/// The undo path needs this and cannot use [`on_edit`]: an undo does not run through the ordinary
/// edit pipeline, and the proposal's own guard is textual — after the undo restores `original`, the
/// window spells exactly what the proposal was computed from, so the guard *passes* and the next
/// boundary lands the correction the reader just took back out. That is the remaining half of the
/// reader's "`cmd+z` sometimes needs two presses" (iteration 90, item 3a): the first undo reverts
/// the correction and the veto suppresses its words, but the stale engine plan is a second route to
/// the same correction, and suppression at plan-derivation time cannot see it because the plan was
/// already derived.
///
/// Returns whether anything changed.
pub fn forget_plan_overlapping(state: &mut SpellingState, range: &Range<SourceOffset>) -> bool {
    let Some(shown) = state.shown.as_ref() else {
        return false;
    };
    if !overlaps(range, &shown.proposal.window) {
        return false;
    }
    state.shown = None;
    true
}

/// Move the mark into the memory, once, newest first.
///
/// The one place a correction stops being the mark and becomes something `cmd+z` can still
/// recognise. Two callers ask for it — the caret leaving ([`on_caret`]) and a new request retiring
/// the mark ([`begin_request`]) — and they must agree about the record's identity, or the same
/// correction could be remembered twice under two different spellings of its range.
fn remember_departed(state: &mut SpellingState, record: AppliedCorrection) {
    state
        .departed
        .retain(|kept| kept.range != record.range || kept.corrected != record.corrected);
    state.departed.push_front(record);
    state.departed.truncate(DEPARTED_CAPACITY);
}

/// Retire the mark, if there is one.
fn retire_applied(state: &mut SpellingState) {
    if let Some(record) = state.applied.take() {
        remember_departed(state, record);
    }
}

/// The caret moved. Closes the popup once the caret has left the window (handbook §8.5).
///
/// The applied correction is judged the same way and against its **own** range — the one the text
/// occupies now (ADR-0090, second revision). The correction is dropped once the caret has left it:
/// the mark the reader can still see under their caret is the one they can still take back, and a
/// mark three words behind them is a surface with no reader — `cmd+z` remains the way back from
/// anywhere.
pub fn on_caret(state: &mut SpellingState, caret: SourceOffset) -> bool {
    let mut changed = false;
    if let Some(shown) = state.shown.as_ref() {
        let window = &shown.proposal.window;
        let low = window.start.0;
        let high = window.end.0.saturating_add(CARET_SLACK_BYTES);
        if caret.0 < low || caret.0 > high {
            state.shown = None;
            changed = true;
        }
    }
    if let Some(applied) = state.applied.as_ref() {
        let low = applied.range.start.0;
        let high = applied.range.end.0.saturating_add(CARET_SLACK_BYTES);
        if caret.0 < low || caret.0 > high {
            // The mark goes; the memory stays (iteration 87, item 4). Dropping the record outright
            // left `veto_taken_back_correction` with nothing to recognise, so `cmd+z` reverted the
            // correction and the deferred pass landed it again a moment later. What the caret
            // leaving really means is "the underline is no longer where the eye is" — it is not a
            // rejection (ADR-0093 D1), so nothing is suppressed here either.
            //
            // It is pushed onto the memory rather than replacing it (iteration 91, second
            // correction): a second correction landing while the first is still in the undo stack
            // used to evict the first, and the undo then had nothing to recognise when it finally
            // reached it. One entry per correction, newest first, and the record that arrives twice
            // (the caret leaving, coming back, leaving again) is kept once.
            let record = state.applied.take();
            if let Some(record) = record {
                remember_departed(state, record);
            }
            changed = true;
        }
    }
    // The reader's caret moving *before* the dismissed word abandons it — the record is about the
    // word being typed at the moment of the Escape, and the reader is no longer typing it.
    // (Insertions at the word's tail keep the start stable, which is why only `before` clears.)
    if let Some(dismissed) = state.dismissed.as_ref()
        && caret.0 < dismissed.word_start.0
    {
        state.dismissed = None;
        changed = true;
    }
    changed
}

/// Remember the word the reader dismissed while typing it (ADR-0093).
pub fn dismiss_word_at(state: &mut SpellingState, document_id: DocumentId, word_start: usize) {
    state.dismissed = Some(DismissedWord {
        document_id,
        word_start: SourceOffset(word_start),
    });
}

/// Whether a plan for the word starting at `word_start` was waved away mid-typing (ADR-0093).
#[must_use]
pub fn is_word_dismissed(
    state: &SpellingState,
    document_id: DocumentId,
    word_start: usize,
) -> bool {
    state.dismissed.as_ref().is_some_and(|dismissed| {
        dismissed.document_id == document_id && dismissed.word_start.0 == word_start
    })
}

/// The word the reader dismissed has just closed on a boundary (ADR-0093).
///
/// When the boundary closes the very word the record remembers — its run starts where the record
/// says — the **final** form takes the string suppression, so the completed word never gets a
/// recommendation either. The record goes either way: it is about one word being typed, and a
/// boundary means that word is over, dismissed at its own start or abandoned for another.
pub fn dismiss_boundary(
    state: &mut SpellingState,
    document_id: DocumentId,
    boundary: SourceOffset,
    source: &str,
) -> bool {
    let Some(dismissed) = state.dismissed.take() else {
        return false;
    };
    if dismissed.document_id != document_id {
        return false;
    }
    let boundary = boundary.0.min(source.len());
    // The boundary is the *start* of the separator the reader just typed, so the answer only exists
    // when there is a separator there. Without this check a boundary placed at the start of the
    // next word would suppress the word behind the space between them, which is the reader moving
    // on rather than closing the dismissed word.
    if !source
        .get(boundary..)
        .and_then(|rest| rest.chars().next())
        .is_some_and(is_word_separator)
    {
        return false;
    }
    // The word it closes is the last word before that separator, and there may already be a
    // separator between the two: the reader who pressed `Escape` after a space had dismissed the
    // word the space closed, and the next `Enter` must still find it (iteration 90 item 3 — scanning
    // back from the boundary over non-whitespace stopped at that earlier space, so the suppression
    // never landed and the word stayed correctable).
    //
    // The run is the same alphanumeric run `word_run_at` names, through the same helper: the record
    // and the suppression must describe one word, or the boundary suppresses a key no plan asks
    // about and the completed word stays correctable (iteration 101, item 5).
    let Some(run) = word_run_ending_at(source, boundary) else {
        return false;
    };
    if run.start != dismissed.word_start.0 {
        return false;
    }
    state
        .suppressed
        .insert((document_id, source[run].to_lowercase()));
    true
}

/// The reader's word run that ends at `end`, in byte offsets.
///
/// One rule for the whole subsystem: a word is a run of **letters and digits**, and a separator is
/// every other character ([`is_word_separator`], handbook §7.1 / ADR-0095). The dotted helpers that
/// used `char::is_whitespace` were splitting `(teh` into `(teh` and `word,` and disagreeing with the
/// plan's own range, so `Escape` suppressed a key no plan asked about (iteration 101, item 5).
///
/// Separators immediately before `end` are skipped: the caret behind a space, a comma or a bracket
/// is still *at* the word that separator closed, and a run that carried the separator could never
/// match a plan's key.
fn word_run_ending_at(source: &str, end: usize) -> Option<Range<usize>> {
    let end = end.min(source.len());
    if !source.is_char_boundary(end) {
        return None;
    }
    let head = &source[..end];
    let word_end = head
        .char_indices()
        .rev()
        .find(|(_, character)| !is_word_separator(*character))
        .map(|(index, character)| index + character.len_utf8())?;
    let word_start = source[..word_end]
        .char_indices()
        .rev()
        .take_while(|(_, character)| !is_word_separator(*character))
        .map(|(index, _)| index)
        .last()?;
    // A run of joiners with no letter or digit in it is punctuation, not a word: `-` at the start
    // of a list line must not arm `Escape` as if the reader were typing a word.
    run_has_a_word(&source[word_start..word_end]).then_some(word_start..word_end)
}

/// The run of word characters the caret is **at** — the word an `Escape` dismisses (ADR-0093).
///
/// Three shapes, one answer: the caret at a word's end mid-typing (the run behind it), the caret
/// inside a word (the run extends *past* the caret too — mid-word is exactly the case the reader
/// described), and the caret just after a separator (the word the separator closed). The last two
/// are told apart by adjacency, not by punctuation: the run grows past the caret only when the caret
/// sits *on* the run's end, because a caret a separator away is at the word that separator opened.
/// A caret on nothing — an empty document, pure whitespace behind it, or a run of punctuation with
/// no word before it — has no word to dismiss.
///
/// The word is **letters and digits**, and the separator is every other character, which is the same
/// rule [`closed_word_range`] applies to the plan and [`dismiss_boundary`] applies to the completed
/// form. Splitting on whitespace instead made `Escape` name `(teh` where the plan named `teh`, or
/// start a run at the comma in `ab ,cd` where the plan's word started before it; the suppression
/// key then matched nothing and the plan the reader had just waved away stayed on screen (iteration
/// 101, item 5). ADR-0093 D2 already said "never including the separator itself" — the separator is
/// this one, and the three call sites now share it.
#[must_use]
pub fn word_run_at(source: &str, caret: usize) -> Option<Range<SourceOffset>> {
    let caret = caret.min(source.len());
    if !source.is_char_boundary(caret) {
        return None;
    }
    // The run behind the caret, whenever it ends: at the caret (mid-word or right at the word's
    // end) or before a separator the caret has just passed.
    let run = word_run_ending_at(source, caret)?;
    // A word that continues **immediately** after the caret is the whole word being typed, so the
    // dismissal covers it — the reader said no to this word, not to the half of it behind the caret.
    //
    // "Immediately" is the whole condition, and it is what the field report turned on: when there
    // are separators between the run and the caret, the caret is at a *different* word (the one
    // those separators open), and the word it is at is the one the separators closed. Growing across
    // them glued `ab ,cd` into one run of `ab ,cd`, which is neither word and could never match the
    // plan's key — so the plan stayed on screen.
    if run.end != caret {
        return Some(SourceOffset(run.start)..SourceOffset(run.end));
    }
    let Some(next) = source[caret..].chars().next() else {
        return Some(SourceOffset(run.start)..SourceOffset(run.end));
    };
    if is_word_separator(next) {
        return Some(SourceOffset(run.start)..SourceOffset(run.end));
    }
    let grown = caret
        + source[caret..]
            .chars()
            .take_while(|character| !is_word_separator(*character))
            .map(char::len_utf8)
            .sum::<usize>();
    Some(SourceOffset(run.start)..SourceOffset(grown))
}

/// What waving the plan away means (handbook §5.2.3, ADR-0090).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dismissal {
    /// There was a **plan** on screen and nothing had been applied: the words it named are
    /// suppressed for this session, and there is nothing to take back out.
    Suppressed,
    /// There was an **applied correction** waiting: its words are suppressed too, and the caller
    /// still has to take the correction back out — the revert needs the editor, which this file
    /// does not have.
    Revert,
}

/// `Escape` (or the close button) while a plan or a correction is on screen (handbook §5.2.3,
/// ADR-0090).
///
/// The keys are the *source* words, lowercased, which is the form the state is keyed by. Only the
/// words of what is on screen are suppressed — a word the reader dismissed once and then retyped
/// into the same sentence has been dismissed, and the next plan for it will not be offered again
/// this session.
///
/// Returns what the caller owes: nothing, a suppression, or a revert. The applied record is
/// deliberately left in place in the [`Dismissal::Revert`] case: the revert itself belongs to the
/// caller, because it needs the editor, and a `dismiss` that dropped the record would leave the
/// caller with nothing to revert.
pub fn dismiss(state: &mut SpellingState) -> Option<Dismissal> {
    if let Some(shown) = state.shown.take() {
        for change in &shown.proposal.changes {
            state
                .suppressed
                .insert((shown.document_id, change.from.to_lowercase()));
        }
        return Some(Dismissal::Suppressed);
    }
    let applied = state.applied.as_ref()?;
    for word in &applied.suppressed_words {
        state.suppressed.insert((applied.document_id, word.clone()));
    }
    Some(Dismissal::Revert)
}

/// The document changed, an IME composition started, or a mode changed. Closes everything.
///
/// The pending request is *not* cancelled — there is no cancel in the protocol — but it can no
/// longer be shown, because [`apply_proposal`] requires an outstanding request id and this drops
/// the only record of it. That is the cheapest correct cancellation available.
///
/// Every `take` runs, in one expression each, before the answer is combined (iteration 87, item 4).
/// It used to be a single `||` chain of `take().is_some()`, which short-circuits: with an applied
/// correction present, the dismissed-word record was never taken at all, so a mode change or an IME
/// composition left a dismissal alive for the next document to inherit.
pub fn reset(state: &mut SpellingState) -> bool {
    let shown = state.shown.take().is_some();
    let pending = state.pending.take().is_some();
    let applied = state.applied.take().is_some();
    let departed = !state.departed.is_empty();
    state.departed.clear();
    let dismissed = state.dismissed.take().is_some();
    shown || pending || applied || departed || dismissed
}

/// The worker stopped. Nothing may be requested again this session (handbook §8.5, last row).
pub fn worker_stopped(state: &mut SpellingState, reason: String) {
    reset(state);
    state.status = inkvault_core::spelling::DictionaryStatus::Failed(
        inkvault_core::spelling::DictionaryError::Parse {
            lang: "worker",
            message: reason,
        },
    );
}

fn overlaps(left: &Range<SourceOffset>, right: &Range<SourceOffset>) -> bool {
    left.start.0 < right.end.0 && right.start.0 < left.end.0
}

/// `ranges` without the ones that touch `exclusions`.
///
/// Iteration 96, item 2. The platform scan has no Markdown structure: it flags every word of the
/// source, including the inside of a fenced block and of an inline code span. The red wave already
/// refused to *paint* there, run by run — which is exactly why the reader saw no underline and still
/// got a correction: the autocorrect plan and the right-click menu read the same range list, and
/// neither of them asked where the word was. Dropping the ranges once, where the pass is adopted, is
/// what makes the three surfaces one answer instead of three opinions.
#[must_use]
pub fn ranges_outside_exclusions(
    ranges: Vec<Range<SourceOffset>>,
    exclusions: &[Range<SourceOffset>],
) -> Vec<Range<SourceOffset>> {
    if exclusions.is_empty() {
        return ranges;
    }
    ranges
        .into_iter()
        .filter(|range| !exclusions.iter().any(|block| overlaps(block, range)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::spelling_state::AppliedCorrection;
    use inkvault_core::spelling::{EditKind, TokenChange};

    fn proposal(window: Range<SourceOffset>, original: &str, corrected: &str) -> SpellingProposal {
        SpellingProposal {
            window: window.clone(),
            original: original.to_owned(),
            corrected: corrected.to_owned(),
            changes: vec![TokenChange {
                range: window,
                from: original.to_owned(),
                to: corrected.to_owned(),
                score_permille: 900,
                edit: EditKind::Other,
            }],
        }
    }

    /// A correction that has landed and can still be taken back, over `range`.    ///
    /// `words` are the source words the popup would suppress if the reader waved it away; they are
    /// lowercased here the way `accept` lowercases them, so a test that asserts on the suppression
    /// set is asserting on the real key.
    fn applied(range: Range<SourceOffset>, words: &[&str]) -> AppliedCorrection {
        AppliedCorrection {
            document_id: DocumentId(1),
            range: range.clone(),
            marks: vec![range],
            original: "тчерез".to_owned(),
            corrected: "через".to_owned(),
            replacement: "через".to_owned(),
            suppressed_words: words.iter().map(|word| word.to_lowercase()).collect(),
        }
    }

    /// Handbook §8.5, row 1: a boundary with everything in order opens a request and closes the
    /// popup, and the invariant holds after every transition in this file.
    #[test]
    fn a_boundary_replaces_the_popup_with_one_pending_request() {
        let mut state = SpellingState::new();
        state.shown = Some(ShownProposal {
            document_id: DocumentId(1),
            proposal: proposal(SourceOffset(0)..SourceOffset(6), "тчерез", "через"),
        });
        let id = begin_request(&mut state, DocumentId(1), SourceOffset(0)..SourceOffset(6));
        assert_eq!(id, 1);
        assert!(state.shown.is_none(), "shown and pending are exclusive");
        assert_eq!(state.pending.as_ref().map(|p| p.request_id), Some(1));
    }

    #[test]
    fn every_boundary_advances_the_request_id_so_an_old_answer_cannot_land() {
        let mut state = SpellingState::new();
        let first = begin_request(&mut state, DocumentId(1), SourceOffset(0)..SourceOffset(6));
        let second = begin_request(&mut state, DocumentId(1), SourceOffset(0)..SourceOffset(6));
        assert_ne!(first, second);
        // The answer to the retired request is dropped rather than shown against newer text.
        assert_eq!(
            apply_proposal(
                &mut state,
                first,
                DocumentId(1),
                Some(proposal(
                    SourceOffset(0)..SourceOffset(6),
                    "тчерез",
                    "через"
                )),
                Some("тчерез"),
            ),
            ProposalDisposition::Stale
        );
        assert!(state.shown.is_none());
    }

    #[test]
    fn an_answer_with_no_outstanding_request_is_dropped() {
        let mut state = SpellingState::new();
        assert_eq!(
            apply_proposal(
                &mut state,
                9,
                DocumentId(1),
                Some(proposal(
                    SourceOffset(0)..SourceOffset(6),
                    "тчерез",
                    "через"
                )),
                Some("тчерез"),
            ),
            ProposalDisposition::Stale
        );
    }

    #[test]
    fn a_proposal_whose_window_moved_is_dropped() {
        let mut state = SpellingState::new();
        let id = begin_request(&mut state, DocumentId(1), SourceOffset(0)..SourceOffset(6));
        assert_eq!(
            apply_proposal(
                &mut state,
                id,
                DocumentId(1),
                Some(proposal(
                    SourceOffset(0)..SourceOffset(6),
                    "тчерез",
                    "через"
                )),
                Some("через"),
            ),
            ProposalDisposition::Stale
        );
    }

    #[test]
    fn a_proposal_for_another_document_is_dropped() {
        let mut state = SpellingState::new();
        let id = begin_request(&mut state, DocumentId(1), SourceOffset(0)..SourceOffset(6));
        assert_eq!(
            apply_proposal(
                &mut state,
                id,
                DocumentId(2),
                Some(proposal(
                    SourceOffset(0)..SourceOffset(6),
                    "тчерез",
                    "через"
                )),
                Some("тчерез"),
            ),
            ProposalDisposition::Stale
        );
    }

    #[test]
    fn a_fully_suppressed_proposal_shows_nothing_rather_than_an_empty_popup() {
        let mut state = SpellingState::new();
        state
            .suppressed
            .insert((DocumentId(1), "тчерез".to_owned()));
        let id = begin_request(&mut state, DocumentId(1), SourceOffset(0)..SourceOffset(6));
        assert_eq!(
            apply_proposal(
                &mut state,
                id,
                DocumentId(1),
                Some(proposal(
                    SourceOffset(0)..SourceOffset(6),
                    "тчерез",
                    "через"
                )),
                Some("тчерез"),
            ),
            ProposalDisposition::Empty
        );
    }

    #[test]
    fn a_suppressed_word_in_one_document_still_shows_in_another() {
        let mut state = SpellingState::new();
        state
            .suppressed
            .insert((DocumentId(1), "тчерез".to_owned()));
        let id = begin_request(&mut state, DocumentId(2), SourceOffset(0)..SourceOffset(6));
        assert_eq!(
            apply_proposal(
                &mut state,
                id,
                DocumentId(2),
                Some(proposal(
                    SourceOffset(0)..SourceOffset(6),
                    "тчерез",
                    "через"
                )),
                Some("тчерез"),
            ),
            ProposalDisposition::Shown
        );
    }

    #[test]
    fn an_edit_inside_the_window_closes_the_popup_and_one_outside_does_not() {
        let mut state = SpellingState::new();
        state.shown = Some(ShownProposal {
            document_id: DocumentId(1),
            proposal: proposal(SourceOffset(10)..SourceOffset(16), "тчерез", "через"),
        });
        assert!(!on_edit(&mut state, &(SourceOffset(0)..SourceOffset(4))));
        assert!(state.shown.is_some());
        assert!(on_edit(&mut state, &(SourceOffset(12)..SourceOffset(14))));
        assert!(state.shown.is_none());
    }

    #[test]
    fn the_caret_leaving_the_window_closes_the_popup_and_a_caret_at_its_edge_does_not() {
        let mut state = SpellingState::new();
        state.shown = Some(ShownProposal {
            document_id: DocumentId(1),
            proposal: proposal(SourceOffset(10)..SourceOffset(16), "тчерез", "через"),
        });
        assert!(!on_caret(&mut state, SourceOffset(16)));
        assert!(!on_caret(&mut state, SourceOffset(20)), "end + slack");
        assert!(on_caret(&mut state, SourceOffset(21)));
        assert!(state.shown.is_none());
    }

    #[test]
    fn escape_suppresses_every_change_in_the_window() {
        let mut state = SpellingState::new();
        state.applied = Some(applied(SourceOffset(0)..SourceOffset(6), &["Тчерез"]));
        assert_eq!(dismiss(&mut state), Some(Dismissal::Revert));
        assert!(state.is_suppressed(DocumentId(1), "тчерез"));
        assert!(
            state.applied.is_some(),
            "the record has to survive the dismissal: the caller still has to revert it"
        );
        assert_eq!(
            dismiss(&mut state),
            Some(Dismissal::Revert),
            "and it keeps asking for the revert until the record is gone"
        );
    }

    /// A plan that has not been applied yet is waved away with a suppression only: there is nothing
    /// to take back out.
    #[test]
    fn escape_over_a_plan_suppresses_it_without_asking_for_a_revert() {
        let mut state = SpellingState::new();
        state.shown = Some(ShownProposal {
            document_id: DocumentId(1),
            proposal: proposal(SourceOffset(0)..SourceOffset(6), "тчерез", "через"),
        });
        assert_eq!(dismiss(&mut state), Some(Dismissal::Suppressed));
        assert!(state.is_suppressed(DocumentId(1), "тчерез"));
        assert!(state.shown.is_none());
        assert_eq!(
            dismiss(&mut state),
            None,
            "and a second Escape does nothing"
        );
    }

    #[test]
    fn escape_with_nothing_applied_asks_for_nothing() {
        let mut state = SpellingState::new();
        assert_eq!(dismiss(&mut state), None);
    }

    #[test]
    fn a_single_inserted_character_is_the_only_thing_that_asks() {
        let allowed = RequestPolicy {
            enabled: true,
            ready: true,
            editable: true,
            composing: false,
            removed_chars: 0,
            inserted_chars: 1,
        };
        assert!(allowed.may_request());
        assert!(!allowed.hides_popup());

        let paste = RequestPolicy {
            inserted_chars: 5,
            ..allowed
        };
        assert!(!paste.may_request(), "handbook §5.5: a paste asks nothing");
        assert!(!paste.hides_popup(), "but it does not close an open popup");

        let overtype = RequestPolicy {
            removed_chars: 1,
            ..allowed
        };
        assert!(!overtype.may_request(), "a replacement is not an insertion");

        let backspace = RequestPolicy {
            inserted_chars: 0,
            ..allowed
        };
        assert!(!backspace.may_request());
    }

    #[test]
    fn no_request_while_ime_composing() {
        let composing = RequestPolicy {
            enabled: true,
            ready: true,
            editable: true,
            composing: true,
            removed_chars: 0,
            inserted_chars: 1,
        };
        assert!(!composing.may_request());
        assert!(
            composing.hides_popup(),
            "the popup is hidden while IME owns input"
        );
    }

    #[test]
    fn no_request_in_read_only_or_code_document() {
        let locked = RequestPolicy {
            enabled: true,
            ready: true,
            editable: false,
            composing: false,
            removed_chars: 0,
            inserted_chars: 1,
        };
        assert!(!locked.may_request());
        assert!(locked.hides_popup());
    }

    #[test]
    fn no_request_when_the_setting_is_off_or_the_dictionaries_failed() {
        let off = RequestPolicy {
            enabled: false,
            ready: true,
            editable: true,
            composing: false,
            removed_chars: 0,
            inserted_chars: 1,
        };
        assert!(!off.may_request() && off.hides_popup());

        let failed = RequestPolicy {
            enabled: true,
            ready: false,
            editable: true,
            composing: false,
            removed_chars: 0,
            inserted_chars: 1,
        };
        assert!(!failed.may_request() && failed.hides_popup());
    }

    #[test]
    fn a_reset_drops_both_the_popup_and_the_outstanding_request() {
        let mut state = SpellingState::new();
        begin_request(&mut state, DocumentId(1), SourceOffset(0)..SourceOffset(6));
        assert!(reset(&mut state));
        assert!(state.pending.is_none());
        assert!(!reset(&mut state));
    }

    /// ADR-0090: a new boundary supersedes the correction before it. This is what makes the undo
    /// affordance temporary — the reader has moved on to the next word.
    #[test]
    fn a_new_boundary_supersedes_the_applied_correction() {
        let mut state = SpellingState::new();
        state.applied = Some(applied(SourceOffset(0)..SourceOffset(6), &["тчерез"]));
        begin_request(
            &mut state,
            DocumentId(1),
            SourceOffset(10)..SourceOffset(16),
        );
        assert!(state.applied.is_none());
        assert!(state.pending.is_some());
    }

    /// An edit that reaches into the corrected text means the reader has overwritten it, so the undo
    /// affordance goes with it. An edit elsewhere leaves it alone.
    #[test]
    fn an_edit_inside_the_applied_range_drops_it_and_one_outside_does_not() {
        let mut state = SpellingState::new();
        state.applied = Some(applied(SourceOffset(10)..SourceOffset(16), &["тчерез"]));
        assert!(!on_edit(&mut state, &(SourceOffset(0)..SourceOffset(4))));
        assert!(state.applied.is_some());
        assert!(on_edit(&mut state, &(SourceOffset(12)..SourceOffset(14))));
        assert!(state.applied.is_none());
    }

    /// The mark's lifetime, stated as a test: the caret leaving the correction drops the **mark**,
    /// because a mark three words behind the reader is a surface with no reader — `cmd+z` is the way
    /// back from anywhere (ADR-0090, second revision).
    ///
    /// Since iteration 87 the record itself is not dropped: it moves to `departed`, where the undo
    /// veto can still find it. That is the difference between "the underline is no longer where the
    /// eye is" and "the reader rejected this word", and conflating the two is what let a `cmd+z`
    /// after a caret move re-apply the correction.
    #[test]
    fn the_caret_leaving_the_correction_drops_the_mark_and_keeps_the_memory() {
        let mut state = SpellingState::new();
        state.applied = Some(applied(SourceOffset(10)..SourceOffset(16), &["тчерез"]));
        assert!(
            !on_caret(&mut state, SourceOffset(20)),
            "still within slack"
        );
        assert!(state.applied.is_some());
        assert!(state.departed.is_empty(), "nothing has left the mark yet");
        assert!(on_caret(&mut state, SourceOffset(21)));
        assert!(state.applied.is_none(), "the mark goes");
        assert_eq!(
            state.departed.front().map(|d| d.range.clone()),
            Some(SourceOffset(10)..SourceOffset(16)),
            "and the memory of it stays, so an undo can still recognise it"
        );
        assert!(
            state.suppressed.is_empty(),
            "leaving a correction is not a rejection (ADR-0093 D1)"
        );
    }

    /// Iteration 91, second correction: the memory is a **stack**, not a slot.
    ///
    /// The reader reported `cmd+z` needing two presses with this shape: a correction lands, a
    /// *second* correction lands while the first is still in the undo stack, and the caret then
    /// leaves the second one. With one slot the second record replaced the first, so the undo that
    /// finally reached the first correction found nothing to recognise, the deferred apply landed it
    /// again, and only the next press stuck. One entry per correction, newest first, and a record
    /// that arrives twice is kept once.
    #[test]
    fn a_second_correction_does_not_evict_the_first_from_the_memory() {
        let mut state = SpellingState::new();
        state.applied = Some(applied(SourceOffset(0)..SourceOffset(6), &["тчерез"]));
        assert!(on_caret(&mut state, SourceOffset(40)));
        assert_eq!(state.departed.len(), 1);

        state.applied = Some(applied(SourceOffset(20)..SourceOffset(26), &["потмо"]));
        assert!(on_caret(&mut state, SourceOffset(40)));
        assert_eq!(
            state.departed.len(),
            2,
            "the older correction is still reachable by the undo"
        );
        assert_eq!(
            state.departed.front().map(|d| d.range.clone()),
            Some(SourceOffset(20)..SourceOffset(26)),
            "newest first, which is the order the undo reaches them in"
        );
        assert_eq!(
            state.departed.back().map(|d| d.range.clone()),
            Some(SourceOffset(0)..SourceOffset(6))
        );

        // The same record leaving the mark twice (caret out, back, out) is one entry.
        state.applied = Some(applied(SourceOffset(20)..SourceOffset(26), &["потмо"]));
        assert!(on_caret(&mut state, SourceOffset(40)));
        assert_eq!(
            state.departed.len(),
            2,
            "a repeat is not a second correction"
        );
    }

    /// Iteration 92, item 2 — the route iteration 91's stack did not close.
    ///
    /// The reader's sequence, as state: a correction is applied, the reader types the next word (so a
    /// request opens for it), and several `cmd+z` presses later the undo reaches the correction. When
    /// the request **dropped** the mark, the veto found no candidate and the deferred apply landed the
    /// correction again within a frame — "it reverts, then applies itself, and the second press
    /// sticks". `begin_request` retires the mark into the memory now, so the candidate survives the
    /// keystroke that opens the next request.
    #[test]
    fn opening_a_request_for_the_next_word_keeps_the_previous_correction_vetoable() {
        let mut state = SpellingState::new();
        state.applied = Some(applied(SourceOffset(20)..SourceOffset(30), &["потмо"]));
        let document = DocumentId(1);
        assert_eq!(
            corrections_for_veto(&state, document)
                .into_iter()
                .filter(|(_, record)| record.range.start.0 == 20)
                .count(),
            1
        );

        // The reader typed the first letter of the next word: a request opens, the mark retires.
        begin_request(&mut state, document, SourceOffset(40)..SourceOffset(42));
        assert!(
            state.applied.is_none(),
            "the mark belongs where the eye is, and the eye moved"
        );
        assert_eq!(
            state.departed.len(),
            1,
            "and the memory keeps it, or the undo reaches a correction nothing recognises"
        );
        assert!(
            corrections_for_veto(&state, document)
                .iter()
                .any(|(_, record)| record.range.start.0 == 20),
            "the veto still has a candidate after the keystroke"
        );

        // A second request does not duplicate it.
        begin_request(&mut state, document, SourceOffset(42)..SourceOffset(44));
        assert_eq!(state.departed.len(), 1, "one record, not one per keystroke");
    }

    /// An edit inside a departed record is the same veto as an edit inside the mark, and it clears
    /// that record — a record whose text no longer spells the correction can only fail closed. The
    /// others stay: an edit is evidence about one window, not about every correction in the stack.
    #[test]
    fn an_edit_inside_a_departed_record_vetoes_and_clears_only_that_record() {
        let mut state = SpellingState::new();
        state
            .departed
            .push_back(applied(SourceOffset(10)..SourceOffset(16), &["тчерез"]));
        state
            .departed
            .push_back(applied(SourceOffset(30)..SourceOffset(36), &["потмо"]));
        assert!(!on_edit(&mut state, &(SourceOffset(0)..SourceOffset(4))));
        assert_eq!(state.departed.len(), 2, "an edit elsewhere leaves them");
        assert!(on_edit(&mut state, &(SourceOffset(12)..SourceOffset(14))));
        assert_eq!(state.departed.len(), 1, "only the record it rewrote goes");
        assert_eq!(
            state.departed.front().map(|d| d.range.clone()),
            Some(SourceOffset(30)..SourceOffset(36))
        );
        assert!(
            state.is_suppressed(DocumentId(1), "тчерез"),
            "the words are suppressed by the same rule as the mark's"
        );
        assert!(
            !state.is_suppressed(DocumentId(1), "серее"),
            "the record that stayed is not suppressed by an edit it never saw"
        );
    }

    /// Iteration 87, item 4, restated for the stack (iteration 91): the veto's own order, in one
    /// place. The mark answers first (it is the newer record), the departed memory after it newest
    /// first, and none of them answers for a document that is not the one being undone.
    #[test]
    fn the_veto_offers_the_mark_then_the_departed_memory_and_only_its_own_document() {
        let mut state = SpellingState::new();
        assert!(corrections_for_veto(&state, DocumentId(1)).is_empty());
        state
            .departed
            .push_back(applied(SourceOffset(0)..SourceOffset(6), &["тчерез"]));
        assert_eq!(
            corrections_for_veto(&state, DocumentId(1))
                .into_iter()
                .map(|(slot, _)| slot)
                .collect::<Vec<_>>(),
            vec![CorrectionSlot::Departed(0)],
            "a correction whose caret has left is still one an undo can take back"
        );
        assert!(
            corrections_for_veto(&state, DocumentId(2)).is_empty(),
            "another document has nothing to veto"
        );
        state.applied = Some(applied(SourceOffset(20)..SourceOffset(26), &["тчерез"]));
        state
            .departed
            .push_front(applied(SourceOffset(30)..SourceOffset(36), &["потмо"]));
        let offered = corrections_for_veto(&state, DocumentId(1));
        assert_eq!(
            offered
                .iter()
                .map(|(slot, record)| (*slot, record.range.start.0))
                .collect::<Vec<_>>(),
            vec![
                (CorrectionSlot::Mark, 20),
                (CorrectionSlot::Departed(0), 30),
                (CorrectionSlot::Departed(1), 0),
            ],
            "the mark first, then the memory newest first"
        );
        assert_eq!(
            take_correction(&mut state, CorrectionSlot::Mark).map(|record| record.range),
            Some(SourceOffset(20)..SourceOffset(26))
        );
        assert!(
            state.applied.is_none() && state.departed.len() == 2,
            "only the slot that answered is cleared"
        );
        assert_eq!(
            take_correction(&mut state, CorrectionSlot::Departed(0))
                .map(|record| record.range.start.0),
            Some(30)
        );
        assert_eq!(
            state.departed.front().map(|record| record.range.start.0),
            Some(0),
            "and the older one is still there for the undo that reaches it next"
        );
    }

    #[test]
    fn a_reset_drops_the_applied_correction_and_its_departed_memory() {
        let mut state = SpellingState::new();
        state.applied = Some(applied(SourceOffset(0)..SourceOffset(6), &["тчерез"]));
        state
            .departed
            .push_back(applied(SourceOffset(20)..SourceOffset(26), &["тчерез"]));
        assert!(reset(&mut state));
        assert!(state.applied.is_none());
        assert!(
            state.departed.is_empty(),
            "a document change, an IME composition or a mode change is not an undo"
        );
    }

    #[test]
    fn a_stopped_worker_leaves_the_subsystem_failed_and_silent() {
        let mut state = SpellingState::new();
        state.status = inkvault_core::spelling::DictionaryStatus::Ready {
            fingerprint: "abc".into(),
        };
        state.shown = Some(ShownProposal {
            document_id: DocumentId(1),
            proposal: proposal(SourceOffset(0)..SourceOffset(6), "тчерез", "через"),
        });
        worker_stopped(&mut state, "channel closed".into());
        assert!(!state.accepts_requests(true));
        assert!(state.shown.is_none());
    }

    #[test]
    fn the_context_ends_at_the_caret_and_never_reads_past_the_budget() {
        let source = "Я использую json тчерез";
        let editor = EditorAdapter::new(source);
        let (context, base) =
            typing_context(&editor, SourceOffset(source.len())).expect("a window");
        assert_eq!(context, source);
        assert_eq!(base, SourceOffset(0));
        assert_eq!(base.0 + context.len(), source.len());
    }

    #[test]
    fn a_caret_in_the_middle_of_a_word_is_the_typing_context() {
        let editor = EditorAdapter::new("тчерез");
        // Byte 4 is after «тч» — two Cyrillic letters are four bytes.
        let (context, base) =
            typing_context(&editor, SourceOffset(4)).expect("the reader is mid-word");
        assert_eq!(context, "тч");
        assert_eq!(base, SourceOffset(0));
    }

    /// A caret right after a separator is a boundary, not a word in progress — the boundary is
    /// where a shown plan is applied, so nothing is asked there.
    #[test]
    fn a_caret_after_a_separator_is_not_a_typing_context() {
        let editor = EditorAdapter::new("тчерез ");
        assert!(typing_context(&editor, SourceOffset(13)).is_none());
        let editor = EditorAdapter::new("тчерез");
        assert!(typing_context(&editor, SourceOffset(12)).is_some());
    }

    #[test]
    fn a_context_longer_than_the_budget_is_trimmed_from_the_front_only() {
        let source = format!("{}тчерез", "x".repeat(400));
        let editor = EditorAdapter::new(&source);
        let (context, base) =
            typing_context(&editor, SourceOffset(source.len())).expect("a window");
        assert!(context.len() <= WINDOW_MAX_BYTES);
        assert!(context.ends_with("тчерез"), "{context}");
        assert_eq!(base.0 + context.len(), source.len());
        assert!(
            source.is_char_boundary(base.0),
            "trimming must not split a character"
        );
    }

    /// The budget boundary is a byte count, so it can land inside a multi-byte character. The start
    /// walks forward to the next one instead of giving up.
    #[test]
    fn a_budget_boundary_inside_a_character_moves_to_the_next_one() {
        // 255 Cyrillic letters is 510 bytes, so the 256-byte budget lands mid-character.
        let source = format!("{}тчерез", "я".repeat(255));
        let editor = EditorAdapter::new(&source);
        let (context, base) =
            typing_context(&editor, SourceOffset(source.len())).expect("a window");
        assert!(source.is_char_boundary(base.0));
        assert!(context.len() <= WINDOW_MAX_BYTES);
        assert!(context.ends_with("тчерез"), "{context}");
    }

    #[test]
    fn a_hard_break_leaves_nothing_to_ask_about() {
        let editor = EditorAdapter::new("тчерез\n");
        assert!(typing_context(&editor, SourceOffset(13)).is_none());
    }

    #[test]
    fn only_the_exclusions_that_intersect_the_context_are_sent() {
        let exclusions = [
            SourceOffset(0)..SourceOffset(10),
            SourceOffset(40)..SourceOffset(60),
            SourceOffset(200)..SourceOffset(210),
        ];
        let context = SourceOffset(45)..SourceOffset(55);
        let narrowed = exclusions_in(&exclusions, context);
        assert_eq!(narrowed, vec![SourceOffset(40)..SourceOffset(60)]);
    }

    /// ADR-0092: the word a boundary closed is the flagged range the caret sits just behind, with
    /// only separators between them. «делаь» is ten bytes.
    #[test]
    fn the_word_behind_the_typed_separator_is_the_closed_word() {
        let ranges = [SourceOffset(0)..SourceOffset(10)];
        let source = "делаь ";
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(11), source, true),
            Some(SourceOffset(0)..SourceOffset(10)),
            "the space is the boundary; the word behind it applies"
        );
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(11), source, false),
            Some(SourceOffset(0)..SourceOffset(10))
        );
    }

    /// The caret exactly at the word's end is the typing state: the popup's moment, not the
    /// apply's — the deferred apply demands a typed separator.
    #[test]
    fn the_caret_at_the_words_end_is_the_typing_state_not_the_boundary() {
        let ranges = [SourceOffset(0)..SourceOffset(10)];
        let source = "делаь";
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(10), source, false),
            Some(SourceOffset(0)..SourceOffset(10)),
            "the popup derives from the word under the caret"
        );
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(10), source, true),
            None,
            "no separator typed yet, so nothing may land on its own"
        );
    }

    /// A caret inside the word, a tail with a letter in it, and a caret beyond the boundary slack
    /// are all not the closed word.
    #[test]
    fn a_caret_inside_a_word_or_ahead_of_it_is_not_the_closed_word() {
        let ranges = [SourceOffset(0)..SourceOffset(10)];
        // Inside «делаь»: the tail slice would run backwards, so nothing matches.
        assert_eq!(
            closed_word_range(
                &[SourceOffset(0)..SourceOffset(10)],
                SourceOffset(6),
                "делаь",
                true
            ),
            None
        );
        // The reader has typed the next word's first letter — too late for this word.
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(13), "делаь по", true),
            None,
            "« по» is a new word, not this word's separator"
        );
        // Tab's indent unit is within the slack; past it the word is no longer "just closed".
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(13), "делаь   ", true),
            Some(SourceOffset(0)..SourceOffset(10)),
            "three separators are within the four-byte boundary slack"
        );
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(15), "делаь     ", true),
            None,
            "five separators put the caret past the boundary slack"
        );
    }

    /// Iteration 75 (ADR-0095): punctuation closes a word exactly the way the space does. «делаь»
    /// is ten bytes; «—» is three, so the dash is the slack's widest honest customer.
    #[test]
    fn a_punctuation_boundary_closes_the_word_the_way_the_space_does() {
        let ranges = [SourceOffset(0)..SourceOffset(10)];
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(11), "делаь,", true),
            Some(SourceOffset(0)..SourceOffset(10)),
            "the comma is the boundary"
        );
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(14), "делаь —", true),
            Some(SourceOffset(0)..SourceOffset(10)),
            "the em dash is three bytes, inside the four-byte slack"
        );
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(12), "делаь, ", true),
            Some(SourceOffset(0)..SourceOffset(10)),
            "comma plus space is still only separators"
        );
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(11), "делаь(", true),
            Some(SourceOffset(0)..SourceOffset(10)),
            "an opening bracket is a boundary too, not only a closing one"
        );
    }

    /// Iteration 75 (ADR-0095): a letter or a digit in the tail is still a different word, not
    /// this word's boundary — the widened rule is "everything except letters and digits".
    #[test]
    fn a_letter_or_a_digit_in_the_tail_is_still_not_the_boundary() {
        let ranges = [SourceOffset(0)..SourceOffset(10)];
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(13), "делаь по", true),
            None,
            "a letter in the tail"
        );
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(12), "делаь 2", true),
            None,
            "a digit in the tail"
        );
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(11), "делаь2", true),
            None,
            "a digit glued straight onto the word"
        );
    }

    /// ADR-0096: the word undo selects inside the restored window is the correction's own source
    /// word — the first alphanumeric run matching a suppressed word, case-insensitively.
    #[test]
    fn the_reverted_word_is_the_suppressed_word_inside_the_window() {
        // «через » is eleven bytes (five Cyrillic letters and a space), so «тчерез» sits at
        // 11..23 in the restored window.
        assert_eq!(
            reverted_word_range("через тчерез", &["тчерез".to_owned()]),
            11..23,
            "the changed word, not the whole window"
        );
        assert_eq!(
            reverted_word_range("Тчерез", &["тчерез".to_owned()]),
            0..12,
            "the match is case-insensitive, like the suppression set"
        );
    }

    /// ADR-0096: when no letter run matches — a capitalization plan's word carries leading
    /// decoration, whose suppressed word is the whole decorated form — the whole window is the
    /// honest answer, and so is an empty suppression list.
    #[test]
    fn a_reverted_word_with_no_matching_run_falls_back_to_the_whole_window() {
        assert_eq!(
            reverted_word_range("«делать", &["«делать".to_owned()]),
            0..14,
            "the letter run «делать» does not equal the decorated suppressed word"
        );
        assert_eq!(
            reverted_word_range("через тчерез", &[]),
            0..23,
            "nothing suppressed, nothing to narrow to"
        );
    }

    #[test]
    fn an_exclusion_that_merely_touches_the_context_is_not_sent() {
        // Half-open ranges: a block ending exactly where the context starts does not overlap it.
        let exclusions = [SourceOffset(0)..SourceOffset(40)];
        assert!(exclusions_in(&exclusions, SourceOffset(40)..SourceOffset(50)).is_empty());
    }

    // ---------------------------------------------------------------- ADR-0093: the reader's veto.

    /// Three shapes, one word: the caret at a word's end mid-typing, the caret inside the word (the
    /// run extends past it), and the caret just after a separator (the word that separator closed —
    /// **without** the separator: a suppression key that carried it would never match).
    /// «делаь» is ten bytes.
    #[test]
    fn the_word_run_at_the_caret_takes_all_three_shapes() {
        assert_eq!(
            word_run_at("делаь", 10),
            Some(SourceOffset(0)..SourceOffset(10)),
            "caret at the word's end mid-typing"
        );
        // Byte 4 is after «тч» — mid-word, and the run continues past the caret.
        assert_eq!(
            word_run_at("делаь", 4),
            Some(SourceOffset(0)..SourceOffset(10))
        );
        assert_eq!(
            word_run_at("делаь ", 11),
            Some(SourceOffset(0)..SourceOffset(10)),
            "the separator behind the caret is not part of the word"
        );
    }

    /// The word a dismissal names is **the word the plan names**, whatever punctuation the caret has
    /// crossed (iteration 101, item 5). Splitting on whitespace made `(teh` a word of its own and
    /// `ab ,cd` start at the comma, so the suppression key never matched the plan's and the plan the
    /// reader had waved away stayed on screen.
    #[test]
    fn the_dismissed_word_is_the_plans_word_across_punctuation() {
        assert_eq!(
            word_run_at("(teh", 4),
            Some(SourceOffset(1)..SourceOffset(4)),
            "an opening bracket is not part of the word"
        );
        assert_eq!(
            word_run_at("ab ,cd", 4),
            Some(SourceOffset(0)..SourceOffset(2)),
            "the caret just past a comma still sits at the word the comma closed"
        );
        assert_eq!(
            word_run_at("«делаь", 12),
            Some(SourceOffset(2)..SourceOffset(12)),
            "a guillemet is a separator, not a letter"
        );
        assert_eq!(word_run_at("(--", 3), None, "punctuation is not a word");
    }

    /// The plan and the dismissal agree on the word they name, for the two shapes the field report
    /// described: a word behind an opening bracket and a word behind a separator and a comma.
    #[test]
    fn a_plan_behind_punctuation_is_dismissed_by_the_word_it_names() {
        for (source, ranges, caret) in [
            ("(teh", vec![SourceOffset(1)..SourceOffset(4)], 4usize),
            ("ab ,cd", vec![SourceOffset(0)..SourceOffset(2)], 4usize),
        ] {
            let plan = closed_word_range(&ranges, SourceOffset(caret), source, false)
                .expect("the pass flagged a word and the caret is just past it");
            let run = word_run_at(source, caret).expect("the caret is at a word");
            assert_eq!(
                run.start, plan.start,
                "{source:?}: the dismissal must name the plan's word"
            );
            assert_eq!(
                source[run.start.0..run.end.0].to_lowercase(),
                source[plan.start.0..plan.end.0].to_lowercase(),
                "{source:?}: and the suppression key must be the plan's key"
            );
        }
    }

    /// A hyphen is an intra-word joiner, not a boundary (iteration 102, item 3). The platform scan
    /// names `ии-агент` as one word, so the dismissal has to name the same one or the suppression
    /// key can never match the plan's.
    #[test]
    fn a_hyphenated_word_is_one_word_for_the_plan_and_the_dismissal() {
        let source = "ии-агент";
        let span = SourceOffset(0)..SourceOffset(source.len());
        assert_eq!(word_run_at(source, source.len()), Some(span.clone()));
        assert_eq!(
            closed_word_range(
                std::slice::from_ref(&span),
                SourceOffset(source.len()),
                source,
                false
            ),
            Some(span.clone())
        );

        let mut state = SpellingState::new();
        state.shown = Some(ShownProposal {
            document_id: DocumentId(1),
            proposal: proposal(span, "ии-агент", "и-агент"),
        });
        assert_eq!(dismiss(&mut state), Some(Dismissal::Suppressed));
        assert!(
            state.is_suppressed(DocumentId(1), "ии-агент"),
            "the key is the whole hyphenated word, not its last segment"
        );

        let with_space = "ии-агент ";
        assert_eq!(
            word_run_ending_at(with_space, with_space.len() - 1),
            Some(0..with_space.len() - 1)
        );
        let mut state = SpellingState::new();
        dismiss_word_at(&mut state, DocumentId(1), 0);
        assert!(dismiss_boundary(
            &mut state,
            DocumentId(1),
            SourceOffset(with_space.len() - 1),
            with_space
        ));
        assert!(state.is_suppressed(DocumentId(1), "ии-агент"));

        // A lone joiner is punctuation: `- ` at the start of a list line must not arm Escape as if
        // the reader were typing a word.
        assert_eq!(word_run_at("-", 1), None);
    }

    /// A caret on nothing — an empty document, or pure whitespace behind it — has no word to
    /// dismiss.
    #[test]
    fn a_caret_on_nothing_has_no_word_run() {
        assert_eq!(word_run_at("", 0), None);
        assert_eq!(word_run_at("   ", 3), None);
        // Byte 11 is between the two separators — and the closed word is still behind the caret.
        // (Byte 15 would sit inside «о», which is not a byte boundary.)
        assert_eq!(
            word_run_at("делаь  по", 11),
            Some(SourceOffset(0)..SourceOffset(10))
        );
    }

    /// The record guards the word **by its start**: the same word grown longer is still the
    /// dismissed word; a different start, or another document, is not.
    #[test]
    fn the_dismissed_record_matches_by_document_and_start() {
        let mut state = SpellingState::new();
        assert!(!is_word_dismissed(&state, DocumentId(1), 0));
        dismiss_word_at(&mut state, DocumentId(1), 0);
        assert!(is_word_dismissed(&state, DocumentId(1), 0));
        assert!(
            !is_word_dismissed(&state, DocumentId(1), 6),
            "a different start is a different word"
        );
        assert!(
            !is_word_dismissed(&state, DocumentId(2), 0),
            "and another document never inherited the dismissal"
        );
    }

    /// The dismissed word closes on its boundary: the **completed** form takes the string
    /// suppression, so the word the reader finished never gets a recommendation either.
    #[test]
    fn the_dismissed_word_at_its_own_boundary_suppresses_its_completed_form() {
        let mut state = SpellingState::new();
        dismiss_word_at(&mut state, DocumentId(1), 0);
        assert!(dismiss_boundary(
            &mut state,
            DocumentId(1),
            SourceOffset(10),
            "делаь "
        ));
        assert!(state.is_suppressed(DocumentId(1), "делаь"));
        assert!(
            state.dismissed.is_none(),
            "the record is about one word being typed, and the boundary ends it"
        );
    }

    /// The boundary closed a *different* word — the reader moved on instead of finishing — so no
    /// suppression lands, and the record is spent all the same.
    #[test]
    fn a_boundary_over_another_word_spends_the_record_without_suppressing() {
        let mut state = SpellingState::new();
        dismiss_word_at(&mut state, DocumentId(1), 0);
        // «потом» starts at byte 6; the boundary at 11 closed it, not «делаь».
        assert!(!dismiss_boundary(
            &mut state,
            DocumentId(1),
            SourceOffset(11),
            "делаь потом"
        ));
        assert!(!state.is_suppressed(DocumentId(1), "делаь"));
        assert!(!state.is_suppressed(DocumentId(1), "потом"));
        assert!(state.dismissed.is_none());
    }

    /// A boundary in *another* document is still the end of the typing session: the record is
    /// spent (the take precedes the document check), no suppression lands anywhere.
    #[test]
    fn a_boundary_in_another_document_spends_the_record_without_suppressing() {
        let mut state = SpellingState::new();
        dismiss_word_at(&mut state, DocumentId(1), 0);
        assert!(!dismiss_boundary(
            &mut state,
            DocumentId(2),
            SourceOffset(10),
            "делаь "
        ));
        assert!(state.dismissed.is_none(), "the typing session is over");
        assert!(!state.is_suppressed(DocumentId(1), "делаь"));
        assert!(!state.is_suppressed(DocumentId(2), "делаь"));
    }

    /// The veto over the ordinary pipeline (ADR-0093): an edit that reaches into the applied
    /// correction suppresses its words as it drops the record — `cmd+z` routed through
    /// `on_edit`, or the reader rewriting the corrected word by hand.
    #[test]
    fn an_edit_into_the_applied_correction_suppresses_its_words() {
        let mut state = SpellingState::new();
        state.applied = Some(applied(SourceOffset(10)..SourceOffset(16), &["Тчерез"]));
        assert!(on_edit(&mut state, &(SourceOffset(12)..SourceOffset(14))));
        assert!(state.applied.is_none());
        assert!(state.is_suppressed(DocumentId(1), "тчерез"));
        assert!(
            !on_edit(&mut state, &(SourceOffset(100)..SourceOffset(104))),
            "an edit elsewhere is no veto: the correction stands"
        );
    }

    /// A removal rewrites the text — the dismissed word is gone, and a rewrite is a new word.
    /// A pure insertion at the tail keeps the record: the word is only growing.
    #[test]
    fn a_removal_clears_the_dismissed_record_and_an_insertion_keeps_it() {
        let mut state = SpellingState::new();
        dismiss_word_at(&mut state, DocumentId(1), 0);
        assert!(
            !on_edit(&mut state, &(SourceOffset(2)..SourceOffset(2))),
            "an insertion is not a rewrite"
        );
        assert!(state.dismissed.is_some());
        assert!(on_edit(&mut state, &(SourceOffset(0)..SourceOffset(2))));
        assert!(state.dismissed.is_none());
    }

    /// The record guards the word *being typed*; the caret moving back before its start abandons
    /// it. A caret at or after the start keeps it — the word still grows from there.
    #[test]
    fn the_caret_moving_before_the_dismissed_word_abandons_it() {
        let mut state = SpellingState::new();
        dismiss_word_at(&mut state, DocumentId(1), 6);
        assert!(!on_caret(&mut state, SourceOffset(6)));
        assert!(state.dismissed.is_some());
        assert!(!on_caret(&mut state, SourceOffset(10)));
        assert!(state.dismissed.is_some());
        assert!(on_caret(&mut state, SourceOffset(4)));
        assert!(state.dismissed.is_none());
    }

    #[test]
    fn a_reset_drops_the_dismissed_record_too() {
        let mut state = SpellingState::new();
        dismiss_word_at(&mut state, DocumentId(1), 0);
        assert!(reset(&mut state));
        assert!(state.dismissed.is_none());
        assert!(!reset(&mut state));
    }

    // ---- The correction radius (iteration 90, item 3b) ----

    /// The reader's report, as an assertion: a word two line breaks above the caret is **not** the
    /// word the boundary just closed, so no plan may be derived for it and nothing can land there.
    /// Two spaces are the same answer, and so is a space followed by a line break.
    #[test]
    fn a_blank_line_or_a_second_separator_ends_the_correction_radius() {
        let ranges = [SourceOffset(0)..SourceOffset(6)];
        let word = "smaple";
        // One boundary is a boundary.
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(7), &format!("{word} "), true),
            Some(ranges[0].clone())
        );
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(7), &format!("{word}\n"), true),
            Some(ranges[0].clone())
        );
        assert_eq!(
            closed_word_range(&ranges, SourceOffset(10), &format!("{word}    "), true),
            Some(ranges[0].clone()),
            "Tab's indent unit is one insertion"
        );
        // Two boundaries are the reader moving on.
        for tail in ["\n\n", " \n", "\n ", "  \n", "     "] {
            assert_eq!(
                closed_word_range(
                    &ranges,
                    SourceOffset(6 + tail.len()),
                    &format!("{word}{tail}"),
                    true
                ),
                None,
                "{tail:?} is not the word's own boundary"
            );
        }
    }

    /// The same-line half of the rule is unchanged: the deferred apply of ADR-0092 still reaches a
    /// word the reader followed with `, ` or ` — ` before the pass answered.
    #[test]
    fn the_boundary_rule_keeps_same_line_punctuation_and_ends_at_a_line_break() {
        for one in [" ", "  ", "\n", "\r\n", "\t", ",", ", ", " —", "    "] {
            assert!(closing_tail_is_one_boundary(one), "{one:?}");
        }
        for more in ["", "     ", "\n\n", " \n", "\n ", " — ", "— \n"] {
            assert!(!closing_tail_is_one_boundary(more), "{more:?}");
        }
    }

    /// `Escape` after a space dismisses the word the space closed; the next boundary (`Enter`) must
    /// still suppress that word. The boundary scan used to stop at the earlier space, so the record
    /// was spent without a suppression and the word stayed correctable — which is how a rejected
    /// word was replaced two line breaks later.
    #[test]
    fn a_dismissed_word_behind_a_separator_is_suppressed_on_the_next_boundary() {
        let mut state = SpellingState::new();
        dismiss_word_at(&mut state, DocumentId(1), 0);
        assert!(dismiss_boundary(
            &mut state,
            DocumentId(1),
            SourceOffset(7),
            "smaple \n"
        ));
        assert!(state.is_suppressed(DocumentId(1), "smaple"));
        assert!(state.dismissed.is_none());
    }

    /// Iteration 90, item 3a: the undo's own veto has to clear a plan that named the restored
    /// text, because that plan's window guard would pass after the undo and re-land the correction
    /// on the next boundary keystroke.
    #[test]
    fn an_undo_forgets_a_plan_that_names_the_text_it_restored() {
        let mut state = SpellingState::new();
        state.shown = Some(ShownProposal {
            document_id: DocumentId(1),
            proposal: proposal(SourceOffset(10)..SourceOffset(16), "smaple", "sample"),
        });
        assert!(forget_plan_overlapping(
            &mut state,
            &(SourceOffset(10)..SourceOffset(16))
        ));
        assert!(
            state.shown.is_none(),
            "the plan described text an undo replaced"
        );

        state.shown = Some(ShownProposal {
            document_id: DocumentId(1),
            proposal: proposal(SourceOffset(40)..SourceOffset(46), "smaple", "sample"),
        });
        assert!(!forget_plan_overlapping(
            &mut state,
            &(SourceOffset(10)..SourceOffset(16))
        ));
        assert!(
            state.shown.is_some(),
            "a plan for another word is untouched"
        );
    }

    #[test]
    fn only_a_layout_scored_change_makes_a_proposal_a_layout_correction() {
        let ordinary = proposal(SourceOffset(0)..SourceOffset(6), "ghbdtn", "привет");
        assert!(
            !is_layout_correction(&ordinary),
            "the helper's change scores 900, which is not the layout rule's"
        );
        let mut layout = ordinary;
        layout.changes[0].score_permille = LAYOUT_SCORE_PERMILLE;
        assert!(is_layout_correction(&layout));
    }

    /// Iteration 96, item 2: a word inside a fenced block is not prose, so its flagged range never
    /// reaches the wave, the menu or the autocorrect plan — and a word beside the fence still does.
    ///
    /// The exclusion list is what `non_prose_ranges` produces for a note with a fence, and the two
    /// ranges are the two words the platform checker would flag. A test that only asserted the code
    /// word was gone would pass with a filter that dropped everything, so the prose word is asserted
    /// to survive in the same call.
    #[test]
    fn a_flagged_word_inside_a_code_block_is_not_a_prose_range() {
        let exclusions = [SourceOffset(10)..SourceOffset(30)];
        let prose = SourceOffset(0)..SourceOffset(6);
        let code = SourceOffset(14)..SourceOffset(20);
        // A word that starts before the fence and ends inside it is not prose either: half of it is
        // code, and a correction would rewrite the half that is not.
        let straddling = SourceOffset(6)..SourceOffset(12);

        let kept = ranges_outside_exclusions(vec![prose.clone(), code, straddling], &exclusions);
        assert_eq!(kept, vec![prose]);
    }

    /// With no exclusions the list is returned untouched — a note with no code must not pay for a
    /// filter it cannot need, and the identity is what proves the early return is not a filter that
    /// happens to agree.
    #[test]
    fn no_exclusions_leaves_every_range_alone() {
        let ranges = vec![
            SourceOffset(0)..SourceOffset(3),
            SourceOffset(9)..SourceOffset(12),
        ];
        assert_eq!(ranges_outside_exclusions(ranges.clone(), &[]), ranges);
    }
}
