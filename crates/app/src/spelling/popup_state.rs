//! The popup's decision table, as pure functions over [`SpellingState`] (handbook §8.5).
//!
//! Every transition is a function that takes the state and the facts and returns what changed. No
//! GPUI type appears here, and no clock is read, so the whole table can be driven from a unit test
//! without a window — which is the only way a twelve-row state machine stays honest.
//!
//! The invariant the table protects is stated once and checked in tests: **`shown` and `pending`
//! are never both set**, and there is at most one pending request.

use crate::models::{PendingRequest, ShownProposal, SpellingState};
use inkvault_core::{
    DocumentId, SourceOffset,
    document::EditorAdapter,
    spelling::{SpellingProposal, WINDOW_MAX_BYTES, extract_window},
};
use std::ops::Range;

/// How far past the end of the window the caret may sit before the popup closes (handbook §8.5).
///
/// Four bytes is "the reader has moved on": the boundary character that triggered the proposal plus
/// a little slack for a combining mark or a trailing punctuation run. Anything stricter would close
/// the popup while the reader is still finishing the word's punctuation.
pub const CARET_SLACK_BYTES: usize = 4;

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
    // A new boundary supersedes the correction before it (ADR-0090). This is what makes the undo
    // affordance *temporary*: the reader has moved on to the next word, and a mark they can no longer
    // see under their caret is a mark they will not use.
    state.applied = None;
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
/// already overwritten what was corrected, so the undo affordance goes with it.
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
        state.applied = None;
        changed = true;
    }
    changed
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
            state.applied = None;
            changed = true;
        }
    }
    changed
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
pub fn reset(state: &mut SpellingState) -> bool {
    state.shown.take().is_some() || state.pending.take().is_some() || state.applied.take().is_some()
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

    /// A correction that has landed and can still be taken back, over `range`.
    ///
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
        assert!(state.is_shown());
        assert!(on_edit(&mut state, &(SourceOffset(12)..SourceOffset(14))));
        assert!(!state.is_shown());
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
        assert!(!state.is_shown());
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

    /// The mark's lifetime, stated as a test: the caret leaving the correction drops it, because a
    /// mark three words behind the reader is a surface with no reader — `cmd+z` is the way back from
    /// anywhere (ADR-0090, second revision).
    #[test]
    fn the_caret_leaving_the_correction_drops_it_and_a_caret_at_its_edge_does_not() {
        let mut state = SpellingState::new();
        state.applied = Some(applied(SourceOffset(10)..SourceOffset(16), &["тчерез"]));
        assert!(
            !on_caret(&mut state, SourceOffset(20)),
            "still within slack"
        );
        assert!(state.applied.is_some());
        assert!(on_caret(&mut state, SourceOffset(21)));
        assert!(state.applied.is_none());
    }

    #[test]
    fn a_reset_drops_the_applied_correction_too() {
        let mut state = SpellingState::new();
        state.applied = Some(applied(SourceOffset(0)..SourceOffset(6), &["тчерез"]));
        assert!(reset(&mut state));
        assert!(state.applied.is_none());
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
        assert!(!state.is_shown());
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

    #[test]
    fn an_exclusion_that_merely_touches_the_context_is_not_sent() {
        // Half-open ranges: a block ending exactly where the context starts does not overlap it.
        let exclusions = [SourceOffset(0)..SourceOffset(40)];
        assert!(exclusions_in(&exclusions, SourceOffset(40)..SourceOffset(50)).is_empty());
    }
}
