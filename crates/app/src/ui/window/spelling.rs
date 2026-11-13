//! The window's spelling slice: the facts only the window has, and the calls that turn them into
//! the subsystem's decisions.
//!
//! Handbook rule S20 keeps the subsystem's logic out of `ui/window.rs` (now the `window/` module).
//! Everything in this file is one of the four things §6.3 allows there: reading the editor, calling
//! `models/spelling_state.rs`, calling `ui/spelling_popup.rs`, or delegating a key to
//! `spelling/popup_state.rs`. There is no decision table here and no geometry — both live in files
//! that can be tested without a window.
//!
//! **Where the plan comes from (ADR-0090, second revision).** The plan the reader sees while typing
//! is the *system spell checker's* own correction for the flagged word under the caret — the same
//! answer Simplenote inherits from `NSTextView`. The whole-document pass that paints the red wave
//! already asks the platform for those corrections per revision
//! ([`Self::active_system_plan`]), so the plan costs no new platform call. The bundled engine is
//! the fallback for a word the system pass has no answer for, and `⌥↩` applies whichever plan is on
//! screen before its boundary arrives.

use super::*;
use crate::i18n::{tr, tr_args};
use crate::models::spelling_state::{
    capitalization_plan, suggestion_with_owed_case, word_opens_sentence,
};
use crate::models::{AcceptOutcome, AcceptRefusal, RevertOutcome, SystemPlan};
use crate::spelling::{
    self, DictionaryAdd, ProposalDisposition, ProposedAnswer, SpellingCommand, popup_state,
};
use crate::ui::spelling_popup::{self, PopupInputs};
use inkvault_core::spelling::PLATFORM_GUESS_DEPTH;

impl WorkspaceWindow {
    /// Whether the reader has the correction popup switched on (handbook §5.4).
    #[must_use]
    pub(super) fn spelling_popup_enabled(&self) -> bool {
        self.effective_correction_popup()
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
    ///
    /// `pub(super)` since iteration 96: `spellcheck.rs` asks the same question about the same
    /// revision when it adopts a pass, and the two must share the cache rather than each pay for a
    /// scan of the note. One question, one answer, one place.
    pub(super) fn spelling_exclusions_for(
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
                let (context, context_base) = popup_state::typing_context(&document.editor, caret)?;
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

    /// Whether the edit that just landed is a **word boundary**: a pure insertion of exactly one
    /// character that is not a letter or a digit — the space, the tab, the newline, and every
    /// punctuation mark, bracket, quote and dash (ADR-0090, second revision; the set widened in
    /// iteration 75, ADR-0095, superseding handbook §7.1's enumerated boundary list).
    ///
    /// These are the keystrokes that close a word, and they are the keystrokes the correction
    /// applies on. Tab never inserts `"\t"` here: [`EditorAdapter::indent_selection_or_insert`]
    /// inserts the four-space indent unit, so that literal stays a boundary in its own right. A
    /// paste is a boundary only in the two shapes indistinguishable from typing — one separator
    /// character, or the indent unit — and the plan's own guards make either misfire a no-op
    /// rather than a wrong correction.
    #[must_use]
    fn boundary_inserted(&self, outcome: &EditOutcome) -> bool {
        if outcome.old_range.start != outcome.old_range.end {
            return false;
        }
        let inserted = self
            .vault
            .active_document
            .and_then(|document_id| self.vault.documents.get(&document_id))
            .and_then(|document| {
                document
                    .editor
                    .slice(outcome.new_range.start.0..outcome.new_range.end.0)
            });
        match inserted.as_deref() {
            Some(text) => inserted_text_closes_a_word(text),
            None => false,
        }
    }

    /// The word the reader dismissed mid-typing has closed on a boundary (ADR-0093).
    ///
    /// Pure plumbing over [`popup_state::dismiss_boundary`]: the record is the word's start, and
    /// the answer needs the document's text to compare the boundary's own word against it.
    fn dismiss_word_at_boundary(&mut self, outcome: &EditOutcome) {
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        if self.spelling.dismissed.as_ref().map(|d| d.document_id) != Some(document_id) {
            return;
        }
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let source = document.editor.source();
        popup_state::dismiss_boundary(
            &mut self.spelling,
            document_id,
            outcome.new_range.start,
            &source,
        );
    }

    /// The edit that takes a correction back out is the reader's **veto** (ADR-0093).
    ///
    /// `edit_history` runs outside the ordinary edit pipeline — `editor.undo()` answers a bool,
    /// not an outcome — so the veto cannot ride `on_edit` there. The applied record's own guard
    /// answers instead: when the text under the record no longer spells the correction, the
    /// correction is gone — `cmd+z` above all — and its words join the suppression set, so no
    /// pass can re-apply what the reader took back out. This is AppKit's own semantic, which
    /// Simplenote inherits: a reverted substitution is a rejected one. A redo that puts the
    /// correction back leaves the text spelling it, and the record alone.
    ///
    /// The answer, when the undo really did restore the record's `original` verbatim at the same
    /// start, is **where the restored word sits** (iteration 75, ADR-0096): Simplenote's undo
    /// leaves the restored word selected, so the reader sees exactly what came back and can type
    /// over it, take the next undo step, or dismiss the selection with an arrow key or a click.
    /// The word is [`popup_state::reverted_word_range`]'s — the first alphanumeric run matching a
    /// suppressed word, else the whole restored window — rebased onto the window's own start.
    /// `None` is every other outcome: no record, another document, a correction that still
    /// stands, or an undo that left the window spelling something else entirely.
    ///
    /// The record is read from **two** places (iteration 87, item 4): the mark, which the reader can
    /// still see, and the departed memory, which the caret has left. The second is the whole point —
    /// `cmd+z` does not require the underline to be under the caret, and requiring it was the defect:
    /// the mark was dropped on the way out, so an undo a few words later found nothing to veto, and
    /// the correction the reader had just taken back was landed again by the pass already in flight.
    ///
    /// **The candidate that answers is the one the undo actually restored**, not the newest one
    /// (iteration 91, second correction). The two are not the same record: a correction that landed
    /// later in the document sits at the front of the memory while the undo is still working
    /// backwards through an earlier one, and asking only the newest made the earlier correction
    /// invisible — the undo reverted it, nothing was suppressed, the deferred apply landed it again,
    /// and only the next `cmd+z` stuck. So every candidate is asked, and the answer is the one whose
    /// window now spells its own `original` while no longer spelling its `corrected`. That is also
    /// strictly safer than the old check, which vetoed on "no longer spells the correction" alone: a
    /// record whose range had merely drifted past the reader's edits used to qualify.
    pub(super) fn veto_taken_back_correction(
        &mut self,
        document_id: DocumentId,
    ) -> Option<Range<SourceOffset>> {
        let candidates = popup_state::corrections_for_veto(&self.spelling, document_id);
        // One read of the document for the whole scan: the candidates are compared against the same
        // text, and an undo press must not copy the buffer once per correction in the memory.
        let source = self
            .vault
            .documents
            .get(&document_id)
            .map(|document| document.editor.source())?;
        let (slot, applied) = candidates.into_iter().find(|(_, applied)| {
            let restored = SourceOffset(applied.range.start.0)
                ..SourceOffset(applied.range.start.0 + applied.original.len());
            let corrected_stands = source.get(applied.range.start.0..applied.range.end.0)
                == Some(applied.corrected.as_str());
            let original_restored =
                source.get(restored.start.0..restored.end.0) == Some(applied.original.as_str());
            !corrected_stands && original_restored
        })?;
        popup_state::take_correction(&mut self.spelling, slot);
        // An engine plan that named the text this undo restored would pass its own window guard on
        // the next boundary keystroke (the restored text is exactly what it was computed from) and
        // land the correction the reader just took back. The ordinary edit pipeline clears such a
        // plan in `on_edit`; the undo runs outside that pipeline, so it is cleared here.
        popup_state::forget_plan_overlapping(&mut self.spelling, &applied.range);
        // The restored window: the undo puts `original` back at the corrected window's own start,
        // so its end is that start plus the original's length — the two lengths need not agree.
        let within = popup_state::reverted_word_range(&applied.original, &applied.suppressed_words);
        for word in &applied.suppressed_words {
            self.spelling
                .suppressed
                .insert((applied.document_id, word.clone()));
        }
        // Only an undo that restored the record's own text selects the word: anything else is an
        // undo of some later keystroke, and yanking the selection then would be a theft. The
        // candidate above already required it, so this is the answer the caller acts on.
        Some(
            SourceOffset(applied.range.start.0 + within.start)
                ..SourceOffset(applied.range.start.0 + within.end),
        )
    }

    /// Handbook §8.5: an edit landed. Close a popup the edit invalidated, then look at the new
    /// boundary.
    ///
    /// A boundary keystroke is where a plan on screen becomes the correction — automatically, with
    /// no approval step, and as its own undo entry so `cmd+z` takes the replacement and leaves the
    /// reader's space (ADR-0090, second revision). Three plans compete for that keystroke, in
    /// order: the system checker's (a real misspelling), the local sentence-capitalization rule
    /// (ADR-0091 — no platform pass offers capitalization), and the bundled engine's.
    pub(super) fn after_spelling_edit(
        &mut self,
        outcome: &EditOutcome,
        cx: &mut Context<Self>,
    ) -> bool {
        let mut changed = popup_state::on_edit(&mut self.spelling, &outcome.old_range);
        let policy = self.spelling_request_policy(outcome);
        if policy.hides_popup() {
            changed |= popup_state::reset(&mut self.spelling);
        } else if self.boundary_inserted(outcome) {
            // The word the reader waved away mid-typing (ADR-0093) is now complete: its final form
            // takes the suppression before anything may apply, and the record goes either way —
            // a boundary means that word is over.
            self.dismiss_word_at_boundary(outcome);
            changed |= self.apply_layout_plan(cx)
                || self.apply_system_plan(cx)
                || self.apply_capitalization_plan(outcome, cx)
                || self.accept_spelling_proposal(cx);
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

    /// Route one proposal through the state machine and *show* it (handbook §9.4, ADR-0090).
    ///
    /// The window reads the proposal's own window range and nothing else: the guard is "does this
    /// text still spell what the engine read", and answering it by copying the whole note would put a
    /// document-sized allocation on the keystroke path for a 256-byte question.
    ///
    /// The proposal is the **plan**, not the correction: it is drawn live while the reader types the
    /// word, and it lands when they type the boundary — or `⌥↩` before it. The system checker's plan
    /// takes priority when it has an answer for the same word; this engine plan is what a reader
    /// without a system pass (or with the wave switched off) still gets.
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
            return false;
        }
        true
    }

    /// The plan that is on screen right now, if there is one (ADR-0090, second revision).
    ///
    /// The **system checker's** answer comes first: it is the pass that already scanned this exact
    /// revision, its top correction is the one the platform's own autocorrect would apply, and its
    /// "no corrections" is an answer rather than a miss — an entry with an empty list means the
    /// system looked and found nothing, which silences the engine plan for that word too. Only when
    /// the system pass has not spoken for this word does the bundled engine's shown proposal stand
    /// in.
    #[must_use]
    fn active_system_plan(&self) -> Option<SystemPlan> {
        if self.spellcheck_document != self.vault.active_document {
            return None;
        }
        self.system_plan_from(&self.spellcheck_ranges, &self.spellcheck_suggestions, false)
    }

    /// Derive a [`SystemPlan`] from one pass answer — the stored one, or a result that has just
    /// arrived (ADR-0092).
    ///
    /// The word is the flagged range the caret sits in or has just closed
    /// ([`popup_state::closed_word_range`]); `boundary_closed` is the deferred apply's stricter
    /// form, where a correction may land on its own only behind a **typed** separator — the caret
    /// exactly at the word's end is the typing state, and that is the popup's moment, not the
    /// apply's. The word is read back from the document and matched against the pass's own key, so
    /// a pass that is a revision behind names a range the reader has already overwritten and
    /// produces nothing — which is what makes deriving from a *stale* result safe.
    ///
    /// The pass keys its suggestions by the lowercased word; the reader — or the capitalization
    /// rule — may have capitalized the word since the pass ran, and the correction keeps their
    /// case.
    #[must_use]
    pub(super) fn system_plan_from(
        &self,
        ranges: &[Range<SourceOffset>],
        suggestions: &HashMap<String, Arc<[String]>>,
        boundary_closed: bool,
    ) -> Option<SystemPlan> {
        if !self.spelling_popup_enabled() {
            return None;
        }
        if self.app.settings.reading_mode || self.editor_is_historical_preview() {
            return None;
        }
        let document_id = self.vault.active_document?;
        let document = self.vault.documents.get(&document_id)?;
        if self
            .document_language_for_path(&document.relative_path)
            .is_code()
        {
            return None;
        }
        let caret = document.editor.cursor_offset();
        let source = document.editor.source();
        let range = popup_state::closed_word_range(ranges, caret, &source, boundary_closed)?;
        // The reader waved this word away mid-typing (ADR-0093): a plan for the word that starts
        // where the dismissal does is dropped, however long the word has grown since.
        if popup_state::is_word_dismissed(&self.spelling, document_id, range.start.0) {
            return None;
        }
        let word = source.get(range.start.0..range.end.0)?.to_owned();
        if word.is_empty() || word.chars().all(char::is_whitespace) {
            return None;
        }
        let key = word.to_lowercase();
        if self.spelling.is_suppressed(document_id, &key) {
            return None;
        }
        // Present-but-empty is the system's "no corrections"; `?` on the list treats it as an
        // answer rather than a miss, and the engine plan is silenced by the same fact in
        // [`Self::active_plan`].
        //
        // How far into the platform's ranked list this reads is `PLATFORM_GUESS_DEPTH` (iteration
        // 87, item 10): `guessesForWordRange…` is ordered by the platform's own preference and
        // carries no scores, so the *only* control over its confidence is the depth, and the
        // shipped depth of one means "the platform's first choice" — its own autocorrection.
        let mut suggestion = suggestions
            .get(&key)?
            .iter()
            .take(PLATFORM_GUESS_DEPTH)
            .next()?
            .clone();
        // Two reasons to capitalise, and they are asked together rather than in two passes
        // (iteration 91, item 6):
        //
        // - the reader capitalized the word, and a correction must keep their case;
        // - or the word **opens a sentence**, and the platform does not know that. `потмо` at the
        //   start of a sentence comes back as `потом`, and the capitalization rule — which runs
        //   *after* this one in `after_spelling_edit` — is never reached, because a landed system
        //   correction short-circuits the chain. So the sentence rule is applied *inside* the
        //   correction: one edit, one undo entry, and the reader sees `Потом` rather than a
        //   correction that silently dropped the capital they were owed.
        //
        // The word is in `ranges`, which is the checker's own prose projection, so a word in code,
        // a link target or a fence never reaches this question — the same exclusion
        // `capitalization_plan` spells out for itself.
        suggestion = suggestion_with_owed_case(
            &suggestion,
            &word,
            word_opens_sentence(&source, range.start.0),
        );
        Some(SystemPlan {
            document_id,
            range,
            word,
            suggestion,
        })
    }

    /// Whether the system pass has spoken for `word` — including "no corrections" (ADR-0090).
    #[must_use]
    fn system_pass_answered(&self, document_id: DocumentId, word: &str) -> bool {
        self.spellcheck_document == Some(document_id)
            && self
                .spellcheck_suggestions
                .contains_key(&word.to_lowercase())
    }

    /// The plan the popup draws: the system's, or the engine's where the system is silent.
    #[must_use]
    fn active_plan(&self) -> Option<ActivePlan> {
        if let Some(plan) = self.active_system_plan() {
            return Some(ActivePlan::System(plan));
        }
        let shown = self.spelling.shown.as_ref()?;
        if self.system_pass_answered(shown.document_id, &shown.proposal.original) {
            return None;
        }
        Some(ActivePlan::Engine(shown.clone()))
    }

    /// Apply the plan that is on screen (ADR-0090, second revision).
    ///
    /// Three callers, one act: the boundary keystroke, `⌥↩`, and nothing else. The system plan is
    /// applied first; only where it has nothing does the engine's shown proposal land.
    pub(super) fn apply_active_plan(&mut self, cx: &mut Context<Self>) -> bool {
        if self.apply_layout_plan(cx) {
            return true;
        }
        if self.apply_system_plan(cx) {
            return true;
        }
        self.accept_spelling_proposal(cx)
    }

    /// A **wrong-keyboard-layout** correction outranks every other plan for the same keystroke
    /// (iteration 82, item 81.14).
    ///
    /// This is the one place the punto switcher has to jump the queue, and the reason is the
    /// conflict the report named: for a word typed in the wrong layout the system checker has an
    /// opinion too — a same-script edit-distance neighbour, because it has no idea the word was
    /// never meant to be in that script. Its answer is a real word, so it passes every guard, and
    /// without this rule the reader would get "ghbdtn" → some English word instead of "привет".
    ///
    /// The engine's proposal carries the layout change at [`LAYOUT_SCORE_PERMILLE`], which no other
    /// rule uses, so "is this proposal a layout correction" is an exact question rather than a
    /// guess about scores. Accepting it lands the whole proposal — the same thing
    /// [`Self::accept_spelling_proposal`] does when the system plan has nothing — and the applied
    /// record gives the reader the ordinary undo, which selects the corrected word (ADR-0096).
    ///
    /// [`LAYOUT_SCORE_PERMILLE`]: inkvault_core::spelling::LAYOUT_SCORE_PERMILLE
    fn apply_layout_plan(&mut self, cx: &mut Context<Self>) -> bool {
        let is_layout = self
            .spelling
            .shown
            .as_ref()
            .is_some_and(|shown| popup_state::is_layout_correction(&shown.proposal));
        is_layout && self.accept_spelling_proposal(cx)
    }

    /// Land the system checker's correction for the flagged word (ADR-0090, second revision).
    ///
    /// The refusals are *silent* here, and that is deliberate: this runs on the keystroke path,
    /// where a stale plan is a normal event (the pass is a revision behind) and a status message for
    /// it would be noise on almost every space. The reader-visible gestures — `⌥↩` and the popup's
    /// own clicks — go through the same guards and report there.
    fn apply_system_plan(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(plan) = self.active_system_plan() else {
            return false;
        };
        self.land_system_plan(plan, cx)
    }

    /// Land **any** [`SystemPlan`] — the system checker's or the local capitalization rule's
    /// (ADR-0091) — as one guarded, undoable edit through [`SpellingState::accept_system`].
    ///
    /// The refusals are *silent* here, and that is deliberate: this runs on the keystroke path,
    /// where a stale plan is a normal event (the pass is a revision behind) and a status message for
    /// it would be noise on almost every space. The reader-visible gestures — `⌥↩` and the popup's
    /// own clicks — go through the same guards and report there.
    pub(super) fn land_system_plan(&mut self, plan: SystemPlan, cx: &mut Context<Self>) -> bool {
        let editable = self.spelling_editable();
        let document_id = plan.document_id;
        let outcome = {
            let Some(document) = self.vault.documents.get_mut(&document_id) else {
                return false;
            };
            self.spelling
                .accept_system(Some(document_id), editable, &mut document.editor, plan)
        };
        match outcome {
            AcceptOutcome::Accepted {
                document_id,
                outcome,
                applied,
                ..
            } => {
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.mark_edited();
                }
                tracing::debug!(
                    target: "inkvault::spelling",
                    "system correction applied on the boundary"
                );
                self.platform_edit_applied(document_id, &outcome, cx);
                // Recorded *after* the pipeline, for the same reason the engine's accept hands the
                // record back: the pipeline runs `on_edit`, which drops an applied record whose
                // range the edit touched — and this edit is the one that created it.
                self.spelling.applied = Some(applied);
                // The engine plan for the same word, if one was on screen, is now a plan for a word
                // that no longer exists — and its own window guard would not fire until the reader
                // typed again. It goes now, so the popup cannot outlive the correction it named.
                self.spelling.shown = None;
                true
            }
            AcceptOutcome::Refused(refusal) => {
                tracing::trace!(
                    target: "inkvault::spelling",
                    ?refusal,
                    "system correction not applied"
                );
                true
            }
            AcceptOutcome::NoOp => false,
        }
    }

    /// The local sentence-capitalization rule (ADR-0091).
    ///
    /// The platform checkers flag misspellings and rank corrections; **capitalization is not a
    /// misspelling**, so no pass offers it and the boundary used to apply nothing for it — that is
    /// the reader's «автозамена с большой буквы». The rule itself lives in
    /// [`crate::models::spelling_state::capitalization_plan`] as a pure function; what the window
    /// adds is the facts only it can see: the gates (popup on, prose, active document), the
    /// document's non-prose ranges, and the shared landing machinery.
    fn apply_capitalization_plan(&mut self, outcome: &EditOutcome, cx: &mut Context<Self>) -> bool {
        if !self.spelling_popup_enabled()
            || self.app.settings.reading_mode
            || self.editor_is_historical_preview()
        {
            return false;
        }
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return false;
        };
        if self
            .document_language_for_path(&document.relative_path)
            .is_code()
        {
            return false;
        }
        let revision = document.editor.revision();
        let source = document.editor.source();
        let excluded = self.spelling_exclusions_for(document_id, revision);
        let Some(plan) =
            capitalization_plan(document_id, &source, outcome.new_range.start.0, &excluded)
        else {
            return false;
        };
        self.land_system_plan(plan, cx)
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
        let user_sent = self
            .spelling_worker
            .try_send(SpellingCommand::ReplaceUserDictionary(
                inkvault_core::spelling::UserDictionary::from_lines(
                    &crate::spelling::user_dictionary_lines(),
                ),
            ));
        // The vault's own words travel in the same message (iteration 112, item 10). `None` is a
        // real message: “nothing from this vault”, so words from the previous one cannot linger.
        let vault = self
            .app
            .settings
            .vault_spelling_dictionary
            .then(|| crate::spelling::vault_dictionary(&self.vault.root.native));
        let vault_sent = self
            .spelling_worker
            .try_send(SpellingCommand::ReplaceVaultDictionary(vault));
        user_sent && vault_sent
    }

    /// Claim `word` for the reader: put it in the user dictionary and make the editor answer again.
    ///
    /// The word is **not** pushed into the platform's own dictionary. macOS can be taught a word
    /// (`NSSpellChecker`'s `learnWord`) but it cannot be made to forget one, so a reader who later
    /// takes the word out of the list here would find the underline still gone and the removal
    /// apparently broken. Subtracting the claimed words from the platform's answer instead keeps
    /// "add" and "remove" symmetric, and it is the same gesture on every platform.
    ///
    /// The outcome is spoken aloud in the status bar in every branch, including the two that do
    /// nothing: a word the dictionary cannot hold (shorter than three characters, a mixed alphabet,
    /// digits — handbook §7.2) is not something the reader can be left to discover by watching an
    /// underline that never goes away.
    pub(super) fn add_word_to_dictionary(&mut self, word: &str, cx: &mut Context<Self>) {
        // With the vault dictionary on, a word is claimed for *this vault*; the user-wide list stays
        // the reader's own language (iteration 112, item 10).
        let add_result = if self.app.settings.vault_spelling_dictionary {
            crate::spelling::add_to_vault_dictionary(&self.vault.root.native, word)
        } else {
            crate::spelling::add_to_user_dictionary(word)
        };
        let message = match add_result {
            Ok(DictionaryAdd::Added) => {
                self.refresh_spelling_dictionary();
                tr_args("“{word}” added to the dictionary", &[("word", word)])
            }
            Ok(DictionaryAdd::AlreadyKnown) => {
                tr_args("“{word}” was already in the dictionary", &[("word", word)])
            }
            Ok(DictionaryAdd::NotAWord) => tr_args(
                "“{word}” is not a word the dictionary can hold",
                &[("word", word)],
            ),
            Err(error) => {
                tracing::warn!(%error, "could not save the spelling user dictionary");
                tr_args(
                    "Could not add “{word}”: {error}",
                    &[("word", word), ("error", &error.to_string())],
                )
            }
        };
        self.show_notice(message);
        cx.notify();
    }

    /// `Escape` (or the popup's close button) while a plan or a correction is on screen (handbook
    /// §5.2.3, ADR-0090, ADR-0093).
    ///
    /// `Escape` means *not that word*, in every state the subsystem can be in. Over a **plan** the
    /// words it named are suppressed and nothing else happens — nothing was applied, so there is
    /// nothing to take back. Over an **applied correction** the words are suppressed and the
    /// correction is taken back out. Over **nothing at all** — the reader mid-word in a short or
    /// custom word the pass has not flagged, with no hint showing — the word under the caret is
    /// dismissed all the same: the reader has said "this one is mine", and no recommendation is
    /// wanted for it, now that it is finished, or ever this session.
    pub(super) fn dismiss_spelling_proposal(&mut self, cx: &mut Context<Self>) -> bool {
        match popup_state::dismiss(&mut self.spelling) {
            Some(popup_state::Dismissal::Revert) => self.revert_spelling_proposal(cx),
            Some(popup_state::Dismissal::Suppressed) => true,
            None => self.dismiss_word_under_caret(),
        }
    }

    /// Whether `Escape` has something to say to the correction subsystem right now (ADR-0093).
    ///
    /// Three states, one key: a plan or a correction **on screen** — dismiss it, and take back out
    /// whatever was applied; an applied correction under the caret; or a word under the caret in a
    /// live, editable, not-composing document — the reader claiming a word nothing has flagged yet.
    ///
    /// This is the condition the editor carries the popup's key context under, and the gate the
    /// key-down `Escape` branch consults. The dispatch has to sit on the key-down path, next to
    /// `⌥↩`'s, because a keymap context scoped to a *visible* popup cannot see the nothing-shown
    /// state the word dismissal lives in — and the system plan, the popup the reader meets almost
    /// always, never sets `shown` at all: it is derived at render time from the pass's ranges. The
    /// first build of ADR-0093 scoped the context to `is_shown()` and so delivered neither.
    /// `dismiss_spelling_proposal` re-checks its own gates either way, so an armed-but-refused
    /// state costs one call and changes nothing.
    #[must_use]
    pub(super) fn spelling_keys_armed(&self) -> bool {
        // A surface above the editor owns the keyboard, so the correction subsystem has nothing to
        // say to `Escape` — not even "dismiss the word under the caret" (iteration 81, item 7,
        // second report; iteration 101, item 7). The context is what makes GPUI match the
        // `SpellingDismiss` *binding* before the key-down dispatch runs, so a caret parked in a word
        // — which it always is while the reader types a query, or sits on a note behind a lightbox —
        // armed the popup's Escape over the surface's own, and that surface could not be closed at
        // all.
        //
        // The palette was the first surface this was found on, and the lightbox the second, so the
        // answer is the shared predicate rather than another `mode ==` clause: every surface
        // `on_key_down` answers before the editor belongs in it.
        if self.overlay_owns_keyboard() {
            return false;
        }
        if self.active_plan().is_some() {
            return true;
        }
        if let Some(applied) = self.spelling.applied.as_ref()
            && self.vault.active_document == Some(applied.document_id)
        {
            return true;
        }
        if !self.spelling_popup_enabled() || !self.spelling_editable() {
            return false;
        }
        let Some(document) = self
            .vault
            .active_document
            .and_then(|document_id| self.vault.documents.get(&document_id))
        else {
            return false;
        };
        if self.ime_marked_range.is_some() || document.editor.is_composing() {
            return false;
        }
        let caret = document.editor.cursor_offset();
        let source = document.editor.source();
        popup_state::word_run_at(&source, caret.0).is_some()
    }

    /// `Escape` with nothing on screen: dismiss the word under the caret (ADR-0093).
    ///
    /// The word is the run the caret is at — behind it while it is being typed, past it when the
    /// caret sits mid-word, before the caret when the separator has just landed. Its **current**
    /// form is suppressed for the session at once, and the record of its start guards the word
    /// while it still grows: a plan derived later for the same word — same start, longer form —
    /// is dropped too, and when the word's boundary finally lands, the completed form joins the
    /// suppression set.
    fn dismiss_word_under_caret(&mut self) -> bool {
        if !self.spelling_popup_enabled() || self.editor_is_read_only() {
            return false;
        }
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return false;
        };
        if self
            .document_language_for_path(&document.relative_path)
            .is_code()
        {
            return false;
        }
        let caret = document.editor.cursor_offset();
        let source = document.editor.source();
        let Some(range) = popup_state::word_run_at(&source, caret.0) else {
            return false;
        };
        let word = source[range.start.0..range.end.0].to_lowercase();
        self.spelling.suppressed.insert((document_id, word));
        popup_state::dismiss_word_at(&mut self.spelling, document_id, range.start.0);
        true
    }

    /// Apply the shown correction as one undoable transaction (handbook §8.6, ADR-0090).
    ///
    /// Called when the reader presses `⌥↩` over an engine plan, or from the boundary apply where the
    /// system plan had nothing.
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
                applied,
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
                // Recorded *after* the pipeline, and that order is the whole reason `accept` hands
                // the record back instead of storing it: the pipeline runs `on_edit`, which drops an
                // applied record whose range the edit touched — and this edit is the one that
                // created it. Storing it inside `accept` would have the correction erase itself.
                self.spelling.applied = Some(applied);
                true
            }
            AcceptOutcome::Refused(refusal) => {
                self.report_spelling_refusal(refusal);
                true
            }
            AcceptOutcome::NoOp => false,
        }
    }

    /// Take the applied correction back out (ADR-0090).
    ///
    /// The mirror of [`Self::accept_spelling_proposal`], and the reason the applied record exists. A
    /// refusal is reported through the same table as an accept's, because they are the same refusals.
    pub(super) fn revert_spelling_proposal(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        let editable = self.spelling_editable();
        let outcome = {
            let Some(document) = self.vault.documents.get_mut(&document_id) else {
                return false;
            };
            self.spelling
                .revert(Some(document_id), editable, &mut document.editor)
        };
        match outcome {
            RevertOutcome::Reverted {
                document_id,
                outcome,
            } => {
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.mark_edited();
                }
                tracing::debug!(
                    target: "inkvault::spelling",
                    "spelling correction reverted"
                );
                self.platform_edit_applied(document_id, &outcome, cx);
                true
            }
            RevertOutcome::Refused(refusal) => {
                self.report_spelling_refusal(refusal);
                true
            }
            RevertOutcome::NoOp => false,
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
                self.show_notice(tr("The text changed before the correction was applied"));
            }
            AcceptRefusal::Internal(error) => {
                tracing::error!(
                    target: "inkvault::spelling",
                    %error,
                    "the correction transaction was refused"
                );
                self.show_notice(tr("The correction could not be applied"));
            }
        }
    }

    /// The rectangle of the word the plan is about, in window coordinates (handbook §11.2).
    ///
    /// The **word**, not the line: the plan names a correction for one word, and the reader asked
    /// for the popup to be centred on it. The painted block layouts already carry everything this
    /// needs — the block's run structure maps the source range into the layout's own byte space, and
    /// [`EditorTextLayout::range_row_rects`] turns that into per-row rectangles with the same
    /// wrap-boundary arithmetic the find bar's outlines are drawn from. A second layout pass here
    /// would be a second source of truth for the same geometry.
    ///
    /// For a word a soft wrap splits in two, the rectangle of the row the word **ends** on is the
    /// anchor: while the reader is typing, the caret — and the eye — is at the word's tail.
    #[must_use]
    pub(super) fn spelling_popup_anchor(
        &self,
        range: &Range<SourceOffset>,
    ) -> Option<Bounds<Pixels>> {
        let layouts = self.editor_block_layouts.borrow();
        let mut last = None;
        for layout in layouts.iter() {
            let Some(start) = source_byte_to_visible(layout.block(), range.start.0) else {
                continue;
            };
            let Some(end) = source_byte_to_visible(layout.block(), range.end.0) else {
                continue;
            };
            let local_start = start.saturating_sub(layout.visible_offset);
            let local_end = end.saturating_sub(layout.visible_offset);
            if local_end == 0 || local_end > layout.layout.len() {
                continue;
            }
            let rects = layout.layout.range_row_rects(local_start..local_end);
            if let Some(rect) = rects.last() {
                last = Some(*rect);
            }
        }
        last
    }

    /// The range of the applied correction, as a decoration range — or nothing (ADR-0090).
    ///
    /// Fail-closed, and that is the whole design: the record is kept as an offset pair, and an offset
    /// pair is only meaningful against the document it was measured in. Rather than track it through
    /// every edit — which is the "frame is usually one turn stale" trap the project already paid for
    /// once — the text under the range is read back and the mark is drawn only when it still spells
    /// exactly what the correction put there. A reader who edits above the correction therefore loses
    /// the underline instead of getting one drawn over the wrong words.
    ///
    /// What comes back is the record's **marks** — the changed words and nothing else — because the
    /// underline names what changed, and the window's unchanged words are part of the revert but
    /// never part of the mark.
    #[must_use]
    pub(super) fn applied_correction_ranges(&self) -> Arc<[Range<SourceOffset>]> {
        let Some(applied) = self.spelling.applied.as_ref() else {
            return Arc::from([]);
        };
        if self.vault.active_document != Some(applied.document_id) {
            return Arc::from([]);
        }
        let matches = self
            .vault
            .documents
            .get(&applied.document_id)
            .and_then(|document| {
                document
                    .editor
                    .slice(applied.range.start.0..applied.range.end.0)
            })
            .is_some_and(|text| text == applied.corrected);
        if matches {
            applied.marks.as_slice().into()
        } else {
            Arc::from([])
        }
    }

    /// The popup element, or an empty placeholder when there is nothing to show.
    pub(super) fn render_spelling_popup(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some((replacement, anchor)) = (match self.active_plan() {
            Some(ActivePlan::System(plan)) => self
                .spelling_popup_anchor(&plan.range)
                .map(|anchor| (plan.suggestion.clone(), anchor)),
            Some(ActivePlan::Engine(shown)) => {
                let proposal = &shown.proposal;
                let range = proposal
                    .changes
                    .first()
                    .map(|first| {
                        SourceOffset(first.range.start.0)
                            ..SourceOffset(
                                proposal
                                    .changes
                                    .last()
                                    .map(|last| last.range.end.0)
                                    .unwrap_or(first.range.end.0),
                            )
                    })
                    .unwrap_or_else(|| proposal.window.clone());
                let replacement = crate::models::spelling_state::replacement_label(proposal);
                self.spelling_popup_anchor(&range)
                    .map(|anchor| (replacement, anchor))
            }
            None => None,
        }) else {
            return div().id("spelling-popup-idle");
        };
        let inputs = PopupInputs {
            replacement: &replacement,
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
        };
        // The one line the popup draws has no room for a keystroke hint, and the handbook's
        // accessibility label (§11.5) has no element role to attach to. A tooltip is
        // the surface that is actually available: it says the same sentence, it costs no height, and
        // it is the only place the reader can find out that ⌥↩ applies the plan now rather than
        // waiting for the boundary.
        let label: SharedString = inputs.accessibility_label().into();
        spelling_popup::render_popup(
            inputs,
            // A click on the correction itself: apply the plan now, without waiting for the
            // boundary — the old checkmark's meaning, back where it belongs.
            cx.listener(|this, _, _, cx| {
                if this.apply_active_plan(cx) {
                    cx.notify();
                }
            }),
            // The close button: not that word. Suppress it, and take back out whatever the plan
            // already changed.
            cx.listener(|this, _, _, cx| {
                if this.dismiss_spelling_proposal(cx) {
                    cx.notify();
                }
            }),
        )
        .tooltip(move |_, app| {
            app.new(|_| ControlTooltip {
                text: label.clone(),
            })
            .into()
        })
    }

    /// `⌥↩` (ADR-0090, second revision): apply the plan that is on screen now.
    ///
    /// The chord never inserts a line break (iteration 73, item 2). What it means is "yes, that is
    /// the word I meant" — the same thing the boundary keystroke means, available before the reader
    /// has to type it.
    pub(super) fn on_spelling_accept(
        &mut self,
        _: &SpellingAccept,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.apply_active_plan(cx) {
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
        if self.dismiss_spelling_proposal(cx) {
            cx.stop_propagation();
            cx.notify();
        }
    }
}

/// The plan the popup is currently drawing (ADR-0090, second revision).
#[derive(Clone, Debug)]
enum ActivePlan {
    /// The system spell checker's top correction for the flagged word under the caret.
    System(SystemPlan),
    /// The bundled engine's proposal, shown where the system pass has no answer.
    Engine(crate::models::ShownProposal),
}

/// The visible-text byte a source byte is painted at inside `block`, when it is prose (ADR-0090).
///
/// The inverse of the core's `visible_byte_to_source`, and deliberately the mirror of it: walk the
/// block's runs accumulating the visible length, and a byte inside a `Text` run is
/// `run visible start + (source byte - run source start)`. Bytes inside hidden runs (Markdown
/// markers) and replacement labels have no glyph of their own and answer `None` — a plan is only
/// ever about a prose word, so there is nothing to anchor for them.
#[must_use]
fn source_byte_to_visible(block: &VisualBlock, source_byte: usize) -> Option<usize> {
    let mut visual = 0usize;
    for run in &block.runs {
        match run {
            inkvault_core::display_map::VisualRun::Text { source, text, .. } => {
                if source_byte < source.start.0 {
                    return None;
                }
                if source_byte <= source.end.0 {
                    return Some(visual + (source_byte - source.start.0).min(text.len()));
                }
                visual += text.len();
            }
            inkvault_core::display_map::VisualRun::Hidden { source }
            | inkvault_core::display_map::VisualRun::HiddenHighlight { source } => {
                if source_byte < source.start.0 {
                    return None;
                }
                if source_byte <= source.end.0 {
                    return None;
                }
            }
            inkvault_core::display_map::VisualRun::Replacement { source, label } => {
                if source_byte < source.start.0 {
                    return None;
                }
                if source_byte <= source.end.0 {
                    return Some(visual);
                }
                visual += label.len();
            }
            inkvault_core::display_map::VisualRun::Image { source, label, .. } => {
                if source_byte < source.start.0 {
                    return None;
                }
                if source_byte <= source.end.0 {
                    return Some(visual);
                }
                visual += label.len();
            }
        }
    }
    None
}

/// Whether a run of inserted text closes the word immediately before it.
///
/// A word is closed by a separator: one character that is not a letter or a digit (Tab's four-byte
/// indent included), or anything at all that **begins** with a line break.
///
/// The second arm is what makes Enter work inside a list. `insert_markdown_newline` writes the
/// newline *and the next item's marker* as one edit, so the insert is `"\n- "` rather than `"\n"`,
/// and the one-character rule read that as ordinary text and applied no plan at all -- so the last
/// word of a bullet was never capitalised or corrected, while the same word at the end of a plain
/// line was (iteration 80, item 3). What closes the word is the line break at the front; what
/// follows it is the next line's business.
pub(super) fn inserted_text_closes_a_word(inserted: &str) -> bool {
    // Tab's indent unit: four bytes, all of them separators.
    if inserted == "    " {
        return true;
    }
    let mut characters = inserted.chars();
    match (characters.next(), characters.next()) {
        (Some('\n' | '\r'), _) => true,
        (Some(single), None) => !single.is_alphanumeric(),
        _ => false,
    }
}
