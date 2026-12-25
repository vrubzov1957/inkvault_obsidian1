//! The `find` slice of `impl WorkspaceWindow`, moved out of `window.rs` in iteration 71
//! (plan phase 3, item 4).
//!
//! Moved verbatim. Inherent methods resolve by type, not by module path, so a method left in
//! `mod.rs` is still callable from here; only what the parent calls back carries `pub(super)`.

use super::*;
use crate::i18n::{tr, tr_args};

impl WorkspaceWindow {
    /// Put a message on the find readout for [`FIND_EVENT_TTL`].
    ///
    /// Find-local messages deliberately do not go through [`Self::show_notice`]: that one is
    /// window-wide and pops a toast over the note, which for a search message covers the text the
    /// match is in. The status bar has a slot for exactly this (iteration 93, item 11), and it
    /// reverts to the counter on its own.
    fn show_find_event(&mut self, message: impl Into<String>, is_error: bool) {
        // A second message arriving while the slot already shows one replaces the text in place.
        self.find.event = Some(crate::models::FindEvent {
            message: message.into(),
            is_error,
            expires_at: Instant::now() + FIND_EVENT_TTL,
        });
    }

    pub(super) fn open_find_in_file(&mut self, cx: &mut Context<Self>) {
        self.find.open = true;
        self.find.input_focused = true;
        self.find.field = FindField::Query;
        self.search.input_focused = false;
        self.release_filter_fields();
        self.context_menu = None;
        self.reset_caret_blink();
        cx.notify();
    }

    /// `Cmd+Alt+F`: open the bar with the replace row expanded.
    fn open_find_replace(&mut self, cx: &mut Context<Self>) {
        self.find.open = true;
        self.find.replace_visible = true;
        self.find.input_focused = true;
        self.find.field = FindField::Replace;
        self.search.input_focused = false;
        self.release_filter_fields();
        self.context_menu = None;
        self.reset_caret_blink();
        cx.notify();
    }

    fn toggle_find_replace_row(&mut self, cx: &mut Context<Self>) {
        self.find.replace_visible = !self.find.replace_visible;
        if !self.find.replace_visible {
            self.find.field = FindField::Query;
        }
        cx.notify();
    }

    pub(super) fn close_find_in_file(&mut self, cx: &mut Context<Self>) {
        if !self.find.open {
            return;
        }
        self.find.open = false;
        self.find.input_focused = false;
        self.find.field = FindField::Query;
        self.find.last_request = None;
        self.find.error = None;
        self.find.navigation_caret = None;
        cx.notify();
    }

    /// A query edit invalidates the match set. A replacement edit does not: the replacement text
    /// never takes part in matching, so retyping it must not restart the search.
    ///
    /// The edit *anchors* the active match on the caret and does **not** reveal it. Anchoring is
    /// what makes the counter and the highlight name the match the writer is standing next to;
    /// revealing is a separate, explicit act, so typing a query never moves the note out from under
    /// the caret that is editing it.
    fn find_query_mutated(&mut self) {
        self.find.active_index = 0;
        self.find.last_request = None;
        self.find.error = None;
        self.find.anchor_on_result = true;
        self.find.revealed = false;
        self.find.navigation_caret = None;
    }

    pub(super) fn handle_find_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        let mut query_changed = false;
        match key {
            "escape" => {
                self.close_find_in_file(cx);
                return;
            }
            "enter" => {
                // Enter acts on the field it was pressed in: the query field steps to the next
                // match, the replace field replaces the active match. That is the convention every
                // replace-capable editor uses and it keeps the common case to one keystroke.
                if self.find.field == FindField::Replace && self.find.replace_visible {
                    self.replace_active_find_match(cx);
                } else {
                    self.navigate_find_match(!modifiers.shift, cx);
                }
                return;
            }
            "tab" if self.find.replace_visible => {
                self.find.field = self.find.field.toggled();
            }
            "backspace" => {
                self.find.backspace_focused();
                query_changed = self.find.field == FindField::Query;
            }
            "delete" => {
                self.find.delete_focused();
                query_changed = self.find.field == FindField::Query;
            }
            // A plain arrow collapses a selection onto the edge it moves towards; `Shift` keeps the
            // anchor and moves the caret, which is the selection gesture every text field has.
            "left" => self.find.move_caret_by(false, modifiers.shift),
            "right" => self.find.move_caret_by(true, modifiers.shift),
            "home" => self.find.caret_to_edge(false, modifiers.shift),
            "end" => self.find.caret_to_edge(true, modifiers.shift),
            _ => {
                if modifiers.platform || modifiers.control || modifiers.alt {
                    // Every other chord belongs to an action binding -- paste, select-all, the
                    // replace commands -- not to text entry in this field.
                    return;
                }
                if let Some(text) = event.keystroke.key_char.as_deref() {
                    self.find.insert_into_focused(text);
                    query_changed = self.find.field == FindField::Query;
                } else {
                    return;
                }
            }
        }
        if query_changed {
            self.find_query_mutated();
        }
        cx.notify();
    }

    /// Replace the active match with the replacement text, as one undoable step.
    ///
    /// The template is expanded per match in regex mode -- `$1`, `${name}`, `$$` -- and inserted
    /// literally otherwise.
    ///
    /// It deliberately neither re-anchors nor reveals. The writer is looking at the match they are
    /// replacing; scrolling to it would be moving the note under the text they just changed, and
    /// re-anchoring would make the *next* match active, so a second press would replace a match they
    /// never saw. Stepping is the arrow controls' job. What the strip reports instead is the one
    /// thing the writer cannot see for themselves: the matched text is gone, so "5 characters became
    /// 3" is the only remaining evidence of what was there.
    fn replace_active_find_match(&mut self, cx: &mut Context<Self>) {
        // The live set: a range from a superseded revision points at text that has since moved, and
        // replacing there would overwrite the writer's edit with the replacement text.
        let Some(range) = self
            .live_find_matches()
            .get(self.find.active_index)
            .cloned()
        else {
            self.show_find_event(tr("Nothing to replace"), false);
            cx.notify();
            return;
        };
        self.find.pending_reveal = None;
        self.find.anchor_on_result = false;
        self.find.reveal_on_result = false;
        if let Some(summary) = self.apply_find_replacement(&[range], cx) {
            self.show_find_event(summary, false);
            cx.notify();
        }
    }

    /// Replace the active match and step to the neighbouring one.
    ///
    /// The stepper does not wrap, so at either edge the replacement still happens and the bar says
    /// the stepper cannot go further instead of jumping to the other end of the note. That is why
    /// the edge case clears both result intents: re-anchoring on the caret the insertion left behind
    /// would resolve to "no match at or after" and fall back to the first match, which is the wrap
    /// this path exists to avoid.
    fn replace_active_find_match_and_navigate(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(range) = self
            .live_find_matches()
            .get(self.find.active_index)
            .cloned()
        else {
            self.show_find_event(tr("Nothing to replace"), false);
            cx.notify();
            return;
        };
        let len = self.live_find_matches().len();
        let at_edge = if forward {
            self.find.active_index + 1 >= len
        } else {
            self.find.active_index == 0
        };
        self.find.pending_reveal = None;
        self.find.anchor_on_result = false;
        self.find.reveal_on_result = false;
        if at_edge {
            if let Some(summary) = self.apply_find_replacement(&[range], cx) {
                self.show_find_event(
                    format!(
                        "{summary} · {}",
                        if forward {
                            tr("no more matches below")
                        } else {
                            tr("no more matches above")
                        }
                    ),
                    false,
                );
                cx.notify();
            }
            return;
        }
        // The anchor is an offset, not an index: the edit moved every later match, so an index
        // chosen before it would name a different match afterwards.
        self.find.pending_reveal = Some(if forward {
            self.caret_offset_after_edit()
                .map(FindRevealAnchor::FirstAtOrAfter)
                .unwrap_or(FindRevealAnchor::FirstAtOrAfter(range.end))
        } else {
            FindRevealAnchor::LastBefore(range.start)
        });
        self.find.reveal_on_result = true;
        if let Some(summary) = self.apply_find_replacement(&[range], cx) {
            self.show_find_event(summary, false);
            cx.notify();
        }
    }

    /// Replace every match in the current match set, as one undoable step.
    ///
    /// "Current" is the *live* set: replace-all applies one transaction built from the ranges, and a
    /// range from a superseded revision would rewrite whatever text has since moved into those
    /// bytes. An edit that invalidated the set therefore makes replace-all say there is nothing to
    /// replace rather than replace the wrong occurrences.
    fn replace_all_find_matches(&mut self, cx: &mut Context<Self>) {
        let ranges = self.live_find_matches().to_vec();
        if ranges.is_empty() {
            self.show_find_event(tr("Nothing to replace"), false);
            cx.notify();
            return;
        }
        // Every match is replaced at once, so there is no "next" to reveal; leaving the intents
        // clear lets the re-dispatched result refresh the counter in place.
        self.find.pending_reveal = None;
        self.find.anchor_on_result = false;
        self.find.reveal_on_result = false;
        if let Some(summary) = self.apply_find_replacement(&ranges, cx) {
            self.show_find_event(summary, false);
            cx.notify();
        }
    }

    /// The edits that applying the replacement template to `ranges` would produce.
    ///
    /// The template is read together with the *result* query and options -- the ones the ranges were
    /// computed from -- so a `$1` names the capture that produced the highlighted text rather than a
    /// capture of whatever the query has since been edited into.
    fn find_replacement_edits(
        &self,
        ranges: &[Range<SourceOffset>],
    ) -> Result<Vec<SourceTextEdit>, String> {
        let Some(document_id) = self.find.document else {
            return Err("no find target".to_owned());
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return Err("find target document is no longer loaded".to_owned());
        };
        let source = document.editor.source();
        replacement_edits(
            &source,
            &self.find.result_query,
            self.find.result_options,
            &self.find.replace_query,
            ranges,
        )
    }

    /// Apply the replacement template to `ranges` as one transaction on the active document,
    /// returning the strip's summary of what was written, or `None` if nothing was.
    ///
    /// The match set is validated against the live revision first. `find.ranges` are byte offsets
    /// into one revision of one document, so applying them to a different revision -- or a different
    /// document -- would edit text the ranges no longer describe. One transaction rather than one
    /// edit per match means a single Undo restores every replacement.
    ///
    /// The reveal intent is *not* set here: "replace", "replace and find next" and "replace and find
    /// previous" want three different things, and a shared default would silently give two of them
    /// the third's behaviour. Nor is the summary shown here: the three callers word it differently
    /// -- two of them append which edge the stepper ran into -- so this returns it instead.
    ///
    /// Every message this raises is find-local and goes on the bar's own strip, never to the
    /// window-wide notice: a toast over the note being searched is the wrong surface for a statement
    /// about the search, and a failed replacement is a statement about the search.
    fn apply_find_replacement(
        &mut self,
        ranges: &[Range<SourceOffset>],
        cx: &mut Context<Self>,
    ) -> Option<String> {
        // The one choke point for every replace in the find bar: Replace, Replace All and both
        // per-hit buttons all come through here, so a single guard covers all four call sites.
        if self.editor_is_read_only() {
            self.show_read_only_edit_notice();
            cx.notify();
            return None;
        }
        let document_id = self.vault.active_document?;
        let revision = self
            .vault
            .documents
            .get(&document_id)
            .map(|document| document.editor.revision())?;
        // The same predicate the counter and the stepper ask. It is deliberately the whole of it --
        // document, revision, query and options -- rather than the document/revision pair alone: a
        // query typed after the result arrived has already invalidated the offsets, and replacing
        // against them would rewrite the wrong text.
        if !self.find_match_set_is_live_for(document_id, revision) {
            self.show_find_event(tr("Find results are stale; nothing replaced"), true);
            cx.notify();
            return None;
        }
        let edits = match self.find_replacement_edits(ranges) {
            Ok(edits) => edits,
            Err(error) => {
                self.show_find_event(
                    tr_args("Replace failed: {error}", &[("error", &error)]),
                    true,
                );
                cx.notify();
                return None;
            }
        };
        // The summary is built from the *pre-edit* source: the matched text is what the writer is
        // about to lose, and it cannot be read back afterwards.
        let summary = self
            .find
            .document
            .and_then(|document_id| self.vault.documents.get(&document_id))
            .map(|document| replacement_summary(&document.editor.source(), &edits));
        let applied = self.vault.documents.get_mut(&document_id).map(|document| {
            let result = document
                .editor
                .apply_batch_as_transaction(revision, &edits)
                .map_err(|error| error.to_string());
            if matches!(result, Ok(Some(_))) {
                document.mark_edited();
            }
            result
        });
        match applied {
            Some(Ok(Some(outcome))) => {
                // A *single* replacement remembers where it wrote, so the next Undo can return the
                // reader to the text it restored instead of to the caret `undo` happens to put back.
                // A replace-all records nothing (there is no one site to return to) and clears any
                // anchor a previous single replace left behind.
                self.pending_replace_undo_reveal = match ranges {
                    [range] => Some(ReplaceUndoReveal {
                        document_id,
                        revision: outcome.revision,
                        offset: range.start,
                    }),
                    _ => None,
                };
                self.platform_edit_applied(document_id, &outcome, cx);
                // A find replacement is not typing: the bar owns the viewport. For Replace
                // nothing moves at all, and Replace-and-Next reveals the next match from the
                // worker's result. The caret reveal `platform_edit_applied` just queued would
                // otherwise run once the find tween lands and pull the viewport back to the
                // replaced row (iteration 129, item 3).
                self.cancel_pending_caret_reveal();
                cx.notify();
                summary
            }
            Some(Ok(None)) => {
                self.show_find_event(tr("Nothing to replace"), false);
                cx.notify();
                None
            }
            Some(Err(error)) => {
                self.show_find_event(
                    tr_args("Replace failed: {error}", &[("error", &error)]),
                    true,
                );
                cx.notify();
                None
            }
            None => {
                self.show_find_event(tr("Find target document is no longer loaded"), true);
                cx.notify();
                None
            }
        }
    }

    /// Whether a keystroke or a paste in this bar belongs to the find fields rather than the note.
    ///
    /// The bar must be open and its field focused **and** no surface above it may own the keyboard.
    /// The palette is the one that matters in practice: it is a modal overlay and it is the topmost
    /// surface whenever it is open, so a find bar left focused behind it used to take the typing, the
    /// arrows and `Enter` while the reader was looking at the palette (iteration 101, item 2).
    #[must_use]
    pub(super) fn find_accepts_platform_input(&self) -> bool {
        self.find.open && self.find.input_focused && self.search.mode != SearchMode::Spotlight
    }

    /// Whether the find bar's match set is still a statement about the note on screen.
    ///
    /// `find.ranges` is a snapshot: it is a list of **source byte offsets**, and an offset only means
    /// anything inside the revision it was measured in. `apply_find_result` guarantees the snapshot
    /// was honest when it landed; nothing guarantees it afterwards, and the document's revision
    /// advances on every keystroke, every paste and every plugin edit.
    ///
    /// A superseded set is not a *smaller* set or a *stale* set — it is a set of positions in a text
    /// that no longer exists. Walking it scrolls to bytes that hold something else, and painting it
    /// outlines nothing at all. So every consumer of the set asks this one question first, and the
    /// answer decides whether the bar may name a count, move to a match or replace one. The
    /// highlight has always been gated this way; the counter and the stepper had not been, which is
    /// how the bar came to announce matches it could not show.
    #[must_use]
    pub(super) fn find_match_set_is_live_for(
        &self,
        document_id: DocumentId,
        revision: Revision,
    ) -> bool {
        self.find.open
            && self.find.document == Some(document_id)
            && self.find.revision == Some(revision)
            && self.find.result_query == self.find.query
            && self.find.result_options == self.find.options
    }

    /// Move the match set across one edit, so the outline does not disappear for the frames between
    /// the keystroke and the worker's answer (iteration 117, item 2).
    ///
    /// The rule is the spell-check cache's rule: a range wholly before or after the edit keeps its
    /// match and shifts by the length change; a range the edit intersects is dropped, because the
    /// text it named no longer exists. `find.revision` advances with the document, which is exactly
    /// what keeps [`Self::find_match_set_is_live_for`] true until the authoritative pass lands.
    pub(super) fn rebase_find_cache_after_edit(
        &mut self,
        document_id: DocumentId,
        outcome: &EditOutcome,
    ) {
        let previous_revision = Revision(outcome.revision.0.saturating_sub(1));
        if !self.find_matches_belong_to(document_id, previous_revision) {
            return;
        }
        let inserted = self
            .vault
            .documents
            .get(&document_id)
            .and_then(|document| {
                document
                    .editor
                    .slice(outcome.new_range.start.0..outcome.new_range.end.0)
            })
            .unwrap_or_default();
        let rebased =
            rebase_source_ranges_after_edit(&self.find.ranges, outcome, &inserted).to_vec();
        self.adopt_rebased_find_ranges(rebased, outcome.revision);
    }

    /// Move the match set across an undo or redo, whose span is a text difference rather than one
    /// `EditOutcome` (iteration 117, item 1).
    pub(super) fn rebase_find_cache_across_history(
        &mut self,
        document_id: DocumentId,
        previous_revision: Revision,
        new_revision: Revision,
        old_source: &str,
        new_source: &str,
    ) {
        if !self.find_matches_belong_to(document_id, previous_revision) {
            return;
        }
        let rebased =
            super::spellcheck::rebase_ranges_by_text(old_source, new_source, &self.find.ranges);
        self.adopt_rebased_find_ranges(rebased, new_revision);
    }

    fn find_matches_belong_to(&self, document_id: DocumentId, revision: Revision) -> bool {
        self.find.open
            && self.find.document == Some(document_id)
            && self.find.revision == Some(revision)
            && self.find.result_query == self.find.query
            && self.find.result_options == self.find.options
    }

    fn adopt_rebased_find_ranges(&mut self, ranges: Vec<Range<SourceOffset>>, revision: Revision) {
        let active = self.find.ranges.get(self.find.active_index).cloned();
        self.find.active_index = rebased_active_find_index(active, &ranges);
        self.find.ranges = ranges.into();
        self.find.revision = Some(revision);
    }

    /// [`Self::find_match_set_is_live_for`] against the live document and revision.
    #[must_use]
    fn find_match_set_is_live(&self) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return false;
        };
        self.find_match_set_is_live_for(document_id, document.editor.revision())
    }

    /// The find bar's match set, but only while it is still a statement about the note on screen.
    ///
    /// An empty slice rather than `None`: every caller already has to handle "the query found
    /// nothing", and a superseded set and an empty one call for exactly the same behaviour —
    /// nothing is named, nothing is walked, nothing is replaced. Returning `None` would make the two
    /// states distinguishable and invite a caller to treat one of them as data.
    #[must_use]
    fn live_find_matches(&self) -> &[Range<SourceOffset>] {
        if self.find_match_set_is_live() {
            &self.find.ranges
        } else {
            &[]
        }
    }

    /// Paste into whichever find field has focus.
    ///
    /// A find field is one line: a pasted line ending would be invisible and would silently break
    /// the query, so runs of line endings collapse to a single space -- the same rule the sidebar
    /// search field uses.
    pub(super) fn paste_find_clipboard(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return false;
        };
        let text = text.replace("\r\n", " ").replace(['\r', '\n'], " ");
        if text.is_empty() {
            return false;
        }
        self.insert_find_text(&text)
    }

    /// Copy the focused find field's selection, if any.
    pub(super) fn copy_find_selection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(text) = self.find.focused_selection_text() else {
            return false;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        true
    }

    /// Cut the focused find field's selection, if any.
    pub(super) fn cut_find_selection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(text) = self.find.focused_selection_text() else {
            return false;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        let range = self.find.focused_selection();
        self.find.replace_in_focused(range, "");
        if self.find.field == FindField::Query {
            self.find_query_mutated();
        }
        true
    }

    /// `Cmd+A` inside the find bar selects the focused field's text, never the note's.
    pub(super) fn select_all_find(&mut self) -> bool {
        if self.find.focused_text().is_empty() {
            return false;
        }
        self.find.select_all_focused();
        true
    }

    /// Insert `text` at the focused find field's caret.
    fn insert_find_text(&mut self, text: &str) -> bool {
        self.find.insert_into_focused(text);
        if self.find.field == FindField::Query {
            self.find_query_mutated();
        }
        true
    }

    /// Platform text replacement (typing, paste, IME) into the focused find field.
    ///
    /// `range_utf16` is a UTF-16 range into the focused field when the platform supplies one, and
    /// `None` when the insertion point is the caret. Both paths clamp onto `char` boundaries, so a
    /// stale range cannot split a code point.
    pub(super) fn replace_find_text(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
    ) -> bool {
        let range = match range_utf16 {
            Some(range) => {
                let text = self.find.focused_text();
                let start = utf8_offset_for_utf16_in_str(text, range.start, false);
                let end = utf8_offset_for_utf16_in_str(text, range.end, true);
                start.min(end)..start.max(end)
            }
            None => {
                let caret = self.find.focused_caret();
                caret..caret
            }
        };
        self.find.replace_in_focused(range, new_text);
        if self.find.field == FindField::Query {
            self.find_query_mutated();
        }
        true
    }

    fn set_find_options(&mut self, options: FindOptions, cx: &mut Context<Self>) {
        if self.find.options == options {
            return;
        }
        self.find.options = options;
        self.find.active_index = 0;
        self.find.last_request = None;
        self.find.error = None;
        // An option change rebuilds the match set the same way a query edit does, so it anchors the
        // active match and leaves the viewport alone for the same reason.
        self.find.anchor_on_result = true;
        self.find.revealed = false;
        self.find.navigation_caret = None;
        cx.notify();
    }

    pub(super) fn maybe_dispatch_find(&mut self) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return self.clear_find_results();
        };
        if !self.find.open || self.find.query.is_empty() {
            return self.clear_find_results();
        }
        let Some(document) = self.vault.documents.get(&document_id) else {
            return self.clear_find_results();
        };
        let revision = document.editor.revision();
        let query = self.find.query.clone();
        let options = self.find.options;
        let signature = (document_id, revision, query.clone(), options);
        if self.find.last_request.as_ref() == Some(&signature) {
            return false;
        }

        self.find.generation = self.find.generation.wrapping_add(1).max(1);
        let request = FindRequest {
            generation: self.find.generation,
            document_id,
            revision,
            query,
            options,
            source: Arc::<str>::from(document.editor.source()),
        };
        if self.find_worker.requests.try_send(request).is_ok() {
            self.find.last_request = Some(signature);
            true
        } else {
            false
        }
    }

    pub(super) fn apply_find_result(&mut self, result: FindResult) -> bool {
        if result.generation != self.find.generation
            || !self.find.open
            || self.find.query != result.query
            || self.find.options != result.options
            || self.vault.active_document != Some(result.document_id)
        {
            return false;
        }
        let Some(document) = self.vault.documents.get(&result.document_id) else {
            return false;
        };
        if document.editor.revision() != result.revision {
            return false;
        }

        let cursor = document.editor.cursor_offset().0;
        self.find.document = Some(result.document_id);
        self.find.revision = Some(result.revision);
        self.find.result_query = result.query;
        self.find.result_options = result.options;
        self.find.error = result.error;
        self.find.ranges = result.ranges;
        // An invalid pattern is announced once per distinct message, never on every keystroke that
        // keeps it invalid. The bar itself must not grow to hold the error -- a long parser message
        // was widening the whole surface -- so the message goes to a transient notice and the regex
        // toggle carries the state.
        let error_changed = self.find.error != self.find.reported_error;
        let reported_error = self.find.error.clone();
        self.find.reported_error = reported_error.clone();
        if error_changed && let Some(error) = reported_error {
            self.show_find_event(
                tr_args("Regex: {error}", &[("error", &single_line_snippet(&error))]),
                true,
            );
        }
        // Both intents are consumed exactly once. A result that arrived because the *document*
        // changed under an open bar carries neither, so it refreshes the match set in place: it must
        // not re-anchor the active index and it must not scroll, or typing in the note while the bar
        // is open yanks the viewport to the active hit on every keystroke.
        let anchor = std::mem::take(&mut self.find.anchor_on_result);
        let reveal = std::mem::take(&mut self.find.reveal_on_result);
        let pending = self.find.pending_reveal.take();
        if self.find.ranges.is_empty() {
            self.find.active_index = 0;
            self.find.revealed = false;
            return true;
        }
        if let Some(pending) = pending {
            self.find.active_index = self.resolve_find_reveal_anchor(pending);
        } else if anchor {
            self.find.active_index = self
                .find
                .ranges
                .iter()
                .position(|range| range.start.0 >= cursor)
                .unwrap_or(0);
            // The caret this result was anchored on becomes the baseline for "has the reader moved
            // the caret since?" (iteration 115, second correction). Without it, the first
            // navigation after a query edit could not see a caret placed afterwards — pressing
            // `↑` with the caret at the end of the note stepped from the anchored index and landed
            // on the topmost hit instead of the last one.
            self.find.navigation_caret = Some(SourceOffset(cursor));
        }
        // The old index may point past a match set that just shrank; clamp instead of trusting.
        self.find.active_index = self.find.active_index.min(self.find.ranges.len() - 1);
        if reveal {
            self.find.revealed = true;
            self.scroll_to_active_find_match();
        }
        true
    }

    /// Resolve a [`FindRevealAnchor`] against the match set that just arrived.
    ///
    /// Neither arm wraps. An anchor is only ever produced by a stepper, and a stepper that wrapped
    /// would hide the end of the document; the wrapping control (`Find`) sets the index directly and
    /// never needs one. The fallbacks therefore stay at the edge the stepper ran into rather than
    /// jumping to the other end of the note.
    fn resolve_find_reveal_anchor(&self, anchor: FindRevealAnchor) -> usize {
        let last = self.find.ranges.len().saturating_sub(1);
        match anchor {
            FindRevealAnchor::FirstAtOrAfter(offset) => self
                .find
                .ranges
                .iter()
                .position(|range| range.start.0 >= offset.0)
                .unwrap_or(last),
            FindRevealAnchor::LastBefore(offset) => self
                .find
                .ranges
                .iter()
                .rposition(|range| range.start.0 < offset.0)
                .unwrap_or(0),
        }
    }

    fn clear_find_results(&mut self) -> bool {
        let changed = self.find.document.take().is_some()
            || self.find.revision.take().is_some()
            || !self.find.result_query.is_empty()
            || !self.find.ranges.is_empty()
            || self.find.error.take().is_some()
            || self.find.last_request.take().is_some();
        self.find.result_query.clear();
        self.find.ranges = Arc::from([]);
        self.find.active_index = 0;
        self.find.revealed = false;
        self.find.pending_reveal = None;
        self.find.navigation_caret = None;
        if changed {
            // A tween the bar started is a suggestion about where the viewport should be, and the
            // suggestion is the *hit* it was travelling to. Once the bar no longer names a match
            // there is no hit to travel to, so a tween still running would keep moving the note
            // under a reader who has just watched the counter say "No matches" — the reported
            // "nothing is found, yet the editor still slides". Cancelling only on a real change
            // keeps the ordinary empty-query pump from touching a page turn.
            self.cancel_editor_scroll_tween();
        }
        changed
    }

    /// The caret offset a find navigation anchors on, when the active document has one.
    fn find_navigation_caret(&self) -> Option<SourceOffset> {
        let document_id = self.vault.active_document?;
        self.vault
            .documents
            .get(&document_id)
            .map(|document| document.editor.cursor_offset())
    }

    /// Step the active match one position and show it.
    ///
    /// The stepper **does not wrap**. A stepper that wrapped would replace the match the writer is
    /// looking at with one from the other end of the note and give no sign that the search had gone
    /// round; the writer would read it as the search having failed. So it stops at the edge and says
    /// so, naming the control that *does* wrap.
    ///
    /// The anchor is the caret whenever the caret has moved since the previous navigation
    /// (iteration 115, item 1b). That is Sublime Text 4's ordering: put the caret between two hits,
    /// press `↓`, and the next hit below it is selected rather than the one after whatever the bar
    /// happened to name. While the caret has not moved, the stepper keeps its plain "one match from
    /// the active one" meaning, so pressing `↓` repeatedly still walks the set one hit at a time —
    /// the active match itself does not move the caret.
    ///
    /// The first press after a query edit shows the match the counter already names rather than
    /// stepping past it: a query edit picks an active match without moving the viewport, so the
    /// counter can name a match the writer has never seen, and a stepper that skipped it would make
    /// the counter and the stepper disagree. A query edit clears `navigation_caret`, so the first
    /// press is the ordinary "reveal the active hit" press; only a caret moved *after* a navigation
    /// re-anchors.
    fn navigate_find_match(&mut self, forward: bool, cx: &mut Context<Self>) {
        // The live set, not the stored one: a stepper that walked a superseded match set would move
        // the note to positions the note no longer has, which is exactly "paging to empty places".
        let caret = self.find_navigation_caret();
        let step = {
            let matches = self.live_find_matches();
            find_stepper_step(
                matches,
                self.find.active_index,
                self.find.revealed,
                forward,
                caret,
                self.find.navigation_caret,
            )
        };
        let Some(step) = step else {
            return;
        };
        // Every path that changes which match is active has to repaint: the active-match highlight
        // and the counter both read `active_index`, and the scroll is only *requested* here (the
        // render pass consumes it).
        cx.notify();
        match step {
            FindStepper::Move { index } => {
                self.find.active_index = index;
                self.find.navigation_caret = caret.or(self.find.navigation_caret);
                self.find.revealed = true;
                self.scroll_to_active_find_match();
            }
            FindStepper::Reveal => {
                self.find.navigation_caret = caret.or(self.find.navigation_caret);
                self.find.revealed = true;
                self.scroll_to_active_find_match();
            }
            FindStepper::Edge => {
                self.show_find_event(
                    if forward {
                        tr("No more matches below")
                    } else {
                        tr("No more matches above")
                    },
                    false,
                );
            }
        }
    }

    /// The `Find` control: anchor on the caret, then walk the set one match at a time and wrap.
    ///
    /// It is **match-index navigation**, deliberately (iteration 115, correction pass). The
    /// previous rule started from source lines, which cannot distinguish several hits inside one
    /// soft-wrapped paragraph: once that paragraph was the top line, "the first hit on a line below
    /// the top" skipped every hit in it, and when it held the only hits the control kept selecting
    /// the first one. The reader saw Find jump far away, and Next jerk the screen and stay on the
    /// same hit.
    ///
    /// The caret is the anchor on the first press after a query/option edit, and again whenever the
    /// reader has moved it since the last navigation: forward takes the first hit at/after it, and
    /// past the last hit the control wraps to the first. After that every press advances one index
    /// and wraps at the end, saying so on the find strip. Both branches change the index or report
    /// the wrap, so no press can leave the control where it was.
    ///
    /// The steppers keep their own meaning (one match each, no wrapping).
    fn reveal_find_match(&mut self, cx: &mut Context<Self>) {
        let caret = self.find_navigation_caret();
        let step = {
            let matches = self.live_find_matches();
            find_control_step(
                matches,
                self.find.active_index,
                self.find.revealed,
                caret,
                self.find.navigation_caret,
            )
        };
        let Some(step) = step else {
            return;
        };
        let (index, wrapped) = match step {
            FindControlStep::RevealAt { index, wrapped }
            | FindControlStep::Advance { index, wrapped } => (index, wrapped),
        };
        self.find.active_index = index;
        self.find.navigation_caret = caret.or(self.find.navigation_caret);
        self.find.revealed = true;
        if wrapped {
            self.show_find_event(tr("Reached the end — continued from the top"), false);
        }
        self.scroll_to_active_find_match();
        cx.notify();
    }

    /// Bring the active match into view, and leave the viewport alone when it is already there.
    ///
    /// A stepper moves to the *next* hit, which is usually a line or two below the one being read.
    /// Re-centring the canvas under every one of those turns reading a run of hits into watching the
    /// page slide, so a hit the viewport can already show in full is not worth a scroll and does not
    /// get one.
    ///
    /// A hit that does need a scroll is centred rather than pinned to the top edge: a match placed at
    /// the top has nothing above it, which is half of the context a writer checking a phrase wants.
    fn scroll_to_active_find_match(&mut self) {
        // A byte offset into a superseded revision names the wrong text, so the live set is the only
        // one worth scrolling to. Cloned out because the borrow has to end before the scroll fields
        // are written.
        let Some(range) = self
            .live_find_matches()
            .get(self.find.active_index)
            .cloned()
        else {
            return;
        };
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let source = document.editor.source();
        let offset = range.start.0.min(source.len());
        // Ask about the hit's **row**, not its block (iteration 115, correction pass). A wrapped
        // block taller than the viewport is never "on screen" as a whole, so the old block test
        // re-centred the same paragraph on every press. A row that cannot be measured has to be
        // scrolled to: "unknown" is never "visible".
        if self.editor_row_at_offset_is_visible(range.start) == Some(true) {
            return;
        }
        // The hit travels as a byte rather than as the line it starts on: the row it has to be
        // centred on is a row of the shaped line, and the line alone cannot name it.
        self.editor.pending_centred_scroll_offset = Some(offset);
        // A fresh reveal starts with its one refinement frame unspent.
        self.editor.centred_scroll_refined = false;
        self.editor.pending_scroll_line = None;
        self.editor.pending_scroll_offset_px = None;
    }

    pub(super) fn on_find_in_file(
        &mut self,
        _: &FindInFile,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_find_in_file(cx);
    }

    pub(super) fn on_toggle_find_replace(
        &mut self,
        _: &ToggleFindReplace,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The action is a toggle: it opens the bar with the replace row when closed, and folds the
        // row away when the bar is already showing it, so one shortcut covers both directions.
        if self.find.open && self.find.replace_visible {
            self.toggle_find_replace_row(cx);
        } else {
            self.open_find_replace(cx);
        }
    }

    /// Move input focus to one of the find bar's fields, opening the replace row when the
    /// replacement field is the target.
    fn focus_find_field(&mut self, field: FindField, window: &mut Window, cx: &mut Context<Self>) {
        self.find.open = true;
        self.find.input_focused = true;
        self.find.field = field;
        if field == FindField::Replace {
            self.find.replace_visible = true;
        }
        self.search.input_focused = false;
        self.release_filter_fields();
        window.focus(&self.focus_handle, cx);
        self.reset_caret_blink();
        cx.notify();
    }

    /// The text of one find field, without moving focus.
    fn find_field_text(&self, field: FindField) -> &str {
        match field {
            FindField::Query => self.find.query.as_str(),
            FindField::Replace => self.find.replace_query.as_str(),
        }
    }

    /// The byte offset in one find field that lies under `point`.
    ///
    /// Mirrors the sidebar field's hit test: the stored bounds come from a canvas inset to the
    /// field's text box, so `origin.x` is where the first glyph starts. A press past the last glyph
    /// clamps to the end of the field rather than to an unbounded offset.
    fn find_input_byte_for_point(
        &self,
        field: FindField,
        point: Point<Pixels>,
        window: &mut Window,
    ) -> usize {
        let text = self.find_field_text(field);
        let Some(bounds) = self.find_input_bounds.borrow()[find_field_slot(field)] else {
            return text.len();
        };
        let x = (f32::from(point.x) - f32::from(bounds.origin.x)).max(0.0);
        let ui_font = font(self.app.settings.ui_font_family.clone());
        let font_id = window.text_system().resolve_font(&ui_font);
        let font_size = ui_text_px(&self.app.settings, FIND_FIELD_FONT_BASE);
        let mut width = 0.0_f32;
        let mut offset = 0usize;
        for (index, ch) in text.char_indices() {
            let advance = window
                .text_system()
                .advance(font_id, font_size, ch)
                .map(|advance| f32::from(advance.width))
                .unwrap_or(f32::from(font_size) * 0.5);
            if x < width + advance * 0.5 {
                return index;
            }
            width += advance;
            offset = index + ch.len_utf8();
        }
        offset
    }

    /// Press inside one find field: focus it, then place the caret, extend the existing selection
    /// with `Shift`, or select the word under the pointer on a double click and the whole field on a
    /// triple click -- the gestures every text field in the app already answers. A first click that
    /// acquires focus selects the whole field (iteration 123, item 8).
    fn begin_find_field_pointer(
        &mut self,
        field: FindField,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let was_focused = self.find_accepts_platform_input() && self.find.field == field;
        self.focus_find_field(field, window, cx);
        self.find_mouse_selection_anchor = None;
        if find_pointer_selects_all(was_focused, event.click_count, event.modifiers.shift) {
            self.find.select_all_focused();
            self.reset_caret_blink();
            cx.notify();
            return;
        }
        let offset = self.find_input_byte_for_point(field, event.position, window);
        if event.click_count >= 3 {
            self.find.select_all_focused();
        } else if event.click_count == 2 {
            let range = rename_word_range(self.find_field_text(field), offset);
            self.find.set_focused_selection(range.start, range.end);
        } else {
            let anchor = if event.modifiers.shift {
                self.find.focused_anchor()
            } else {
                offset
            };
            self.find.set_focused_selection(anchor, offset);
            self.find_mouse_selection_anchor = Some(anchor);
        }
        self.reset_caret_blink();
        cx.notify();
    }

    /// Extend a find-field selection while the left button is held, which is what makes the
    /// double-click word selection draggable.
    fn update_find_field_drag(
        &mut self,
        field: FindField,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.pressed_button != Some(MouseButton::Left)
            || !self.find_accepts_platform_input()
            || self.find.field != field
        {
            return;
        }
        let Some(anchor) = self.find_mouse_selection_anchor else {
            return;
        };
        let caret = self.find_input_byte_for_point(field, event.position, window);
        if self.find.focused_selection() != (anchor.min(caret)..anchor.max(caret)) {
            self.find.set_focused_selection(anchor, caret);
            self.reset_caret_blink();
            cx.notify();
        }
    }

    /// One of the find bar's two single-line fields.
    ///
    /// Both fields render the same way: the text before the selection, the selection itself, a
    /// caret bar when nothing is selected, then the text after. The placeholder sits after the
    /// caret so an empty field still shows where typing lands. A transparent canvas inset to the
    /// text box records the field's geometry for the pointer hit test.
    ///
    /// Each segment is a `StyledText` rather than a plain string so a regex delimiter can be drawn a
    /// shade lighter than the rest of the query. It has to be *one* shaped run per segment: the
    /// layout is what preserves the spaces inside a query, and splitting a segment into one element
    /// per character would let the spaces collapse at the seams.
    fn render_find_field(
        &self,
        field: FindField,
        placeholder: &'static str,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let zoom = self.app.settings.ui_zoom;
        // The caret marks the field that owns the keyboard, so it follows the same answer the
        // routing does: with the palette on screen the find bar keeps its text and its selection,
        // and loses the caret (iteration 101, item 2).
        let focused = self.find_accepts_platform_input() && self.find.field == field;
        let (text, caret) = match field {
            FindField::Query => (self.find.query.as_str(), self.find.query_caret),
            FindField::Replace => (self.find.replace_query.as_str(), self.find.replace_caret),
        };
        let caret = caret.min(text.len());
        let show_caret = focused && self.caret_visible;
        // A selection is only drawn for the field that owns the keyboard; the other field's anchor
        // is stale by definition and showing it would claim a selection that no chord can act on.
        let selection = if focused {
            self.find.focused_selection()
        } else {
            caret..caret
        };
        let empty = text.is_empty();
        // One shaped run for the whole field (iteration 125, item 11). The previous split into
        // head/selected/tail shaped each piece on its own, so every caret move or selection change
        // reshaped the field and the glyphs shifted by a couple of pixels. The selection ground and
        // the caret bar are painted quads behind/over that one run, at x positions measured from
        // the same per-character advances the pointer hit-test uses.
        let displayed = if empty {
            placeholder.to_owned()
        } else {
            text.to_owned()
        };
        // Only the query field holds a pattern, and only in regex mode: with regex off a `[` is a
        // literal `[`, and shading it would claim a meaning it does not have.
        let shade = field == FindField::Query && self.find.options.regex && !empty;
        let id = match field {
            FindField::Query => "find-in-file-input",
            FindField::Replace => "find-in-file-replace-input",
        };
        let input_bounds = self.find_input_bounds.clone();
        let slot = find_field_slot(field);
        let font_family = self.app.settings.ui_font_family.clone();
        let font_size = ui_text_px(&self.app.settings, FIND_FIELD_FONT_BASE);
        let measured_text = text.to_owned();
        let selection_for_paint = selection.clone();
        let selection_family = font_family.clone();
        let caret_for_paint = caret;
        let caret_text = text.to_owned();
        let caret_family = font_family.clone();
        let pixel_size = f32::from(font_size);
        let text_width = move |window: &mut Window, family: &str, source: &str| -> f32 {
            let ui_font = font(family.to_owned());
            let font_id = window.text_system().resolve_font(&ui_font);
            source.chars().fold(0.0_f32, |width, ch| {
                width
                    + window
                        .text_system()
                        .advance(font_id, font_size, ch)
                        .map(|advance| f32::from(advance.width))
                        .unwrap_or(pixel_size * 0.5)
            })
        };
        div()
            .id(id)
            .relative()
            .h(px(30.0 * zoom))
            // `flex_1`, not `w_full`: a percentage width would make the field's base size the whole
            // row and the flex algorithm would then shrink the square controls alongside it, so the
            // steppers would come out a few pixels narrow and `replace ↓` would drift off `↓`.
            // With a zero basis the field is exactly what the fixed columns leave over.
            .flex_1()
            .min_w(rems(0.0 / 16.0))
            .px_2()
            .rounded_sm()
            .bg(BG_ROOT)
            .border_1()
            // The field's border does not answer focus (iteration 81, item 5).
            //
            // It used to take `LINK` on focus, which made the two find fields the only inputs in
            // the window that flashed the accent when clicked — and in the bar the accent is
            // already spoken for: it is the active match's colour and the enabled option toggles'.
            // A field that wears it on focus reads as "this match", not "you are typing here".
            // Focus is legible without it: the caret blinks in the field that owns the keyboard and
            // the selection is painted only there (`selection` above is empty for the other field).
            .border_color(BORDER)
            .flex()
            .items_center()
            .overflow_hidden()
            .whitespace_nowrap()
            .cursor(CursorStyle::IBeam)
            .text_size(ui_text_px(&self.app.settings, FIND_FIELD_FONT_BASE))
            .text_color(if empty { TEXT_MUTED } else { TEXT })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.begin_find_field_pointer(field, event, window, cx);
                }),
            )
            .on_mouse_move(
                cx.listener(move |this, event: &MouseMoveEvent, window, cx| {
                    this.update_find_field_drag(field, event, window, cx);
                }),
            )
            // Selection ground, behind the single text run. It never participates in layout.
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        if selection_for_paint.is_empty() {
                            return;
                        }
                        let start = text_width(
                            window,
                            &selection_family,
                            &measured_text[..selection_for_paint.start.min(measured_text.len())],
                        );
                        let end = text_width(
                            window,
                            &selection_family,
                            &measured_text[..selection_for_paint.end.min(measured_text.len())],
                        );
                        let top = f32::from(bounds.origin.y) + 5.0 * zoom;
                        let height = (f32::from(bounds.size.height) - 10.0 * zoom).max(1.0);
                        window.paint_quad(fill(
                            gpui::Bounds::new(
                                Point::new(px(f32::from(bounds.origin.x) + start), px(top)),
                                size(px((end - start).max(1.0)), px(height)),
                            ),
                            EDITOR_SELECTION_BG.rgba(),
                        ));
                    },
                )
                .absolute()
                .top(rems(0.0 / 16.0))
                .right(rems(8.0 / 16.0))
                .bottom(rems(0.0 / 16.0))
                .left(rems(8.0 / 16.0)),
            )
            .child(find_field_text_run(&displayed, shade))
            // Caret bar over the text, visible only on an empty selection, as before.
            .when(show_caret && selection.is_empty(), |row| {
                row.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let x = text_width(
                                window,
                                &caret_family,
                                &caret_text[..caret_for_paint.min(caret_text.len())],
                            );
                            let top = f32::from(bounds.origin.y) + 5.0 * zoom;
                            let height = (f32::from(bounds.size.height) - 10.0 * zoom).max(1.0);
                            window.paint_quad(fill(
                                gpui::Bounds::new(
                                    Point::new(px(f32::from(bounds.origin.x) + x), px(top)),
                                    size(px(1.0), px(height)),
                                ),
                                TEXT.rgba(),
                            ));
                        },
                    )
                    .absolute()
                    .top(rems(0.0 / 16.0))
                    .right(rems(8.0 / 16.0))
                    .bottom(rems(0.0 / 16.0))
                    .left(rems(8.0 / 16.0)),
                )
            })
            .child(
                canvas(
                    move |bounds, _, _| {
                        input_bounds.borrow_mut()[slot] = Some(bounds);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top(rems(0.0 / 16.0))
                .right(rems(8.0 / 16.0))
                .bottom(rems(0.0 / 16.0))
                .left(rems(8.0 / 16.0)),
            )
    }

    /// The in-note find panel (iteration 80, item 8).
    ///
    /// A full-width strip at the bottom of the workspace, **above** the status bar and a sibling of
    /// the content row — which is the whole point: as a flex child of the window's column it pushes
    /// everything above it up, sidebars included, instead of floating over the note. The old bar was
    /// an overlay pinned inside the editor with two widths and a strip to switch between them; a
    /// panel that spans the window has no width left to toggle, so the `FindBarWidth` state, the
    /// widen strip and both width glyphs retired with it.
    ///
    /// The rows share one column template, so a control in the replace row sits directly under the
    /// query-row control it belongs to:
    ///
    /// ```text
    /// query    [Aa .*] [query field] [Find] [↓] [↑] [⇄] [×]
    /// replace  [  W ] [replace fld] [Repl] [r↓] [r↑] [  All  ]
    /// ```
    ///
    /// With the replace row closed the mode toggles are one row of three (`Aa W .*`) and there is no
    /// second row; with it open, `W` moves down under `Aa`, where its "and only whole words" meaning
    /// reads as a refinement of the case toggle rather than as a third sibling. `All` spans the last
    /// two columns, so it sits under the replace-mode toggle and the close button.
    ///
    /// The columns are fixed widths rather than a grid, because this gpui version has no grid
    /// builder: the two rows walk the same [`FIND_BAR_COLUMNS`] template, carry the same sum of fixed
    /// widths and one equal gap between neighbours, and the field is the only flexible child.
    /// `find_bar_columns_leave_a_usable_field_width_on_both_rows` is the test that keeps the template
    /// honest.
    ///
    /// The panel carries the fields and their controls and nothing else: the counter and the
    /// find-local messages moved to the status bar (iteration 93, item 11), so the panel's width is
    /// the fields' again.
    pub(super) fn render_find_panel(
        &mut self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let zoom = self.app.settings.ui_zoom;
        let replace_visible = self.find.replace_visible;
        let query_field = self.render_find_field(FindField::Query, tr("Find"), cx);
        let replace_field = replace_visible
            .then(|| self.render_find_field(FindField::Replace, tr("Replace with"), cx));

        let gap = px(FIND_BAR_GAP * zoom);
        // The columns are read back from the template so the render and the invariant test cannot
        // disagree about a width.
        let action_width = FIND_BAR_COLUMNS[2];
        let control_size = FIND_BAR_CONTROL_SIZE;
        let option_size = FIND_BAR_OPTION_SIZE;

        let case_active = self.find.options.case_sensitive;
        let word_active = self.find.options.whole_word;
        let regex_active = self.find.options.regex;
        // A pattern that does not compile is a state of the *regex toggle*, not a message the bar has
        // to find room for. A parser error is a sentence, and a sentence laid into a one-line bar
        // widened the whole surface and pushed the controls the pointer was aiming at. The toggle
        // carries the state and the sentence goes to the bar's own event strip, under the rows.
        let regex_error = regex_active && self.find.error.is_some();
        // A control in this bar is a glyph or two, so its *meaning* lives in its tip rather than in a
        // label — `Aa`, `W` and `.*` are conventions, and the arrows do not say which of the four
        // things they step through. The tip is a parameter of both builders rather than a `.tooltip`
        // added at twelve call sites: one place decides how a tip is drawn, the same
        // `ControlTooltip` the status bar's own controls use (iteration 96, item 3).
        let tip = |text: &'static str| {
            move |_: &mut Window, app: &mut App| {
                app.new(|_| ControlTooltip {
                    text: SharedString::from(text),
                })
                .into()
            }
        };
        let option_button =
            |id: &'static str, label: &'static str, tooltip: &'static str, color: Hsla| {
                div()
                    .id(id)
                    .flex_none()
                    .size(px(option_size * zoom))
                    .rounded_sm()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .text_size(ui_text_px(&self.app.settings, 9.5))
                    .text_color(color)
                    .tooltip(tip(tooltip))
                    .child(label)
            };
        let square_control = |id: &'static str, tooltip: &'static str| {
            div()
                .id(id)
                .flex_none()
                .size(px(control_size * zoom))
                .rounded_sm()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .tooltip(tip(tooltip))
        };
        // One fixed-width column, so the two rows' fields start at the same x whatever buttons each
        // row shows.
        let option_column = |buttons: Vec<gpui::Stateful<gpui::Div>>| {
            let mut column = div()
                .flex()
                .items_center()
                .flex_none()
                .w(px(FIND_BAR_OPTIONS_WIDTH * zoom))
                .gap(px(FIND_BAR_OPTION_GAP * zoom));
            for button in buttons {
                column = column.child(button);
            }
            column
        };

        let case_button = option_button(
            "find-case",
            "Aa",
            tr("Match case"),
            if case_active {
                Hsla::from(LINK)
            } else {
                Hsla::from(TEXT_MUTED)
            },
        )
        .on_click(cx.listener(|this, _, _, cx| {
            let mut options = this.find.options;
            options.case_sensitive = !options.case_sensitive;
            this.set_find_options(options, cx);
        }));
        let word_button = option_button(
            "find-word",
            "W",
            tr("Whole word"),
            if word_active {
                Hsla::from(LINK)
            } else {
                Hsla::from(TEXT_MUTED)
            },
        )
        .on_click(cx.listener(|this, _, _, cx| {
            let mut options = this.find.options;
            options.whole_word = !options.whole_word;
            this.set_find_options(options, cx);
        }));
        let regex_button = option_button(
            "find-regex",
            ".*",
            tr("Regular expression"),
            if regex_error {
                Hsla::from(ERROR)
            } else if regex_active {
                Hsla::from(LINK)
            } else {
                Hsla::from(TEXT_MUTED)
            },
        )
        .on_click(cx.listener(|this, _, _, cx| {
            let mut options = this.find.options;
            options.regex = !options.regex;
            this.set_find_options(options, cx);
        }));

        // With the replace row open the option column splits: row 1 keeps the two toggles that say
        // *what* matches, and whole-word moves down to sit under case. The two branches are
        // exclusive, so each button is built once and moved into exactly one row.
        let (query_options, replace_options) = if replace_visible {
            (vec![case_button, regex_button], vec![word_button])
        } else {
            (vec![case_button, word_button, regex_button], Vec::new())
        };

        let query_row = div()
            .flex()
            .items_center()
            .flex_none()
            .gap(gap)
            .child(option_column(query_options))
            .child(query_field)
            .child(
                div()
                    .id("find-button")
                    .flex_none()
                    .w(px(action_width * zoom))
                    .h(px(control_size * zoom))
                    .rounded_sm()
                    .bg(BG_ROOT)
                    .border_1()
                    .border_color(BORDER)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .text_size(ui_text_px(&self.app.settings, 11.0))
                    .text_color(TEXT_CHROME)
                    .tooltip(tip(tr("Find the next match from here")))
                    .on_click(cx.listener(|this, _, _, cx| this.reveal_find_match(cx)))
                    .child(tr("Find")),
            )
            .child(
                square_control("find-next", tr("Next match"))
                    .on_click(cx.listener(|this, _, _, cx| this.navigate_find_match(true, cx)))
                    .child(icons::icon(icons::CHEVRON_DOWN, 15.0, ICON_MUTED)),
            )
            .child(
                square_control("find-previous", tr("Previous match"))
                    .on_click(cx.listener(|this, _, _, cx| this.navigate_find_match(false, cx)))
                    .child(icons::icon(icons::CHEVRON_UP, 15.0, ICON_MUTED)),
            )
            .child(
                square_control("find-toggle-replace", tr("Toggle replace"))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_find_replace_row(cx)))
                    .child(icons::icon(
                        icons::FIND_REPLACE_TOGGLE,
                        15.0,
                        if replace_visible { LINK } else { ICON_MUTED },
                    )),
            )
            .child(
                square_control("find-close", tr("Close find"))
                    .on_click(cx.listener(|this, _, _, cx| this.close_find_in_file(cx)))
                    .child(icons::icon(icons::CLOSE, 14.0, ICON_MUTED)),
            );

        // The replace row walks the same columns, so `Replace ↓` lands under `↓`. `All` takes the
        // last two columns at once -- the replace-mode toggle and the close button -- which is both
        // where the report put it and what makes the two rows' trailing runs the same width: the
        // replace row has one child *and* one gap fewer than the query row, so its last child has to
        // be one gap wider for the two fields to stay identical.
        let replace_row = replace_field.map(|field| {
            div()
                .flex()
                .items_center()
                .flex_none()
                .gap(gap)
                .child(option_column(replace_options))
                .child(field)
                .child(
                    div()
                        .id("find-replace-one")
                        .flex_none()
                        .w(px(action_width * zoom))
                        .h(px(control_size * zoom))
                        .rounded_sm()
                        .bg(BG_ROOT)
                        .border_1()
                        .border_color(BORDER)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|style| style.bg(BG_HOVER))
                        .text_size(ui_text_px(&self.app.settings, 11.0))
                        .text_color(TEXT_CHROME)
                        .tooltip(tip(tr("Replace")))
                        .on_click(cx.listener(|this, _, _, cx| this.replace_active_find_match(cx)))
                        .child(tr("Replace")),
                )
                .child(
                    square_control("find-replace-next", tr("Replace and find next"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.replace_active_find_match_and_navigate(true, cx);
                        }))
                        .child(icons::icon(icons::FIND_REPLACE_DOWN, 15.0, ICON_MUTED)),
                )
                .child(
                    square_control("find-replace-previous", tr("Replace and find previous"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.replace_active_find_match_and_navigate(false, cx);
                        }))
                        .child(icons::icon(icons::FIND_REPLACE_UP, 15.0, ICON_MUTED)),
                )
                .child(
                    div()
                        .id("find-replace-all")
                        .flex_none()
                        .w(px(FIND_BAR_ALL_WIDTH * zoom))
                        .h(px(control_size * zoom))
                        .rounded_sm()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|style| style.bg(BG_HOVER))
                        .text_size(ui_text_px(&self.app.settings, 10.0))
                        .text_color(TEXT_MUTED)
                        .tooltip(tip(tr("Replace all")))
                        .on_click(cx.listener(|this, _, _, cx| this.replace_all_find_matches(cx)))
                        .child(tr("All")),
                )
        });

        let mut rows = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(rems(0.0 / 16.0))
            .gap(gap)
            .child(query_row);
        if let Some(replace_row) = replace_row {
            rows = rows.child(replace_row);
        }

        // The panel is a composition row of the window's own column, not a floating block: it sits
        // between the content row and the status bar, so opening it shrinks the note (and the
        // sidebars, which are siblings of the editor column) by the panel's height, and closing it
        // gives the space back. No shadow and no rounding — chrome that pushes content is part of
        // the interface, not something laid over it.
        //
        // `stop_propagation` on a press keeps the editor's own mouse-down from treating a click on
        // the panel as "the reader reached for the note" and dropping the fields' keyboard.
        div()
            .id("find-panel")
            .w_full()
            .flex_none()
            .p(gap)
            .bg(BG_TAB)
            .border_t_1()
            .border_color(BORDER)
            .flex()
            .items_center()
            .gap(gap)
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
            .child(rows)
    }

    /// The find bar's readout, for the status bar (iteration 93, item 11).
    ///
    /// One line that says what the bar used to say beside its fields: the counter ("3 of 20
    /// matches"), the word that the question is still being answered, or the bar's own transient
    /// message — a pattern that does not compile, or the wrap that `Find` just made. The status bar
    /// is where readouts belong in this shell, and the panel had been paying a column of its width
    /// for one.
    ///
    /// Present only while the find bar is open. A status readout about a search that is closed is a
    /// number about nothing, which is exactly what the reader asked to stop showing.
    ///
    /// The message wins over the counter while it is alive, without a cross-fade: the status bar is a
    /// strip of readouts side by side, not a block with room for two stacked layers, and the message
    /// has its own lifetime (`FIND_EVENT_TTL`) after which the counter is simply back.
    pub(super) fn find_status_readout(&self) -> Option<(String, Hsla)> {
        if !self.find.open {
            return None;
        }
        if let Some(event) = self.find.event.as_ref() {
            let color = if event.is_error { ERROR } else { TEXT_MUTED };
            return Some((
                event.message.clone(),
                Hsla::from(color.with_alpha(FIND_EVENT_ALPHA)),
            ));
        }
        // The counter reads the *live* set, so it can never name matches the note does not have.
        // `self.find.ranges` is a snapshot of one revision; the moment the note is edited the
        // snapshot describes a text that no longer exists.
        let matches_live = self.find_match_set_is_live();
        let total = if matches_live {
            self.find.ranges.len()
        } else {
            0
        };
        let label = if matches_live {
            find_count_label(self.find.active_index, total)
        } else if self.find.query.is_empty() {
            find_count_label(0, 0)
        } else {
            tr("Searching…").to_owned()
        };
        let alpha = if total == 0 {
            FIND_COUNT_EMPTY_ALPHA
        } else {
            FIND_COUNT_ALPHA
        };
        Some((label, Hsla::from(TEXT_MUTED.with_alpha(alpha))))
    }
}

/// Which match the counter should name after a rebase removed some of the old set.
///
/// The active hit is a **match**, not an index: if the edit dropped it, the first surviving hit at
/// or after its start takes its place; if every later hit went too, the last surviving one does. An
/// empty set can only be index zero.
pub(super) fn rebased_active_find_index(
    active: Option<Range<SourceOffset>>,
    ranges: &[Range<SourceOffset>],
) -> usize {
    active
        .and_then(|range| {
            ranges
                .iter()
                .position(|candidate| candidate.start.0 >= range.start.0)
        })
        .unwrap_or_else(|| ranges.len().saturating_sub(1))
}

/// Whether a press should select the whole find field (iteration 123, item 8).
///
/// A plain first click that brings focus *into* the field selects all of its text, because the
/// reader is about to type a new query and expects the old one to be replaced. Clicking again,
/// pressing Shift, or clicking a field that already has focus keeps normal caret placement so a
/// small edit can append to the query.
pub(super) fn find_pointer_selects_all(was_focused: bool, click_count: usize, shift: bool) -> bool {
    !was_focused && click_count == 1 && !shift
}
