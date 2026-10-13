//! A feature slice of `impl WorkspaceWindow`, moved out of `window.rs` in iteration 69 (plan phase 3).
//!
//! The methods are moved verbatim. Inherent methods resolve by type, so a method left in
//! `mod.rs` is still callable from here; only what the parent calls back carries `pub(super)`.

use super::*;

impl WorkspaceWindow {
    pub(super) fn dispatch_git_rename_operation(
        &mut self,
        from: VaultRelativePath,
        to: VaultRelativePath,
    ) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            self.show_notice("Git is no longer ready; rename was not started");
            return;
        }
        if self.git.operation_in_flight || self.git_rename_in_flight.is_some() {
            self.show_notice("Another Git operation is already running");
            return;
        }

        let generation = self.git.next_generation();
        let request = GitRequest::RenameFile {
            generation,
            from: from.0.to_string(),
            to: to.0.to_string(),
        };
        if self.git_worker.requests.try_send(request).is_err() {
            self.show_notice("Git worker is busy; rename was not started");
            return;
        }

        self.expected_self_rename = Some(ExpectedSelfRename {
            from: from.clone(),
            to: to.clone(),
            allow_reverse: true,
        });
        self.git.operation_in_flight = true;
        self.git.operation_generation = generation;
        self.git_rename_in_flight = Some(GitRenameInFlight {
            generation,
            from,
            to,
            baseline: self.vault.tree.clone(),
        });
        self.show_notice("Renaming and committing to Git…");
    }

    pub(super) fn step_git_history_preview(&mut self, down: bool, cx: &mut Context<Self>) -> bool {
        if !self.git.history_open || self.git.history_entries.is_empty() {
            return false;
        }
        let current_oid = self.git.preview_loading_oid.as_deref().or_else(|| {
            self.git
                .preview
                .as_ref()
                .map(|preview| preview.commit_oid.as_str())
        });
        let current = current_oid.and_then(|oid| {
            self.git
                .history_entries
                .iter()
                .position(|entry| entry.oid == oid)
        });
        let next = match current {
            Some(index) if down => (index + 1).min(self.git.history_entries.len() - 1),
            Some(index) => index.saturating_sub(1),
            None => 0,
        };
        self.git_history_list.scroll_to(ListOffset {
            item_ix: next,
            offset_in_item: px(0.0),
        });
        let oid = self.git.history_entries[next].oid.clone();
        self.request_git_preview(oid, false, cx);
        true
    }

    pub(super) fn close_git_preview(&mut self) -> bool {
        let source_line = self
            .vault
            .active_document
            .map(|document_id| self.current_editor_top_source_line(document_id));
        let changed = self.git.preview.take().is_some()
            || self.git.preview_loading_oid.take().is_some()
            || self.git.restore_after_preview.take().is_some();
        if changed {
            let generation = self.git.next_generation();
            self.git.preview_generation = generation;
            self.editor.invalidate_projection();
            self.editor_list_document = None;
            self.mouse_selection_anchor = None;
            self.editor.pending_scroll_source_line = source_line;
            self.editor.pending_scroll_line = None;
        }
        self.git.preview_source_line_anchor = None;
        changed
    }

    pub(super) fn reset_git_view_for_navigation(&mut self) {
        self.close_git_preview();
        let generation = self.git.next_generation();
        self.git.status_generation = generation;
        self.git.history_generation = generation;
        self.git.preview_generation = generation;
        self.git.active_status = None;
        self.git.last_status_signature = None;
        self.git.status_refresh_due =
            matches!(self.git.repo_state, GitRepoState::Ready).then(Instant::now);
        self.git.history_open = false;
        self.git.history_loading = false;
        self.git.history_for_document = None;
        self.git.history_for_path = None;
        self.git.history_entries = Arc::from([]);
        self.git.preview_loading_oid = None;
        self.git.restore_after_preview = None;
        self.git.preview_source_line_anchor = None;
    }

    pub(super) fn schedule_git_status_refresh(&mut self) {
        if matches!(self.git.repo_state, GitRepoState::Ready) {
            self.git.last_status_signature = None;
            self.git.status_refresh_due = Some(Instant::now() + GIT_STATUS_DELAY);
        }
    }

    pub(super) fn maybe_dispatch_git_changes(&mut self) -> bool {
        if !matches!(self.git.repo_state, GitRepoState::Ready)
            || self.git.changes_loading
            || self.git.operation_in_flight
        {
            return false;
        }
        let visible = self.sidebar_panel_mode == SidebarPanelMode::GitChanges;
        let due = self
            .git
            .changes_refresh_due
            .is_some_and(|due| Instant::now() >= due);
        if !visible && !due {
            return false;
        }
        if visible && self.git.changes_refresh_due.is_none() {
            self.git.changes_refresh_due = Some(Instant::now());
        }
        if !self
            .git
            .changes_refresh_due
            .is_some_and(|due| Instant::now() >= due)
        {
            return false;
        }
        let generation = self.git.next_generation();
        if self
            .git_worker
            .requests
            .try_send(GitRequest::RefreshChanges { generation })
            .is_ok()
        {
            self.git.changes_generation = generation;
            self.git.changes_loading = true;
            self.git.changes_refresh_due = None;
            true
        } else {
            self.git.changes_refresh_due = Some(Instant::now() + GIT_CHANGES_REFRESH_INTERVAL);
            false
        }
    }

    pub(super) fn maybe_auto_commit_git(&mut self) -> bool {
        let minutes = self.app.settings.git_auto_commit_interval_minutes;
        if minutes == 0 || !matches!(self.git.repo_state, GitRepoState::Ready) {
            self.git.next_auto_commit_due = None;
            return false;
        }
        let now = Instant::now();
        let interval = Duration::from_secs(u64::from(minutes) * 60);
        let due = self.git.next_auto_commit_due.get_or_insert(now + interval);
        if now < *due || self.git.operation_in_flight || self.git.changes_loading {
            return false;
        }
        let generation = self.git.next_generation();
        let request = GitRequest::CommitAll {
            generation,
            message: "InkVault automatic commit".into(),
        };
        if self.git_worker.requests.try_send(request).is_ok() {
            self.git.operation_generation = generation;
            self.git.operation_in_flight = true;
            self.git.next_auto_commit_due = Some(now + interval);
            true
        } else {
            self.git.next_auto_commit_due = Some(now + Duration::from_secs(30));
            false
        }
    }

    fn set_git_change_staged(&mut self, path: String, staged: bool, cx: &mut Context<Self>) {
        if self.git.operation_in_flight || !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        let generation = self.git.next_generation();
        if self
            .git_worker
            .requests
            .try_send(GitRequest::SetStaged {
                generation,
                path,
                staged,
            })
            .is_ok()
        {
            self.git.operation_generation = generation;
            self.git.operation_in_flight = true;
            self.show_notice(if staged {
                "Staging Git change…"
            } else {
                "Unstaging Git change…"
            });
        }
        cx.notify();
    }

    fn commit_git_staged(&mut self, cx: &mut Context<Self>) {
        if self.git.operation_in_flight || !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        let generation = self.git.next_generation();
        if self
            .git_worker
            .requests
            .try_send(GitRequest::CommitStaged {
                generation,
                message: "InkVault staged changes".into(),
            })
            .is_ok()
        {
            self.git.operation_generation = generation;
            self.git.operation_in_flight = true;
            self.show_notice("Committing staged Git changes…");
        }
        cx.notify();
    }

    fn commit_git_all(&mut self, cx: &mut Context<Self>) {
        if self.git.operation_in_flight || !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        let generation = self.git.next_generation();
        if self
            .git_worker
            .requests
            .try_send(GitRequest::CommitAll {
                generation,
                message: "InkVault changes".into(),
            })
            .is_ok()
        {
            self.git.operation_generation = generation;
            self.git.operation_in_flight = true;
            self.show_notice("Committing Git changes…");
        }
        cx.notify();
    }

    fn commit_git_change(&mut self, path: String, cx: &mut Context<Self>) {
        if self.git.operation_in_flight || !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        let generation = self.git.next_generation();
        let message = path
            .rsplit('/')
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("InkVault change")
            .to_owned();
        if self
            .git_worker
            .requests
            .try_send(GitRequest::CommitChange {
                generation,
                path,
                message,
            })
            .is_ok()
        {
            self.git.operation_generation = generation;
            self.git.operation_in_flight = true;
            self.show_notice("Committing Git file…");
        }
        cx.notify();
    }

    pub(super) fn maybe_dispatch_git_status(&mut self) -> bool {
        if !matches!(self.git.repo_state, GitRepoState::Ready)
            || self.git.operation_in_flight
            || self.editor_is_historical_preview()
        {
            return false;
        }
        if self
            .git
            .status_refresh_due
            .is_some_and(|due| Instant::now() < due)
        {
            return false;
        }
        let Some(document_id) = self.vault.active_document else {
            self.git.active_status = None;
            self.git.last_status_signature = None;
            return false;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return false;
        };
        if !matches!(document.disk.save_state, SaveState::Clean) {
            return false;
        }
        let revision = document.editor.revision();
        let path = document.relative_path.0.to_string();
        let signature = (document_id, revision, path.clone());
        if self.git.last_status_signature.as_ref() == Some(&signature)
            && self.git.status_refresh_due.is_none()
        {
            return false;
        }
        let generation = self.git.next_generation();
        let request = GitRequest::StatusFile {
            generation,
            document_id,
            path,
            document_revision: revision,
        };
        if self.git_worker.requests.try_send(request).is_ok() {
            self.git.status_generation = generation;
            self.git.last_status_signature = Some(signature);
            self.git.status_refresh_due = None;
            true
        } else {
            false
        }
    }

    pub(super) fn apply_git_result(&mut self, result: GitResult, cx: &mut Context<Self>) {
        match result {
            GitResult::RepoState { generation, state } => {
                if generation != self.git.repo_generation {
                    return;
                }
                self.git.operation_in_flight = false;
                self.git.repo_state = state.clone();
                self.git.error = match &state {
                    GitRepoState::Error(message) | GitRepoState::Unavailable(message) => {
                        Some(message.clone())
                    }
                    _ => None,
                };
                self.git.clear_file_state();
                if matches!(state, GitRepoState::Ready) {
                    self.git.status_refresh_due = Some(Instant::now());
                    self.git.changes_refresh_due = Some(Instant::now());
                    self.git.next_auto_commit_due = None;
                    self.show_notice("Git repository ready");
                } else if self.sidebar_panel_mode == SidebarPanelMode::GitChanges {
                    self.sidebar_panel_mode = SidebarPanelMode::Tree;
                }
            }
            GitResult::Status {
                generation,
                document_id,
                path,
                document_revision,
                status,
            } => {
                if generation != self.git.status_generation {
                    return;
                }
                let current_matches = self.vault.active_document == Some(document_id)
                    && self
                        .vault
                        .documents
                        .get(&document_id)
                        .is_some_and(|document| {
                            document.relative_path.0.as_str() == path
                                && document.editor.revision() == document_revision
                                && matches!(document.disk.save_state, SaveState::Clean)
                        });
                if !current_matches {
                    return;
                }
                match status {
                    Ok(status) => {
                        self.git.error = None;
                        self.git.active_status = Some(ActiveGitFileStatus {
                            document_id,
                            path,
                            document_revision,
                            status,
                        });
                    }
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.show_notice(format!("Git status: {message}"));
                    }
                }
            }
            GitResult::Commit {
                generation,
                document_id,
                path,
                expected_revision,
                status,
            } => {
                if generation != self.git.operation_generation {
                    return;
                }
                self.git.operation_in_flight = false;
                self.git.pending_commit = None;
                match status {
                    Ok(status) => {
                        let still_same_revision = self
                            .vault
                            .documents
                            .get(&document_id)
                            .is_some_and(|document| {
                                document.relative_path.0.as_str() == path
                                    && document.editor.revision() == expected_revision
                                    && matches!(document.disk.save_state, SaveState::Clean)
                            });
                        if still_same_revision && self.vault.active_document == Some(document_id) {
                            self.git.active_status = Some(ActiveGitFileStatus {
                                document_id,
                                path: path.clone(),
                                document_revision: expected_revision,
                                status,
                            });
                        } else {
                            self.schedule_git_status_refresh();
                        }
                        self.git.history_cache.remove(&path);
                        self.show_notice("Committed active note to Git");
                        if self.git.history_open && self.vault.active_document == Some(document_id)
                        {
                            self.request_git_history(cx);
                        }
                    }
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.show_notice(format!("Git commit failed: {message}"));
                    }
                }
            }
            GitResult::Changes {
                generation,
                result,
                notice,
            } => {
                if generation != self.git.changes_generation
                    && generation != self.git.operation_generation
                {
                    return;
                }
                if generation == self.git.changes_generation {
                    self.git.changes_loading = false;
                }
                if generation == self.git.operation_generation {
                    self.git.operation_in_flight = false;
                }
                match result {
                    Ok(changes) => {
                        self.git.error = None;
                        self.git.changes = changes.into();
                        if self.git_changes_list.item_count() != self.git.changes.len() {
                            self.git_changes_list.reset(self.git.changes.len());
                        }
                        if self.sidebar_panel_mode == SidebarPanelMode::GitChanges {
                            self.git.changes_refresh_due =
                                Some(Instant::now() + GIT_CHANGES_REFRESH_INTERVAL);
                        }
                        self.schedule_git_status_refresh();
                        self.git.history_cache.clear();
                        if let Some(notice) = notice {
                            self.show_notice(notice);
                        }
                    }
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.show_notice(format!("Git changes: {message}"));
                        self.git.changes_refresh_due =
                            Some(Instant::now() + GIT_CHANGES_REFRESH_INTERVAL);
                    }
                }
            }
            GitResult::History {
                generation,
                document_id,
                path,
                entries,
            } => {
                let current_matches = self.vault.active_document == Some(document_id)
                    && self
                        .vault
                        .documents
                        .get(&document_id)
                        .is_some_and(|document| document.relative_path.0.as_str() == path);
                if generation != self.git.history_generation || !current_matches {
                    return;
                }
                self.git.history_loading = false;
                match entries {
                    Ok(entries) => {
                        self.git.error = None;
                        let entries: Arc<[crate::git::GitHistoryEntry]> = entries.into();
                        self.git.history_cache.insert(path.clone(), entries.clone());
                        self.git.history_entries = entries;
                        self.git.history_for_document = Some(document_id);
                        self.git.history_for_path = Some(path);
                        if self.git_history_list.item_count() != self.git.history_entries.len() {
                            self.git_history_list.reset(self.git.history_entries.len());
                        }
                    }
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.show_notice(format!("Git history: {message}"));
                    }
                }
            }
            GitResult::HistoricalFile {
                generation,
                document_id,
                path,
                commit_oid,
                source,
            } => {
                let current_matches = self.vault.active_document == Some(document_id)
                    && self
                        .vault
                        .documents
                        .get(&document_id)
                        .is_some_and(|document| document.relative_path.0.as_str() == path);
                if generation != self.git.preview_generation || !current_matches {
                    return;
                }
                self.git.preview_loading_oid = None;
                match source {
                    Ok(source) => {
                        let restore_now =
                            self.git.restore_after_preview.as_deref() == Some(commit_oid.as_str());
                        let committed_at = self
                            .git
                            .history_entries
                            .iter()
                            .find(|entry| entry.oid == commit_oid)
                            .map(|entry| entry.committed_at.clone());
                        self.git.preview = Some(HistoricalPreview {
                            document_id,
                            path,
                            commit_oid: commit_oid.clone(),
                            committed_at,
                            source: Arc::<str>::from(source),
                        });
                        let source_line_anchor = self.git.preview_source_line_anchor.take();
                        self.editor.invalidate_projection();
                        self.editor_list_document = None;
                        self.editor.pending_scroll_source_line = source_line_anchor;
                        self.editor.pending_scroll_line = None;
                        if restore_now {
                            self.git.preview_source_line_anchor = source_line_anchor;
                            self.git.restore_after_preview = None;
                            self.restore_git_preview(cx);
                        }
                    }
                    Err(message) => {
                        self.git.restore_after_preview = None;
                        self.git.error = Some(message.clone());
                        self.show_notice(format!("Git preview: {message}"));
                    }
                }
            }
            GitResult::HasHistory {
                generation,
                path,
                has_history,
            } => {
                let Some(pending) = self.pending_git_rename.as_ref() else {
                    return;
                };
                if generation != pending.generation || path != pending.from.0.as_str() {
                    return;
                }
                match has_history {
                    Ok(true) => {
                        if let Some(pending) = self.pending_git_rename.as_mut() {
                            pending.checking = false;
                        }
                        self.git.error = None;
                        self.show_notice("Git history found; choose how to rename the file");
                    }
                    Ok(false) => {
                        let pending = self
                            .pending_git_rename
                            .take()
                            .expect("Git rename preflight matched pending state");
                        self.git.error = None;
                        let focus_editor = pending.focus_editor_after_commit;
                        self.begin_file_operation(FileOperationKind::Rename {
                            from: pending.from,
                            new_stem: pending.new_stem,
                        });
                        if focus_editor {
                            self.focus_editor_body_start();
                        }
                    }
                    Err(message) => {
                        let pending = self
                            .pending_git_rename
                            .take()
                            .expect("Git rename preflight matched pending state");
                        self.restore_git_rename_edit(pending);
                        self.git.error = Some(message.clone());
                        self.show_notice(format!(
                            "Git history check failed; rename was not started ({message})"
                        ));
                    }
                }
            }
            GitResult::RenameFile {
                generation,
                from,
                to,
                result,
            } => {
                let Some(in_flight) = self.git_rename_in_flight.as_ref() else {
                    return;
                };
                if generation != in_flight.generation
                    || from != in_flight.from.0.as_str()
                    || to != in_flight.to.0.as_str()
                {
                    return;
                }
                let in_flight = self
                    .git_rename_in_flight
                    .take()
                    .expect("Git rename result matched in-flight state");
                self.git.operation_in_flight = false;
                match result {
                    Ok(()) => {
                        self.git.error = None;
                        self.git.active_status = None;
                        self.git.last_status_signature = None;
                        self.git.history_cache.remove(in_flight.from.0.as_str());
                        self.git.history_cache.remove(in_flight.to.0.as_str());
                        self.git.history_entries = Arc::from([]);
                        self.git.history_for_document = None;
                        self.git.history_for_path = None;
                        self.git_history_list.reset(0);
                        self.schedule_git_status_refresh();

                        let root = self.vault.root.clone();
                        let tx = self.events_tx.clone();
                        thread::spawn(move || {
                            match full_reconcile_after_rename(
                                &root,
                                &in_flight.baseline,
                                &in_flight.from,
                                &in_flight.to,
                            ) {
                                Ok((tree, deltas)) => {
                                    let _ = tx
                                        .send_blocking(AppEvent::VaultReconciled { tree, deltas });
                                    let _ = tx.send_blocking(AppEvent::OperationSucceeded {
                                        message: format!(
                                            "Renamed to {} and committed the rename to Git",
                                            in_flight.to.file_name()
                                        ),
                                    });
                                }
                                Err(error) => {
                                    let _ = tx.send_blocking(AppEvent::OperationFailed {
                                        message: format!(
                                            "Git rename was committed, but vault refresh failed: {error}"
                                        ),
                                    });
                                }
                            }
                        });
                    }
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.show_notice(format!(
                            "Git rename failed; reconciling the vault state ({message})"
                        ));

                        // The Git command attempts to roll `git mv` back if its commit fails.
                        // Reconcile after that serialized command settles, while keeping the
                        // expected rename echo alive until OperationFailed clears it. This covers
                        // both successful rollback and the actionable partial-failure case.
                        let root = self.vault.root.clone();
                        let tx = self.events_tx.clone();
                        thread::spawn(move || match full_reconcile(&root, &in_flight.baseline) {
                            Ok((tree, deltas)) => {
                                let _ =
                                    tx.send_blocking(AppEvent::VaultReconciled { tree, deltas });
                                let _ = tx.send_blocking(AppEvent::OperationFailed {
                                    message: format!("Git rename failed: {message}"),
                                });
                            }
                            Err(error) => {
                                let _ = tx.send_blocking(AppEvent::OperationFailed {
                                    message: format!(
                                        "Git rename failed: {message}. Vault refresh also failed: {error}"
                                    ),
                                });
                            }
                        });
                    }
                }
            }
        }
    }

    fn initialize_git_repo(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.git.repo_state, GitRepoState::NotRepository)
            || self.git.operation_in_flight
        {
            return;
        }
        let generation = self.git.next_generation();
        self.git.repo_generation = generation;
        self.git.operation_in_flight = true;
        self.git.repo_state = GitRepoState::Probing;
        if self
            .git_worker
            .requests
            .try_send(GitRequest::InitRepo { generation })
            .is_err()
        {
            self.git.operation_in_flight = false;
            self.git.repo_state = GitRepoState::NotRepository;
            self.show_notice("Git worker is busy; try again");
        }
        cx.notify();
    }

    fn restore_git_rename_edit(&mut self, pending: PendingGitRenameDecision) {
        if self.vault.tree.by_path(&pending.from).is_none() {
            return;
        }
        let cursor = pending.new_stem.len();
        self.rename_edit = Some(RenameEdit {
            file_id: pending.file_id,
            relative_path: pending.from,
            original_value: pending.original_value,
            value: pending.new_stem,
            cursor,
            selection_anchor: None,
            surface: pending.surface,
            focus_editor_after_commit: pending.focus_editor_after_commit,
        });
    }

    fn dispatch_git_commit(&mut self, pending: PendingGitCommit, cx: &mut Context<Self>) {
        let generation = self.git.next_generation();
        let file_name = pending
            .path
            .rsplit('/')
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("note.md");
        let request = GitRequest::CommitFile {
            generation,
            document_id: pending.document_id,
            path: pending.path.clone(),
            expected_revision: pending.expected_revision,
            message: file_name.to_owned(),
        };
        if self.git_worker.requests.try_send(request).is_ok() {
            self.git.operation_generation = generation;
            self.git.operation_in_flight = true;
            self.git.pending_commit = None;
            self.show_notice("Committing active note…");
        } else {
            self.git.pending_commit = None;
            self.show_notice("Git worker is busy; try commit again");
        }
        cx.notify();
    }

    fn request_git_commit(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.git.repo_state, GitRepoState::Ready)
            || self.git.operation_in_flight
            || self.editor_is_historical_preview()
        {
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let status_changed = self.git.active_status.as_ref().is_some_and(|active| {
            active.document_id == document_id
                && active.path == document.relative_path.0.as_str()
                && active.document_revision == document.editor.revision()
                && active.status.changed
        });
        if !status_changed && matches!(document.disk.save_state, SaveState::Clean) {
            self.show_notice("No Git changes for the active note");
            cx.notify();
            return;
        }
        if matches!(
            document.disk.save_state,
            SaveState::Conflict { .. } | SaveState::Missing { .. } | SaveState::Error { .. }
        ) {
            self.show_notice("Resolve the note save state before committing");
            cx.notify();
            return;
        }
        let pending = PendingGitCommit {
            document_id,
            path: document.relative_path.0.to_string(),
            expected_revision: document.editor.revision(),
        };
        if matches!(document.disk.save_state, SaveState::Clean)
            && !self.editor.save_in_flight.contains_key(&document_id)
        {
            self.dispatch_git_commit(pending, cx);
            return;
        }
        self.git.pending_commit = Some(pending);
        self.show_notice("Saving the active note before Git commit…");
        if !self.editor.save_in_flight.contains_key(&document_id)
            && !self.queue_save(document_id, SaveIntent::Explicit, None)
        {
            self.git.pending_commit = None;
            self.show_notice("Could not queue the note save before commit");
        }
        cx.notify();
    }

    pub(super) fn advance_pending_git_commit(
        &mut self,
        document_id: DocumentId,
        cx: &mut Context<Self>,
    ) {
        let Some(pending) = self.git.pending_commit.clone() else {
            return;
        };
        if pending.document_id != document_id {
            return;
        }
        let ready = self
            .vault
            .documents
            .get(&document_id)
            .is_some_and(|document| {
                document.relative_path.0.as_str() == pending.path
                    && document.editor.revision() == pending.expected_revision
                    && matches!(document.disk.save_state, SaveState::Clean)
            });
        if ready {
            self.dispatch_git_commit(pending, cx);
        } else {
            self.git.pending_commit = None;
            self.show_notice("New edits arrived; press Commit again when ready");
        }
    }

    fn request_git_history(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let generation = self.git.next_generation();
        let path = document.relative_path.0.to_string();
        let request = GitRequest::HistoryFile {
            generation,
            document_id,
            path: path.clone(),
            limit: GIT_HISTORY_LIMIT,
        };
        if self.git_worker.requests.try_send(request).is_ok() {
            let same_scope = self.git.history_for_document == Some(document_id)
                && self.git.history_for_path.as_deref() == Some(path.as_str());
            self.git.history_generation = generation;
            self.git.history_loading = true;
            self.git.history_for_document = Some(document_id);
            self.git.history_for_path = Some(path.clone());
            if let Some(cached) = self.git.history_cache.get(&path) {
                self.git.history_entries = cached.clone();
                if !same_scope
                    || self.git_history_list.item_count() != self.git.history_entries.len()
                {
                    self.git_history_list.reset(self.git.history_entries.len());
                }
            } else if !same_scope {
                self.git.history_entries = Arc::from([]);
                self.git_history_list.reset(0);
            }
        } else {
            self.git.history_loading = false;
            self.show_notice("Git worker is busy; history will not refresh yet");
        }
        cx.notify();
    }

    fn toggle_git_history(&mut self, cx: &mut Context<Self>) {
        if self.git.history_open {
            self.git.history_open = false;
            self.close_git_preview();
        } else {
            self.git.history_open = true;
            self.request_git_history(cx);
        }
        cx.notify();
    }

    fn request_git_preview(
        &mut self,
        commit_oid: String,
        restore_after_load: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        self.git.preview_source_line_anchor =
            Some(self.current_editor_top_source_line(document_id));
        if restore_after_load
            && self.git.preview.as_ref().is_some_and(|preview| {
                preview.document_id == document_id
                    && preview.path == document.relative_path.0.as_str()
                    && preview.commit_oid == commit_oid
            })
        {
            self.restore_git_preview(cx);
            return;
        }
        let generation = self.git.next_generation();
        let current_path = document.relative_path.0.to_string();
        let historical_path = self
            .git
            .history_entries
            .iter()
            .find(|entry| entry.oid == commit_oid)
            .map(|entry| entry.historical_path.clone())
            .filter(|path| !path.is_empty())
            .unwrap_or_else(|| current_path.clone());
        let request = GitRequest::ReadHistoricalFile {
            generation,
            document_id,
            path: current_path,
            historical_path,
            commit_oid: commit_oid.clone(),
        };
        if self.git_worker.requests.try_send(request).is_ok() {
            self.git.preview_generation = generation;
            self.git.preview_loading_oid = Some(commit_oid.clone());
            self.git.restore_after_preview = restore_after_load.then_some(commit_oid);
        } else {
            self.show_notice("Git worker is busy; preview could not be loaded");
        }
        cx.notify();
    }

    fn restore_git_preview(&mut self, cx: &mut Context<Self>) {
        let source_line_anchor = self.git.preview_source_line_anchor.take().or_else(|| {
            self.vault
                .active_document
                .map(|document_id| self.current_editor_top_source_line(document_id))
        });
        let Some(preview) = self.git.preview.take() else {
            return;
        };
        let current_matches = self.vault.active_document == Some(preview.document_id)
            && self
                .vault
                .documents
                .get(&preview.document_id)
                .is_some_and(|document| document.relative_path.0.as_str() == preview.path);
        if !current_matches {
            return;
        }
        let restored_at = preview
            .committed_at
            .as_deref()
            .map(git_history_date_label)
            .unwrap_or_else(|| "unknown date".to_owned());
        let Some(document) = self.vault.documents.get_mut(&preview.document_id) else {
            return;
        };
        match document.editor.replace_all_as_transaction(&preview.source) {
            Ok(_) => {
                document.mark_edited();
                self.editor
                    .dirty_since
                    .insert(preview.document_id, Instant::now());
                self.editor.invalidate_projection();
                self.editor_list_document = None;
                self.editor.pending_scroll_source_line = source_line_anchor;
                self.editor.pending_scroll_line = None;
                self.sync_reveal_to_active_cursor();
                self.git.last_status_signature = None;
                self.git.active_status = None;
                self.git.history_open = false;
                self.git.history_loading = false;
                self.git.history_for_document = None;
                self.git.history_for_path = None;
                self.git.preview_loading_oid = None;
                self.git.restore_after_preview = None;
                let generation = self.git.next_generation();
                self.git.preview_generation = generation;
                self.show_notice(format!(
                    "Restored Git version from {restored_at}; not committed"
                ));
            }
            Err(error) => {
                self.git.preview = Some(preview);
                self.show_notice(format!("Could not restore Git revision: {error}"));
            }
        }
        cx.notify();
    }

    fn show_git_changes(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        self.search.mode = SearchMode::None;
        self.read_aloud_settings_open = false;
        self.sidebar_panel_mode = SidebarPanelMode::GitChanges;
        self.git.changes_refresh_due = Some(Instant::now());
        self.set_sidebar_visible(true, cx);
    }

    pub(super) fn render_git_changes_sidebar(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let changes = self.git.changes.clone();
        if self.git_changes_list.item_count() != changes.len() {
            self.git_changes_list.reset(changes.len());
        }
        let staged_count = changes.iter().filter(|change| change.staged).count();
        let operation_in_flight = self.git.operation_in_flight;
        let row_text_size = ui_text_px(&self.app.settings, 10.5);
        let weak = cx.weak_entity();
        let rows = changes.clone();
        let list_view = list(
            self.git_changes_list.clone(),
            move |index, _window, _app| {
                // The list's item count is spliced from `self.git.changes` and this closure reads a
                // clone of it. A commit replaces `git.changes` from the worker result, so the count
                // and this snapshot can disagree for exactly one frame -- and a raw index is a panic
                // inside paint when they do, which is the crash reported after a commit. Degrade to
                // an empty row of the right height instead, the same rule the editor, search and
                // transform-preview lists already follow.
                let Some(change) = rows.get(index) else {
                    return div().h(rems(34.0 / 16.0)).w_full().into_any_element();
                };
                let path = change.path.clone();
                let status = if change.untracked {
                    "U".to_owned()
                } else if change.staged && change.unstaged {
                    "S+M".to_owned()
                } else if change.staged {
                    "S".to_owned()
                } else {
                    "M".to_owned()
                };
                let stage_path = path.clone();
                let commit_path = path.clone();
                let open_path = path.clone();
                let stage_weak = weak.clone();
                let commit_weak = weak.clone();
                let open_weak = weak.clone();
                let staged = change.staged;
                div()
                    .id(("git-change-row", index))
                    .w_full()
                    .min_h(rems(34.0 / 16.0))
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_size(row_text_size)
                    .hover(|style| style.bg(BG_HOVER))
                    .child(
                        div()
                            .w(rems(28.0 / 16.0))
                            .flex_none()
                            .text_color(if staged { SUCCESS } else { TEXT_MUTED })
                            .child(status),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("git-change-open-{index}")))
                            .min_w(rems(0.0 / 16.0))
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .cursor_pointer()
                            .text_color(TEXT_CHROME)
                            .on_click(move |_, window, app| {
                                let _ = open_weak.update(app, |this, cx| {
                                    let relative = VaultRelativePath(open_path.clone().into());
                                    if let Some(file_id) =
                                        this.vault.tree.by_path(&relative).map(|node| node.id)
                                    {
                                        this.on_tree_click(file_id, window, cx);
                                    }
                                });
                            })
                            .child(path.clone()),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("git-change-stage-{index}")))
                            .size(rems(24.0 / 16.0))
                            .rounded_sm()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .text_color(TEXT_MUTED)
                            .hover(|style| style.bg(BG_SELECTED).text_color(TEXT))
                            .when(!operation_in_flight, |button| {
                                button.on_click(move |_, _, app| {
                                    let _ = stage_weak.update(app, |this, cx| {
                                        this.set_git_change_staged(stage_path.clone(), !staged, cx);
                                    });
                                })
                            })
                            .child(if staged { "−" } else { "+" }),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("git-change-commit-{index}")))
                            .h(rems(24.0 / 16.0))
                            .px_2()
                            .rounded_sm()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .text_size(px(9.5))
                            .text_color(TEXT_MUTED)
                            .hover(|style| style.bg(BG_SELECTED).text_color(TEXT))
                            .when(!operation_in_flight, |button| {
                                button.on_click(move |_, _, app| {
                                    let _ = commit_weak.update(app, |this, cx| {
                                        this.commit_git_change(commit_path.clone(), cx);
                                    });
                                })
                            })
                            .child("Commit"),
                    )
                    .into_any_element()
            },
        )
        .w_full()
        .h_full();

        let summary = if changes.is_empty() {
            if self.git.changes_loading {
                "Refreshing changes…".to_owned()
            } else {
                "Working tree clean".to_owned()
            }
        } else {
            format!("{} changed · {} staged", changes.len(), staged_count)
        };
        let button = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .h(rems(28.0 / 16.0))
                .px_3()
                .rounded_md()
                .border_1()
                .border_color(BORDER)
                .flex()
                .items_center()
                .justify_center()
                .text_size(ui_text_px(&self.app.settings, 10.5))
                .text_color(if operation_in_flight {
                    TEXT_MUTED
                } else {
                    TEXT
                })
                .when(!operation_in_flight, |control| {
                    control.cursor_pointer().hover(|style| style.bg(BG_HOVER))
                })
                .child(label)
        };

        div()
            .size_full()
            .bg(BG_SIDEBAR)
            .flex()
            .flex_col()
            .child(
                div()
                    .h(rems(SIDEBAR_TOOLBAR_HEIGHT / 16.0))
                    .flex_none()
                    .px_3()
                    .border_b_1()
                    .border_color(BORDER)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 12.5))
                            .text_color(TEXT)
                            .child("Source Control"),
                    )
                    .child(
                        div()
                            .id("git-changes-refresh")
                            .size(rems(26.0 / 16.0))
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.git.changes_refresh_due = Some(Instant::now());
                                cx.notify();
                            }))
                            .child("↻"),
                    ),
            )
            .child(
                div()
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(BORDER)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 10.5))
                            .text_color(TEXT_MUTED)
                            .child(summary),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(button("git-commit-staged", "Commit staged").when(
                                staged_count > 0 && !operation_in_flight,
                                |control| {
                                    control.on_click(
                                        cx.listener(|this, _, _, cx| this.commit_git_staged(cx)),
                                    )
                                },
                            ))
                            .child(button("git-commit-all", "Commit all").when(
                                !changes.is_empty() && !operation_in_flight,
                                |control| {
                                    control.on_click(
                                        cx.listener(|this, _, _, cx| this.commit_git_all(cx)),
                                    )
                                },
                            )),
                    ),
            )
            .child(div().flex_1().min_h(rems(0.0 / 16.0)).child(list_view))
            .when_some(self.git.error.clone(), |panel, error| {
                panel.child(
                    div()
                        .flex_none()
                        .px_3()
                        .py_2()
                        .border_t_1()
                        .border_color(BORDER)
                        .text_size(ui_text_px(&self.app.settings, 10.0))
                        .text_color(ERROR)
                        .child(error),
                )
            })
    }

    pub(super) fn render_git_sidebar_callout(&self, cx: &mut Context<Self>) -> Option<gpui::Div> {
        let (message, action) = match &self.git.repo_state {
            GitRepoState::NotRepository => (
                "Version history is available with Git. Initialize this vault?".to_owned(),
                true,
            ),
            GitRepoState::InheritedRepository { top_level } => (
                format!(
                    "This vault is inside another Git repository ({}). One-click Git is disabled for safety.",
                    top_level.display()
                ),
                false,
            ),
            GitRepoState::Unavailable(message) | GitRepoState::Error(message) => {
                (format!("Git unavailable: {message}"), false)
            }
            GitRepoState::Probing | GitRepoState::Ready => return None,
        };
        let mut row = div()
            .mx_2()
            .mb_2()
            .p_2()
            .rounded_md()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .flex()
            .flex_col()
            .gap_2()
            .text_size(ui_text_px(&self.app.settings, 10.5))
            .text_color(TEXT_MUTED)
            .child(message);
        if action {
            row = row.child(
                div()
                    .id("git-init-vault")
                    .h(rems(28.0 / 16.0))
                    .px_3()
                    .rounded_md()
                    .bg(BG_TAB)
                    .border_1()
                    // The Git family speaks the theme's accent, not the link role. A hyperlink
                    // colour means "this text is a link you can open", which no Git control is; the
                    // accent is the role the rest of the shell already uses for "this is the
                    // live/primary one of these" (the bottom bar's active toggles, the editor focus
                    // control).
                    .border_color(ACCENT)
                    .text_color(ACCENT)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(cx.listener(|this, _, _, cx| this.initialize_git_repo(cx)))
                    .child(if self.git.operation_in_flight {
                        "Initializing…"
                    } else {
                        "Initialize Git"
                    }),
            );
        }
        Some(row)
    }

    pub(super) fn rail_git_changes_button(
        &self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let item = ActivityRailItem {
            section: ActivityRailSection::System,
            key: "git-changes".into(),
        };
        let active =
            self.app.sidebar_visible && self.sidebar_panel_mode == SidebarPanelMode::GitChanges;
        self.rail_button(
            "rail-git-changes",
            active,
            item,
            cx,
            |color| icons::icon(icons::GIT_BRANCH, RAIL_ICON_SIZE, color),
            |this, _, cx| this.show_git_changes(cx),
        )
    }

    pub(super) fn render_git_navigation_controls(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut controls = div().flex_none().flex().items_center().gap_1();
        if !matches!(self.git.repo_state, GitRepoState::Ready)
            || self.vault.active_document.is_none()
        {
            return controls;
        }

        let changed = self.active_git_file_changed();
        let preview = self.editor_is_historical_preview();
        // The accent, not the link role: a changed file is the theme's own "this is the live one",
        // and a historical preview keeps the warning colour because "you are looking at the past" is
        // a different statement that must not be folded into the accent.
        let history_color = if preview {
            WARNING
        } else if changed {
            ACCENT
        } else {
            TEXT_MUTED
        };
        let history_active = self.git.history_open;
        controls = controls.child(
            div()
                .id("git-history-toggle")
                .w(rems(TOPBAR_CONTROL_WIDTH / 16.0))
                .h(rems(TOPBAR_CONTROL_HEIGHT / 16.0))
                .rounded_sm()
                .when(history_active, |button| {
                    button.border_1().border_color(ACCENT.with_alpha(0.42))
                })
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(|this, _, _, cx| this.toggle_git_history(cx)))
                .child(icons::icon(
                    icons::GIT_BRANCH,
                    TOPBAR_ICON_SIZE,
                    history_color,
                )),
        );

        if preview {
            let preview_label = self
                .git
                .preview
                .as_ref()
                .and_then(|preview| preview.committed_at.as_deref())
                .map(git_history_date_label)
                .map_or_else(|| "PREVIEW".to_owned(), |date| format!("PREVIEW · {date}"));
            controls = controls.child(
                div()
                    .h(rems(24.0 / 16.0))
                    .px_2()
                    .rounded_sm()
                    .bg(BG_SELECTED)
                    .flex()
                    .items_center()
                    .text_size(ui_text_px(&self.app.settings, 9.5))
                    .text_color(WARNING)
                    .child(preview_label),
            );
        }
        controls
    }

    fn active_git_file_changed(&self) -> bool {
        self.git.active_status.as_ref().is_some_and(|active| {
            self.vault.active_document == Some(active.document_id)
                && self
                    .vault
                    .documents
                    .get(&active.document_id)
                    .is_some_and(|document| {
                        document.relative_path.0.as_str() == active.path
                            && document.editor.revision() == active.document_revision
                    })
                && active.status.changed
        })
    }

    pub(super) fn render_git_history_popup(
        &mut self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        if !self.git.history_open || !matches!(self.git.repo_state, GitRepoState::Ready) {
            return div().id("git-history-popup-empty");
        }

        let active_history_path = self.vault.active_document.and_then(|document_id| {
            self.vault
                .documents
                .get(&document_id)
                .map(|document| (document_id, document.relative_path.0.as_str()))
        });
        let history_scope_matches = active_history_path.is_some_and(|(document_id, path)| {
            self.git.history_for_document == Some(document_id)
                && self.git.history_for_path.as_deref() == Some(path)
        });
        let max_visible_rows = 5usize;
        let row_height = 38.0;
        let visible_rows = self.git.history_entries.len().clamp(1, max_visible_rows);
        let list_height = row_height * visible_rows as f32;

        let rows = if !history_scope_matches {
            div()
                .h(px(list_height))
                .px_3()
                .flex()
                .items_center()
                .text_size(ui_text_px(&self.app.settings, 11.5))
                .text_color(TEXT_MUTED)
                .child("History scope changed; reopen Git history for this note.")
                .into_any_element()
        } else if self.git.history_entries.is_empty() {
            div()
                .h(px(list_height))
                .px_3()
                .flex()
                .items_center()
                .text_size(ui_text_px(&self.app.settings, 11.5))
                .text_color(TEXT_MUTED)
                .child(if self.git.history_loading {
                    "Loading Git history…"
                } else {
                    "No commits for this note yet."
                })
                .into_any_element()
        } else {
            if self.git_history_list.item_count() != self.git.history_entries.len() {
                self.git_history_list.reset(self.git.history_entries.len());
            }
            let entries = self.git.history_entries.clone();
            let selected_oid = self
                .git
                .preview
                .as_ref()
                .map(|preview| preview.commit_oid.clone());
            let loading_oid = self.git.preview_loading_oid.clone();
            let settings = self.app.settings.clone();
            let weak = cx.weak_entity();
            list(
                self.git_history_list.clone(),
                move |index, _window, _app| {
                    // Same rule as the change list: the count is spliced from `history_entries` and
                    // this closure reads a clone of it, and a commit result replaces that snapshot
                    // from the worker. Degrade instead of indexing.
                    let Some(entry) = entries.get(index).cloned() else {
                        return div().h(px(row_height)).w_full().into_any_element();
                    };
                    let oid_for_preview = entry.oid.clone();
                    let oid_for_restore = entry.oid.clone();
                    let selected = selected_oid.as_deref() == Some(entry.oid.as_str());
                    let loading = loading_oid.as_deref() == Some(entry.oid.as_str());
                    let active = selected || loading;
                    let stats = if entry.binary {
                        "binary".to_owned()
                    } else {
                        format!("+{}  -{}", entry.added, entry.deleted)
                    };
                    let preview_weak = weak.clone();
                    let restore_weak = weak.clone();
                    div()
                        .id(SharedString::from(format!("git-history-row-{index}")))
                        .w_full()
                        .h(px(row_height))
                        .px_2()
                        .rounded_md()
                        .bg(if active { BG_SELECTED } else { BG_TAB })
                        .cursor_pointer()
                        .hover(|style| style.bg(BG_HOVER))
                        .flex()
                        .items_center()
                        .gap_2()
                        .on_click(move |_, _, app| {
                            let _ = preview_weak.update(app, |this, cx| {
                                this.request_git_preview(oid_for_preview.clone(), false, cx);
                            });
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w(rems(0.0 / 16.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(ui_text_px(&settings, 10.5))
                                .text_color(if active { TEXT } else { TEXT_CHROME })
                                .child(if loading {
                                    "Loading…".to_owned()
                                } else {
                                    git_history_date_label(&entry.committed_at)
                                }),
                        )
                        .child(
                            div()
                                .ml_auto()
                                .flex_none()
                                .min_w(rems(112.0 / 16.0))
                                .flex()
                                .items_center()
                                .justify_end()
                                .gap_2()
                                .text_size(ui_text_px(&settings, 9.5))
                                .text_color(TEXT_MUTED)
                                .child(stats)
                                .child(
                                    div()
                                        .id(SharedString::from(format!(
                                            "git-history-restore-{index}"
                                        )))
                                        .size(rems(26.0 / 16.0))
                                        .flex_none()
                                        .rounded_sm()
                                        .cursor_pointer()
                                        .hover(|style| style.bg(BG_SELECTED))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_click(move |_, _, app| {
                                            app.stop_propagation();
                                            let _ = restore_weak.update(app, |this, cx| {
                                                this.request_git_preview(
                                                    oid_for_restore.clone(),
                                                    true,
                                                    cx,
                                                );
                                            });
                                        })
                                        .child(icons::icon(icons::PLAY, 14.0, ACCENT)),
                                ),
                        )
                        .into_any_element()
                },
            )
            .h(px(list_height))
            .w_full()
            .into_any_element()
        };

        let show_history_scrollbar =
            history_scope_matches && self.git.history_entries.len() > max_visible_rows;
        let history_scrollbar =
            show_history_scrollbar.then(|| self.render_scrollbar(ScrollbarKind::GitHistory, cx));
        let rows = div()
            .id("git-history-list-surface")
            .relative()
            .w_full()
            .h(px(list_height))
            .flex_none()
            .child(rows)
            .when_some(history_scrollbar, |surface, scrollbar| {
                surface.child(scrollbar)
            })
            .into_any_element();

        let history_range = if history_scope_matches && !self.git.history_entries.is_empty() {
            let newest = self
                .git
                .history_entries
                .first()
                .map(|entry| git_history_day_label(&entry.committed_at));
            let oldest = self
                .git
                .history_entries
                .last()
                .map(|entry| git_history_day_label(&entry.committed_at));
            oldest.zip(newest).map(|(oldest, newest)| {
                if oldest == newest {
                    oldest
                } else {
                    format!("{oldest} — {newest}")
                }
            })
        } else {
            None
        };
        let read_only = self.editor_is_read_only();
        // Git sits in the right-hand document control cluster, and the popup hangs from the same edge so
        // opening or closing the sidebar cannot move it back over the legacy left toolbar area. Iteration
        // 57 left exactly two controls to Git's right — the document ellipsis and the focus control — so
        // the offset is those two boxes, the gap between them and the bar's right padding.
        let git_popup_right = EDITOR_TOOLBAR_HORIZONTAL_PADDING
            + TOPBAR_CONTROL_WIDTH
            + EDITOR_TOOLBAR_CONTROL_GAP
            + TOPBAR_CONTROL_WIDTH
            + EDITOR_TOOLBAR_CONTROL_GAP;
        // The popup hangs from the Git icon, not from the top of the editor column: its `top` is the top
        // bar's own height plus the gap, with **no** tab-strip term. The tab strip is a sibling of the
        // top bar and the popup paints after the whole shell (see the overlay order in `render`), so a
        // popup that started below the strip left the reader's eye travelling down a whole tab row and
        // the popup looked detached from its icon. Overlapping the strip is the intended z-order: the
        // popup is nearer the reader than both the bar and the tabs.
        let popup_top = NORMAL_TOPBAR_HEIGHT + GIT_HISTORY_POPUP_GAP;

        let mut header_actions = div().flex().items_center().gap_1();
        if read_only {
            header_actions = header_actions.child(
                div()
                    .id("git-history-cancel-preview")
                    .h(rems(28.0 / 16.0))
                    .px_2()
                    .rounded_md()
                    .border_1()
                    .border_color(WARNING)
                    .text_color(WARNING)
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .flex()
                    .items_center()
                    .text_size(ui_text_px(&self.app.settings, 10.5))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.editor_is_historical_preview() {
                            this.close_git_preview();
                        }
                        if this.app.settings.reading_mode {
                            this.toggle_reading_mode(cx);
                        } else {
                            cx.notify();
                        }
                    }))
                    .child("Cancel"),
            );
        } else if self.active_git_file_changed() {
            header_actions = header_actions.child(
                div()
                    .id("git-history-commit-now")
                    .h(rems(28.0 / 16.0))
                    .px_2()
                    .rounded_md()
                    .border_1()
                    .border_color(ACCENT)
                    .text_color(ACCENT)
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .flex()
                    .items_center()
                    .text_size(ui_text_px(&self.app.settings, 10.5))
                    .on_click(cx.listener(|this, _, _, cx| this.request_git_commit(cx)))
                    .child(if self.git.operation_in_flight {
                        "Committing…"
                    } else {
                        "Commit now"
                    }),
            );
        }
        header_actions = header_actions.child(
            div()
                .id("git-history-close")
                .size(rems(28.0 / 16.0))
                .rounded_sm()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.git.history_open = false;
                    this.close_git_preview();
                    cx.notify();
                }))
                .child(icons::icon(icons::CLOSE, 13.0, ICON_MUTED)),
        );

        div()
            .id("git-history-popup")
            .absolute()
            .top(rems(popup_top / 16.0))
            .right(rems(git_popup_right / 16.0))
            .w(rems(390.0 / 16.0))
            .rounded_xl()
            .overflow_hidden()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .shadow_lg()
            .occlude()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(rems(44.0 / 16.0))
                    .flex_none()
                    .px_3()
                    .border_b_1()
                    .border_color(BORDER)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .min_w(rems(0.0 / 16.0))
                            .flex_1()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_none()
                                    .text_size(ui_text_px(&self.app.settings, 12.5))
                                    .text_color(TEXT)
                                    .child("Git history"),
                            )
                            .when_some(history_range, |title, range| {
                                title.child(
                                    div()
                                        .min_w(rems(0.0 / 16.0))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_size(ui_text_px(&self.app.settings, 9.0))
                                        .text_color(TEXT_MUTED)
                                        .child(range),
                                )
                            }),
                    )
                    .child(header_actions),
            )
            .child(rows)
            .child(
                div()
                    .h(rems(32.0 / 16.0))
                    .flex_none()
                    .px_3()
                    .border_t_1()
                    .border_color(BORDER)
                    .flex()
                    .items_center()
                    .text_size(ui_text_px(&self.app.settings, 9.0))
                    .text_color(TEXT_MUTED)
                    .child("↑/↓ previews revisions · ▶ restores locally"),
            )
    }

    pub(super) fn render_git_rename_prompt(
        &self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(pending) = self.pending_git_rename.as_ref() else {
            return div().id("git-rename-prompt-empty");
        };
        if pending.checking {
            return div().id("git-rename-prompt-checking");
        }
        let from = pending.from.0.to_string();
        let to = pending.to.0.to_string();
        let button = |id: &'static str| {
            div()
                .id(id)
                .h(rems(34.0 / 16.0))
                .px_4()
                .rounded_md()
                .border_1()
                .border_color(BORDER)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(ui_text_px(&self.app.settings, 11.5))
                .text_color(TEXT)
                .hover(|style| style.bg(BG_HOVER))
        };

        div()
            .id("git-rename-prompt")
            .absolute()
            .top(rems(0.0))
            .right(rems(0.0))
            .bottom(rems(0.0))
            .left(rems(0.0))
            .bg(gpui::rgba(0x00000088))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(rems(590.0 / 16.0))
                    .max_w(rems(590.0 / 16.0))
                    .max_h(rems(520.0 / 16.0))
                    .p_5()
                    .rounded_xl()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex_none()
                            .text_size(ui_text_px(&self.app.settings, 16.0))
                            .text_color(TEXT)
                            .child("This file has Git history"),
                    )
                    .child(
                        div()
                            .id("git-rename-history-scroll")
                            .max_h(rems(260.0 / 16.0))
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.app.settings, 12.0))
                                    .line_height(ui_text_px(&self.app.settings, 18.0))
                                    .text_color(TEXT_MUTED)
                                    .child(
                                        "A plain filesystem rename can make the existing history harder to follow. InkVault can perform the move through Git and create a rename commit, or rename only on disk without touching Git.",
                                    ),
                            )
                            .child(
                                div()
                                    .p_2()
                                    .rounded_md()
                                    .bg(BG_SELECTED)
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_size(ui_text_px(&self.app.settings, 11.0))
                                    .text_color(TEXT_MUTED)
                                    .child(format!("{from}  →  {to}")),
                            ),
                    )
                    .child(
                        div()
                            .mt_2()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(
                                button("git-rename-cancel")
                                    .bg(BG_SELECTED)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.pending_git_rename = None;
                                        this.app.status_message = Some("Rename cancelled".into());
                                        cx.notify();
                                    }))
                                    .child("Cancel"),
                            )
                            .child(
                                button("git-rename-plain")
                                    .bg(BG_SELECTED)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let Some(pending) = this.pending_git_rename.take() else {
                                            return;
                                        };
                                        let focus_editor = pending.focus_editor_after_commit;
                                        this.begin_file_operation(FileOperationKind::Rename {
                                            from: pending.from,
                                            new_stem: pending.new_stem,
                                        });
                                        if focus_editor {
                                            this.focus_editor_body_start();
                                        }
                                        cx.notify();
                                    }))
                                    .child("Rename without Git history"),
                            )
                            .child(
                                button("git-rename-preserve")
                                    .bg(ACCENT)
                                    .border_color(ACCENT)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let Some(pending) = this.pending_git_rename.take() else {
                                            return;
                                        };
                                        let focus_editor = pending.focus_editor_after_commit;
                                        this.begin_file_operation(FileOperationKind::GitRename {
                                            from: pending.from,
                                            to: pending.to,
                                        });
                                        if focus_editor {
                                            this.focus_editor_body_start();
                                        }
                                        cx.notify();
                                    }))
                                    .child("Rename with Git"),
                            ),
                    ),
            )
    }
}
