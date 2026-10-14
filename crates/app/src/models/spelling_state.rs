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
use std::collections::HashSet;
use std::ops::Range;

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
    /// The transaction landed. The caller runs its ordinary post-edit pipeline.
    Accepted {
        document_id: DocumentId,
        outcome: Box<EditOutcome>,
        changes: usize,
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

/// The subsystem's foreground state (handbook §8.4).
pub struct SpellingState {
    /// A mirror of the engine's `OnceLock`, kept here because the UI must be able to read it
    /// without blocking on a 3.5 MB dictionary parse.
    pub status: DictionaryStatus,
    pub next_request_id: u64,
    pub pending: Option<PendingRequest>,
    pub shown: Option<ShownProposal>,
    /// `(document, lowercased source word)` for every change the reader has dismissed this session
    /// (handbook §5.2.3). Session-scoped on purpose: it is a statement about this sitting, not a
    /// durable preference — a word added to the user dictionary is the durable form of the same
    /// wish.
    pub suppressed: HashSet<(DocumentId, String)>,
}

impl Default for SpellingState {
    fn default() -> Self {
        Self {
            status: DictionaryStatus::Loading,
            next_request_id: 0,
            pending: None,
            shown: None,
            suppressed: HashSet::new(),
        }
    }
}

impl SpellingState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether a proposal is on screen.
    #[must_use]
    pub fn is_shown(&self) -> bool {
        self.shown.is_some()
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

    /// Apply the shown proposal as one undoable transaction (handbook §8.6).
    ///
    /// The state's half of the algorithm is here; the caller supplies the two facts only the window
    /// knows — which document is active, and whether the editor is editable right now — and runs
    /// the post-edit pipeline on success. The popup is hidden on **every** path, including the
    /// refusals, because a popup that survives its own failed accept is a popup that lies.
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
        let edits = proposal
            .changes
            .iter()
            .map(|change| GuardedEdit {
                range: change.range.clone(),
                expected: change.from.clone(),
                replacement: change.to.clone(),
            })
            .collect::<Vec<_>>();
        match editor.apply_ranged_edits_as_transaction(&edits) {
            Ok(Some(outcome)) => AcceptOutcome::Accepted {
                document_id: shown.document_id,
                outcome: Box::new(outcome),
                changes: edits.len(),
            },
            // Every guard matched and nothing moved: the correction is already in the text. Not an
            // error, and not an edit either — the popup closes and the document is untouched.
            Ok(None) => AcceptOutcome::NoOp,
            Err(error) => AcceptOutcome::Refused(AcceptRefusal::Internal(error)),
        }
    }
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
        assert!(!state.is_shown(), "the popup is hidden by the accept");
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
        assert!(!state.is_shown());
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
}
