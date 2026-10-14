//! The window's spelling slice: the facts only the window has, and the calls that turn them into
//! the subsystem's decisions.
//!
//! Handbook rule S20 keeps the subsystem's logic out of `ui/window.rs` (now the `window/` module).
//! Everything in this file is one of the four things §6.3 allows there: reading the editor, calling
//! `models/spelling_state.rs`, calling `ui/spelling_popup.rs`, or delegating a key to
//! `spelling/popup_state.rs`. There is no decision table here and no geometry — both live in files
//! that can be tested without a window.

use super::*;
use crate::models::{AcceptOutcome, AcceptRefusal};
use crate::spelling::{self, ProposalDisposition, ProposedAnswer, SpellingCommand, popup_state};
use crate::ui::spelling_popup::{self, PopupInputs};

/// The keystroke the popup advertises for accepting.
///
/// macOS spells Option as `⌥` and Return as `↩`, and a hint that said `Alt+Enter` on a Mac would be
/// naming a key the keyboard does not have. The binding itself is the same either way: GPUI reports
/// both as `enter` with `alt`.
const fn accept_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌥↩"
    } else {
        "Alt+Enter"
    }
}

impl WorkspaceWindow {
    /// Whether the reader has the correction popup switched on (handbook §5.4).
    #[must_use]
    pub(super) fn spelling_popup_enabled(&self) -> bool {
        self.app.settings.spelling_autocorrect_popup
    }

    /// Handbook §8.6's `editable_kind`: every lock that makes a document uncorrectable.
    ///
    /// Reading mode, read-only mode and a historical preview are one predicate already
    /// ([`Self::editor_is_read_only`]). What is added here is the language: a document whose
    /// extension names a code language has no prose in it, so a correction offered inside one would
    /// be a correction of an identifier.
    #[must_use]
    pub(super) fn spelling_editable(&self) -> bool {
        if self.editor_is_read_only() {
            return false;
        }
        self.vault
            .active_document
            .and_then(|document_id| self.vault.documents.get(&document_id))
            .is_some_and(|document| {
                !self
                    .document_language_for_path(&document.relative_path)
                    .is_code()
            })
    }

    /// The document's non-prose ranges for one revision (handbook §7.9, decision D-f).
    ///
    /// Computed from the request's own revision, so the exclusion set cannot be stale — which is
    /// what §7.9 asks for and what makes its "stale syntax tree" row unreachable rather than
    /// implemented. Cached per revision because the scan is linear in the document and the popup is
    /// asked about on the keystroke path; the cache holds one entry, so it can only ever answer for
    /// the revision it was built from.
    fn spelling_exclusions_for(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
    ) -> Arc<[Range<SourceOffset>]> {
        if let Some((cached_document, cached_revision, ranges)) = self.spelling_exclusions.as_ref()
            && *cached_document == document_id
            && *cached_revision == revision
        {
            return ranges.clone();
        }
        let ranges: Arc<[Range<SourceOffset>]> = self
            .vault
            .documents
            .get(&document_id)
            .map(|document| document.editor.source())
            .map(|source| inkvault_core::markdown::non_prose_ranges(&source).into())
            .unwrap_or_else(|| Arc::from([]));
        self.spelling_exclusions = Some((document_id, revision, ranges.clone()));
        ranges
    }

    /// Handbook §8.7: gather the context and the exclusions and hand them to the worker.
    ///
    /// Returns whether anything changed. Every refusal path is silent on purpose — the reader is
    /// typing, and a notice for "no suggestion here" would be a notice on almost every keystroke.
    pub(super) fn maybe_request_spelling_proposal(&mut self) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return popup_state::reset(&mut self.spelling);
        };
        let Some((revision, context, context_base)) =
            self.vault.documents.get(&document_id).and_then(|document| {
                let revision = document.editor.revision();
                let caret = document.editor.cursor_offset();
                let (context, context_base) =
                    popup_state::boundary_context(&document.editor, caret)?;
                Some((revision, context, context_base))
            })
        else {
            return false;
        };
        let context_end = SourceOffset(context_base.0 + context.len());
        let exclusions = self.spelling_exclusions_for(document_id, revision);
        let excluded = popup_state::exclusions_in(&exclusions, context_base..context_end);
        let request_id =
            popup_state::begin_request(&mut self.spelling, document_id, context_base..context_end);
        let queued = self.spelling_worker.try_send(SpellingCommand::Propose {
            request_id,
            document_id,
            revision,
            context,
            context_base,
            excluded,
        });
        if !queued {
            // The queue was full and the request was dropped (handbook §9.5). The pending record
            // has to go with it, or the popup would wait for an answer nobody was asked for.
            self.spelling.pending = None;
        }
        queued
    }

    /// The facts a boundary has to satisfy, gathered from the places only the window can see
    /// (handbook §5.5). The decision itself is [`popup_state::RequestPolicy::may_request`].
    #[must_use]
    fn spelling_request_policy(&self, outcome: &EditOutcome) -> popup_state::RequestPolicy {
        let document = self
            .vault
            .active_document
            .and_then(|document_id| self.vault.documents.get(&document_id));
        // The inserted text is read back out of the document rather than measured from the ranges:
        // a range length is a byte count, and one Cyrillic letter is one character and two bytes.
        let inserted_chars = document
            .and_then(|document| {
                document
                    .editor
                    .slice(outcome.new_range.start.0..outcome.new_range.end.0)
            })
            .map_or(0, |text| text.chars().count());
        popup_state::RequestPolicy {
            enabled: self.spelling_popup_enabled(),
            ready: self.spelling.accepts_requests(true),
            editable: self.spelling_editable(),
            // Two sources, because they cover different halves of a composition: the adapter knows
            // about a marked-text session still in progress, and the window knows about one whose
            // final replacement has already been committed to the buffer.
            composing: self.ime_marked_range.is_some()
                || document.is_some_and(|document| document.editor.is_composing()),
            removed_chars: outcome
                .old_range
                .end
                .0
                .saturating_sub(outcome.old_range.start.0),
            inserted_chars,
        }
    }

    /// Handbook §8.5: an edit landed. Close a popup the edit invalidated, then look at the new
    /// boundary.
    pub(super) fn after_spelling_edit(&mut self, outcome: &EditOutcome) -> bool {
        let mut changed = popup_state::on_edit(&mut self.spelling, &outcome.old_range);
        let policy = self.spelling_request_policy(outcome);
        if policy.hides_popup() {
            changed |= popup_state::reset(&mut self.spelling);
        } else if policy.may_request() {
            changed |= self.maybe_request_spelling_proposal();
        }
        changed
    }

    /// Handbook §8.5: the caret moved out of the window, the document went away, or a lock came on.
    ///
    /// Checked on the tick rather than at every caret-moving call site: there are a dozen of those
    /// (mouse, arrows, home/end, word jumps, plugin commands) and one of them would eventually be
    /// forgotten. A tick is 32 ms, which is below the threshold at which a popup closing late reads
    /// as a popup that did not close — and it is also where "reading mode was just switched on"
    /// lands, which has no caret movement at all to hang off.
    pub(super) fn spelling_follow_caret(&mut self) -> bool {
        if !self.spelling_popup_enabled()
            || !self.spelling.accepts_requests(true)
            || !self.spelling_editable()
        {
            return popup_state::reset(&mut self.spelling);
        }
        let caret = self
            .vault
            .active_document
            .and_then(|document_id| self.vault.documents.get(&document_id))
            .map(|document| document.editor.cursor_offset());
        match caret {
            Some(caret) => popup_state::on_caret(&mut self.spelling, caret),
            None => popup_state::reset(&mut self.spelling),
        }
    }

    /// Apply every answer the worker has already produced. Returns whether anything changed.
    pub(super) fn apply_spelling_events(&mut self) -> bool {
        let drained = self.spelling_worker.drain();
        let mut changed = false;
        for event in drained.status {
            changed |= spelling::apply_status(&mut self.spelling, event);
        }
        for answer in drained.proposals {
            changed |= self.apply_spelling_answer(answer);
        }
        changed
    }

    /// Route one proposal through the state machine (handbook §9.4).
    ///
    /// The window reads the proposal's own window range and nothing else: the guard is "does this
    /// text still spell what the engine read", and answering it by copying the whole note would put
    /// a document-sized allocation on the keystroke path for a 256-byte question.
    fn apply_spelling_answer(&mut self, answer: ProposedAnswer) -> bool {
        let current_window = self
            .vault
            .documents
            .get(&answer.document_id)
            .and_then(|document| {
                answer.result.as_ref().and_then(|proposal| {
                    document
                        .editor
                        .slice(proposal.window.start.0..proposal.window.end.0)
                })
            });
        let disposition = popup_state::apply_proposal(
            &mut self.spelling,
            answer.request_id,
            answer.document_id,
            answer.result,
            current_window.as_deref(),
        );
        if disposition != ProposalDisposition::Shown {
            tracing::trace!(
                target: "inkvault::spelling",
                document_id = ?answer.document_id,
                revision = answer.revision.0,
                request_id = answer.request_id,
                ?disposition,
                "spelling proposal dropped"
            );
        }
        disposition == ProposalDisposition::Shown
    }

    /// Re-open the frequency reader after the index was rebuilt (handbook §8.3).
    pub(super) fn reopen_spelling_vocabulary(&mut self) -> bool {
        self.spelling_worker.try_send(SpellingCommand::ReopenVocab {
            db_path: self.index_path.clone(),
        })
    }

    /// Hand the worker the user dictionary as it stands on disk (handbook §8.8).
    ///
    /// The list is a file rather than a settings field, so the only way the worker learns about a
    /// change is being told. The command coalesces, and a result computed against the previous list
    /// is discarded by the next boundary, so no further synchronisation is needed.
    pub(super) fn sync_spelling_user_dictionary(&mut self) -> bool {
        self.spelling_worker
            .try_send(SpellingCommand::ReplaceUserDictionary(
                inkvault_core::spelling::UserDictionary::from_lines(
                    &crate::spelling::user_dictionary_lines(),
                ),
            ))
    }

    /// `Escape` while the popup is open (handbook §5.2.3).
    pub(super) fn dismiss_spelling_proposal(&mut self) -> bool {
        popup_state::dismiss(&mut self.spelling)
    }

    /// Apply the shown correction as one undoable transaction (handbook §8.6).
    pub(super) fn accept_spelling_proposal(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        let editable = self.spelling_editable();
        let outcome = {
            let Some(document) = self.vault.documents.get_mut(&document_id) else {
                return false;
            };
            self.spelling
                .accept(Some(document_id), editable, &mut document.editor)
        };
        match outcome {
            AcceptOutcome::Accepted {
                document_id,
                outcome,
                changes,
            } => {
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.mark_edited();
                }
                tracing::debug!(
                    target: "inkvault::spelling",
                    changes,
                    "spelling correction applied"
                );
                self.platform_edit_applied(document_id, &outcome, cx);
                true
            }
            AcceptOutcome::Refused(refusal) => {
                self.report_spelling_refusal(refusal);
                true
            }
            AcceptOutcome::NoOp => false,
        }
    }

    /// Say what happened when a correction was refused (handbook §12.4).
    ///
    /// `Policy` is the only refusal the reader caused, and even then only when a lock is on — an
    /// open IME composition is a refusal they are in the middle of causing and must not be
    /// interrupted about. The two remaining variants are bugs, and they are logged rather than
    /// shown, because a notice is a promise that the reader can do something about it.
    fn report_spelling_refusal(&mut self, refusal: AcceptRefusal) {
        match refusal {
            AcceptRefusal::Policy => {
                if self.editor_is_read_only() {
                    self.show_read_only_edit_notice();
                }
            }
            AcceptRefusal::Document => {}
            AcceptRefusal::Stale => {
                self.app.status_message =
                    Some("The text changed before the correction was applied".into());
            }
            AcceptRefusal::Internal(error) => {
                tracing::error!(
                    target: "inkvault::spelling",
                    %error,
                    "the correction transaction was refused"
                );
                self.app.status_message = Some("The correction could not be applied".into());
            }
        }
    }

    /// The rectangle of the visual line the window sits on, in window coordinates (handbook §11.2).
    ///
    /// Taken from the rows captured during prepaint — the same geometry
    /// [`Self::editor_offset_for_pointer`] hit-tests against — rather than from a layout computed
    /// here, because only the painted rows know where the line actually is. `reveal_line` is the
    /// line of the caret, and the window never leaves that line: the engine reads at most 256 bytes
    /// ending at the caret and stops at a hard break.
    #[must_use]
    pub(super) fn spelling_popup_anchor(&self) -> Option<Bounds<Pixels>> {
        let line = self.editor.reveal_line;
        let block_index = {
            let layouts = self.editor_block_layouts.borrow();
            editor_block_layout_for_line(&layouts, line)?.block_index
        };
        let rows = self.editor_pointer_rows.borrow();
        rows.iter()
            .find(|row| row.block_index == block_index && row.line_index == line)
            .map(|row| row.bounds)
    }

    /// The popup element, or an empty placeholder when there is nothing to show.
    pub(super) fn render_spelling_popup(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(shown) = self.spelling.shown.as_ref() else {
            return div().id("spelling-popup-idle");
        };
        let Some(anchor) = self.spelling_popup_anchor() else {
            // The line has scrolled out of the painted band, so there is no rectangle to hang the
            // popup from. Hiding it is the documented behaviour (handbook §11.4); the state is left
            // alone, because the line may come back.
            return div().id("spelling-popup-offscreen");
        };
        let inputs = PopupInputs {
            proposal: &shown.proposal,
            anchor,
            viewport: Bounds {
                origin: Point {
                    x: px(0.0),
                    y: px(0.0),
                },
                size: window.viewport_size(),
            },
            zoom: self.app.settings.ui_zoom,
            editor_font_size: self.app.settings.font_size,
            accept_hint: accept_hint(),
        };
        spelling_popup::render_popup(
            inputs,
            cx.listener(|this, _, _, cx| {
                if this.accept_spelling_proposal(cx) {
                    cx.notify();
                }
            }),
        )
    }

    pub(super) fn on_spelling_accept(
        &mut self,
        _: &SpellingAccept,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.accept_spelling_proposal(cx) {
            cx.stop_propagation();
            cx.notify();
        }
    }

    pub(super) fn on_spelling_dismiss(
        &mut self,
        _: &SpellingDismiss,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dismiss_spelling_proposal() {
            cx.stop_propagation();
            cx.notify();
        }
    }
}
