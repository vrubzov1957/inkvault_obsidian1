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
        // The rebase needs to know whether the keystroke closed the word or extended it, and that
        // is a property of the inserted text, not of its length. The document already holds the
        // text the outcome describes, so the slice is read here rather than threaded through the
        // outcome — `EditOutcome` is a core type with many readers, and only this one asks.
        //
        // Read through `slice`, not through `source` (iteration 105): this runs on **every** edit,
        // and `source` materialises the whole note to answer for a handful of bytes. On a 748 KB
        // note that was one full copy of the document per keystroke for a range the edit already
        // named.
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
        self.spellcheck_ranges =
            rebase_source_ranges_after_edit(&self.spellcheck_ranges, outcome, &inserted);
        self.spellcheck_revision = Some(outcome.revision);
    }

    /// Move the last spell-check pass across an undo or redo.
    ///
    /// Undo and redo run outside the edit pipeline and can span more than one edit, so the ranges are
    /// re-expressed against the moved text rather than through one `EditOutcome`. The paint gates on
    /// `spellcheck_revision == document revision`, and leaving the old revision here is what made the
    /// underline vanish for the frames between the history move and the next pass — the flicker the
    /// reader reported (iteration 117, item 1).
    pub(super) fn rebase_spellcheck_cache_across_history(
        &mut self,
        document_id: DocumentId,
        previous_revision: Revision,
        new_revision: Revision,
        old_source: &str,
        new_source: &str,
    ) {
        if self.spellcheck_document != Some(document_id)
            || self.spellcheck_revision != Some(previous_revision)
        {
            return;
        }
        self.spellcheck_ranges =
            rebase_ranges_by_text(old_source, new_source, &self.spellcheck_ranges).into();
        // The corrections are keyed by word, not by offset, and the rebase already dropped every
        // range it could not vouch for. Keeping the entries costs nothing and preserves a right-click
        // menu opened on a word the undo did not touch.
        self.spellcheck_revision = Some(new_revision);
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

    /// Re-read the user dictionary and make every surface that depends on it answer again.
    ///
    /// Three things have to happen together, which is why they are one function:
    ///
    /// * the cached set is replaced, so the *next* pass skips the new word;
    /// * `spellcheck_requested` is cleared, because [`Self::maybe_dispatch_spellcheck`] answers "no
    ///   work to do" whenever it still holds the revision it already asked about — without this the
    ///   pass never runs again and the underline the reader just dismissed stays on screen;
    /// * the autocorrect worker is told, which is what [`Self::sync_spelling_user_dictionary`] has
    ///   always done on its own.
    ///
    /// Returns whether the cached set actually changed, so a caller that wrote the file can tell a
    /// real change from a no-op.
    pub(super) fn refresh_spelling_dictionary(&mut self) -> bool {
        let claimed = crate::spelling::claimed_words_with_vault(
            Some(&self.vault.root.native),
            self.app.settings.vault_spelling_dictionary,
        );
        let changed = *self.spellcheck_claimed_words != claimed;
        if changed {
            self.spellcheck_claimed_words = Arc::new(claimed);
            self.spellcheck_requested = None;
        }
        self.sync_spelling_user_dictionary();
        changed
    }

    pub(super) fn maybe_dispatch_spellcheck(&mut self) -> bool {
        // The pass serves two surfaces: the red wave, which paints only while its own setting is on,
        // and the autocorrect plan (ADR-0090), which the paint path gates separately. Either setting
        // is reason enough to run the pass; turning both off is the only way to stop asking.
        if !self.effective_spellcheck() && !self.app.settings.spelling_autocorrect_popup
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
        // The pass needs the whole note, and so does this frame's projection — so it asks the
        // revision-addressed snapshot instead of copying the rope again (iteration 105). The render
        // that follows in the same frame then finds the cache warm and copies nothing. Before this,
        // every keystroke copied the note once here and once in `prepare_editor_surface`.
        let source = self
            .editor
            .source_snapshot(document_id, revision, || document.editor.source());
        let source_bytes = source.len();
        let request = SpellcheckRequest {
            document_id,
            revision,
            source: source.clone(),
            claimed: self.spellcheck_claimed_words.clone(),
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

    /// The flagged ranges that sit in prose, for one revision (iteration 96, item 2).
    ///
    /// `spelling_exclusions_for` is cached per revision and already paid for on the typing path, so
    /// this asks a question the window can answer without a second scan of the note. A range that
    /// merely *touches* an exclusion is dropped too: a word the checker split across the edge of a
    /// code span is not a prose word, and a correction there would rewrite code.
    fn prose_only_spellcheck_ranges(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        ranges: Vec<Range<SourceOffset>>,
    ) -> Vec<Range<SourceOffset>> {
        let exclusions = self.spelling_exclusions_for(document_id, revision);
        crate::spelling::popup_state::ranges_outside_exclusions(ranges, &exclusions)
    }

    pub(super) fn apply_spellcheck_result(
        &mut self,
        result: SpellcheckResult,
        cx: &mut Context<Self>,
    ) -> bool {
        // The pass serves two surfaces — the red wave and the autocorrect plan (ADR-0090) — and
        // either setting is reason enough to run it, so either setting accepts its answer. Each
        // surface gates its own presentation: the wave by `settings.spellcheck` in the paint, the
        // plan by [`Self::system_plan_from`]. (Refusing results here because the wave is off made
        // wave-off + popup-on a configuration where no plan could ever exist.)
        if !self.effective_spellcheck() && !self.app.settings.spelling_autocorrect_popup
            || self.vault.active_document != Some(result.document_id)
        {
            return false;
        }
        let (current, current_source) = {
            let Some(document) = self.vault.documents.get(&result.document_id) else {
                return false;
            };
            let revision = document.editor.revision();
            // Through the snapshot cache: a pass that answers for the current revision is the common
            // case, and this frame is about to project that same revision (iteration 105).
            let source = self
                .editor
                .source_snapshot(result.document_id, revision, || document.editor.source());
            (revision, source)
        };
        if current != result.revision {
            // The pass answered for a revision the buffer has already left — the fast reader's
            // normal event: the boundary keystroke lands while the checker is still thinking.
            //
            // Iteration 81 threw such an answer away and kept only its autocorrect plan, which is
            // why the underline could lag seconds behind: while typing, *every* answer was stale,
            // so no answer was ever adopted. Iteration 82 (item D) rebases it instead. The result
            // carries the text it describes, so the difference between that text and the current
            // one is a prefix/suffix diff, and a range that the difference does not touch is still
            // exactly the same range. A range the difference touches is dropped: the next pass is
            // its authority, and guessing where a half-edited word ended is how an underline lands
            // on the wrong syllable.
            //
            // A result newer than the buffer cannot happen, and is refused rather than rebased.
            if current.0 < result.revision.0 {
                return false;
            }
            let ranges = rebase_ranges_by_text(&result.source, &current_source, &result.ranges);
            // The pass flags the whole source; the prose is the part a reader asked to have checked
            // (iteration 96, item 2). Filtered here — the single point where a pass becomes the
            // window's answer — so the wave, the right-click menu and the autocorrect plan cannot
            // disagree about a word inside a code block.
            let ranges = self.prose_only_spellcheck_ranges(result.document_id, current, ranges);
            let suggestions = suggestions_for_ranges(
                &current_source,
                &ranges,
                result.suggestions.iter().cloned(),
            );
            if let Some(error) = result.error.as_ref() {
                if self.spellcheck_last_error.as_deref() != Some(error.as_str()) {
                    tracing::warn!(%error, "system spellcheck request failed");
                    self.spellcheck_last_error = Some(error.clone());
                }
                return true;
            }
            self.spellcheck_last_error = None;
            self.spellcheck_document = Some(result.document_id);
            // The stored ranges now describe the *current* buffer, which is what the revision field
            // means; the request bookkeeping (`spellcheck_requested`) is untouched, so the next
            // revision still asks for a pass of its own.
            self.spellcheck_revision = Some(current);
            self.spellcheck_ranges = ranges.into();
            self.spellcheck_suggestions = suggestions;
            if let Some(plan) =
                self.system_plan_from(&self.spellcheck_ranges, &self.spellcheck_suggestions, true)
            {
                self.land_system_plan(plan, cx);
            }
            return true;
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
        self.spellcheck_ranges = self
            .prose_only_spellcheck_ranges(
                result.document_id,
                result.revision,
                result.ranges.to_vec(),
            )
            .into();
        // The corrections ride in with the ranges, so every word the right-click menu is allowed to
        // ask about is answered before that menu is opened rather than while it is on screen.
        self.spellcheck_suggestions = result
            .suggestions
            .iter()
            .map(|(word, suggestions)| (word.clone(), suggestions.clone()))
            .collect();
        // ADR-0092: this answer may be for the boundary it missed — the reader typed the space
        // while this pass was in flight. If the caret still sits just behind a flagged word,
        // behind a typed separator, the plan lands now instead of never.
        if let Some(plan) =
            self.system_plan_from(&self.spellcheck_ranges, &self.spellcheck_suggestions, true)
        {
            self.land_system_plan(plan, cx);
        }
        true
    }

    /// Build a suggestion request for the misspelled range containing `offset`.
    ///
    /// Since iteration 73 this is the right-click menu's only entry point: the caret-anchored
    /// `Alt+Enter` popup is gone, and the pointer is what resolves `offset`. The menu resolves it
    /// from the painted rows rather than from the caret, which is exactly what lets a word *away*
    /// from the caret be fixed without moving the caret first.
    ///
    /// The rule it encodes is unchanged: it refuses any offset the last pass did not flag, and it
    /// refuses when the pass has not caught up with the buffer, so the menu's height is exact on its
    /// first paint rather than a placeholder row that disappears a moment later.
    pub(super) fn spell_suggestion_request_at(
        &self,
        offset: usize,
    ) -> Option<SpellSuggestionRequest> {
        if !self.effective_spellcheck() || self.editor_is_historical_preview() {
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

    /// Replace `word` at `source_range` with `replacement`, refusing a stale target.
    ///
    /// This is the **only** choke point a spelling rewrite goes through, so the read-only lock is
    /// checked here rather than at each entry point (handbook §12.1). The caret-anchored `Alt+Enter`
    /// popup used to carry its own copy of that check; it is gone (ADR-0090), and the right-click menu
    /// that remains is not itself gated by the lock — the editor's input handler is not what opens it,
    /// so nothing else would have refused the edit.
    ///
    /// The rest of the guard is the one the right-click menu relies on: the document still has to
    /// exist, still be at the revision the request was made against, and still spell the word at the
    /// remembered range. A range that no longer holds its word is dropped instead of overwriting
    /// whatever moved into its place — which is the whole reason the request carries a revision at all.
    pub(super) fn replace_spelling(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        source_range: &Range<SourceOffset>,
        word: &str,
        replacement: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.editor_is_read_only() {
            self.show_read_only_edit_notice();
            return false;
        }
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
}

/// Re-express a pass's ranges in the coordinates of a text the buffer has since moved to.
///
/// The two texts differ by one edit in the ordinary case, so the answer is a common prefix and a
/// common suffix: every range that ends before the prefix is untouched, every range that starts
/// after the suffix moves by the length change, and every range that overlaps the difference is
/// dropped. Dropping is the honest outcome — the edit may have split, joined or replaced the word
/// the range named, and a range that guesses is worse than no underline for one frame.
///
/// Returns the input unchanged when the texts are equal, which is the common case for a pass that
/// landed on the revision it was asked about.
pub(crate) fn rebase_ranges_by_text(
    old: &str,
    new: &str,
    ranges: &[std::ops::Range<SourceOffset>],
) -> Vec<std::ops::Range<SourceOffset>> {
    if old == new {
        return ranges.to_vec();
    }
    let (prefix, suffix) = crate::spellcheck::common_affixes_for_rebase(old, new);
    let old_end = old.len().saturating_sub(suffix);
    let new_end = new.len().saturating_sub(suffix);
    let delta = new_end as isize - old_end as isize;
    ranges
        .iter()
        .filter_map(|range| {
            if range.end.0 <= prefix {
                Some(range.clone())
            } else if range.start.0 >= old_end {
                let start = (range.start.0 as isize + delta).max(0) as usize;
                let end = (range.end.0 as isize + delta).max(0) as usize;
                (start < end && end <= new.len()).then_some(SourceOffset(start)..SourceOffset(end))
            } else {
                None
            }
        })
        .collect()
}

/// The corrections a rebased answer may still offer: one entry per word a range names, first
/// occurrence first, and nothing for a word no range names any more.
fn suggestions_for_ranges(
    source: &str,
    ranges: &[std::ops::Range<SourceOffset>],
    entries: impl Iterator<Item = (String, Arc<[String]>)>,
) -> HashMap<String, Arc<[String]>> {
    let mut by_word = entries.collect::<HashMap<_, _>>();
    let mut kept = HashMap::new();
    for range in ranges {
        let Some(word) = source.get(range.start.0..range.end.0) else {
            continue;
        };
        let key = word.to_lowercase();
        if kept.contains_key(&key) {
            continue;
        }
        if let Some(list) = by_word.remove(&key) {
            kept.insert(key, list);
        }
    }
    kept
}
