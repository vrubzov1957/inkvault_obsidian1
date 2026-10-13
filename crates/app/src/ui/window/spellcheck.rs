//! The `spellcheck` slice of `impl WorkspaceWindow`, moved out of `window.rs` in iteration 71
//! (plan phase 3, item 4).
//!
//! Moved verbatim. Inherent methods resolve by type, not by module path, so a method left in
//! `mod.rs` is still callable from here; only what the parent calls back carries `pub(super)`.

use super::*;

impl WorkspaceWindow {
    pub(super) fn rebase_spellcheck_cache_after_edit(
        &mut self,
        document_id: DocumentId,
        outcome: &EditOutcome,
    ) {
        if self.spellcheck_document != Some(document_id) {
            return;
        }
        let Some(previous_revision) = self.spellcheck_revision else {
            return;
        };
        if previous_revision.0.saturating_add(1) != outcome.revision.0 {
            return;
        }
        self.spellcheck_ranges = rebase_source_ranges_after_edit(&self.spellcheck_ranges, outcome);
        self.spellcheck_revision = Some(outcome.revision);
    }

    /// Forget the last spell-check pass: its misspelled ranges and the corrections it warmed.
    ///
    /// The two are one answer from one pass, so they are dropped together. A correction list whose
    /// ranges are gone describes words the right-click menu can no longer be opened on, and leaving
    /// it behind would keep the editor's memory tied to a document it no longer shows.
    pub(super) fn clear_spellcheck_pass(&mut self) {
        self.spellcheck_ranges = Arc::from([]);
        self.spellcheck_suggestions.clear();
    }

    pub(super) fn maybe_dispatch_spellcheck(&mut self) -> bool {
        if !self.app.settings.spellcheck
            || self.app.settings.reading_mode
            || self.editor_is_historical_preview()
        {
            let changed = self.spellcheck_document.take().is_some()
                || self.spellcheck_revision.take().is_some()
                || !self.spellcheck_ranges.is_empty();
            self.clear_spellcheck_pass();
            self.spellcheck_requested = None;
            return changed;
        }
        let Some(document_id) = self.vault.active_document else {
            let changed = self.spellcheck_document.take().is_some()
                || self.spellcheck_revision.take().is_some()
                || !self.spellcheck_ranges.is_empty();
            self.clear_spellcheck_pass();
            self.spellcheck_requested = None;
            return changed;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return false;
        };
        if self
            .document_language_for_path(&document.relative_path)
            .is_code()
        {
            let changed = self.spellcheck_document.take().is_some()
                || self.spellcheck_revision.take().is_some()
                || !self.spellcheck_ranges.is_empty();
            self.clear_spellcheck_pass();
            self.spellcheck_requested = None;
            return changed;
        }
        let revision = document.editor.revision();
        if self.spellcheck_requested == Some((document_id, revision)) {
            return false;
        }
        let source = document.editor.source();
        let source_bytes = source.len();
        let request = SpellcheckRequest {
            document_id,
            revision,
            source: Arc::<str>::from(source),
        };
        if self.spellcheck_worker.requests.try_send(request).is_ok() {
            if self.app.diagnostics {
                tracing::debug!(
                    target: "inkvault::spellcheck",
                    document_id = ?document_id,
                    revision = revision.0,
                    bytes = source_bytes,
                    "system spellcheck request queued"
                );
            }
            self.spellcheck_requested = Some((document_id, revision));
            true
        } else {
            false
        }
    }

    pub(super) fn apply_spellcheck_result(&mut self, result: SpellcheckResult) -> bool {
        if !self.app.settings.spellcheck || self.vault.active_document != Some(result.document_id) {
            return false;
        }
        let Some(document) = self.vault.documents.get(&result.document_id) else {
            return false;
        };
        if document.editor.revision() != result.revision {
            return false;
        }
        if let Some(error) = result.error {
            if self.spellcheck_last_error.as_deref() != Some(error.as_str()) {
                tracing::warn!(%error, "system spellcheck request failed");
                self.spellcheck_last_error = Some(error);
            }
            self.spellcheck_document = Some(result.document_id);
            self.spellcheck_revision = Some(result.revision);
            self.clear_spellcheck_pass();
            return true;
        }
        if self.app.diagnostics {
            tracing::debug!(
                target: "inkvault::spellcheck",
                document_id = ?result.document_id,
                revision = result.revision.0,
                misspellings = result.ranges.len(),
                "system spellcheck result applied"
            );
        }
        self.spellcheck_last_error = None;
        self.spellcheck_document = Some(result.document_id);
        self.spellcheck_revision = Some(result.revision);
        self.spellcheck_ranges = result.ranges;
        // The corrections ride in with the ranges, so every word the right-click menu is allowed to
        // ask about is answered before that menu is opened rather than while it is on screen.
        self.spellcheck_suggestions = result
            .suggestions
            .iter()
            .map(|(word, suggestions)| (word.clone(), suggestions.clone()))
            .collect();
        true
    }

    fn active_caret_popup_anchor(&self) -> Option<Point<Pixels>> {
        let document_id = self.vault.active_document?;
        let document = self.vault.documents.get(&document_id)?;
        let cursor = document.editor.cursor_offset();
        let layouts = self.editor_block_layouts.borrow();
        let current = editor_block_layout_for_line(&layouts, self.editor.reveal_line)?;
        let visible = editor_block::source_to_visible_byte(current.block(), cursor)?;
        let local =
            editor_body_layout_local_byte(visible, current.visible_offset, current.layout.len());
        let position = current.layout.caret_position_for_index(local)?;
        Some(Point::new(
            position.x,
            position.y + current.layout.line_height() + px(6.0),
        ))
    }

    /// Build a suggestion request for the misspelled range containing `offset`.
    ///
    /// Shared by the `Alt+Enter` popup (which passes the caret) and the editor context menu (which
    /// passes the pointer under the right-click). Both entry points have to agree on what "the
    /// word here" means, on the revision they are asking about, and on refusing when the
    /// spellcheck pass has not caught up with the buffer — so the rule lives in one place.
    pub(super) fn spell_suggestion_request_at(
        &self,
        offset: usize,
    ) -> Option<SpellSuggestionRequest> {
        if !self.app.settings.spellcheck || self.editor_is_historical_preview() {
            return None;
        }
        let document_id = self.vault.active_document?;
        let document = self.vault.documents.get(&document_id)?;
        let revision = document.editor.revision();
        if self.spellcheck_document != Some(document_id)
            || self.spellcheck_revision != Some(revision)
        {
            return None;
        }
        let range = self
            .spellcheck_ranges
            .iter()
            .find(|range| {
                (range.start.0 <= offset && offset < range.end.0)
                    || (offset == range.end.0 && range.start.0 < offset)
            })
            .cloned()?;
        let word = document
            .editor
            .source()
            .get(range.start.0..range.end.0)?
            .to_owned();
        if word.chars().all(char::is_whitespace) {
            return None;
        }
        Some(SpellSuggestionRequest {
            document_id,
            revision,
            range,
            word,
        })
    }

    pub(super) fn request_spell_suggestions(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(cursor) = self
            .vault
            .active_document
            .and_then(|document_id| self.vault.documents.get(&document_id))
            .map(|document| document.editor.cursor_offset().0)
        else {
            return false;
        };
        let Some(request) = self.spell_suggestion_request_at(cursor) else {
            return false;
        };
        if self
            .spellcheck_worker
            .suggestion_requests
            .try_send(request.clone())
            .is_err()
        {
            self.show_notice("Spell suggestions are busy; try again");
            return true;
        }
        self.context_menu = None;
        self.spell_suggestion_menu = None;
        self.spell_suggestion_pending = Some(PendingSpellSuggestion {
            request,
            anchor: self
                .active_caret_popup_anchor()
                .unwrap_or(Point::new(px(120.0), px(120.0))),
        });
        self.app.status_message = Some("Checking spelling suggestions…".into());
        cx.notify();
        true
    }

    /// Route one worker answer to the surface that asked for it.
    ///
    /// Only the caret-anchored `Alt+Enter` popup asks the worker any more. The right-click menu
    /// answers out of the cache the spell-check pass warmed, so it never has a request outstanding
    /// and there is nothing to route an answer to but the popup.
    pub(super) fn apply_spell_suggestion_result(&mut self, result: SpellSuggestionResult) -> bool {
        self.apply_spell_popup_result(result)
    }

    /// Deliver a suggestion answer to the caret-anchored `Alt+Enter` popup.
    fn apply_spell_popup_result(&mut self, result: SpellSuggestionResult) -> bool {
        // A suggestion rewrites the misspelled word in the editor, so it is a mutation like any other
        // and takes the same lock. Refusing *before* the pending request is taken leaves the popup
        // intact, so the reader can still apply the fix once the lock is lifted.
        if self.editor_is_read_only() {
            self.show_read_only_edit_notice();
            return false;
        }
        let Some(pending) = self.spell_suggestion_pending.take() else {
            return false;
        };
        if result.document_id != pending.request.document_id
            || result.revision != pending.request.revision
            || result.range != pending.request.range
            || result.word != pending.request.word
        {
            return false;
        }
        let current_matches =
            self.vault
                .documents
                .get(&result.document_id)
                .is_some_and(|document| {
                    document.editor.revision() == result.revision
                        && document
                            .editor
                            .source()
                            .get(result.range.start.0..result.range.end.0)
                            .is_some_and(|value| value == result.word)
                });
        if self.vault.active_document != Some(result.document_id) || !current_matches {
            return false;
        }
        if let Some(error) = result.error {
            tracing::debug!(target: "inkvault::spellcheck", %error, "spell suggestions unavailable");
            self.app.status_message = Some("No system spelling suggestions available".into());
            return true;
        }
        if result.suggestions.is_empty() {
            self.app.status_message = Some("No spelling suggestions".into());
            return true;
        }
        self.spell_suggestion_menu = Some(SpellSuggestionMenu {
            document_id: result.document_id,
            revision: result.revision,
            source_range: result.range,
            word: result.word,
            suggestions: result.suggestions,
            selected_index: 0,
            anchor: pending.anchor,
        });
        self.app.status_message = None;
        true
    }

    fn apply_selected_spell_suggestion(&mut self, index: usize, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.spell_suggestion_menu.clone() else {
            return false;
        };
        let Some(replacement) = menu.suggestions.get(index).cloned() else {
            return false;
        };
        // The popup closes before the edit lands. `mark_edited` and `platform_edit_applied` can
        // both trigger a redraw, and the popup must not be painted over text that already changed.
        self.spell_suggestion_menu = None;
        self.replace_spelling(
            menu.document_id,
            menu.revision,
            &menu.source_range,
            &menu.word,
            &replacement,
            cx,
        )
    }

    /// Replace `word` at `source_range` with `replacement`, refusing a stale target.
    ///
    /// The guards both entry points share live here: the document still has to exist, still be at
    /// the revision the request was made against, and still spell the word at the remembered
    /// range. A range that no longer holds its word is dropped instead of overwriting whatever
    /// moved into its place — which is the whole reason the request carries a revision at all.
    pub(super) fn replace_spelling(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        source_range: &Range<SourceOffset>,
        word: &str,
        replacement: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(document) = self.vault.documents.get_mut(&document_id) else {
            return false;
        };
        if document.editor.revision() != revision {
            return false;
        }
        if document
            .editor
            .source()
            .get(source_range.start.0..source_range.end.0)
            != Some(word)
        {
            return false;
        }
        let outcome = match document
            .editor
            .replace(source_range.start.0..source_range.end.0, replacement)
        {
            Ok(outcome) => outcome,
            Err(_) => return false,
        };
        document.mark_edited();
        self.platform_edit_applied(document_id, &outcome, cx);
        true
    }

    pub(super) fn handle_spell_suggestion_key(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(menu) = self.spell_suggestion_menu.as_mut() else {
            return false;
        };
        match event.keystroke.key.as_str() {
            "escape" => {
                self.spell_suggestion_menu = None;
                true
            }
            "up" => {
                let len = menu.suggestions.len();
                if len > 0 {
                    menu.selected_index = (menu.selected_index + len - 1) % len;
                }
                true
            }
            "down" => {
                let len = menu.suggestions.len();
                if len > 0 {
                    menu.selected_index = (menu.selected_index + 1) % len;
                }
                true
            }
            "enter" => {
                let selected = menu.selected_index;
                self.apply_selected_spell_suggestion(selected, cx)
            }
            _ => false,
        }
    }

    pub(super) fn render_spell_suggestion_menu(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(menu) = self.spell_suggestion_menu.clone() else {
            return div().id("spell-suggestion-menu-empty");
        };
        let viewport = window.viewport_size();
        let width = 280.0 * self.app.settings.ui_zoom;
        let row_height = 30.0 * self.app.settings.ui_zoom;
        let height = (menu.suggestions.len() as f32 * row_height + 8.0)
            .min(320.0 * self.app.settings.ui_zoom);
        let edge = 8.0 * self.app.settings.ui_zoom;
        let left = f32::from(menu.anchor.x)
            .clamp(edge, (f32::from(viewport.width) - width - edge).max(edge));
        let top = f32::from(menu.anchor.y)
            .clamp(edge, (f32::from(viewport.height) - height - edge).max(edge));
        let mut rows = div().flex().flex_col();
        for (index, suggestion) in menu.suggestions.iter().cloned().enumerate() {
            let selected = index == menu.selected_index;
            rows = rows.child(
                div()
                    .id(SharedString::from(format!("spell-suggestion-{index}")))
                    .h(px(row_height))
                    .w_full()
                    .px_3()
                    .rounded_sm()
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .bg(if selected { BG_SELECTED } else { BG_TAB })
                    .text_size(ui_text_px(&self.app.settings, 11.5))
                    .text_color(if selected { TEXT } else { TEXT_CHROME })
                    .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            let _ = this.apply_selected_spell_suggestion(index, cx);
                            cx.notify();
                        }),
                    )
                    .child(suggestion),
            );
        }
        div()
            .id("spell-suggestion-menu")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .max_h(px(height))
            .p_1()
            .rounded_md()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .shadow_lg()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                if this.spell_suggestion_menu.take().is_some() {
                    cx.notify();
                }
            }))
            .child(rows)
    }
}
