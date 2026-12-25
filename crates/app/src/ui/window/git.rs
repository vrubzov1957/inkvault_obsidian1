//! A feature slice of `impl WorkspaceWindow`, moved out of `window.rs` in iteration 69 (plan phase 3).
//!
//! The methods are moved verbatim. Inherent methods resolve by type, so a method left in
//! `mod.rs` is still callable from here; only what the parent calls back carries `pub(super)`.

use super::*;
use crate::git::AutoCommitScope;
use crate::git::GitChange;
use crate::git::GitHistoryEntry;
use crate::git::GitNotice;
use crate::git::PlainRenameReason;
use crate::git::TrashAction;
use crate::git::is_git_lfs_missing_error;
use crate::git::is_repository_control_path;
use crate::i18n::{tr, tr_args};

/// Which setup question the file sidebar asks (iteration 104, item 4).
///
/// The **order** is the requirement, not the layout: install Git first, then Git LFS, and only when
/// both answer is a repository recommended — media lives in LFS, so a repository offered without it
/// would be a history that silently omits every picture. Pure, so the ladder is testable without a
/// window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SetupPrompt {
    InstallGit,
    InstallLfs,
    Initialize,
}

fn setup_prompt(state: &GitRepoState, lfs_available: bool) -> Option<SetupPrompt> {
    match state {
        GitRepoState::Missing => Some(SetupPrompt::InstallGit),
        GitRepoState::NotRepository if !lfs_available => Some(SetupPrompt::InstallLfs),
        GitRepoState::NotRepository => Some(SetupPrompt::Initialize),
        // A repository that already exists has nothing to set up; its LFS state is the Settings
        // row's business, where the reader goes to look for it.
        _ => None,
    }
}

impl WorkspaceWindow {
    pub(super) fn dispatch_git_rename_operation(
        &mut self,
        from: VaultRelativePath,
        to: VaultRelativePath,
    ) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            self.show_notice(tr("Git is no longer ready; rename was not started"));
            return;
        }
        if self.git.operation_in_flight || self.git_rename_in_flight.is_some() {
            self.show_notice(tr("Another Git operation is already running"));
            return;
        }

        let generation = self.git.next_generation();
        let request = GitRequest::RenameFile {
            generation,
            from: from.0.to_string(),
            to: to.0.to_string(),
        };
        if self.git_worker.requests.try_send(request).is_err() {
            self.show_notice(tr("Git worker is busy; rename was not started"));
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
        self.show_notice(tr("Renaming and committing to Git…"));
    }

    pub(super) fn step_git_history_preview(&mut self, down: bool, cx: &mut Context<Self>) -> bool {
        if !self.git.history_open {
            return false;
        }
        // The rows **on screen**, not the whole history (iteration 91, item 1). A reader who
        // narrowed the popup steps through what they narrowed it to; stepping onto a row the filter
        // hid would move the highlight to nothing and load a revision they had just excluded.
        let rows = self.git_history_visible_rows();
        if rows.is_empty() {
            return false;
        }
        let current_oid = self.git.preview_loading_oid.as_deref().or_else(|| {
            self.git
                .preview
                .as_ref()
                .map(|preview| preview.commit_oid.as_str())
        });
        let current = current_oid.and_then(|oid| {
            rows.iter().position(|index| {
                self.git
                    .history_entries
                    .get(*index)
                    .is_some_and(|entry| entry.oid == oid)
            })
        });
        let next = match current {
            Some(index) if down => (index + 1).min(rows.len() - 1),
            Some(index) => index.saturating_sub(1),
            None => 0,
        };
        self.git_history_list.scroll_to(ListOffset {
            item_ix: next,
            offset_in_item: px(0.0),
        });
        let Some(entry) = self
            .git
            .history_entries
            .get(rows[next])
            .map(|entry| entry.oid.clone())
        else {
            return false;
        };
        self.request_git_preview(entry, false, cx);
        true
    }

    /// The history entries the popup is showing, as indices into `git.history_entries`.
    ///
    /// One projection for the list, its count, its scrollbar and the arrow keys: the popup's row
    /// count, the row at index *n* and "the row after the selected one" must all be answered by the
    /// same function, or the keys step through one list while the reader looks at another.
    fn git_history_visible_rows(&self) -> Vec<usize> {
        git_history_rows(&self.git.history_entries, &self.git_history_filter.folded())
    }

    /// Take the keyboard away from the popup's filter.
    ///
    /// Called where the reader *closes* the popup. The other dismissals — a click in the editor, a
    /// restore, focus mode — are covered by `filter_accepts_platform_input`, which asks whether the
    /// popup is on screen before it lets the field own the platform input. This is the half that
    /// keeps the flag honest for the surfaces that ask it directly.
    pub(super) fn blur_git_history_filter(&mut self) {
        self.git_history_filter.focused = false;
    }

    /// Close the history popup, and end a historical preview only when one is on screen.
    ///
    /// This is the popup's Cancel (and its close cross). Under read-only the button used to toggle
    /// the *reading mode* instead, so pressing Cancel with no preview changed the shell and left the
    /// popup open — the reader's report (iteration 109, item 3). Closing the popup is the one answer
    /// that is true in every state: with a preview it also returns the note to the working copy;
    /// without one it only takes the popup away. Git history browsing itself is not gated by the
    /// read-only setting: `request_git_preview` writes nothing until the reader asks to restore, and
    /// that restore refuses in read-only through the editor transaction.
    /// Reload the explicit path rules in `.gitignore`.
    ///
    /// The answer is a snapshot of the file, not a Git process per row: the context menu has to
    /// know which action it offers before it is built, and a menu that opened a frame late while
    /// `check-ignore` ran would be a worse answer than one built from the file the reader just
    /// edited.
    pub(super) fn request_ignored_paths(&mut self) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        let generation = self.git.next_generation();
        if self
            .git_worker
            .requests
            .try_send(GitRequest::IgnoredPaths { generation })
            .is_ok()
        {
            self.git.ignored_generation = generation;
        }
    }

    /// Ask the worker which currently listed tree paths Git's ignore rules match.
    ///
    /// A batch request rather than one process per row: all folders, notes and images go to
    /// `git check-ignore --no-index --stdin` in one call, and the answer covers ignored folders,
    /// descendants inside them, nested `.gitignore` rules and globs. While Git is not ready the
    /// set stays empty, so a vault without Git paints ordinary rows.
    pub(super) fn request_ignored_tree_paths(&mut self) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        let paths = self
            .vault
            .tree
            .nodes
            .iter()
            .map(|node| node.relative_path.0.to_string())
            .collect::<Vec<_>>();
        if paths.is_empty() {
            if !self.git.ignored_tree_paths.is_empty() {
                self.git.ignored_tree_paths = Arc::new(HashSet::new());
            }
            self.git.ignored_tree_generation = 0;
            return;
        }
        let generation = self.git.next_generation();
        if self
            .git_worker
            .requests
            .try_send(GitRequest::IgnoredTreePaths { generation, paths })
            .is_ok()
        {
            self.git.ignored_tree_generation = generation;
        }
    }

    /// The one `.gitignore` action that is true for `path`.
    ///
    /// The sidebar carries an invisible ignored state per relative path; the menu asks it instead
    /// of offering both rows. Adding when no rule names the path, removing when one does — the
    /// default is Add, which is also the answer while the snapshot is still loading.
    pub(super) fn tree_path_is_ignored(&self, path: &VaultRelativePath) -> bool {
        self.git.ignored_paths.contains(path.0.as_str())
    }

    /// Add or remove the exact `.gitignore` rule for one sidebar path.
    ///
    /// The worker does the file write, so a right-click never blocks the frame (iteration 109,
    /// item 5). The menu picks the direction from [`Self::tree_path_is_ignored`].
    pub(super) fn set_tree_path_ignored(
        &mut self,
        path: VaultRelativePath,
        ignored: bool,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            self.show_notice(tr("Git is not available for this vault"));
            cx.notify();
            return;
        }
        if self.git.operation_in_flight {
            self.show_notice(tr("Another Git operation is already running"));
            cx.notify();
            return;
        }
        let generation = self.git.next_generation();
        if self
            .git_worker
            .requests
            .try_send(GitRequest::SetIgnored {
                generation,
                path: path.0.to_string(),
                ignored,
            })
            .is_ok()
        {
            self.git.operation_generation = generation;
            self.git.operation_in_flight = true;
        } else {
            self.show_notice(tr("Git worker is busy; .gitignore was not changed"));
        }
        cx.notify();
    }

    pub(super) fn close_git_history(&mut self, cx: &mut Context<Self>) {
        self.git.history_open = false;
        self.blur_git_history_filter();
        self.close_git_preview();
        cx.notify();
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
            self.editor.pending_scroll_offset_px = None;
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
        // The popup is gone, so its filter cannot keep the keyboard: this path runs on navigation,
        // which is the one dismissal the reader cannot see coming.
        self.blur_git_history_filter();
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

    /// The sentence for a notice the Git worker produced.
    ///
    /// The worker holds no interface text, so a notice that describes an *outcome* rather than a
    /// path arrives as a fact and is spelled here (iteration 97, item 2). Everything else was
    /// composed by the caller that asked for the work and is shown as it is.
    fn git_notice_sentence(&self, notice: GitNotice) -> String {
        match notice {
            GitNotice::Text(text) => text,
            // Two sentences rather than one with a clause: "media went to Git LFS" is the half the
            // reader has to be able to see, and a comma-joined variant makes it easy to miss.
            GitNotice::AutoCommit {
                media_via_lfs: true,
                media_skipped: _,
            } => tr("Committed all Git changes; media went to Git LFS").to_owned(),
            // Media was in scope and Git LFS is missing, so the media stayed in the working tree.
            // The notes were still committed, and this sentence is what stops the reader believing
            // the pictures were stored as blobs (iteration 104, item 4).
            GitNotice::AutoCommit {
                media_via_lfs: false,
                media_skipped: true,
            } => tr("Committed notes; media stayed uncommitted because Git LFS is not installed")
                .to_owned(),
            GitNotice::AutoCommit {
                media_via_lfs: false,
                media_skipped: false,
            } => tr("Committed all Git changes").to_owned(),
            // The panel's own ticks. The worker used to send these as ready-made sentences, which
            // is the same defect the auto-commit toast had: interface text in a module that holds
            // none, and therefore English in a Russian window (iteration 97, item 2).
            GitNotice::StagedPath { path, staged: true } => {
                tr_args("Staged {path}", &[("path", &path)])
            }
            GitNotice::StagedPath {
                path,
                staged: false,
            } => tr_args("Unstaged {path}", &[("path", &path)]),
            GitNotice::StagedCount {
                files,
                staged: true,
            } => tr_args("Staged {files} file(s)", &[("files", &files.to_string())]),
            GitNotice::StagedCount {
                files,
                staged: false,
            } => tr_args("Unstaged {files} file(s)", &[("files", &files.to_string())]),
            GitNotice::Reverted { path } => tr_args("Reverted {path}", &[("path", &path)]),
            GitNotice::Committed => tr("Committed staged changes").to_owned(),
        }
    }

    /// The interval this vault uses: its own override, else the application setting
    /// (iteration 112, item 9). Read at every tick so a change takes effect on the next one.
    pub(super) fn vault_auto_commit_interval_minutes(&self) -> u32 {
        self.vault_metadata
            .git
            .interval_minutes(self.app.settings.git_auto_commit_interval_minutes)
    }

    /// Whether media joins automatic commits in this vault (iteration 112, item 9).
    pub(super) fn vault_auto_commit_media(&self) -> bool {
        self.vault_metadata
            .git
            .commit_media(self.app.settings.git_auto_commit_media)
    }

    /// Store this vault's automatic-commit interval (`None` = follow the app setting).
    pub(super) fn set_vault_git_auto_commit_interval(
        &mut self,
        minutes: Option<u32>,
        cx: &mut Context<Self>,
    ) {
        // The same ceiling `AppSettings::normalize` uses: a hand-edited value cannot ask for a
        // commit every three weeks or overflow the timer.
        self.vault_metadata.git.auto_commit_interval_minutes =
            minutes.map(|minutes| minutes.clamp(5, 24 * 60));
        self.git.next_auto_commit_due = None;
        self.persist_vault_metadata();
        cx.notify();
    }

    /// Store this vault's media-in-auto-commit choice (`None` = follow the app setting).
    pub(super) fn set_vault_git_auto_commit_media(
        &mut self,
        media: Option<bool>,
        cx: &mut Context<Self>,
    ) {
        self.vault_metadata.git.auto_commit_media = media;
        self.git.next_auto_commit_due = None;
        self.persist_vault_metadata();
        cx.notify();
    }

    pub(super) fn maybe_auto_commit_git(&mut self) -> bool {
        let minutes = self.vault_auto_commit_interval_minutes();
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
            message: tr("InkVault automatic commit").into(),
            // Read here, at the moment the tick fires, so a setting changed while the timer was
            // waiting takes effect on this tick rather than the next one.
            scope: if self.vault_auto_commit_media() {
                AutoCommitScope::NotesConfigAndMedia
            } else {
                AutoCommitScope::NotesAndConfig
            },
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
                message: tr("InkVault staged changes").into(),
            })
            .is_ok()
        {
            self.git.operation_generation = generation;
            self.git.operation_in_flight = true;
            self.show_notice(tr("Committing staged Git changes…"));
        }
        cx.notify();
    }

    /// Stage or unstage a whole section at once (iteration 73, item 9).
    ///
    /// The bulk form of [`Self::set_git_change_staged`], for the "−" on the Staged Changes header
    /// and the "+" on the Changes header. One worker request for the whole list, so the panel does
    /// not run one git process per file.
    fn set_all_git_changes_staged(
        &mut self,
        paths: Vec<String>,
        staged: bool,
        cx: &mut Context<Self>,
    ) {
        if paths.is_empty()
            || self.git.operation_in_flight
            || !matches!(self.git.repo_state, GitRepoState::Ready)
        {
            return;
        }
        let generation = self.git.next_generation();
        if self
            .git_worker
            .requests
            .try_send(GitRequest::SetAllStaged {
                generation,
                paths,
                staged,
            })
            .is_ok()
        {
            self.git.operation_generation = generation;
            self.git.operation_in_flight = true;
            self.show_notice(if staged {
                "Staging all Git changes…"
            } else {
                "Unstaging all Git changes…"
            });
        }
        cx.notify();
    }

    /// Discard one file's changes, back to the last committed snapshot (iteration 73, item 9).
    fn revert_git_change(&mut self, path: String, cx: &mut Context<Self>) {
        if self.git.operation_in_flight || !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        let generation = self.git.next_generation();
        if self
            .git_worker
            .requests
            .try_send(GitRequest::RevertChange { generation, path })
            .is_ok()
        {
            self.git.operation_generation = generation;
            self.git.operation_in_flight = true;
            self.show_notice(tr("Reverting Git change…"));
        }
        cx.notify();
    }

    /// The active document's path as the git change list spells it, when there is one.
    ///
    /// The git list carries paths as strings, so the "is this row the file the reader is in" test
    /// needs the same string. `None` for a tab with no file, a historical preview, or no active
    /// document at all.
    #[must_use]
    fn active_relative_path_string(&self) -> Option<String> {
        let document_id = self.vault.active_document?;
        let document = self.vault.documents.get(&document_id)?;
        Some(document.relative_path.0.as_str().to_owned())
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
                // Read before `clear_file_state` forgets it: the answer below is the *first* one a
                // repository this window just initialized gives, and that is the only case in which
                // the timed auto-commit changes on the reader's behalf (iteration 93, item 3).
                let initiated_here = std::mem::take(&mut self.git.init_in_flight);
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
                    self.request_ignored_paths();
                    self.request_ignored_tree_paths();
                    self.git.status_refresh_due = Some(Instant::now());
                    self.git.changes_refresh_due = Some(Instant::now());
                    self.git.next_auto_commit_due = None;
                    // A vault that has just been given a repository starts committing on its own, so
                    // the history the reader asked for actually accumulates. Only `InitRepo`
                    // answers this (`initiated_here`), only when the timer is off, and never in the
                    // Temporary-files workspace: that workspace is a staging area for external
                    // files, and its paths are managed rather than the reader's own notes.
                    if initiated_here && !self.is_temporary_workspace() {
                        // The interval becomes this **vault's** setting rather than the app's
                        // (iteration 112, item 9): initialising a repository here says nothing about
                        // the next vault, and it must not silently rewrite the global timer.
                        let ready = if self.vault_auto_commit_interval_minutes() == 0 {
                            self.vault_metadata.git.auto_commit_interval_minutes =
                                Some(AUTO_COMMIT_AFTER_INIT_MINUTES);
                            self.git.next_auto_commit_due = None;
                            self.persist_vault_metadata();
                            // The sentence names the interval it just chose, from the same label the
                            // Settings row paints, so the toast and the row cannot disagree.
                            // Iteration 95, item 4: the interval travels as a slot. It used to be
                            // spliced in and lower-cased, which is an English-only trick — a
                            // translated interval would have had its first letter flattened too.
                            tr_args(
                                "Git repository ready. Automatic commits: {interval}.",
                                &[(
                                    "interval",
                                    git_auto_commit_interval_label(AUTO_COMMIT_AFTER_INIT_MINUTES)
                                        .as_str(),
                                )],
                            )
                        } else {
                            tr("Git repository ready").to_owned()
                        };
                        // A repository initialized without Git LFS keeps notes only (iteration 104,
                        // item 4). The setup callout said so before the click; the confirmation has
                        // to say it again, because "ready" on its own reads as "everything saved".
                        let message = if crate::git::git_lfs_available() {
                            ready
                        } else {
                            format!(
                                "{ready} {}",
                                tr(
                                    "Media will not be stored in history until Git LFS is installed."
                                )
                            )
                        };
                        self.show_notice(message);
                    } else {
                        self.show_notice(tr("Git repository ready"));
                    }
                } else if self.sidebar_panel_mode == SidebarPanelMode::GitChanges {
                    self.sidebar_panel_mode = self.sidebar_file_panel_mode();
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
                        self.show_notice(tr_args("Git status: {error}", &[("error", &message)]));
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
                        self.show_notice(tr("Committed active note to Git"));
                        if self.git.history_open && self.vault.active_document == Some(document_id)
                        {
                            self.request_git_history(cx);
                        }
                    }
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.show_notice(tr_args(
                            "Git commit failed: {error}",
                            &[("error", &message)],
                        ));
                    }
                }
            }
            GitResult::Ignored {
                generation,
                path,
                ignored,
                changed,
            } => {
                if generation != self.git.operation_generation {
                    return;
                }
                self.git.operation_in_flight = false;
                match changed {
                    Ok(true) => {
                        // Update the invisible state immediately, then let the worker re-read the
                        // file. The immediate update makes a second right-click agree with the
                        // first one even before the reload lands; the reload is the authority for
                        // hand-edited rules and for another window's write.
                        let mut paths = (*self.git.ignored_paths).clone();
                        if ignored {
                            paths.insert(path);
                        } else {
                            paths.remove(&path);
                        }
                        self.git.ignored_paths = Arc::new(paths);
                        self.request_ignored_paths();
                        self.request_ignored_tree_paths();
                        self.show_notice(if ignored {
                            tr("Added to .gitignore")
                        } else {
                            tr("Removed from .gitignore")
                        });
                        // The status list is derived from Git, and the rule just changed which
                        // paths Git reports. Ask for a fresh sweep instead of editing it locally.
                        self.git.last_status_signature = None;
                        self.git.changes_refresh_due = Some(Instant::now());
                    }
                    Ok(false) => self.show_notice(if ignored {
                        tr("Already in .gitignore")
                    } else {
                        tr("Not in .gitignore")
                    }),
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.show_notice(tr_args(
                            "Git ignore failed: {error}",
                            &[("error", &message)],
                        ));
                    }
                }
                cx.notify();
            }
            GitResult::IgnoredPaths { generation, paths } => {
                if generation != self.git.ignored_generation {
                    return;
                }
                match paths {
                    Ok(paths) => {
                        self.git.ignored_paths = Arc::new(paths.into_iter().collect());
                        cx.notify();
                    }
                    // A repository whose `.gitignore` cannot be read keeps the last good snapshot.
                    // The menu then offers the action that snapshot describes rather than guessing.
                    Err(message) => {
                        self.git.error = Some(message);
                        cx.notify();
                    }
                }
            }
            GitResult::IgnoredTreePaths { generation, paths } => {
                if generation != self.git.ignored_tree_generation {
                    return;
                }
                match paths {
                    Ok(paths) => {
                        self.git.ignored_tree_paths = Arc::new(paths.into_iter().collect());
                        cx.notify();
                    }
                    // Keep the last good dimming set if Git could not answer; a transient error
                    // must not make the whole list flash back to ordinary text.
                    Err(message) => {
                        self.git.error = Some(message);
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
                        // The list's item count is not synced here, deliberately. `git_change_rows`
                        // adds two section headers, so a reset to `changes.len()` would always be
                        // short by two, throw the reader to the top, and be undone on the next
                        // paint — every refresh interval (iteration 112, item 1). The render is the
                        // one sync point and it restores the scroll position.
                        if self.sidebar_panel_mode == SidebarPanelMode::GitChanges {
                            self.git.changes_refresh_due =
                                Some(Instant::now() + GIT_CHANGES_REFRESH_INTERVAL);
                        }
                        self.schedule_git_status_refresh();
                        self.git.history_cache.clear();
                        if let Some(notice) = notice {
                            self.show_notice(self.git_notice_sentence(notice));
                        }
                    }
                    Err(message) => {
                        // Git LFS has its own sentence: the raw filter-process error names neither
                        // the file nor the fix (iteration 102, item 8). Every other failure keeps
                        // the "Git changes: …" shape, now translated as one message id.
                        let sentence = if is_git_lfs_missing_error(&message) {
                            tr(
                                "Git LFS is required for this vault, but git-lfs is not installed. Install Git LFS and stage the file again.",
                            )
                            .to_owned()
                        } else {
                            tr_args("Git changes: {message}", &[("message", &message)])
                        };
                        self.git.error = Some(sentence.clone());
                        self.show_notice(sentence);
                        self.git.changes_refresh_due =
                            Some(Instant::now() + GIT_CHANGES_REFRESH_INTERVAL);
                    }
                }
            }
            GitResult::TrashList {
                generation,
                entries,
            } => {
                if generation != self.git.trash_generation {
                    return;
                }
                self.git.trash_loading = false;
                match entries {
                    Ok(entries) => {
                        self.git.trash_entries = entries.into();
                        if self.git_trash_list.item_count() != self.git.trash_entries.len() {
                            self.git_trash_list.reset(self.git.trash_entries.len());
                        }
                    }
                    Err(message) => {
                        self.show_notice(tr_args("Trash: {error}", &[("error", &message)]));
                        self.git.trash_entries = Arc::from([]);
                        self.git_trash_list.reset(0);
                    }
                }
            }
            GitResult::TrashChanged {
                generation,
                action,
                result,
                entries,
            } => {
                if generation != self.git.trash_generation {
                    return;
                }
                self.git.trash_loading = false;
                if let Ok(entries) = entries {
                    self.git.trash_entries = entries.into();
                    self.git_trash_list.reset(self.git.trash_entries.len());
                }
                match result {
                    Ok(()) => {
                        // The tree changed under the list: a restore puts a note back, a purge
                        // removes one for good. Reconciling off-thread is what makes the sidebar
                        // agree with the panel, without blocking the frame that reports the answer.
                        self.spawn_external_reconcile();
                        self.show_notice(match action {
                            TrashAction::Restore => tr("Restored from the InkVault trash"),
                            TrashAction::Purge => tr("Deleted from the InkVault trash"),
                        });
                    }
                    Err(message) => {
                        self.show_notice(tr_args("Trash: {error}", &[("error", &message)]));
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
                        self.show_notice(tr_args("Git history: {error}", &[("error", &message)]));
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
                        self.editor.pending_scroll_offset_px = None;
                        if restore_now {
                            self.git.preview_source_line_anchor = source_line_anchor;
                            self.git.restore_after_preview = None;
                            self.restore_git_preview(cx);
                        }
                    }
                    Err(message) => {
                        self.git.restore_after_preview = None;
                        self.git.error = Some(message.clone());
                        self.show_notice(tr_args("Git preview: {error}", &[("error", &message)]));
                    }
                }
            }
            GitResult::RenamePreflight {
                generation,
                path,
                history,
            } => {
                let Some(pending) = self.pending_git_rename.as_ref() else {
                    return;
                };
                if generation != pending.generation || path != pending.from.0.as_str() {
                    return;
                }
                match history {
                    Ok(history) if history.preserves_history() => {
                        // A dirty path is offered the Git rename too (iteration 101, item 6): the
                        // command commits the note's current content first and moves it afterwards,
                        // so the prompt has to say so rather than let the reader find a commit they
                        // did not ask for in their history.
                        let commits_first = history.commits_before_move();
                        if let Some(pending) = self.pending_git_rename.as_mut() {
                            pending.checking = false;
                            pending.commits_first = commits_first;
                        }
                        self.git.error = None;
                        self.show_notice(if commits_first {
                            tr("Uncommitted changes found; choose how to rename the file")
                        } else {
                            tr("Git history found; choose how to rename the file")
                        });
                    }
                    Ok(history) => {
                        // Git cannot carry this rename, and asking it would refuse *after* the
                        // reader had chosen. The rename happens on disk, and the completion message
                        // says why the history stayed behind.
                        let reason = history.plain_reason();
                        let pending = self
                            .pending_git_rename
                            .take()
                            .expect("Git rename preflight matched pending state");
                        self.git.error = None;
                        let focus_editor = pending.focus_editor_after_commit;
                        self.begin_file_operation(FileOperationKind::Rename {
                            from: pending.from,
                            new_stem: pending.new_stem,
                            note: reason.map(PlainRenameReason::message),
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
                        self.show_notice(tr_args(
                            "Git history check failed; rename was not started ({error})",
                            &[("error", &message)],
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
                    Ok(outcome) => {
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
                                    let name = in_flight.to.file_name();
                                    let message = match &outcome {
                                        RenameOutcome::Committed => tr_args(
                                            "Renamed to {name} and committed the rename to Git",
                                            &[("name", name)],
                                        ),
                                        // The Git half failed and the command fell back to the
                                        // filesystem move: the rename the reader asked for happened,
                                        // so the message says so and names the cost.
                                        RenameOutcome::Plain { reason, detail } => {
                                            let reason = plain_rename_reason_label(*reason);
                                            let detail = detail.trim();
                                            if detail.is_empty() {
                                                tr_args(
                                                    "Renamed to {name} without Git history: {reason}",
                                                    &[("name", name), ("reason", reason)],
                                                )
                                            } else {
                                                tr_args(
                                                    "Renamed to {name} without Git history: {reason} ({detail})",
                                                    &[
                                                        ("name", name),
                                                        ("reason", reason),
                                                        ("detail", detail),
                                                    ],
                                                )
                                            }
                                        }
                                    };
                                    let _ =
                                        tx.send_blocking(AppEvent::OperationSucceeded { message });
                                }
                                Err(error) => {
                                    let _ = tx.send_blocking(AppEvent::OperationFailed {
                                        message: tr_args(
                                            "Git rename finished, but vault refresh failed: {error}",
                                            &[("error", &error.to_string())],
                                        ),
                                    });
                                }
                            }
                        });
                    }
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.show_notice(tr_args(
                            "Git rename failed; reconciling the vault state ({error})",
                            &[("error", &message)],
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
                                    message: tr_args(
                                        "Git rename failed: {error}",
                                        &[("error", &message)],
                                    ),
                                });
                            }
                            Err(error) => {
                                let _ = tx.send_blocking(AppEvent::OperationFailed {
                                    message: tr_args(
                                        "Git rename failed: {error}. Vault refresh also failed: {refresh_error}",
                                        &[
                                            ("error", &message),
                                            ("refresh_error", &error.to_string()),
                                        ],
                                    ),
                                });
                            }
                        });
                    }
                }
            }
        }
    }

    /// Initialize this vault's repository. The **only** init path: the sidebar callout and the
    /// Settings row both land here, so the state, the notice and the "a new repository starts
    /// committing hourly" rule have one owner (iteration 93, items 3 and 4).
    pub(super) fn initialize_git_repo(&mut self, cx: &mut Context<Self>) {
        if !self.vault.storage.capabilities().supports_git {
            self.show_notice(tr("Git operations are disabled for protected vaults"));
            cx.notify();
            return;
        }
        if !matches!(self.git.repo_state, GitRepoState::NotRepository)
            || self.git.operation_in_flight
        {
            return;
        }
        let generation = self.git.next_generation();
        self.git.repo_generation = generation;
        self.git.operation_in_flight = true;
        self.git.init_in_flight = true;
        self.git.repo_state = GitRepoState::Probing;
        if self
            .git_worker
            .requests
            .try_send(GitRequest::InitRepo { generation })
            .is_err()
        {
            self.git.operation_in_flight = false;
            self.git.repo_state = GitRepoState::NotRepository;
            self.show_notice(tr("Git worker is busy; try again"));
        }
        cx.notify();
    }

    fn restore_git_rename_edit(&mut self, pending: PendingGitRenameDecision) {
        // The lane is coming back, so the optimistic name has to go: two surfaces painting the same
        // rename is how the old name flashes back in (iteration 79, item 6).
        self.pending_rename_preview = None;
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
            self.show_notice(tr("Committing active note…"));
        } else {
            self.git.pending_commit = None;
            self.show_notice(tr("Git worker is busy; try commit again"));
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
            self.show_notice(tr("No Git changes for the active note"));
            cx.notify();
            return;
        }
        if matches!(
            document.disk.save_state,
            SaveState::Conflict { .. } | SaveState::Missing { .. } | SaveState::Error { .. }
        ) {
            self.show_notice(tr("Resolve the note save state before committing"));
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
        self.show_notice(tr("Saving the active note before Git commit…"));
        if !self.editor.save_in_flight.contains_key(&document_id)
            && !self.queue_save(document_id, SaveIntent::Explicit, None)
        {
            self.git.pending_commit = None;
            self.show_notice(tr("Could not queue the note save before commit"));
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
            self.show_notice(tr("New edits arrived; press Commit again when ready"));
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
            self.show_notice(tr("Git worker is busy; history will not refresh yet"));
        }
        cx.notify();
    }

    fn toggle_git_history(&mut self, cx: &mut Context<Self>) {
        if self.git.history_open {
            self.git.history_open = false;
            self.blur_git_history_filter();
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
            self.show_notice(tr("Git worker is busy; preview could not be loaded"));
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
                self.editor.pending_scroll_offset_px = None;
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
                self.show_notice(tr_args(
                    "Restored Git version from {restored_at}; not committed",
                    &[("restored_at", &restored_at)],
                ));
            }
            Err(error) => {
                self.git.preview = Some(preview);
                self.show_notice(tr_args(
                    "Could not restore Git revision: {error}",
                    &[("error", &error.to_string())],
                ));
            }
        }
        cx.notify();
    }

    pub(super) fn show_git_changes(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        self.search.mode = SearchMode::None;
        self.read_aloud_settings_open = false;
        self.sidebar_panel_mode = SidebarPanelMode::GitChanges;
        self.git.changes_refresh_due = Some(Instant::now());
        // A rule may have been added by hand since the last snapshot. Entering the panel is the
        // natural refresh point, and the request is read-only.
        self.request_ignored_paths();
        self.request_ignored_tree_paths();
        // Entering the panel is the reader's request to see the list, so the active file is revealed
        // once more (iteration 79, item 4).
        self.git_changes_revealed_path = None;
        self.set_sidebar_visible(true, cx);
    }

    /// The hover card for a git change row (iteration 73, item 5).
    ///
    /// The card opens with the file's path and then grows by the file's own measurements — source
    /// lines, characters and the size on disk. They are counted off the UI thread: a hover must not
    /// read a file synchronously, and a note large enough to matter would otherwise hitch the frame
    /// that paints the card. The counts are derived from the file's UTF-8 text, so a file that is not
    /// valid UTF-8 contributes its byte size alone rather than a wrong line count.
    pub(super) fn begin_git_change_tooltip(
        &mut self,
        path: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = format!("git-change-tooltip:{path}");
        self.begin_file_tooltip(
            key,
            SharedString::from(path.clone()),
            Vec::new(),
            FileTooltipPlacement::Sidebar,
            window,
            cx,
        );
        let generation = self.file_tooltip_generation;
        let root = self.vault.root.clone();
        let relative = VaultRelativePath(path.clone().into());
        let read = cx.background_spawn(async move {
            let resolved = root.resolve(&relative);
            let bytes = std::fs::metadata(&resolved).map(|meta| meta.len()).ok()?;
            let body = std::fs::read_to_string(&resolved).ok();
            Some((bytes, body))
        });
        cx.spawn(async move |this, cx| {
            let Some((bytes, body)) = read.await else {
                return;
            };
            let mut details = Vec::new();
            if let Some(body) = body.as_deref() {
                details.push(SharedString::from(format!(
                    "{} lines",
                    body.lines().count()
                )));
                details.push(SharedString::from(format!(
                    "{} characters",
                    body.chars().count()
                )));
            }
            details.push(SharedString::from(file_size_label(bytes)));
            let _ = this.update(cx, move |workspace, cx| {
                workspace.attach_file_tooltip_details(generation, details, cx);
            });
        })
        .detach();
    }

    /// The Source Control panel (iteration 73, item 9).
    ///
    /// Three things changed here from the iteration-72 panel, all of them the reader's asks:
    ///
    /// * the header row is the changed-files **filter** rather than a "Source Control" title, and the
    ///   changed/staged counts are gone — the two sections below say the same thing structurally;
    /// * the list is a **virtual two-section list** (Staged Changes / Changes) whose rows are a pure
    ///   function of the changes and the filter ([`git_change_rows`]), each section headed by a bulk
    ///   stage/unstage control and each file carrying its own `+`/`−` and, under Changes, a revert;
    /// * the panel has its own **scrollbar**, the active file's row is highlighted, and the list
    ///   follows the active file when the sidebar's follow mode is on.
    ///
    /// Remember which Git changes row the pointer is over, so its controls have somewhere to be.
    ///
    /// The row is named by its **identity** — the section and the file's path, or the section header
    /// — and never by its position in the list (iteration 106, item 1). The list is rebuilt on every
    /// status refresh (twice a second) and whenever a file is staged, which moves it from Changes to
    /// Staged and shifts every row below it. A remembered *index* then pointed at whatever row now
    /// sat in that slot, so the `+` appeared on a file the pointer was not over, or on none: the
    /// flicker the reader reported. A path cannot move.
    ///
    /// Nothing is repainted when the state did not move, so a hover that repeats (or a drag across
    /// the panel) does not ask for a frame per pointer event.
    pub(super) fn set_git_row_hovered(
        &mut self,
        target: GitHoverTarget,
        hovered: bool,
        cx: &mut Context<Self>,
    ) {
        let next = next_git_hover(self.git_hovered.as_ref(), &target, hovered);
        if self.git_hovered == next {
            return;
        }
        self.git_hovered = next;
        cx.notify();
    }

    pub(super) fn render_git_changes_sidebar(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let changes = self.git.changes.clone();
        let filter = self.git_changes_filter.folded();
        let rows = git_change_rows(&changes, &filter, self.git_show_media);
        // A row that leaves the list cannot clear its own hover: the pointer never leaves it, it is
        // simply gone (the file was staged into the other section, committed, or reverted). Dropping
        // the hover with it keeps the `+` from outliving the file it belongs to.
        if let Some(hovered) = self.git_hovered.clone()
            && !rows
                .iter()
                .any(|row| row.hover_target(&changes).as_ref() == Some(&hovered))
        {
            self.git_hovered = None;
        }
        if self.git_changes_list.item_count() != rows.len() {
            // A row count that changed (a file staged, a filter keystroke) must not throw the reader
            // back to the top of the list. `reset` is required — the list's count has to match the
            // rows — but the position it drops is restorable, clamped into the new list.
            let top = self.git_changes_list.logical_scroll_top();
            self.git_changes_list.reset(rows.len());
            if !rows.is_empty() {
                self.git_changes_list.scroll_to(ListOffset {
                    item_ix: top.item_ix.min(rows.len() - 1),
                    offset_in_item: top.offset_in_item,
                });
            }
        }
        let active_path = self.active_relative_path_string();
        // Follow the active file: reveal its row when the reader *arrives* at a different file. The
        // rows are a pure function of the changes and the filter, so the index is known before the
        // list paints and nothing here reads a laid-out row. The remembered path is what keeps a
        // 2 s status refresh from counting as an arrival (iteration 79, item 4).
        let follow = self.effective_follow_active_file();
        if !follow {
            self.git_changes_revealed_path = None;
        }
        if follow
            && let Some(path) = active_path.as_deref()
            && self.git_changes_revealed_path.as_deref() != Some(path)
            && let Some(index) = rows.iter().position(|row| match row {
                GitChangeRow::File { index, .. } => changes
                    .get(*index)
                    .is_some_and(|change| change.path == path),
                GitChangeRow::Header(_) => false,
            })
        {
            self.git_changes_revealed_path = Some(path.to_owned());
            let top = self.git_changes_list.logical_scroll_top().item_ix;
            let row_px = (GIT_CHANGE_ROW_HEIGHT * self.app.settings.ui_zoom).max(1.0);
            let visible = (f32::from(self.git_changes_list.viewport_bounds().size.height) / row_px)
                .floor()
                .max(1.0) as usize;
            if index < top || index >= top.saturating_add(visible) {
                self.git_changes_list.scroll_to_reveal_item(index);
            }
        }

        let staged_paths = changes
            .iter()
            .filter(|change| change.staged)
            .map(|change| change.path.clone())
            .collect::<Vec<_>>();
        let unstaged_paths = changes
            .iter()
            .filter(|change| !change.staged || change.unstaged)
            .map(|change| change.path.clone())
            .collect::<Vec<_>>();
        let operation_in_flight = self.git.operation_in_flight;
        // One Commit, across the whole sidebar, inverted: the ground is the theme's text colour and
        // the label is the panel's own ground. It commits the *staged* set, so it is enabled exactly
        // when something is staged. Computed here, before the list closure captures the path lists.
        let commit_enabled = !operation_in_flight && !staged_paths.is_empty();
        let row_text_size = ui_text_px(&self.app.settings, 10.5);
        let header_text_size = ui_text_px(&self.app.settings, 10.0);
        let weak = cx.weak_entity();
        let rows_for_list = rows.clone();
        let changes_for_list = changes.clone();
        let active_for_list = active_path.clone();
        let staged_paths_for_list = staged_paths.clone();
        let unstaged_paths_for_list = unstaged_paths.clone();
        let list_view = list(self.git_changes_list.clone(), move |index, _window, app| {
            let Some(row) = rows_for_list.get(index).copied() else {
                // The item count is spliced from `rows` and this closure reads a clone of it. A
                // commit replaces `git.changes` from the worker result, so the count and this
                // snapshot can disagree for exactly one frame — and a raw index is a panic inside
                // paint when they do. Degrade to an empty row of the right height instead.
                return div()
                    .h(rems(GIT_CHANGE_ROW_HEIGHT / 16.0))
                    .w_full()
                    .into_any_element();
            };
            // The row's identity, which is what the hover is remembered by. A change index that no
            // longer resolves names no row, and no row can be hovered without a pointer on it.
            let hover_target = row.hover_target(&changes_for_list);
            // Read the hovered row *through the app the list hands the closure*, not from a value
            // captured before it: the closure is re-invoked per visible row per frame, and a
            // captured boolean would freeze at whatever the hover was when the list was built.
            let hovered = hover_target.as_ref().is_some_and(|target| {
                weak.upgrade()
                    .is_some_and(|entity| entity.read(app).git_hovered.as_ref() == Some(target))
            });
            match row {
                GitChangeRow::Header(section) => {
                    let (title, paths, staged) = match section {
                        GitSection::Staged => {
                            (tr("Staged Changes"), staged_paths_for_list.clone(), false)
                        }
                        GitSection::Changes => {
                            (tr("Changes"), unstaged_paths_for_list.clone(), true)
                        }
                    };
                    let bulk_weak = weak.clone();
                    let hover_weak = weak.clone();
                    let header_target = hover_target.clone();
                    div()
                        .id(("git-section-header", index))
                        .h(rems(GIT_CHANGE_ROW_HEIGHT / 16.0))
                        .w_full()
                        .px_2()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_1()
                        .text_size(header_text_size)
                        .text_color(TEXT_MUTED)
                        .font_weight(FontWeight::SEMIBOLD)
                        // The header's own bulk button is hover-only too, for the same reason the
                        // file controls are: a section title is not a button.
                        .on_hover(move |hovered, _window, app| {
                            let _ = hover_weak.update(app, |this, cx| {
                                if let Some(target) = header_target.clone() {
                                    this.set_git_row_hovered(target, *hovered, cx);
                                }
                            });
                        })
                        .child(title)
                        .when(hovered, |header| {
                            header.child(
                                div()
                                    .id(("git-section-bulk", index))
                                    .size(rems(20.0 / 16.0))
                                    .flex_none()
                                    .rounded_sm()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .text_size(px(12.0))
                                    .hover(|style| style.bg(BG_SELECTED).text_color(TEXT))
                                    .when(!operation_in_flight, |button| {
                                        button.on_click(move |_, _, app| {
                                            let _ = bulk_weak.update(app, |this, cx| {
                                                this.set_all_git_changes_staged(
                                                    paths.clone(),
                                                    staged,
                                                    cx,
                                                );
                                            });
                                        })
                                    })
                                    .child(if staged { "+" } else { "−" }),
                            )
                        })
                        .into_any_element()
                }
                GitChangeRow::File {
                    index: change_index,
                    section,
                } => {
                    let Some(change) = changes_for_list.get(change_index) else {
                        return div()
                            .h(rems(GIT_CHANGE_ROW_HEIGHT / 16.0))
                            .w_full()
                            .into_any_element();
                    };
                    let path = change.path.clone();
                    let staged_row = section == GitSection::Staged;
                    // M is a modification (amber), U an untracked file (green), and both are bold
                    // so the letter reads at a glance rather than as a grey annotation.
                    let (status, status_color) = if change.untracked {
                        ("U", SUCCESS)
                    } else {
                        ("M", WARNING)
                    };
                    let is_active = active_for_list.as_deref() == Some(path.as_str());
                    let mut controls = div().flex_none().flex().items_center().gap_1();
                    if !staged_row {
                        // The revert control sits to the left of the `+`, as the reader asked:
                        // discard this file's changes, back to the last committed snapshot.
                        let revert_path = path.clone();
                        let revert_weak = weak.clone();
                        controls = controls.child(
                            div()
                                .id(("git-change-revert", index))
                                .size(rems(20.0 / 16.0))
                                .flex_none()
                                .rounded_sm()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|style| style.bg(BG_SELECTED))
                                .when(!operation_in_flight, |button| {
                                    button.on_click(move |_, _, app| {
                                        let _ = revert_weak.update(app, |this, cx| {
                                            this.revert_git_change(revert_path.clone(), cx);
                                        });
                                    })
                                })
                                .child(icons::icon(icons::REVERT, 13.0, ICON_MUTED)),
                        );
                    }
                    let stage_path = path.clone();
                    let stage_weak = weak.clone();
                    controls = controls.child(
                        div()
                            .id(("git-change-stage", index))
                            .size(rems(20.0 / 16.0))
                            .flex_none()
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .text_size(px(12.0))
                            .text_color(TEXT_MUTED)
                            .hover(|style| style.bg(BG_SELECTED).text_color(TEXT))
                            .when(!operation_in_flight, |button| {
                                button.on_click(move |_, _, app| {
                                    let _ = stage_weak.update(app, |this, cx| {
                                        this.set_git_change_staged(
                                            stage_path.clone(),
                                            !staged_row,
                                            cx,
                                        );
                                    });
                                })
                            })
                            .child(if staged_row { "−" } else { "+" }),
                    );
                    let open_path = path.clone();
                    let open_weak = weak.clone();
                    let tooltip_weak = weak.clone();
                    let context_weak = weak.clone();
                    let context_path = path.clone();
                    let row_target = hover_target.clone();
                    let tooltip_key_hover = format!("git-change-tooltip:{path}");
                    let tooltip_path = path.clone();
                    div()
                        .id(("git-change-row", index))
                        .h(rems(GIT_CHANGE_ROW_HEIGHT / 16.0))
                        .w_full()
                        .px_2()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_size(row_text_size)
                        .when(is_active, |row| row.bg(BG_SELECTED))
                        .hover(|style| style.bg(BG_HOVER))
                        .on_mouse_down(MouseButton::Right, move |event, _, app| {
                            let _ = context_weak.update(app, |this, cx| {
                                this.open_context_menu(
                                    ContextMenuTarget::GitChange(context_path.clone()),
                                    event.position,
                                );
                                cx.notify();
                            });
                        })
                        .on_hover(move |hovered, window, app| {
                            let _ = tooltip_weak.update(app, |this, cx| {
                                if *hovered {
                                    this.begin_git_change_tooltip(tooltip_path.clone(), window, cx);
                                } else {
                                    this.end_file_tooltip(&tooltip_key_hover, cx);
                                }
                                // Same gesture, second reader: the row's controls. One hover
                                // callback rather than two, so the tooltip and the buttons can
                                // never disagree about which row the pointer is over.
                                if let Some(target) = row_target.clone() {
                                    this.set_git_row_hovered(target, *hovered, cx);
                                }
                            });
                        })
                        .child(
                            div()
                                .w(rems(20.0 / 16.0))
                                .flex_none()
                                .font_weight(FontWeight::BOLD)
                                .text_color(status_color)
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
                        // Hover-only, as the reader asked: the row is a file name, and the `+`,
                        // `−` and revert controls appear when the pointer is on it. Drawn
                        // conditionally rather than faded with opacity, because an invisible
                        // element still answers clicks -- and a control the reader cannot see is
                        // not one they should be able to hit.
                        .when(hovered, |row| row.child(controls))
                        .into_any_element()
                }
            }
        })
        .w_full()
        .h_full();

        // The commit button: `commit_enabled` was computed before the list closure captured the path
        // lists, so nothing here reads a moved value.
        let mut commit_button = div()
            .id("git-commit-staged")
            .h(rems(30.0 / 16.0))
            .w_full()
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(&self.app.settings, 11.0))
            .font_weight(FontWeight::SEMIBOLD)
            // Inverted: the ground is the theme's text colour and the label is the panel's own
            // ground, which is the reader's own instruction. Both have to be named explicitly — the
            // label has to be a child of the button (not merely a colour on it), and the colour has
            // to be set on the button so the child inherits it rather than the panel's own text.
            .bg(if commit_enabled { TEXT } else { BORDER })
            .text_color(if commit_enabled {
                BG_SIDEBAR
            } else {
                TEXT_MUTED
            })
            .child(tr("Commit"))
            .when(commit_enabled, |button| {
                button.cursor_pointer().hover(|style| style.opacity(0.88))
            });
        if commit_enabled {
            commit_button =
                commit_button.on_click(cx.listener(|this, _, _, cx| this.commit_git_staged(cx)));
        }

        // The header strip is the filter's row, and that row's height belongs to the control — not to
        // this panel (iteration 87, item 2). It used to pass `GIT_CHANGE_ROW_HEIGHT`, which happened
        // to be 34: the same number as the right pane's header and not the same number as the
        // sidebar's, which is how one shared control came to be painted at three heights.
        let filter_field = self.render_filter_field(FilterTarget::GitChanges, cx);
        let scrollbar = self.render_scrollbar(ScrollbarKind::GitChanges, cx);
        let show_media = self.git_show_media;
        let media_toggle = div()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_sm()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .child(
                div()
                    .size(rems(13.0 / 16.0))
                    .rounded_sm()
                    .border_1()
                    .border_color(BORDER)
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(show_media, |checkbox| {
                        checkbox
                            .bg(ACCENT)
                            .child(icons::icon(icons::CHECK, 10.0, TEXT))
                    }),
            )
            .child(
                div()
                    .text_size(ui_text_px(&self.app.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child(tr("Show media")),
            )
            .id("git-show-media")
            .on_click(cx.listener(|this, _, _, cx| {
                this.git_show_media = !this.git_show_media;
                cx.notify();
            }));

        div()
            .size_full()
            .bg(BG_SIDEBAR)
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .border_b_1()
                    .border_color(BORDER)
                    .child(filter_field),
            )
            .child(div().flex_none().px_2().pt_1().child(media_toggle))
            .child(div().flex_none().px_2().py_2().child(commit_button))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(rems(0.0 / 16.0))
                    .child(list_view)
                    .child(scrollbar),
            )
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
        // The managed Temporary-files workspace is never asked to initialize a repository
        // (iteration 93, item 4). Its paths are mirrors of files that live elsewhere, so a repository
        // over them would version a staging area rather than the reader's own notes — and the mode is
        // a place files pass through, not a place history is kept. The escape hatch is Settings →
        // Files and links, which can still initialize one when the reader wants it.
        if self.is_temporary_workspace() {
            return None;
        }
        match setup_prompt(&self.git.repo_state, crate::git::git_lfs_available()) {
            // A session without Git speaks once, in the same slot as the other repository states.
            // The notice explains a missing *tool*, so it belongs beside the file list rather than
            // above the note, where it competed with the document and clipped its own actions on a
            // narrow window.
            Some(SetupPrompt::InstallGit) => {
                return (!self.git_missing_notice_dismissed)
                    .then(|| self.render_git_missing_callout(cx));
            }
            // Git is here but Git LFS is not (iteration 104, item 4). Media is only ever stored
            // through LFS, so this is a real decision for the reader rather than a warning:
            // initialize now and keep notes only, or install LFS first and keep everything. The
            // callout says both and offers both, in that order.
            Some(SetupPrompt::InstallLfs) => return Some(self.render_git_lfs_callout(cx)),
            // The recommendation to initialize is the last rung, and the match below already says
            // it; reaching it at all means Git and Git LFS both answered.
            Some(SetupPrompt::Initialize) | None => {}
        }
        let (message, action) = match &self.git.repo_state {
            GitRepoState::NotRepository => (
                tr("Version history is available with Git. Initialize this vault?").to_owned(),
                true,
            ),
            GitRepoState::InheritedRepository { top_level } => (
                tr_args(
                    "This vault is inside another Git repository ({path}). One-click Git is disabled for safety.",
                    &[("path", &top_level.display().to_string())],
                ),
                false,
            ),
            GitRepoState::Unavailable(message) | GitRepoState::Error(message) => (
                tr_args("Git unavailable: {message}", &[("message", message)]),
                false,
            ),
            // `Missing` was answered above; the remaining states have nothing to say in the sidebar.
            GitRepoState::Missing | GitRepoState::Probing | GitRepoState::Ready => return None,
        };
        // "Ignore" answers the initialize question for this vault, so the question is not asked
        // again. The other states above are facts about the machine and keep their callout.
        if action && self.git_setup_prompt_dismissed {
            return None;
        }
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
                    // One below the other, both the width of the card: the initialize answer is
                    // the primary one, and the decline sits under it rather than beside it
                    // (iteration 113 feedback).
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .id("git-init-vault")
                            .w_full()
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
                                tr("Initializing…")
                            } else {
                                tr("Initialize Git")
                            }),
                    )
                    // Grey, and not the accent: declining is a legitimate answer, not a warning and
                    // not a second primary action. It hides the card and says where the question
                    // can be answered later (iteration 112, item 12).
                    .child(
                        div()
                            .id("git-init-vault-ignore")
                            .w_full()
                            .h(rems(28.0 / 16.0))
                            .px_3()
                            .rounded_md()
                            .border_1()
                            .border_color(BORDER)
                            .text_color(TEXT_MUTED)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .child(tr("Ignore"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.git_setup_prompt_dismissed = true;
                                if let Some(presentation) =
                                    this.vault_metadata.presentation.as_mut()
                                {
                                    presentation.git_setup_prompt_dismissed = true;
                                }
                                this.persist_vault_metadata();
                                this.show_notice(tr("Git can be initialized later in Settings"));
                                cx.notify();
                            })),
                    ),
            );
        }
        Some(row)
    }

    /// The "Git without Git LFS" setup prompt (iteration 104, item 4).
    ///
    /// The same slot, colours and width as the other setup callouts, because it is the same question
    /// asked one step later. Two buttons and no modal: install Git LFS and keep media in history, or
    /// initialize now and keep notes only. The second is deliberately named for its cost rather than
    /// for its convenience — "Initialize without Git LFS" cannot be mistaken for the recommended
    /// path — and the warning line above it says what stays out of the repository.
    fn render_git_lfs_callout(&self, cx: &mut Context<Self>) -> gpui::Div {
        let install_url = crate::git::git_lfs_download_url();
        let busy = self.git.operation_in_flight;
        div()
            .mx_2()
            .mb_2()
            .p_2()
            .rounded_md()
            .bg(BG_TAB)
            .border_1()
            .border_color(WARNING)
            .flex()
            .flex_col()
            .gap_2()
            .text_size(ui_text_px(&self.app.settings, 10.5))
            .text_color(TEXT_MUTED)
            .child(crate::git::git_lfs_missing_guidance().to_owned())
            .child(
                div()
                    .text_size(ui_text_px(&self.app.settings, 10.0))
                    .text_color(WARNING)
                    .child(tr(
                        "Without Git LFS a repository can keep notes but not media.",
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("git-lfs-download")
                            .h(rems(26.0 / 16.0))
                            .px_2()
                            .rounded_md()
                            .border_1()
                            .border_color(ACCENT)
                            .text_color(ACCENT)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .child(tr("Get Git LFS"))
                            .on_click(cx.listener(move |_, _, _, cx| cx.open_url(install_url))),
                    )
                    .child(
                        div()
                            .id("git-init-vault-without-lfs")
                            .h(rems(26.0 / 16.0))
                            .px_2()
                            .rounded_md()
                            .border_1()
                            .border_color(BORDER)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .child(if busy {
                                tr("Initializing…")
                            } else {
                                tr("Initialize without Git LFS")
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.initialize_git_repo(cx);
                            })),
                    ),
            )
    }

    /// The missing-Git notice in the file sidebar (iteration 92, item 1).
    ///
    /// It shares the sidebar callout's colours and width, so it reads as information about this
    /// vault rather than as an application-level failure banner. The note is left alone: the missing
    /// program does not change the document, and `Hide` removes the notice for the rest of the
    /// session. A restart is the reliable remedy because the executable lookup is cached for the
    /// process; the download link is the other half of the instruction.
    fn render_git_missing_callout(&self, cx: &mut Context<Self>) -> gpui::Div {
        let install_url = crate::git::git_download_url();
        div()
            .flex_none()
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
            .child(crate::git::git_missing_guidance().to_owned())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("git-missing-download")
                            .h(rems(26.0 / 16.0))
                            .px_2()
                            .rounded_md()
                            .border_1()
                            .border_color(ACCENT)
                            .text_color(ACCENT)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .child(tr("Download Git"))
                            .on_click(cx.listener(move |_, _, _, cx| cx.open_url(install_url))),
                    )
                    .child(
                        div()
                            .id("git-missing-hide")
                            .h(rems(26.0 / 16.0))
                            .px_2()
                            .rounded_md()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .child(tr("Hide"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.git_missing_notice_dismissed = true;
                                cx.notify();
                            })),
                    ),
            )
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
            RailEntry::new(active, tr("Git changes")),
            item,
            cx,
            |color| icons::icon(icons::GIT_BRANCH, RAIL_ICON_SIZE, color),
            |this, _, _, cx| {
                // The panel choke point (ADR-0094). Git is the one temporary surface `Code` allows and
                // `Notes` does not, so the decision belongs to the policy and not to this button.
                if this
                    .allow_temporary_surface(SidebarSurface::GitChanges, cx)
                    .is_ok()
                {
                    this.show_git_changes(cx);
                }
            },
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
                // The branch glyph says "Git" and nothing more; what this control opens is *this
                // file's* revisions, so the tip says so (iteration 96, item 3).
                .tooltip(move |_, app| {
                    app.new(|_| ControlTooltip {
                        text: SharedString::from(tr("File history")),
                    })
                    .into()
                })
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
                .map_or_else(
                    || tr("PREVIEW").to_owned(),
                    |date| tr_args("PREVIEW · {date}", &[("date", &date)]),
                );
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
        // The popup lists the revisions its own filter kept (iteration 91, item 1). Every number
        // below — the row count, the list's height, the scrollbar's presence, the header's date
        // range and the arrow keys — is derived from this one projection, so a narrowed popup cannot
        // show a height for one list and rows from another.
        let visible_indices = self.git_history_visible_rows();
        let row_count = visible_indices.len();
        let visible_rows = row_count.clamp(1, max_visible_rows);
        let list_height = row_height * visible_rows as f32;

        let history_range = if history_scope_matches && !visible_indices.is_empty() {
            let newest = visible_indices
                .first()
                .and_then(|index| self.git.history_entries.get(*index))
                .map(|entry| git_history_day_label(&entry.committed_at));
            let oldest = visible_indices
                .last()
                .and_then(|index| self.git.history_entries.get(*index))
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

        let rows = if !history_scope_matches {
            div()
                .h(px(list_height))
                .px_3()
                .flex()
                .items_center()
                .text_size(ui_text_px(&self.app.settings, 11.5))
                .text_color(TEXT_MUTED)
                .child(tr(
                    "History scope changed; reopen Git history for this note.",
                ))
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
                    tr("No commits for this note yet.")
                })
                .into_any_element()
        } else if visible_indices.is_empty() {
            // The note has history; the filter excluded all of it. Saying so is the difference
            // between "this note has no commits" and "your query matched none of them", and the
            // cross on the field is the way back.
            div()
                .h(px(list_height))
                .px_3()
                .flex()
                .items_center()
                .text_size(ui_text_px(&self.app.settings, 11.5))
                .text_color(TEXT_MUTED)
                .child(tr("No revisions match the filter."))
                .into_any_element()
        } else {
            if self.git_history_list.item_count() != row_count {
                // The same rule as the change list: a filter keystroke changes the count, and
                // `reset` is required for that, but the position it drops is restorable.
                let top = self.git_history_list.logical_scroll_top();
                self.git_history_list.reset(row_count);
                self.git_history_list.scroll_to(ListOffset {
                    item_ix: top.item_ix.min(row_count - 1),
                    offset_in_item: top.offset_in_item,
                });
            }
            let entries = self.git.history_entries.clone();
            let indices: Arc<[usize]> = visible_indices.into();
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
                    let Some(entry) = indices
                        .get(index)
                        .and_then(|entry_ix| entries.get(*entry_ix))
                        .cloned()
                    else {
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
                    let context_weak = weak.clone();
                    let context_oid = entry.oid.clone();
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
                        .on_mouse_down(MouseButton::Right, move |event, _, app| {
                            app.stop_propagation();
                            let _ = context_weak.update(app, |this, cx| {
                                this.open_context_menu(
                                    ContextMenuTarget::GitHistory(context_oid.clone()),
                                    event.position,
                                );
                                cx.notify();
                            });
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w(rems(0.0 / 16.0))
                                .flex()
                                .items_center()
                                .gap_2()
                                .overflow_hidden()
                                .text_size(ui_text_px(&settings, 10.5))
                                .text_color(if active { TEXT } else { TEXT_CHROME })
                                .child(div().flex_none().whitespace_nowrap().child(if loading {
                                    "Loading…".to_owned()
                                } else {
                                    git_history_date_label(&entry.committed_at)
                                }))
                                // The subject is the half of the row the filter's second half
                                // compares against, so it is on the row: a filter satisfied only by
                                // text the row does not show would narrow the list for a reason the
                                // reader cannot see. It truncates rather than wraps — the row's
                                // height is the list's row height, and a wrapped subject would shear
                                // the rows apart.
                                .when(!loading, |row| {
                                    row.child(
                                        div()
                                            .flex_1()
                                            .min_w(rems(0.0 / 16.0))
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_color(TEXT_MUTED)
                                            .child(entry.subject.clone()),
                                    )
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

        let show_history_scrollbar = history_scope_matches && row_count > max_visible_rows;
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
                    .on_click(cx.listener(|this, _, _, cx| this.close_git_history(cx)))
                    .child(tr("Cancel")),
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
                        tr("Commit now")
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
                .on_click(cx.listener(|this, _, _, cx| this.close_git_history(cx)))
                .child(icons::icon(icons::CLOSE, 13.0, ICON_MUTED)),
        );

        // The selected snapshot's own details (iteration 73, item 5): the preview already carries the
        // file's content at that commit, so the counts are arithmetic over what is in memory and cost
        // no read. This is the fact the reader asked for when they opened the popup — "what is in the
        // note at this snapshot" — stated in the same units the change list's hover card uses.
        let snapshot_details = self.git.preview.as_ref().map(|preview| {
            let lines = preview.source.lines().count();
            let characters = preview.source.chars().count();
            let when = preview
                .committed_at
                .as_deref()
                .map(git_history_date_label)
                .unwrap_or_else(|| "snapshot".to_owned());
            format!(
                "{when} · {lines} lines · {characters} characters · {}",
                file_size_label(preview.source.len() as u64)
            )
        });

        // The popup's own filter (iteration 91, item 1). It is the same control as the sidebar's —
        // the caret, the UTF-16 selection, the drag, the IME and the clear cross are the same code —
        // and it sits between the header and the rows, where a reader looks for it. The row's height
        // belongs to the control, so the popup grows by exactly one `FILTER_ROW_HEIGHT`.
        let history_filter_field = self.render_filter_field(FilterTarget::GitHistory, cx);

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
                                    .child(tr("Git history")),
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
            .child(
                div()
                    .flex_none()
                    .border_b_1()
                    .border_color(BORDER)
                    .child(history_filter_field),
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
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(ui_text_px(&self.app.settings, 9.0))
                    .text_color(TEXT_MUTED)
                    // The selected snapshot's details when there is one; the navigation hints
                    // otherwise. The hints are discoverable on the first visit, and the reader who
                    // is stepping through history is reading the snapshot, not the help line.
                    .child(snapshot_details.unwrap_or_else(|| {
                        tr("↑/↓ previews revisions · ▶ restores locally").to_owned()
                    })),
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
        let commits_first = pending.commits_first;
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
                            .child(if commits_first {
                                tr("This note has uncommitted changes")
                            } else {
                                tr("This file has Git history")
                            }),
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
                                    .child(if commits_first {
                                        tr("Changes are saved first, then Git records the rename.")
                                    } else {
                                        tr("Git records the rename in the file history.")
                                    }),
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
                                        // Cancelled before dispatch: drop the optimistic name too.
                                        this.pending_rename_preview = None;
                                        this.show_notice(tr("Rename cancelled"));
                                        cx.notify();
                                    }))
                                    .child(tr("Cancel")),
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
                                            // The reader chose this in the prompt, which already
                                            // explained what a plain rename costs.
                                            note: None,
                                        });
                                        if focus_editor {
                                            this.focus_editor_body_start();
                                        }
                                        cx.notify();
                                    }))
                                    .child(tr("Rename without Git history")),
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
                                    .child(tr("Rename with Git")),
                            ),
                    ),
            )
    }
}

/// The reason a Git rename fell back to a filesystem move, in the reader's language.
///
/// The command layer returns a typed reason and a `message()` that is interface text; iteration 97
/// moved that kind of sentence out of `command.rs`, and iteration 102 item 6 finishes the job for
/// the rename toast, which used to append the English reason to an English prefix.
fn plain_rename_reason_label(reason: PlainRenameReason) -> &'static str {
    match reason {
        PlainRenameReason::Dirty => tr("it has uncommitted Git changes"),
        PlainRenameReason::Untracked => tr("it is not committed to Git yet"),
        PlainRenameReason::NoCommits => tr("Git has no commit that holds it"),
        PlainRenameReason::GitFailed => tr("Git could not complete the move"),
        PlainRenameReason::Ignored => tr("it is in .gitignore"),
    }
}

/// A file size in the unit a reader thinks in.
///
/// Bytes below one KiB (a nearly empty note, or a `.gitkeep`) and KiB with one decimal above. Not a
/// general-purpose size formatter: the git tooltip is the only caller, and a size that is exact in
/// bytes for small files is what makes "0 B" and "42 B" honest rather than rounding both to "0.0 KB".
fn file_size_label(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    }
}

/// Which of the panel's two virtual sections a git row belongs to (iteration 73, item 9).
///
/// `pub(super)` because [`GitHoverTarget`] carries it to the window, which owns the hover state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GitSection {
    Staged,
    Changes,
}

/// Which row of the Source Control list the pointer is over (iteration 106, item 1).
///
/// **Identity, not position.** The list is a pure function of `git.changes` and the filter, and the
/// changes are replaced by every status refresh and every stage/unstage; a row's index is therefore
/// a fact about one snapshot. The path is not — a file keeps its name when it moves from Changes to
/// Staged, and a section header has no path, so its identity is its section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum GitHoverTarget {
    Section(GitSection),
    File { section: GitSection, path: String },
}

/// The hover a pointer event asks for.
///
/// A leave only clears the row it belongs to. Hover events arrive in no guaranteed order when the
/// pointer crosses a row boundary — the new row's enter can land before the old row's leave — so an
/// unconditional clear would race the enter and the controls would flicker: shown, gone, shown
/// again. An enter always wins, because it is the newer fact about where the pointer is.
fn next_git_hover(
    current: Option<&GitHoverTarget>,
    target: &GitHoverTarget,
    hovered: bool,
) -> Option<GitHoverTarget> {
    if hovered {
        Some(target.clone())
    } else if current == Some(target) {
        None
    } else {
        current.cloned()
    }
}

/// One row of the Source Control list: a section separator or a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GitChangeRow {
    /// The "Staged Changes" / "Changes" header, which carries the section's bulk stage control.
    Header(GitSection),
    /// A file, addressed by its index into the unfiltered `git.changes`.
    File { index: usize, section: GitSection },
}

impl GitChangeRow {
    /// The row's stable identity, or `None` for a file index the snapshot no longer holds.
    ///
    /// The index is what addresses the change; the identity is what the hover remembers. A row whose
    /// index no longer resolves is a frame where the count and the snapshot disagree, and it cannot
    /// be hovered because there is nothing to draw controls for.
    fn hover_target(&self, changes: &[GitChange]) -> Option<GitHoverTarget> {
        match self {
            Self::Header(section) => Some(GitHoverTarget::Section(*section)),
            Self::File { index, section } => {
                changes.get(*index).map(|change| GitHoverTarget::File {
                    section: *section,
                    path: change.path.clone(),
                })
            }
        }
    }
}

/// The rows the panel shows for `changes` under `filter` (iteration 73, item 9).
///
/// Pure, so the projection can be tested without a window. The two sections are VS Code's: a change
/// with staged content appears under Staged, and a change with unstaged content — including one that
/// is *also* staged — appears under Changes, so a file that is both staged and further edited is
/// visible in both places with the control each one needs.
///
/// Both headers are emitted whenever at least one file survives the filter, so the bulk
/// "stage all"/"unstage all" controls never disappear and the panel keeps a stable shape. A filter
/// that matches nothing yields no rows at all — an empty list, not two empty sections.
#[must_use]
fn git_change_rows(changes: &[GitChange], filter: &str, show_media: bool) -> Vec<GitChangeRow> {
    let needle = filter.trim().to_lowercase();
    let matches = |path: &str| {
        // The repository's own control files belong to the note-shaped half: `.gitignore` is a
        // vault file the reader writes and the timer commits beside the notes, so a "Show media"
        // switch that hid it would hide the one file that decides what the repository holds
        // (ADR-0248).
        (show_media || is_note_or_json(path) || is_repository_control_path(path))
            && (needle.is_empty() || path.to_lowercase().contains(&needle))
    };
    let staged = changes
        .iter()
        .enumerate()
        .filter(|(_, change)| change.staged && matches(&change.path))
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    let changed = changes
        .iter()
        .enumerate()
        .filter(|(_, change)| (!change.staged || change.unstaged) && matches(&change.path))
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    if staged.is_empty() && changed.is_empty() {
        return Vec::new();
    }
    let mut rows = Vec::with_capacity(staged.len() + changed.len() + 2);
    rows.push(GitChangeRow::Header(GitSection::Staged));
    rows.extend(staged.into_iter().map(|index| GitChangeRow::File {
        index,
        section: GitSection::Staged,
    }));
    rows.push(GitChangeRow::Header(GitSection::Changes));
    rows.extend(changed.into_iter().map(|index| GitChangeRow::File {
        index,
        section: GitSection::Changes,
    }));
    rows
}

/// Whether a changed path belongs to the note-shaped half of the repository.
///
/// The Git panel's "Show media" switch is off by default only in the sense that it starts on; when
/// the reader turns it off, the question is "which rows are prose?" and the answer is the two
/// extensions this app treats as documents. Everything else — pictures, PDFs, lock files, build
/// output — stays out of a panel that is about writing.
#[must_use]
fn is_note_or_json(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| matches!(extension.to_ascii_lowercase().as_str(), "md" | "json"))
}

/// The history rows the popup shows for `entries` under `filter` (iteration 91, item 1).
///
/// Pure, so the projection can be tested without a window, and written the same way as
/// [`git_change_rows`]: a folded needle compared against the text the row paints.
///
/// The row paints a commit's date and its subject, so those are exactly what the filter compares.
/// A filter satisfied by anything else would narrow the list for a reason the reader cannot see.
/// The date is the **painted** form — `2026-10-21 18:42`, see [`git_history_date_label`] — and not
/// Git's raw `%ci` (`2026-10-21 18:42:11 +0300`), because what the reader can see is what they can
/// type.
///
/// An empty filter keeps every entry, in order. The result is indices into `entries` rather than
/// clones: the caller already holds the entries, and a second copy of the history is a second thing
/// that can disagree with the first.
#[must_use]
fn git_history_rows(entries: &[GitHistoryEntry], filter: &str) -> Vec<usize> {
    let needle = filter.trim().to_lowercase();
    entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            needle.is_empty()
                || git_history_date_label(&entry.committed_at)
                    .to_lowercase()
                    .contains(&needle)
                || entry.subject.to_lowercase().contains(&needle)
        })
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::GitChange;

    fn change(path: &str, staged: bool, unstaged: bool, untracked: bool) -> GitChange {
        GitChange {
            path: path.to_owned(),
            staged,
            unstaged,
            untracked,
            renamed_from: None,
        }
    }

    fn paths_of(changes: &[GitChange], rows: &[GitChangeRow]) -> Vec<String> {
        rows.iter()
            .map(|row| match row {
                GitChangeRow::Header(GitSection::Staged) => "== Staged".to_owned(),
                GitChangeRow::Header(GitSection::Changes) => "== Changes".to_owned(),
                GitChangeRow::File { index, .. } => changes[*index].path.clone(),
            })
            .collect()
    }

    /// The order of the setup checks (iteration 104, item 4): a missing Git is installed first, a
    /// missing Git LFS second, and a repository is recommended only when both answer.
    #[test]
    fn the_setup_checks_run_from_git_to_lfs_to_the_recommendation() {
        // Git missing: the LFS answer is irrelevant, because there is no Git to ask.
        assert_eq!(
            setup_prompt(&GitRepoState::Missing, false),
            Some(SetupPrompt::InstallGit)
        );
        assert_eq!(
            setup_prompt(&GitRepoState::Missing, true),
            Some(SetupPrompt::InstallGit)
        );
        // Git answers but LFS does not: the media consequence has to be on screen *before* the
        // repository is offered, which is the state that used to fall through to the plain prompt.
        assert_eq!(
            setup_prompt(&GitRepoState::NotRepository, false),
            Some(SetupPrompt::InstallLfs)
        );
        assert_eq!(
            setup_prompt(&GitRepoState::NotRepository, true),
            Some(SetupPrompt::Initialize)
        );
        // Nothing to set up once a repository exists; its LFS state belongs to the Settings row.
        assert_eq!(setup_prompt(&GitRepoState::Ready, false), None);
        assert_eq!(setup_prompt(&GitRepoState::Ready, true), None);
        assert_eq!(setup_prompt(&GitRepoState::Probing, true), None);
    }

    /// The two sections, in order, each headed by its separator: a staged-only file lands under
    /// Staged, an unstaged one under Changes.
    #[test]
    fn the_two_sections_are_emitted_in_order_with_their_files() {
        let changes = vec![
            change("staged.md", true, false, false),
            change("unstaged.md", false, true, false),
        ];
        let rows = git_change_rows(&changes, "", true);
        assert_eq!(
            paths_of(&changes, &rows),
            vec!["== Staged", "staged.md", "== Changes", "unstaged.md"]
        );
    }

    /// A file that is both staged and further edited appears in **both** sections — the staged half
    /// under Staged, the pending half under Changes — which is what the per-section controls need.
    #[test]
    fn a_file_both_staged_and_edited_appears_in_both_sections() {
        let changes = vec![change("both.md", true, true, false)];
        let rows = git_change_rows(&changes, "", true);
        assert_eq!(
            paths_of(&changes, &rows),
            vec!["== Staged", "both.md", "== Changes", "both.md"]
        );
    }

    /// The headers survive an empty section, so the bulk controls stay reachable, but a filter that
    /// matches nothing yields no rows at all.
    #[test]
    fn an_empty_section_keeps_its_header_and_a_miss_shows_nothing() {
        let changes = vec![change("only.md", false, true, false)];
        let rows = git_change_rows(&changes, "", true);
        assert_eq!(
            paths_of(&changes, &rows),
            vec!["== Staged", "== Changes", "only.md"]
        );
        assert!(git_change_rows(&changes, "nope", true).is_empty());
    }

    /// The filter is a case-insensitive substring over the whole path, not the file name alone.
    #[test]
    fn the_filter_matches_a_path_case_insensitively() {
        let changes = vec![
            change("Notes/Idea.md", false, true, false),
            change("other.md", false, true, false),
        ];
        let rows = git_change_rows(&changes, "idea", true);
        assert_eq!(
            paths_of(&changes, &rows),
            vec!["== Staged", "== Changes", "Notes/Idea.md"]
        );
        // A folder prefix matches too.
        let rows = git_change_rows(&changes, "notes/", true);
        assert_eq!(
            paths_of(&changes, &rows),
            vec!["== Staged", "== Changes", "Notes/Idea.md"]
        );
    }

    /// Turning media off leaves the note-shaped half: Markdown and JSON rows only.
    #[test]
    fn hidden_media_keeps_only_markdown_and_json() {
        let changes = vec![
            change("notes/idea.md", false, true, false),
            change("data.json", false, true, false),
            change("media/photo.PNG", false, true, false),
            change("archive.zip", false, true, false),
        ];
        let rows = git_change_rows(&changes, "", false);
        assert_eq!(
            paths_of(&changes, &rows),
            vec!["== Staged", "== Changes", "notes/idea.md", "data.json"]
        );
        // The switch is a display choice, not a filter: turning it back on restores every row.
        let rows = git_change_rows(&changes, "", true);
        assert_eq!(
            rows.iter()
                .filter(|row| matches!(row, GitChangeRow::File { .. }))
                .count(),
            4
        );
    }

    /// The repository's own control files are part of the note-shaped half: turning media off must
    /// not hide the one file that decides what the repository holds (ADR-0248).
    #[test]
    fn hidden_media_keeps_the_repository_control_files() {
        let changes = vec![
            change("note.md", false, true, false),
            change(".gitignore", false, true, false),
            change(".gitattributes", false, true, false),
            change("media/photo.png", false, true, false),
        ];
        let rows = git_change_rows(&changes, "", false);
        assert_eq!(
            paths_of(&changes, &rows),
            vec![
                "== Staged",
                "== Changes",
                "note.md",
                ".gitignore",
                ".gitattributes"
            ]
        );
    }

    fn commit(oid: &str, committed_at: &str, subject: &str) -> GitHistoryEntry {
        GitHistoryEntry {
            oid: oid.to_owned(),
            committed_at: committed_at.to_owned(),
            subject: subject.to_owned(),
            added: 1,
            deleted: 0,
            binary: false,
            historical_path: "note.md".to_owned(),
        }
    }

    /// The popup's filter narrows by the two things a row paints — the date and the subject — and by
    /// nothing else (iteration 91, item 1).
    ///
    /// The date it compares is the **painted** one (`2026-10-21 18:42`), not Git's raw `%ci`, which
    /// carries seconds and a timezone the row does not show. That is the whole point of the item: the
    /// reader was told the row shows a date and asked for a filter organised around it, so a query
    /// the reader can read off the row has to be a query that works.
    #[test]
    fn the_history_filter_matches_the_painted_date_and_the_subject() {
        let entries = vec![
            commit("aaa", "2026-10-21 18:42:11 +0300", "Retune the tab strip"),
            commit("bbb", "2026-10-19 09:05:44 +0300", "Fix the caret reveal"),
            commit(
                "ccc",
                "2026-09-30 23:11:02 +0300",
                "Rename the outline pane",
            ),
        ];
        let all = vec![0, 1, 2];
        assert_eq!(
            git_history_rows(&entries, ""),
            all,
            "an empty filter keeps all"
        );
        assert_eq!(
            git_history_rows(&entries, "  "),
            all,
            "whitespace is not a query"
        );
        assert_eq!(
            git_history_rows(&entries, "2026-10-21 18:42"),
            vec![0],
            "the exact painted date matches"
        );
        assert_eq!(
            git_history_rows(&entries, "2026-10"),
            vec![0, 1],
            "a date prefix narrows to the month"
        );
        assert_eq!(
            git_history_rows(&entries, "caret"),
            vec![1],
            "the subject matches case-insensitively"
        );
        assert_eq!(
            git_history_rows(&entries, "RENAME"),
            vec![2],
            "and case folding is on both sides"
        );
        assert!(
            git_history_rows(&entries, "18:42:11").is_empty(),
            "the raw %ci seconds are not on the row, so they are not searchable"
        );
        assert!(
            git_history_rows(&entries, "note.md").is_empty(),
            "the path is not on the row either — the popup is already about one note"
        );
    }

    /// The projection is indices into the unfiltered history, in order, so the row at list index *n*
    /// is the *n*-th surviving commit — which is what the arrow keys and the preview selection index
    /// with (iteration 91, item 1).
    ///
    /// A projection that renumbered or reordered the entries would make `step_git_history_preview`
    /// load a revision the reader did not point at, and the defect would be invisible in the list
    /// itself: the rows would look right and the preview would be one commit off.
    #[test]
    fn the_history_projection_is_ordered_indices_into_the_unfiltered_list() {
        let entries = vec![
            commit("aaa", "2026-10-21 18:42:11 +0300", "third"),
            commit("bbb", "2026-10-20 18:42:11 +0300", "second"),
            commit("ccc", "2026-10-19 18:42:11 +0300", "first"),
        ];
        let rows = git_history_rows(&entries, "2026-10-2");
        assert_eq!(rows, vec![0, 1], "newest first, as the list shows them");
        assert_eq!(entries[rows[1]].oid, "bbb");
        // A miss yields no rows at all rather than a row that indexes nothing.
        assert!(git_history_rows(&entries, "zzz").is_empty());
    }
}

#[cfg(test)]
mod hover_tests {
    use super::*;

    fn change(path: &str, staged: bool, unstaged: bool) -> GitChange {
        GitChange {
            path: path.to_owned(),
            staged,
            unstaged,
            untracked: false,
            renamed_from: None,
        }
    }

    /// Iteration 106, item 1: an enter claims the row, and a leave only clears the row it belongs to.
    #[test]
    fn a_leave_only_clears_the_row_it_belongs_to() {
        let a = GitHoverTarget::File {
            section: GitSection::Changes,
            path: "a.md".into(),
        };
        let b = GitHoverTarget::File {
            section: GitSection::Changes,
            path: "b.md".into(),
        };
        let hovered = next_git_hover(None, &a, true);
        assert_eq!(hovered.as_ref(), Some(&a));
        // The next row's enter can arrive before this row's leave.
        let hovered = next_git_hover(hovered.as_ref(), &b, true);
        assert_eq!(hovered.as_ref(), Some(&b), "an enter is the newer fact");
        let hovered = next_git_hover(hovered.as_ref(), &a, false);
        assert_eq!(
            hovered.as_ref(),
            Some(&b),
            "a stale leave cannot clear another row"
        );
        assert_eq!(next_git_hover(hovered.as_ref(), &b, false), None);
    }

    /// The file keeps its identity when staging moves it into the other section: the rows shift, the
    /// target does not. This is the defect the reader reported — the `+` stayed on a slot, not a file.
    #[test]
    fn staging_a_file_moves_its_row_but_not_its_identity() {
        let mut changes = vec![change("a.md", false, true), change("b.md", false, true)];
        let rows = git_change_rows(&changes, "", true);
        assert_eq!(
            rows[2].hover_target(&changes),
            Some(GitHoverTarget::File {
                section: GitSection::Changes,
                path: "a.md".into(),
            })
        );
        changes[0].staged = true;
        changes[0].unstaged = false;
        let rows = git_change_rows(&changes, "", true);
        let position = rows
            .iter()
            .position(|row| {
                row.hover_target(&changes)
                    .is_some_and(|target| match target {
                        GitHoverTarget::File { path, .. } => path == "a.md",
                        GitHoverTarget::Section(_) => false,
                    })
            })
            .expect("the file is still listed");
        assert_ne!(position, 2, "the row moved");
        assert_eq!(
            rows[position].hover_target(&changes),
            Some(GitHoverTarget::File {
                section: GitSection::Staged,
                path: "a.md".into(),
            }),
            "and the identity still names the same file"
        );
    }

    /// A row whose change the snapshot no longer holds names nothing, so it can draw no controls.
    #[test]
    fn a_row_whose_change_is_gone_has_no_identity() {
        let changes = vec![change("a.md", false, true)];
        assert_eq!(
            GitChangeRow::File {
                index: 7,
                section: GitSection::Changes
            }
            .hover_target(&changes),
            None
        );
        assert_eq!(
            GitChangeRow::Header(GitSection::Staged).hover_target(&[]),
            Some(GitHoverTarget::Section(GitSection::Staged))
        );
    }
}
