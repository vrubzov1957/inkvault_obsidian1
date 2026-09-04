use crate::{
    app_events::AppEvent,
    bootstrap::{self, WorkspaceInit},
    commands::*,
    models::{
        AppModel, EditorViewState, PendingSearchJump, SearchMode, SearchState, TabId, VaultModel,
    },
    platform::paths::{move_prompt_options, vault_prompt_options},
    ui::{
        conflict_banner::CONFLICT_COPY,
        editor::{
            EDITOR_BLANK_LINE_HEIGHT, EDITOR_BOTTOM_PADDING, EDITOR_CONTENT_MAX_WIDTH,
            EDITOR_HIDDEN_LINE_HEIGHT, EDITOR_HORIZONTAL_PADDING, EDITOR_TOP_PADDING,
        },
        editor_block,
        file_tree::visible_rows,
        icons,
        quick_open::{MAX_VISIBLE_RESULTS, MODAL_WIDTH},
        search_panel::{
            SEARCH_INPUT_HEIGHT, SEARCH_RESULT_HEIGHT, result_file_name, single_line_snippet,
            snippet_highlights,
        },
        shell::{
            BG_CODE, BG_HOVER, BG_RAIL, BG_ROOT, BG_SELECTED, BG_SIDEBAR, BG_TAB, BG_TAB_INACTIVE,
            BORDER, CODE, SEARCH_MATCH_BG, TEXT, TEXT_CHROME, TEXT_MUTED, UI_FONT_FAMILY,
        },
        sidebar::{DEFAULT_TREE_WIDTH, RAIL_WIDTH, SIDEBAR_TOOLBAR_HEIGHT, TREE_ROW_HEIGHT},
        status_bar::save_label,
        tab_bar::tab_label,
    },
};
use async_channel::{Receiver, Sender};
use gpui::{
    App, ClipboardItem, Context, CursorStyle, FocusHandle, Focusable, HighlightStyle, Hsla,
    KeyDownEvent, ListAlignment, ListOffset, ListState, MouseButton, MouseDownEvent,
    MouseMoveEvent, Pixels, Point, Render, SharedString, StyledText, TextLayout, Timer, Window,
    WindowControlArea, canvas, div, fill, list, prelude::*, px, size,
};
use inkvault_core::{
    DocumentId, FileId, Revision, SourceOffset, VaultRelativePath,
    display_map::{CodeBlockPart, DisplayMap, VisualBlock, visible_byte_to_source},
    document::{Document, encode_utf8, load_note_file},
    save::{
        ConflictObservation, ConflictToken, ContentFingerprint, SaveBase, SaveFailure, SaveIntent,
        SaveRequest, SaveResult, SaveState, SaveWorker, worker::write_copy_atomic,
    },
    session::{AppSettings, VaultSession, save_settings, save_vault_session},
    vault::{
        VaultDelta, VaultNodeKind, VaultWatcher, create_folder, create_note, full_reconcile,
        full_reconcile_after_rename, move_to, move_to_trash, rename, validate_rename_stem,
    },
};
use inkvault_search_index::{
    IndexCommand, IndexDocument, IndexWriter, SearchRequest, SearchWorker, SearchWorkerResult,
    query::locate_current_match, title_from_source,
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const EVENT_PUMP: Duration = Duration::from_millis(32);
const AUTOSAVE_DELAY: Duration = Duration::from_millis(500);
const SEARCH_DELAY: Duration = Duration::from_millis(75);
const CARET_BLINK: Duration = Duration::from_millis(530);
const SESSION_WRITE_DELAY: Duration = Duration::from_secs(1);

pub struct LandingWindow {
    settings: AppSettings,
    diagnostics: bool,
    error: Option<String>,
}

impl LandingWindow {
    #[must_use]
    pub fn new(settings: AppSettings, diagnostics: bool) -> Self {
        Self {
            settings,
            diagnostics,
            error: None,
        }
    }
    #[must_use]
    pub fn with_error(settings: AppSettings, diagnostics: bool, error: String) -> Self {
        Self {
            settings,
            diagnostics,
            error: Some(error),
        }
    }

    fn open_vault(&mut self, _: &gpui::ClickEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(vault_prompt_options());
        let settings = self.settings.clone();
        let diagnostics = self.diagnostics;
        cx.spawn(async move |_, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = cx.update(|cx| {
                    bootstrap::prepare_and_open(path, settings, diagnostics, false, cx)
                });
            }
        })
        .detach();
    }
}

impl Render for LandingWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let button = div()
            .id("open-vault")
            .px_5()
            .py_3()
            .rounded_md()
            .bg(BG_SELECTED)
            .border_1()
            .border_color(BORDER)
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .text_color(TEXT)
            .child("Open folder as Vault")
            .on_click(cx.listener(Self::open_vault));

        div()
            .size_full()
            .bg(BG_ROOT)
            .font_family(UI_FONT_FAMILY)
            .text_color(TEXT)
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_4()
            .child(div().text_size(px(34.0)).child("InkVault"))
            .child(
                div()
                    .text_color(TEXT_MUTED)
                    .text_size(px(15.0))
                    .child("Local Markdown. Native editor. No web runtime."),
            )
            .child(button)
            .when_some(self.error.clone(), |this, error| {
                this.child(
                    div()
                        .max_w(px(500.0))
                        .p_3()
                        .rounded_md()
                        .bg(gpui::rgba(0x5a2630aa))
                        .text_color(gpui::rgb(0xffb3c4))
                        .child(error),
                )
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RenameSurface {
    Tree,
    Header,
}

#[derive(Clone, Debug)]
struct RenameEdit {
    file_id: FileId,
    relative_path: inkvault_core::VaultRelativePath,
    original_value: String,
    value: String,
    cursor: usize,
    surface: RenameSurface,
}

#[derive(Clone, Debug)]
enum ContextMenuTarget {
    Editor,
    Tree(FileId),
}

#[derive(Clone, Debug)]
struct ContextMenuState {
    position: Point<Pixels>,
    target: ContextMenuTarget,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NavigationDisposition {
    CurrentTab,
    NewTab,
}

#[derive(Clone, Debug)]
enum FileOperationKind {
    Rename {
        from: VaultRelativePath,
        new_stem: String,
    },
    Move {
        from: VaultRelativePath,
        destination: Option<VaultRelativePath>,
    },
    Trash {
        from: VaultRelativePath,
        affected_files: Vec<FileId>,
    },
}

impl FileOperationKind {
    fn source(&self) -> &VaultRelativePath {
        match self {
            Self::Rename { from, .. } | Self::Move { from, .. } | Self::Trash { from, .. } => from,
        }
    }

    fn progress_message(&self) -> &'static str {
        match self {
            Self::Rename { .. } => "Renaming…",
            Self::Move { .. } => "Moving…",
            Self::Trash { .. } => "Moving to Trash…",
        }
    }
}

#[derive(Clone, Debug)]
struct PendingFileOperation {
    kind: FileOperationKind,
    waiting_for_save: HashSet<DocumentId>,
}

pub struct WorkspaceWindow {
    app: AppModel,
    vault: VaultModel,
    editor: EditorViewState,
    search: SearchState,
    events_tx: Sender<AppEvent>,
    events_rx: Receiver<AppEvent>,
    index_writer: IndexWriter,
    search_worker: SearchWorker,
    save_worker: SaveWorker,
    focus_handle: FocusHandle,
    editor_list: ListState,
    editor_list_document: Option<DocumentId>,
    editor_list_revision: Option<Revision>,
    editor_list_reveal_line: usize,
    caret_visible: bool,
    next_caret_toggle: Instant,
    rename_edit: Option<RenameEdit>,
    mouse_selection_anchor: Option<SourceOffset>,
    context_menu: Option<ContextMenuState>,
    pending_tab_close: HashMap<DocumentId, Vec<TabId>>,
    pending_file_operation: Option<PendingFileOperation>,
    session_dirty_since: Option<Instant>,
    last_persisted_session: VaultSession,
    session_write_thread: Option<thread::JoinHandle<(VaultSession, Result<(), String>)>>,
}

impl WorkspaceWindow {
    pub fn new(
        init: WorkspaceInit,
        mut app: AppModel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        app.settings.last_vault = Some(init.root.native.clone());
        if let Err(error) = save_settings(&app.settings) {
            tracing::warn!(%error, "failed to persist last vault");
        }
        let (events_tx, events_rx) = async_channel::bounded::<AppEvent>(4096);
        start_watcher_service(init.root.clone(), init.tree.clone(), events_tx.clone());
        start_initial_index(
            init.root.clone(),
            init.tree.clone(),
            init.index_writer.commands.clone(),
            events_tx.clone(),
        );

        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(EVENT_PUMP).await;
                if this
                    .update(cx, |workspace, cx| {
                        if workspace.tick() {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();

        let last_persisted_session = init.session.clone();
        let mut workspace = Self {
            vault: VaultModel::new(init.root, init.tree, init.lock, init.session),
            app,
            editor: EditorViewState::default(),
            search: SearchState::default(),
            events_tx,
            events_rx,
            index_writer: init.index_writer,
            search_worker: init.search_worker,
            save_worker: SaveWorker::spawn(64),
            focus_handle,
            editor_list: ListState::new(0, ListAlignment::Top, px(720.0)),
            editor_list_document: None,
            editor_list_revision: None,
            editor_list_reveal_line: 0,
            caret_visible: true,
            next_caret_toggle: Instant::now() + CARET_BLINK,
            rename_edit: None,
            mouse_selection_anchor: None,
            context_menu: None,
            pending_tab_close: HashMap::new(),
            pending_file_operation: None,
            session_dirty_since: None,
            last_persisted_session,
            session_write_thread: None,
        };
        let restore_files = workspace
            .vault
            .tabs
            .iter()
            .map(|tab| tab.current_file)
            .collect::<HashSet<_>>();
        for file_id in restore_files {
            workspace.ensure_note_loaded(file_id);
        }
        // Legacy session tabs are migrated to flow tabs on the first coalesced session flush.
        workspace.mark_session_dirty();
        workspace
    }

    fn tick(&mut self) -> bool {
        let mut changed = false;
        while let Ok(event) = self.events_rx.try_recv() {
            self.apply_event(event);
            changed = true;
        }
        while let Ok(result) = self.save_worker.results.try_recv() {
            self.apply_save_result(result);
            changed = true;
        }
        while let Ok(result) = self.search_worker.results.try_recv() {
            self.apply_search_result(result);
            changed = true;
        }
        changed |= self.maybe_autosave();
        changed |= self.maybe_dispatch_search();
        changed |= self.capture_scroll_position_if_changed();
        changed |= self.maybe_persist_session();
        if (self.vault.active_document.is_some()
            || self.search.mode != SearchMode::None
            || self.rename_edit.is_some())
            && Instant::now() >= self.next_caret_toggle
        {
            self.caret_visible = !self.caret_visible;
            self.next_caret_toggle = Instant::now() + CARET_BLINK;
            changed = true;
        }
        if self
            .app
            .notice
            .as_ref()
            .is_some_and(|notice| notice.expires_at <= Instant::now())
        {
            self.app.notice = None;
            changed = true;
        }
        changed
    }

    fn reset_caret_blink(&mut self) {
        self.caret_visible = true;
        self.next_caret_toggle = Instant::now() + CARET_BLINK;
    }

    fn show_notice(&mut self, message: impl Into<String>) {
        self.app.notice = Some(crate::models::app_model::TransientNotice {
            message: message.into(),
            expires_at: Instant::now() + Duration::from_millis(2200),
        });
    }

    fn apply_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::VaultReconciled { tree, deltas } => {
                self.handle_external_deltas(&deltas);
                self.reindex_vault_deltas(&deltas);
                self.vault.replace_tree(tree);
                self.mark_session_dirty();
            }
            AppEvent::NoteLoaded {
                file_id,
                relative_path,
                native_path,
                decoded,
                fingerprint,
            } => {
                if self.vault.file_to_document.contains_key(&file_id) {
                    self.vault.loading_files.remove(&file_id);
                    return;
                }
                let document = Document::from_decoded(
                    file_id,
                    relative_path,
                    native_path,
                    decoded,
                    fingerprint,
                );
                let document_id = document.id;
                self.vault.attach_document(document);
                if self.vault.active_file() == Some(file_id) {
                    self.restore_active_view_state();
                    self.apply_pending_search_jump(document_id);
                }
            }
            AppEvent::NoteLoadFailed {
                file_id,
                path,
                message,
            } => {
                self.vault.loading_files.remove(&file_id);
                self.app.status_message =
                    Some(format!("Failed to open {}: {message}", path.display()))
            }
            AppEvent::OperationFailed { message } => {
                self.app.status_message = Some(message.clone());
                self.show_notice(message);
            }
            AppEvent::ItemCreated {
                relative_path,
                open_note,
                display_name,
            } => {
                self.show_notice(format!("Created {display_name}"));
                let created_id = self.vault.tree.by_path(&relative_path).map(|node| node.id);
                if let Some(file_id) = created_id
                    && let Some(parent_id) =
                        self.vault.tree.node(file_id).and_then(|node| node.parent)
                    && let Some(parent) = self.vault.tree.node(parent_id)
                {
                    self.vault
                        .expanded
                        .insert(parent.relative_path.0.to_string());
                }
                self.vault.selected_node = created_id;
                if open_note && let Some(file_id) = created_id {
                    self.search.pending_jump = None;
                    self.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
                }
                self.mark_session_dirty();
            }
            AppEvent::ExternalObserved {
                document_id,
                decoded,
                fingerprint,
            } => {
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    if document.disk.base_fingerprint == Some(fingerprint) {
                        return;
                    }
                    let dirty = matches!(
                        document.disk.save_state,
                        SaveState::Dirty { .. }
                            | SaveState::Saving { .. }
                            | SaveState::Conflict { .. }
                    );
                    if dirty {
                        document.disk.save_state = SaveState::Conflict {
                            local_revision: document.editor.revision(),
                            observed_disk: ConflictObservation {
                                fingerprint: Some(fingerprint),
                                path: document.native_path.clone(),
                                message: "File changed outside InkVault".into(),
                            },
                        };
                    } else {
                        document.reload_from_decoded(decoded, fingerprint);
                        self.editor.invalidate_projection();
                    }
                }
            }
            AppEvent::DiskReloaded {
                document_id,
                decoded,
                fingerprint,
            } => {
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.reload_from_decoded(decoded, fingerprint);
                    self.editor.dirty_since.remove(&document_id);
                    self.editor.save_in_flight.remove(&document_id);
                    self.editor.invalidate_projection();
                    self.app.status_message = Some("Reloaded disk version".into());
                }
                self.close_pending_tabs_for_document(document_id);
                self.advance_pending_file_operation(document_id);
            }
            AppEvent::IndexProgress { indexed, total } => {
                self.search.indexing = Some((indexed, total))
            }
            AppEvent::IndexFinished {
                indexed,
                total,
                failed,
            } => {
                self.search.indexing = None;
                self.app.status_message = Some(if failed == 0 {
                    format!("Indexed {indexed}/{total} notes")
                } else {
                    format!("Indexed {indexed}/{total} notes · {failed} unreadable")
                });
            }
            AppEvent::WatcherFailed { message } => {
                self.app.status_message = Some(format!("File watching unavailable: {message}"))
            }
            AppEvent::WatcherUsingPolling => {
                self.app.status_message = Some("Using polling for file changes".into())
            }
            AppEvent::OperationSucceeded { message } => {
                self.app.status_message = Some(message.clone());
                self.show_notice(message);
            }
            AppEvent::ItemsTrashed { file_ids, message } => {
                let removed = file_ids.iter().copied().collect::<HashSet<_>>();
                self.vault.remove_files_from_navigation(&removed);
                for file_id in file_ids {
                    self.vault.loading_files.remove(&file_id);
                    if let Some(document_id) = self.vault.file_to_document.remove(&file_id) {
                        self.editor.dirty_since.remove(&document_id);
                        self.editor.save_in_flight.remove(&document_id);
                        self.pending_tab_close.remove(&document_id);
                        self.vault.documents.remove(&document_id);
                    }
                }
                self.vault.selected_node = self.vault.active_file();
                self.restore_active_view_state();
                self.mark_session_dirty();
                self.app.status_message = Some(message.clone());
                self.show_notice(message);
            }
        }
    }

    fn handle_external_deltas(&mut self, deltas: &[VaultDelta]) {
        for delta in deltas {
            match delta {
                VaultDelta::Changed(observation) => {
                    let document_id = self.vault.documents.iter().find_map(|(id, doc)| {
                        (&doc.relative_path == &observation.path).then_some(*id)
                    });
                    if let Some(document_id) = document_id {
                        let path = self.vault.root.resolve(&observation.path);
                        let tx = self.events_tx.clone();
                        thread::spawn(move || {
                            if let Ok(loaded) = load_note_file(&path) {
                                let _ = tx.send_blocking(AppEvent::ExternalObserved {
                                    document_id,
                                    decoded: loaded.decoded,
                                    fingerprint: loaded.fingerprint,
                                });
                            }
                        });
                    }
                }
                VaultDelta::Deleted { path, .. } => {
                    let document_id = self
                        .vault
                        .documents
                        .iter()
                        .find_map(|(id, doc)| (&doc.relative_path == path).then_some(*id));
                    if let Some(document_id) = document_id
                        && let Some(document) = self.vault.documents.get_mut(&document_id)
                    {
                        let dirty = !matches!(document.disk.save_state, SaveState::Clean);
                        document.disk.save_state = SaveState::Missing {
                            local_revision: document.editor.revision(),
                            dirty,
                        };
                        self.editor.dirty_since.remove(&document_id);
                        self.editor.save_in_flight.remove(&document_id);
                        self.show_notice(if dirty {
                            "File was deleted outside InkVault; autosave paused"
                        } else {
                            "File was deleted outside InkVault"
                        });
                    }
                }
                VaultDelta::Renamed { file_id, from, to } => {
                    self.vault.expanded = std::mem::take(&mut self.vault.expanded)
                        .into_iter()
                        .map(|value| {
                            let path = VaultRelativePath(value.into());
                            rewritten_relative_path(&path, from, to)
                                .unwrap_or(path)
                                .0
                                .to_string()
                        })
                        .collect();
                    self.vault.session.rewrite_path_prefix(from, to);
                    if let Some(pending) = self.search.pending_jump.as_mut()
                        && pending.relative_path == from.0.as_str()
                    {
                        pending.relative_path = to.0.to_string();
                    }
                    let document_id = file_id
                        .as_ref()
                        .and_then(|file_id| self.vault.file_to_document.get(file_id).copied())
                        .or_else(|| {
                            self.vault.documents.iter().find_map(|(id, document)| {
                                (&document.relative_path == from).then_some(*id)
                            })
                        });
                    if let Some(document_id) = document_id
                        && let Some(document) = self.vault.documents.get_mut(&document_id)
                    {
                        document.relative_path = to.clone();
                        document.native_path = self.vault.root.resolve(to);
                    }
                }
                VaultDelta::Created(_) | VaultDelta::UnsupportedChanged => {}
            }
        }
    }

    fn reindex_vault_deltas(&self, deltas: &[VaultDelta]) {
        let mut deletes = Vec::new();
        let mut upserts = Vec::new();
        for delta in deltas {
            match delta {
                VaultDelta::Created(observation) | VaultDelta::Changed(observation) => {
                    if is_markdown_path(&observation.path) {
                        upserts.push(observation.path.clone());
                    }
                }
                VaultDelta::Renamed { from, to, .. } => {
                    if is_markdown_path(from) {
                        deletes.push(from.clone());
                    }
                    if is_markdown_path(to) {
                        upserts.push(to.clone());
                    }
                }
                VaultDelta::Deleted { path, .. } => {
                    if is_markdown_path(path) {
                        deletes.push(path.clone());
                    }
                }
                VaultDelta::UnsupportedChanged => {}
            }
        }
        if deletes.is_empty() && upserts.is_empty() {
            return;
        }

        let root = self.vault.root.clone();
        let commands = self.index_writer.commands.clone();
        thread::spawn(move || {
            for path in deletes {
                let _ = commands.send_blocking(IndexCommand::DeleteByPath(path.0.to_string()));
            }
            for relative_path in upserts {
                let native_path = root.resolve(&relative_path);
                let Ok(loaded) = load_note_file(&native_path) else {
                    continue;
                };
                let file_name = relative_path.file_name().to_owned();
                let title = title_from_source(&loaded.decoded.text, &file_name);
                let mtime_ns = loaded
                    .modified
                    .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                    .map_or(0, |duration| {
                        duration.as_nanos().min(i64::MAX as u128) as i64
                    });
                let index_document = IndexDocument {
                    relative_path: relative_path.0.to_string(),
                    file_name,
                    title: Some(title),
                    body: loaded.decoded.text,
                    mtime_ns,
                    size_bytes: loaded.raw_len.min(i64::MAX as u64) as i64,
                    content_hash: Some(loaded.fingerprint.blake3.to_vec()),
                };
                let _ = commands.send_blocking(IndexCommand::Upsert(index_document));
            }
        });
    }

    fn ensure_note_loaded(&mut self, file_id: FileId) {
        if self.vault.file_to_document.contains_key(&file_id)
            || !self.vault.loading_files.insert(file_id)
        {
            return;
        }
        let Some(node) = self.vault.tree.node(file_id).cloned() else {
            self.vault.loading_files.remove(&file_id);
            return;
        };
        if !matches!(node.kind, VaultNodeKind::Markdown) {
            self.vault.loading_files.remove(&file_id);
            return;
        }
        let path = self.vault.root.resolve(&node.relative_path);
        let relative_path = node.relative_path;
        let tx = self.events_tx.clone();
        thread::spawn(move || {
            let result = (|| {
                let loaded = load_note_file(&path).map_err(|e| e.to_string())?;
                Ok(AppEvent::NoteLoaded {
                    file_id,
                    relative_path,
                    native_path: path.clone(),
                    decoded: loaded.decoded,
                    fingerprint: loaded.fingerprint,
                })
            })();
            let event = result.unwrap_or_else(|message| AppEvent::NoteLoadFailed {
                file_id,
                path,
                message,
            });
            let _ = tx.send_blocking(event);
        });
    }

    fn navigate_to_file(&mut self, file_id: FileId, disposition: NavigationDisposition) {
        let Some(node) = self.vault.tree.node(file_id) else {
            return;
        };
        if !matches!(&node.kind, VaultNodeKind::Markdown) {
            return;
        }
        self.capture_active_view_state();
        match disposition {
            NavigationDisposition::CurrentTab => {
                self.vault.navigate_active(file_id);
            }
            NavigationDisposition::NewTab => {
                self.vault.open_new_tab(file_id);
            }
        }
        self.vault.selected_node = Some(file_id);
        self.context_menu = None;
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        self.ensure_note_loaded(file_id);
        self.restore_active_view_state();
        if let Some(document_id) = self.vault.active_document {
            self.apply_pending_search_jump(document_id);
        }
        self.reset_caret_blink();
        self.prune_unreferenced_clean_documents();
        self.mark_session_dirty();
    }

    fn spawn_open_note(&mut self, file_id: FileId) {
        self.search.pending_jump = None;
        self.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
    }

    fn activate_tab_flow(&mut self, tab_id: TabId) {
        if self.vault.active_tab == Some(tab_id) {
            return;
        }
        self.capture_active_view_state();
        self.search.pending_jump = None;
        if !self.vault.activate_tab(tab_id) {
            return;
        }
        self.vault.selected_node = self.vault.active_file();
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        if let Some(file_id) = self.vault.active_file() {
            self.ensure_note_loaded(file_id);
        }
        self.restore_active_view_state();
        self.reset_caret_blink();
        self.mark_session_dirty();
    }

    fn navigate_history(&mut self, back: bool) {
        self.capture_active_view_state();
        self.search.pending_jump = None;
        let target = if back {
            self.vault.go_back()
        } else {
            self.vault.go_forward()
        };
        let Some(file_id) = target else {
            return;
        };
        self.vault.selected_node = Some(file_id);
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        self.ensure_note_loaded(file_id);
        self.restore_active_view_state();
        self.reset_caret_blink();
        self.mark_session_dirty();
    }

    fn capture_active_view_state(&mut self) {
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let top_line = if self.editor_list_document == Some(document_id) {
            self.editor_list.logical_scroll_top().item_ix
        } else {
            self.editor.top_visible_line
        };
        self.editor.top_visible_line = top_line;
        self.editor.scrolled_from_top = top_line > 0;
        if self.vault.session.upsert_file_view_state(
            document.relative_path.clone(),
            document.editor.cursor_offset().0,
            top_line,
        ) {
            self.schedule_session_write();
        }
    }

    fn capture_scroll_position_if_changed(&mut self) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        if self.editor_list_document != Some(document_id) {
            return false;
        }
        let top_line = self.editor_list.logical_scroll_top().item_ix;
        let Some(document) = self.vault.documents.get(&document_id) else {
            return false;
        };
        self.editor.top_visible_line = top_line;
        self.editor.scrolled_from_top = top_line > 0;
        let changed = self.vault.session.upsert_file_view_state(
            document.relative_path.clone(),
            document.editor.cursor_offset().0,
            top_line,
        );
        if changed {
            self.schedule_session_write();
        }
        changed
    }

    fn restore_active_view_state(&mut self) {
        let Some(document_id) = self.vault.active_document else {
            self.editor.top_visible_line = 0;
            self.editor.scrolled_from_top = false;
            self.editor.pending_scroll_line = None;
            return;
        };
        let Some(document) = self.vault.documents.get_mut(&document_id) else {
            return;
        };
        let state = self
            .vault
            .session
            .file_view_state(&document.relative_path)
            .cloned();
        let (cursor_offset, top_line) = state
            .map(|state| (state.cursor_offset, state.top_line))
            .unwrap_or((document.editor.cursor_offset().0, 0));
        let source = document.editor.source();
        let cursor_offset = clamp_char_boundary(&source, cursor_offset.min(source.len()));
        let _ = document
            .editor
            .set_cursor(SourceOffset(cursor_offset), false);
        self.editor.reveal_line = source[..cursor_offset]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        self.editor.top_visible_line = top_line;
        self.editor.scrolled_from_top = top_line > 0;
        self.editor.pending_scroll_line = Some(top_line);
        self.editor.invalidate_projection();
    }

    fn on_tree_click(&mut self, file_id: FileId, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .rename_edit
            .as_ref()
            .is_some_and(|edit| edit.file_id == file_id)
        {
            window.focus(&self.focus_handle);
            return;
        }
        if self.rename_edit.is_some() && !self.commit_rename() {
            window.focus(&self.focus_handle);
            cx.notify();
            return;
        }
        self.context_menu = None;
        self.vault.selected_node = Some(file_id);
        let Some(node) = self.vault.tree.node(file_id).cloned() else {
            return;
        };
        match node.kind {
            // Handbook interaction: a folder single-click selects it. Expansion belongs to the
            // disclosure control or a double-click, so selecting a create target is stable.
            VaultNodeKind::Folder | VaultNodeKind::Image(_) => {}
            VaultNodeKind::Markdown => {
                self.spawn_open_note(file_id);
                window.focus(&self.focus_handle);
            }
        }
        cx.notify();
    }

    fn toggle_tree_folder(&mut self, file_id: FileId) {
        let Some(node) = self.vault.tree.node(file_id) else {
            return;
        };
        if !matches!(&node.kind, VaultNodeKind::Folder) {
            return;
        }
        let key = node.relative_path.0.to_string();
        if !self.vault.expanded.remove(&key) {
            self.vault.expanded.insert(key);
        }
        self.mark_session_dirty();
    }

    fn on_tree_double_click(&mut self, file_id: FileId, cx: &mut Context<Self>) {
        let Some(node) = self.vault.tree.node(file_id).cloned() else {
            return;
        };
        match node.kind {
            VaultNodeKind::Folder => self.toggle_tree_folder(file_id),
            VaultNodeKind::Markdown => self.begin_rename_on(file_id, RenameSurface::Tree),
            VaultNodeKind::Image(_) => {
                cx.open_with_system(&self.vault.root.resolve(&node.relative_path))
            }
        }
        cx.notify();
    }

    fn open_context_menu(&mut self, target: ContextMenuTarget, position: Point<Pixels>) {
        self.context_menu = Some(ContextMenuState { position, target });
    }

    fn begin_editor_selection(&mut self, line: usize, offset: SourceOffset, extend: bool) {
        self.reset_caret_blink();
        self.context_menu = None;
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let mut anchor = offset;
        if let Some(document) = self.vault.documents.get_mut(&document_id) {
            let safe = SourceOffset(offset.0.min(document.editor.len()));
            if extend {
                let cursor = document.editor.cursor_offset();
                anchor = document
                    .editor
                    .selection()
                    .map(|(a, b)| if cursor == a { b } else { a })
                    .unwrap_or(cursor);
                let _ = document.editor.select(anchor, safe);
            } else {
                anchor = safe;
                let _ = document.editor.set_cursor(safe, false);
            }
        }
        self.mouse_selection_anchor = Some(anchor);
        if self.editor.reveal_line != line {
            self.editor.reveal_line = line;
            self.editor.invalidate_projection();
        }
    }

    fn extend_editor_selection(&mut self, line: usize, offset: SourceOffset) {
        let Some(anchor) = self.mouse_selection_anchor else {
            return;
        };
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        if let Some(document) = self.vault.documents.get_mut(&document_id) {
            let safe = SourceOffset(offset.0.min(document.editor.len()));
            let _ = document.editor.select(anchor, safe);
        }
        if self.editor.reveal_line != line {
            self.editor.reveal_line = line;
            self.editor.invalidate_projection();
        }
        self.reset_caret_blink();
    }

    fn end_editor_selection(&mut self) {
        self.mouse_selection_anchor = None;
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.reset_caret_blink();
        if event.keystroke.key == "escape" && self.context_menu.take().is_some() {
            cx.notify();
            return;
        }
        if self.rename_edit.is_some() {
            self.handle_rename_key(event);
            cx.notify();
            return;
        }
        if self.search.mode != SearchMode::None {
            self.handle_search_key(event);
            cx.notify();
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let key = event.keystroke.key.as_str();
        let (edited, moved) = {
            let Some(document) = self.vault.documents.get_mut(&document_id) else {
                return;
            };
            let mut moved = false;
            let edited = match key {
                "backspace" => document.editor.backspace().ok().flatten().is_some(),
                "delete" => document.editor.delete_forward().ok().flatten().is_some(),
                "enter" => document.editor.insert("\n").is_ok(),
                "tab" => document.editor.insert("    ").is_ok(),
                "left" => {
                    moved = document
                        .editor
                        .move_grapheme(false, event.keystroke.modifiers.shift)
                        .is_ok();
                    false
                }
                "right" => {
                    moved = document
                        .editor
                        .move_grapheme(true, event.keystroke.modifiers.shift)
                        .is_ok();
                    false
                }
                _ => {
                    if !event.keystroke.modifiers.platform
                        && !event.keystroke.modifiers.control
                        && !event.keystroke.modifiers.alt
                    {
                        event.keystroke.key_char.as_deref().is_some_and(|text| {
                            !text.is_empty() && document.editor.insert(text).is_ok()
                        })
                    } else {
                        false
                    }
                }
            };
            if edited {
                document.mark_edited();
            }
            (edited, moved)
        };

        if edited {
            self.editor.dirty_since.insert(document_id, Instant::now());
            self.app.status_message = None;
            self.editor.invalidate_projection();
        }
        if edited || moved {
            self.sync_reveal_to_active_cursor();
            cx.notify();
        }
    }

    fn sync_reveal_to_active_cursor(&mut self) {
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let source = document.editor.source();
        let cursor = document.editor.cursor_offset().0.min(source.len());
        let line = source[..cursor]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        if self.editor.reveal_line != line {
            self.editor.reveal_line = line;
            self.editor.invalidate_projection();
        }
    }

    fn begin_rename_selected(&mut self) {
        let file_id = self.vault.selected_node.or_else(|| {
            self.vault
                .active_document
                .and_then(|id| self.vault.documents.get(&id))
                .map(|document| document.file_id)
        });
        let Some(file_id) = file_id else {
            self.show_notice("Select a file or folder to rename");
            return;
        };
        self.begin_rename_on(file_id, RenameSurface::Tree);
    }

    fn begin_rename_on(&mut self, file_id: FileId, surface: RenameSurface) {
        self.search.mode = SearchMode::None;
        self.context_menu = None;
        self.vault.selected_node = Some(file_id);
        let Some(node) = self.vault.tree.node(file_id).cloned() else {
            return;
        };
        let value = match node.kind {
            VaultNodeKind::Folder => node.name.clone(),
            VaultNodeKind::Markdown | VaultNodeKind::Image(_) => node
                .relative_path
                .0
                .file_stem()
                .unwrap_or(node.name.as_str())
                .to_owned(),
        };
        self.rename_edit = Some(RenameEdit {
            file_id,
            relative_path: node.relative_path,
            original_value: value.clone(),
            cursor: value.len(),
            value,
            surface,
        });
        self.reset_caret_blink();
    }

    fn handle_rename_key(&mut self, event: &KeyDownEvent) {
        match event.keystroke.key.as_str() {
            "escape" => {
                self.rename_edit = None;
                return;
            }
            "enter" => {
                self.commit_rename();
                return;
            }
            "left" => {
                if let Some(edit) = self.rename_edit.as_mut() {
                    edit.cursor = previous_char_boundary(&edit.value, edit.cursor);
                }
                return;
            }
            "right" => {
                if let Some(edit) = self.rename_edit.as_mut() {
                    edit.cursor = next_char_boundary(&edit.value, edit.cursor);
                }
                return;
            }
            "home" => {
                if let Some(edit) = self.rename_edit.as_mut() {
                    edit.cursor = 0;
                }
                return;
            }
            "end" => {
                if let Some(edit) = self.rename_edit.as_mut() {
                    edit.cursor = edit.value.len();
                }
                return;
            }
            "backspace" => {
                if let Some(edit) = self.rename_edit.as_mut() {
                    let previous = previous_char_boundary(&edit.value, edit.cursor);
                    if previous < edit.cursor {
                        edit.value.replace_range(previous..edit.cursor, "");
                        edit.cursor = previous;
                    }
                }
                return;
            }
            "delete" => {
                if let Some(edit) = self.rename_edit.as_mut() {
                    let next = next_char_boundary(&edit.value, edit.cursor);
                    if next > edit.cursor {
                        edit.value.replace_range(edit.cursor..next, "");
                    }
                }
                return;
            }
            _ => {}
        }
        if event.keystroke.modifiers.platform
            || event.keystroke.modifiers.control
            || event.keystroke.modifiers.alt
        {
            return;
        }
        if let Some(text) = event.keystroke.key_char.as_deref()
            && !text.is_empty()
            && let Some(edit) = self.rename_edit.as_mut()
        {
            edit.value.insert_str(edit.cursor, text);
            edit.cursor += text.len();
        }
    }

    fn commit_rename(&mut self) -> bool {
        let Some(edit) = self.rename_edit.as_ref() else {
            return true;
        };
        if edit.value == edit.original_value {
            self.rename_edit = None;
            return true;
        }
        if let Err(error) = validate_rename_stem(&edit.value) {
            let message = format!("Rename rejected: {error}");
            self.app.status_message = Some(message.clone());
            self.show_notice(message);
            return false;
        }
        let edit = self.rename_edit.take().expect("rename edit checked above");
        self.begin_file_operation(FileOperationKind::Rename {
            from: edit.relative_path,
            new_stem: edit.value,
        });
        true
    }

    fn begin_file_operation(&mut self, kind: FileOperationKind) {
        if self.pending_file_operation.is_some() {
            self.show_notice("Another file operation is waiting for save completion");
            return;
        }
        let source = kind.source().clone();
        let affected_documents = self
            .vault
            .documents
            .iter()
            .filter_map(|(document_id, document)| {
                path_is_within(&document.relative_path, &source).then_some(*document_id)
            })
            .collect::<Vec<_>>();

        if affected_documents.iter().any(|document_id| {
            self.vault
                .documents
                .get(document_id)
                .is_some_and(|document| {
                    matches!(
                        document.disk.save_state,
                        SaveState::Conflict { .. } | SaveState::Missing { .. }
                    )
                })
        }) {
            self.app.status_message =
                Some("Resolve missing/conflicted affected notes before the file operation".into());
            self.show_notice("File operation blocked by unresolved note state");
            return;
        }

        let waiting_for_save = affected_documents
            .into_iter()
            .filter(|document_id| {
                self.vault
                    .documents
                    .get(document_id)
                    .is_some_and(|document| !matches!(document.disk.save_state, SaveState::Clean))
            })
            .collect::<HashSet<_>>();

        if waiting_for_save.is_empty() {
            self.spawn_file_operation(kind);
            return;
        }

        self.app.status_message = Some("Saving affected notes before file operation…".into());
        self.show_notice("Saving affected notes before file operation…");
        let to_queue = waiting_for_save
            .iter()
            .copied()
            .filter(|document_id| !self.editor.save_in_flight.contains_key(document_id))
            .collect::<Vec<_>>();
        self.pending_file_operation = Some(PendingFileOperation {
            kind,
            waiting_for_save,
        });
        for document_id in to_queue {
            if !self.queue_save(document_id, SaveIntent::CloseFlush, None) {
                self.cancel_pending_file_operation_for(
                    document_id,
                    "File operation cancelled because the save queue is unavailable",
                );
                break;
            }
        }
    }

    fn advance_pending_file_operation(&mut self, document_id: DocumentId) {
        let ready = if let Some(pending) = self.pending_file_operation.as_mut() {
            pending.waiting_for_save.remove(&document_id);
            pending.waiting_for_save.is_empty()
        } else {
            false
        };
        if ready {
            let pending = self
                .pending_file_operation
                .take()
                .expect("pending operation checked above");
            self.spawn_file_operation(pending.kind);
        }
    }

    fn cancel_pending_file_operation_for(&mut self, document_id: DocumentId, message: &str) {
        let affected = self
            .pending_file_operation
            .as_ref()
            .is_some_and(|pending| pending.waiting_for_save.contains(&document_id));
        if affected {
            self.pending_file_operation = None;
            self.app.status_message = Some(message.into());
            self.show_notice(message);
        }
    }

    fn spawn_file_operation(&mut self, kind: FileOperationKind) {
        let root = self.vault.root.clone();
        let baseline = self.vault.tree.clone();
        let tx = self.events_tx.clone();
        self.show_notice(kind.progress_message());
        thread::spawn(move || match kind {
            FileOperationKind::Rename { from, new_stem } => {
                let result = (|| {
                    let target =
                        rename(&root, &from, &new_stem).map_err(|error| error.to_string())?;
                    let to = root
                        .relative_utf8(&target)
                        .map_err(|error| error.to_string())?;
                    let (tree, deltas) = full_reconcile_after_rename(&root, &baseline, &from, &to)
                        .map_err(|error| error.to_string())?;
                    Ok::<_, String>((tree, deltas, to))
                })();
                match result {
                    Ok((tree, deltas, to)) => {
                        let _ = tx.send_blocking(AppEvent::VaultReconciled { tree, deltas });
                        let _ = tx.send_blocking(AppEvent::OperationSucceeded {
                            message: format!("Renamed to {}", to.file_name()),
                        });
                    }
                    Err(message) => {
                        let _ = tx.send_blocking(AppEvent::OperationFailed {
                            message: format!("Rename failed: {message}"),
                        });
                    }
                }
            }
            FileOperationKind::Move { from, destination } => {
                let result = (|| {
                    let target = move_to(&root, &from, destination.as_ref())
                        .map_err(|error| error.to_string())?;
                    let to = root
                        .relative_utf8(&target)
                        .map_err(|error| error.to_string())?;
                    let (tree, deltas) = full_reconcile_after_rename(&root, &baseline, &from, &to)
                        .map_err(|error| error.to_string())?;
                    Ok::<_, String>((tree, deltas, to))
                })();
                match result {
                    Ok((tree, deltas, to)) => {
                        let _ = tx.send_blocking(AppEvent::VaultReconciled { tree, deltas });
                        let _ = tx.send_blocking(AppEvent::OperationSucceeded {
                            message: format!(
                                "Moved to {}",
                                to.0.parent().unwrap_or(to.0.as_path())
                            ),
                        });
                    }
                    Err(message) => {
                        let _ = tx.send_blocking(AppEvent::OperationFailed {
                            message: format!("Move failed: {message}"),
                        });
                    }
                }
            }
            FileOperationKind::Trash {
                from,
                affected_files,
            } => match move_to_trash(&root, &from) {
                Ok(()) => {
                    let message = format!("Moved {} to Trash", from.file_name());
                    let _ = tx.send_blocking(AppEvent::ItemsTrashed {
                        file_ids: affected_files,
                        message,
                    });
                    match full_reconcile(&root, &baseline) {
                        Ok((tree, deltas)) => {
                            let _ = tx.send_blocking(AppEvent::VaultReconciled { tree, deltas });
                        }
                        Err(error) => {
                            let _ = tx.send_blocking(AppEvent::OperationFailed {
                                message: format!(
                                    "Item was moved to Trash, but vault refresh failed: {error}"
                                ),
                            });
                        }
                    }
                }
                Err(error) => {
                    let _ = tx.send_blocking(AppEvent::OperationFailed {
                        message: format!("Trash failed: {error}"),
                    });
                }
            },
        });
    }

    fn begin_move(&mut self, file_id: FileId, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(move_prompt_options());
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |workspace, cx| {
                    workspace.finish_move_destination(file_id, path);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn finish_move_destination(&mut self, file_id: FileId, path: std::path::PathBuf) {
        let Some(source) = self
            .vault
            .tree
            .node(file_id)
            .map(|node| node.relative_path.clone())
        else {
            return;
        };
        let selected = path.canonicalize().unwrap_or(path);
        let destination = if selected == self.vault.root.native {
            None
        } else {
            let Ok(relative) = self.vault.root.relative_utf8(&selected) else {
                self.show_notice("Move destination must be inside the open vault");
                return;
            };
            let Some(node) = self.vault.tree.by_path(&relative) else {
                self.show_notice("Move destination is not a tracked vault folder");
                return;
            };
            if !matches!(&node.kind, VaultNodeKind::Folder) {
                self.show_notice("Move destination must be a folder");
                return;
            }
            Some(relative)
        };
        if destination
            .as_ref()
            .is_some_and(|folder| path_is_within(folder, &source))
        {
            self.show_notice("A folder cannot be moved into itself or its descendants");
            return;
        }
        self.begin_file_operation(FileOperationKind::Move {
            from: source,
            destination,
        });
    }

    fn begin_trash(&mut self, file_id: FileId) {
        let Some(source) = self
            .vault
            .tree
            .node(file_id)
            .map(|node| node.relative_path.clone())
        else {
            return;
        };
        let affected_files = self
            .vault
            .tree
            .nodes
            .iter()
            .filter(|node| path_is_within(&node.relative_path, &source))
            .map(|node| node.id)
            .collect::<Vec<_>>();
        self.begin_file_operation(FileOperationKind::Trash {
            from: source,
            affected_files,
        });
    }

    fn reveal_in_file_manager(&mut self, file_id: FileId, cx: &mut Context<Self>) {
        let Some(node) = self.vault.tree.node(file_id) else {
            return;
        };
        cx.reveal_path(&self.vault.root.resolve(&node.relative_path));
        self.context_menu = None;
    }

    fn on_rename_selected(
        &mut self,
        _: &RenameSelected,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.begin_rename_selected();
        window.focus(&self.focus_handle);
        cx.notify();
    }

    fn handle_search_key(&mut self, event: &KeyDownEvent) {
        match event.keystroke.key.as_str() {
            "escape" => {
                self.search.mode = SearchMode::None;
                return;
            }
            "up" => {
                self.search.selected = self.search.selected.saturating_sub(1);
                return;
            }
            "down" => {
                self.search.selected = self
                    .search
                    .selected
                    .saturating_add(1)
                    .min(self.current_search_len().saturating_sub(1));
                return;
            }
            "enter" => {
                self.activate_search_selection();
                return;
            }
            "backspace" => {
                self.search.query.pop();
            }
            _ => {
                if !event.keystroke.modifiers.platform
                    && !event.keystroke.modifiers.control
                    && !event.keystroke.modifiers.alt
                {
                    if let Some(text) = event.keystroke.key_char.as_deref() {
                        self.search.query.push_str(text);
                    }
                } else {
                    return;
                }
            }
        }
        self.search.selected = 0;
        self.search.changed_at = Some(Instant::now());
        if self.search.mode == SearchMode::QuickOpen {
            self.search.quick_results = self.vault.quick_open.query(&self.search.query, 100);
        }
    }

    fn current_search_len(&self) -> usize {
        match self.search.mode {
            SearchMode::QuickOpen => self.search.quick_results.len(),
            SearchMode::Global => self.search.global_results.len(),
            SearchMode::None => 0,
        }
    }

    fn activate_search_selection(&mut self) {
        let file_id = match self.search.mode {
            SearchMode::QuickOpen => {
                self.search.pending_jump = None;
                self.search
                    .quick_results
                    .get(self.search.selected)
                    .map(|item| item.file_id)
            }
            SearchMode::Global => {
                let hit = self
                    .search
                    .global_results
                    .get(self.search.selected)
                    .cloned();
                if let Some(hit) = hit {
                    let file_id = self
                        .vault
                        .tree
                        .nodes
                        .iter()
                        .find(|node| node.relative_path.0.as_str() == hit.relative_path)
                        .map(|node| node.id);
                    self.search.pending_jump = file_id.map(|_| PendingSearchJump {
                        relative_path: hit.relative_path,
                        terms: hit.terms,
                    });
                    file_id
                } else {
                    self.search.pending_jump = None;
                    None
                }
            }
            SearchMode::None => None,
        };
        if let Some(file_id) = file_id {
            self.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
            self.search.mode = SearchMode::None;
        }
    }

    fn apply_pending_search_jump(&mut self, document_id: DocumentId) {
        let Some(pending) = self.search.pending_jump.clone() else {
            return;
        };
        let match_line = {
            let Some(document) = self.vault.documents.get_mut(&document_id) else {
                return;
            };
            if document.relative_path.0.as_str() != pending.relative_path {
                return;
            }
            let source = document.editor.source();
            if let Some(range) = locate_current_match(&source, &pending.terms) {
                let _ = document
                    .editor
                    .select(SourceOffset(range.start), SourceOffset(range.end));
                Some(
                    source[..range.start]
                        .bytes()
                        .filter(|byte| *byte == b'\n')
                        .count(),
                )
            } else {
                let _ = document.editor.set_cursor(SourceOffset(0), false);
                None
            }
        };
        let line = match_line.unwrap_or(0);
        self.editor.reveal_line = line;
        self.editor.pending_scroll_line = Some(line);
        self.editor.invalidate_projection();
        self.reset_caret_blink();
        self.app.status_message = Some(if match_line.is_some() {
            format!("Search match: {}", pending.relative_path)
        } else {
            format!(
                "Search match changed on disk; opened {} at the start",
                pending.relative_path
            )
        });
        self.search.pending_jump = None;
    }

    fn maybe_dispatch_search(&mut self) -> bool {
        if self.search.mode != SearchMode::Global {
            return false;
        }
        let Some(changed_at) = self.search.changed_at else {
            return false;
        };
        if changed_at.elapsed() < SEARCH_DELAY
            || self.search.query == self.search.last_dispatched_query
        {
            return false;
        }
        self.search_worker.interrupt.interrupt();
        self.search.generation.0 = self.search.generation.0.wrapping_add(1);
        let request = SearchRequest {
            generation: self.search.generation,
            user_query: self.search.query.clone(),
        };
        if self.search_worker.requests.try_send(request).is_ok() {
            self.search.last_dispatched_query = self.search.query.clone();
            return true;
        }
        false
    }

    fn apply_search_result(&mut self, result: SearchWorkerResult) {
        match result {
            SearchWorkerResult::Results { generation, hits }
                if generation == self.search.generation =>
            {
                self.search.global_results = hits
            }
            SearchWorkerResult::InvalidQuery {
                generation,
                message,
            }
            | SearchWorkerResult::Failed {
                generation,
                message,
            } if generation == self.search.generation => self.app.status_message = Some(message),
            SearchWorkerResult::Cancelled { .. }
            | SearchWorkerResult::Results { .. }
            | SearchWorkerResult::InvalidQuery { .. }
            | SearchWorkerResult::Failed { .. } => {}
        }
    }

    fn maybe_autosave(&mut self) -> bool {
        let now = Instant::now();
        let due = self
            .editor
            .dirty_since
            .iter()
            .filter_map(|(id, since)| (now.duration_since(*since) >= AUTOSAVE_DELAY).then_some(*id))
            .collect::<Vec<_>>();
        let mut queued = false;
        for document_id in due {
            if self.editor.save_in_flight.contains_key(&document_id) {
                continue;
            }
            queued |= self.queue_save(document_id, SaveIntent::Autosave, None);
        }
        queued
    }

    fn queue_save(
        &mut self,
        document_id: DocumentId,
        intent: SaveIntent,
        forced_base: Option<SaveBase>,
    ) -> bool {
        let Some(document) = self.vault.documents.get_mut(&document_id) else {
            return false;
        };
        if matches!(document.disk.save_state, SaveState::Conflict { .. }) && forced_base.is_none() {
            return false;
        }
        let revision = document.editor.revision();
        let raw = encode_utf8(
            &document.editor.source(),
            document.disk.line_ending,
            document.disk.had_utf8_bom,
        );
        let expected_base = forced_base.unwrap_or_else(|| {
            document
                .disk
                .base_fingerprint
                .map_or(SaveBase::Missing, SaveBase::Existing)
        });
        let request = SaveRequest {
            document_id,
            file_id: document.file_id,
            target_path: document.native_path.clone(),
            snapshot_revision: revision,
            raw_bytes: Arc::from(raw),
            expected_base,
            intent,
            queued_at: Instant::now(),
        };
        document.disk.save_state = SaveState::Saving {
            snapshot_revision: revision,
            current_revision: revision,
        };
        if self.save_worker.requests.try_send(request).is_ok() {
            self.editor.save_in_flight.insert(document_id, revision.0);
            self.editor.dirty_since.remove(&document_id);
            true
        } else {
            document.disk.save_state = SaveState::Error {
                local_revision: revision,
                error: SaveFailure::Io("save queue is full".into()),
            };
            false
        }
    }

    fn apply_save_result(&mut self, result: SaveResult) {
        match result {
            SaveResult::Committed {
                document_id,
                revision,
                fingerprint,
            } => {
                self.editor.save_in_flight.remove(&document_id);
                let mut clean = false;
                let mut flush_latest = false;
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.disk.base_fingerprint = Some(fingerprint);
                    document.last_saved_revision = revision;
                    if document.editor.revision() == revision {
                        document.disk.save_state = SaveState::Clean;
                        let doc = index_document(document, fingerprint);
                        let _ = self
                            .index_writer
                            .commands
                            .try_send(IndexCommand::Upsert(doc));
                        clean = true;
                    } else {
                        document.disk.save_state = SaveState::Dirty {
                            revision: document.editor.revision(),
                        };
                        self.editor.dirty_since.insert(document_id, Instant::now());
                        flush_latest = self.pending_tab_close.contains_key(&document_id)
                            || self.pending_file_operation.as_ref().is_some_and(|pending| {
                                pending.waiting_for_save.contains(&document_id)
                            });
                    }
                }
                if clean {
                    self.close_pending_tabs_for_document(document_id);
                    self.advance_pending_file_operation(document_id);
                    self.prune_unreferenced_clean_documents();
                } else if flush_latest && !self.editor.save_in_flight.contains_key(&document_id) {
                    if self.queue_save(document_id, SaveIntent::CloseFlush, None) {
                        self.app.status_message =
                            Some("Waiting for the latest edits to reach disk".into());
                    } else {
                        self.pending_tab_close.remove(&document_id);
                        self.cancel_pending_file_operation_for(
                            document_id,
                            "File operation cancelled because the save queue is unavailable",
                        );
                        self.app.status_message =
                            Some("Could not queue the latest edits for durable save".into());
                    }
                }
            }
            SaveResult::Conflict {
                document_id,
                revision: _,
                observed,
            } => {
                self.editor.save_in_flight.remove(&document_id);
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.disk.save_state = SaveState::Conflict {
                        local_revision: document.editor.revision(),
                        observed_disk: ConflictObservation {
                            fingerprint: observed,
                            path: document.native_path.clone(),
                            message: "File changed on disk during save".into(),
                        },
                    };
                }
                self.cancel_pending_file_operation_for(
                    document_id,
                    "File operation paused because a note has a disk conflict",
                );
            }
            SaveResult::Failed {
                document_id,
                revision: _,
                message,
            } => {
                self.editor.save_in_flight.remove(&document_id);
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.disk.save_state = SaveState::Error {
                        local_revision: document.editor.revision(),
                        error: SaveFailure::Io(message),
                    };
                }
                self.cancel_pending_file_operation_for(
                    document_id,
                    "File operation cancelled because a note could not be saved",
                );
            }
        }
    }

    fn begin_open_vault(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(vault_prompt_options());
        let settings = self.app.settings.clone();
        let diagnostics = self.app.diagnostics;
        cx.spawn(async move |_, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = cx.update(|cx| {
                    bootstrap::prepare_and_open(path, settings, diagnostics, false, cx)
                });
            }
        })
        .detach();
    }

    fn on_open_vault(&mut self, _: &OpenVault, _window: &mut Window, cx: &mut Context<Self>) {
        self.begin_open_vault(cx);
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.app.sidebar_visible = !self.app.sidebar_visible;
        cx.notify();
    }

    fn on_toggle_sidebar(&mut self, _: &ToggleSidebar, _: &mut Window, cx: &mut Context<Self>) {
        self.toggle_sidebar(cx);
    }
    fn on_quick_open(&mut self, _: &QuickOpen, window: &mut Window, cx: &mut Context<Self>) {
        self.reset_caret_blink();
        if self.rename_edit.is_some() && !self.commit_rename() {
            window.focus(&self.focus_handle);
            cx.notify();
            return;
        }
        self.search.mode = SearchMode::QuickOpen;
        self.search.query.clear();
        self.search.selected = 0;
        self.search.quick_results = self.vault.quick_open.query("", 100);
        window.focus(&self.focus_handle);
        cx.notify();
    }
    fn activate_global_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reset_caret_blink();
        if self.rename_edit.is_some() && !self.commit_rename() {
            window.focus(&self.focus_handle);
            cx.notify();
            return;
        }
        self.app.sidebar_visible = true;
        self.search.mode = SearchMode::Global;
        self.search.selected = 0;
        self.search.changed_at = Some(Instant::now());
        window.focus(&self.focus_handle);
        cx.notify();
    }

    fn on_search_all(&mut self, _: &SearchAll, window: &mut Window, cx: &mut Context<Self>) {
        self.activate_global_search(window, cx);
    }
    fn on_save_note(&mut self, _: &SaveNote, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.vault.active_document {
            self.queue_save(id, SaveIntent::Explicit, None);
            cx.notify();
        }
    }
    fn on_undo(&mut self, _: &Undo, _: &mut Window, cx: &mut Context<Self>) {
        self.edit_history(true);
        cx.notify();
    }
    fn on_redo(&mut self, _: &Redo, _: &mut Window, cx: &mut Context<Self>) {
        self.edit_history(false);
        cx.notify();
    }
    fn copy_editor_selection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get(&id) else {
            return false;
        };
        let Some((a, b)) = document.editor.selection().filter(|(a, b)| a != b) else {
            return false;
        };
        let source = document.editor.source();
        let range = a.0.min(b.0)..a.0.max(b.0);
        cx.write_to_clipboard(ClipboardItem::new_string(source[range].to_owned()));
        true
    }

    fn cut_editor_selection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get_mut(&id) else {
            return false;
        };
        let Some((a, b)) = document.editor.selection().filter(|(a, b)| a != b) else {
            return false;
        };
        let source = document.editor.source();
        let range = a.0.min(b.0)..a.0.max(b.0);
        cx.write_to_clipboard(ClipboardItem::new_string(source[range.clone()].to_owned()));
        if document.editor.replace(range, "").is_err() {
            return false;
        }
        document.mark_edited();
        self.editor.dirty_since.insert(id, Instant::now());
        self.editor.invalidate_projection();
        self.sync_reveal_to_active_cursor();
        true
    }

    fn paste_editor_clipboard(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return false;
        };
        let Some(id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get_mut(&id) else {
            return false;
        };
        if document.editor.insert(&text).is_err() {
            return false;
        }
        document.mark_edited();
        self.editor.dirty_since.insert(id, Instant::now());
        self.editor.invalidate_projection();
        self.sync_reveal_to_active_cursor();
        true
    }

    fn select_all_editor(&mut self) -> bool {
        let Some(id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get_mut(&id) else {
            return false;
        };
        let len = document.editor.len();
        document
            .editor
            .select(SourceOffset(0), SourceOffset(len))
            .is_ok()
    }

    fn on_copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if self.copy_editor_selection(cx) {
            cx.notify();
        }
    }
    fn on_cut(&mut self, _: &Cut, _: &mut Window, cx: &mut Context<Self>) {
        if self.cut_editor_selection(cx) {
            cx.notify();
        }
    }
    fn on_paste(&mut self, _: &Paste, _: &mut Window, cx: &mut Context<Self>) {
        if self.paste_editor_clipboard(cx) {
            cx.notify();
        }
    }
    fn on_select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        if self.select_all_editor() {
            cx.notify();
        }
    }
    fn edit_history(&mut self, undo: bool) {
        let Some(id) = self.vault.active_document else {
            return;
        };
        let changed = if let Some(document) = self.vault.documents.get_mut(&id) {
            let changed = if undo {
                document.editor.undo()
            } else {
                document.editor.redo()
            };
            if changed {
                document.mark_edited();
                self.editor.dirty_since.insert(id, Instant::now());
                self.editor.invalidate_projection();
            }
            changed
        } else {
            false
        };
        if changed {
            self.sync_reveal_to_active_cursor();
        }
    }
    fn request_close_tab(&mut self, tab_id: TabId, cx: &mut Context<Self>) {
        let document_id = self
            .vault
            .tabs
            .iter()
            .find(|tab| tab.id == tab_id)
            .and_then(|tab| self.vault.file_to_document.get(&tab.current_file).copied());
        let Some(document_id) = document_id else {
            self.close_tab(tab_id);
            cx.notify();
            return;
        };
        if let Some(document) = self.vault.documents.get(&document_id) {
            if matches!(document.disk.save_state, SaveState::Conflict { .. }) {
                self.app.status_message =
                    Some("Resolve the disk conflict before closing this tab".into());
                cx.notify();
                return;
            }
            if !matches!(document.disk.save_state, SaveState::Clean) {
                let tabs = self.pending_tab_close.entry(document_id).or_default();
                if !tabs.contains(&tab_id) {
                    tabs.push(tab_id);
                }
                if self.editor.save_in_flight.contains_key(&document_id) {
                    self.app.status_message =
                        Some("Close requested; waiting for the current save".into());
                } else if self.queue_save(document_id, SaveIntent::CloseFlush, None) {
                    self.app.status_message =
                        Some("Close requested; waiting for durable save".into());
                } else {
                    self.pending_tab_close.remove(&document_id);
                    self.app.status_message =
                        Some("Could not queue durable save; tab remains open".into());
                }
                cx.notify();
                return;
            }
        }
        self.close_tab(tab_id);
        cx.notify();
    }

    fn close_pending_tabs_for_document(&mut self, document_id: DocumentId) {
        let Some(tabs) = self.pending_tab_close.remove(&document_id) else {
            return;
        };
        let file_id = self
            .vault
            .documents
            .get(&document_id)
            .map(|document| document.file_id);
        for tab_id in tabs {
            let still_points_to_document = file_id.is_some_and(|file_id| {
                self.vault
                    .tabs
                    .iter()
                    .find(|tab| tab.id == tab_id)
                    .is_some_and(|tab| tab.current_file == file_id)
            });
            if still_points_to_document {
                self.close_tab(tab_id);
            }
        }
    }

    fn on_close_tab(&mut self, _: &CloseTab, _: &mut Window, cx: &mut Context<Self>) {
        let Some(tab_id) = self.vault.active_tab else {
            return;
        };
        self.request_close_tab(tab_id, cx);
    }

    fn on_new_note(&mut self, _: &NewNote, _: &mut Window, cx: &mut Context<Self>) {
        self.spawn_create(false);
        self.show_notice("Creating note…");
        cx.notify();
    }
    fn on_new_folder(&mut self, _: &NewFolder, _: &mut Window, cx: &mut Context<Self>) {
        self.spawn_create(true);
        self.show_notice("Creating folder…");
        cx.notify();
    }
    fn spawn_create(&self, folder: bool) {
        let root = self.vault.root.clone();
        let baseline = self.vault.tree.clone();
        let parent = self.vault.create_parent();
        let tx = self.events_tx.clone();
        thread::spawn(move || {
            let result = if folder {
                create_folder(&root, parent.as_ref())
            } else {
                create_note(&root, parent.as_ref())
            };
            match result {
                Ok(path) => {
                    let display_name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("item")
                        .to_owned();
                    match (root.relative_utf8(&path), full_reconcile(&root, &baseline)) {
                        (Ok(relative_path), Ok((tree, deltas))) => {
                            let _ = tx.send_blocking(AppEvent::VaultReconciled { tree, deltas });
                            let _ = tx.send_blocking(AppEvent::ItemCreated {
                                relative_path,
                                open_note: !folder,
                                display_name,
                            });
                        }
                        (Err(error), _) | (_, Err(error)) => {
                            let _ = tx.send_blocking(AppEvent::OperationFailed {
                                message: format!(
                                    "Created {display_name}, but refresh failed: {error}"
                                ),
                            });
                        }
                    }
                }
                Err(error) => {
                    let _ = tx.send_blocking(AppEvent::OperationFailed {
                        message: error.to_string(),
                    });
                }
            }
        });
    }

    fn keep_mine(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.vault.active_document else {
            return;
        };
        let base =
            self.vault
                .documents
                .get(&id)
                .and_then(|document| match &document.disk.save_state {
                    SaveState::Conflict { observed_disk, .. } => Some(
                        observed_disk
                            .fingerprint
                            .map_or(SaveBase::Missing, |observed| SaveBase::ConflictConfirmed {
                                observed,
                            }),
                    ),
                    _ => None,
                });
        if let Some(base) = base {
            let intent = match base {
                SaveBase::ConflictConfirmed { observed } => SaveIntent::ConflictKeepMine {
                    confirmed_against: ConflictToken { observed },
                },
                _ => SaveIntent::Explicit,
            };
            self.queue_save(id, intent, Some(base));
            cx.notify();
        }
    }

    fn on_keep_mine(&mut self, _: &KeepMine, _: &mut Window, cx: &mut Context<Self>) {
        self.keep_mine(cx);
    }

    fn reload_disk(&mut self) {
        let Some(id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&id) else {
            return;
        };
        let path = document.native_path.clone();
        let tx = self.events_tx.clone();
        thread::spawn(move || match load_note_file(&path) {
            Ok(loaded) => {
                let _ = tx.send_blocking(AppEvent::DiskReloaded {
                    document_id: id,
                    decoded: loaded.decoded,
                    fingerprint: loaded.fingerprint,
                });
            }
            Err(error) => {
                let _ = tx.send_blocking(AppEvent::OperationFailed {
                    message: error.to_string(),
                });
            }
        });
    }

    fn on_reload_disk(&mut self, _: &ReloadDisk, _: &mut Window, _: &mut Context<Self>) {
        self.reload_disk();
    }

    fn save_copy(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&id) else {
            return;
        };
        let suggested = format!(
            "{}-local-copy.md",
            document.relative_path.0.file_stem().unwrap_or("note")
        );
        let receiver = cx.prompt_for_new_path(&self.vault.root.native, Some(&suggested));
        let raw = encode_utf8(
            &document.editor.source(),
            document.disk.line_ending,
            document.disk.had_utf8_bom,
        );
        let tx = self.events_tx.clone();
        cx.spawn(async move |_, _cx| {
            if let Ok(Ok(Some(path))) = receiver.await {
                thread::spawn(move || {
                    let event = match write_copy_atomic(&path, &raw) {
                        Ok(()) => AppEvent::OperationSucceeded {
                            message: format!("Saved copy to {}", path.display()),
                        },
                        Err(message) => AppEvent::OperationFailed { message },
                    };
                    let _ = tx.send_blocking(event);
                });
            }
        })
        .detach();
    }

    fn on_save_copy(&mut self, _: &SaveCopy, _: &mut Window, cx: &mut Context<Self>) {
        self.save_copy(cx);
    }

    fn close_tab(&mut self, tab_id: TabId) {
        if self.vault.active_tab == Some(tab_id) {
            self.capture_active_view_state();
        }
        if !self.vault.close_tab(tab_id) {
            return;
        }
        self.vault.selected_node = self.vault.active_file();
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        if let Some(file_id) = self.vault.active_file() {
            self.ensure_note_loaded(file_id);
        }
        self.restore_active_view_state();
        self.prune_unreferenced_clean_documents();
        self.mark_session_dirty();
    }

    fn prune_unreferenced_clean_documents(&mut self) {
        for document_id in self.vault.prune_unreferenced_clean_documents() {
            self.editor.dirty_since.remove(&document_id);
            self.editor.save_in_flight.remove(&document_id);
            self.pending_tab_close.remove(&document_id);
        }
    }

    fn sync_session_model(&mut self) {
        self.vault.session.schema = 1;
        self.vault.sync_session_navigation();
        let mut expanded = self
            .vault
            .expanded
            .iter()
            .filter_map(|path| {
                self.vault
                    .tree
                    .nodes
                    .iter()
                    .find(|node| node.relative_path.0.as_str() == path)
                    .map(|node| node.relative_path.clone())
            })
            .collect::<Vec<_>>();
        expanded.sort_by(|a, b| a.0.cmp(&b.0));
        self.vault.session.expanded_folders = expanded;
        self.vault.session.tree_sort = self.vault.tree_sort;
    }

    fn schedule_session_write(&mut self) {
        if !self.vault.session.persistence_writable() {
            return;
        }
        if self.vault.session != self.last_persisted_session && self.session_dirty_since.is_none() {
            self.session_dirty_since = Some(Instant::now());
        }
    }

    fn mark_session_dirty(&mut self) {
        self.sync_session_model();
        self.schedule_session_write();
    }

    fn maybe_persist_session(&mut self) -> bool {
        let mut changed = false;
        if self
            .session_write_thread
            .as_ref()
            .is_some_and(thread::JoinHandle::is_finished)
        {
            let handle = self
                .session_write_thread
                .take()
                .expect("finished session writer checked above");
            match handle.join() {
                Ok((snapshot, Ok(()))) => {
                    self.last_persisted_session = snapshot;
                    if self.vault.session == self.last_persisted_session {
                        self.session_dirty_since = None;
                    } else if self.session_dirty_since.is_none() {
                        self.session_dirty_since = Some(Instant::now());
                    }
                }
                Ok((_snapshot, Err(message))) => {
                    tracing::warn!(%message, "failed to persist vault session");
                    self.app.status_message =
                        Some(format!("Session state could not be saved: {message}"));
                    if self.session_dirty_since.is_none() {
                        self.session_dirty_since = Some(Instant::now());
                    }
                    changed = true;
                }
                Err(_) => {
                    tracing::warn!("vault session writer panicked");
                    self.app.status_message = Some("Session state writer failed".into());
                    if self.session_dirty_since.is_none() {
                        self.session_dirty_since = Some(Instant::now());
                    }
                    changed = true;
                }
            }
        }

        let due = self
            .session_dirty_since
            .is_some_and(|since| since.elapsed() >= SESSION_WRITE_DELAY);
        if due && self.session_write_thread.is_none() {
            self.sync_session_model();
            if self.vault.session == self.last_persisted_session {
                self.session_dirty_since = None;
                return changed;
            }
            let cache_dir = self.vault._instance_lock.cache_dir.clone();
            let snapshot = self.vault.session.clone();
            self.session_dirty_since = None;
            self.session_write_thread = Some(thread::spawn(move || {
                let result =
                    save_vault_session(&cache_dir, &snapshot).map_err(|error| error.to_string());
                (snapshot, result)
            }));
        }
        changed
    }

    fn render_tree(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let rows = visible_rows(&self.vault.tree, &self.vault.expanded, self.vault.tree_sort);
        let weak = cx.weak_entity();
        let mut tree = div()
            .id("file-tree-scroll")
            .flex_1()
            .overflow_y_scroll()
            .py_2();
        for row in rows {
            let id = row.node.id;
            let selected = self.vault.selected_node == Some(id);
            let is_folder = matches!(row.node.kind, VaultNodeKind::Folder);
            let expanded = is_folder
                && self
                    .vault
                    .expanded
                    .contains(row.node.relative_path.0.as_str());
            let display_name = match &row.node.kind {
                VaultNodeKind::Markdown => row
                    .node
                    .relative_path
                    .0
                    .file_stem()
                    .unwrap_or(row.node.name.as_str())
                    .to_owned(),
                _ => row.node.name.clone(),
            };

            let disclosure = if is_folder {
                let weak = weak.clone();
                div()
                    .id(SharedString::from(format!("tree-disclosure-{}", id.0)))
                    .size(px(18.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_sm()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .child(icons::icon(
                        if expanded {
                            icons::CHEVRON_DOWN
                        } else {
                            icons::CHEVRON_RIGHT
                        },
                        14.0,
                        TEXT_MUTED,
                    ))
                    .on_click(move |_, _, app| {
                        app.stop_propagation();
                        let _ = weak.update(app, |this, cx| {
                            this.vault.selected_node = Some(id);
                            this.toggle_tree_folder(id);
                            cx.notify();
                        });
                    })
            } else {
                div()
                    .size(px(18.0))
                    .flex_none()
                    .id(SharedString::from(format!(
                        "tree-disclosure-placeholder-{}",
                        id.0
                    )))
            };

            let mut label = div()
                .id(SharedString::from(format!("tree-label-{}", id.0)))
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .text_ellipsis();
            if let Some(edit) = self.rename_edit.as_ref().filter(|edit| edit.file_id == id) {
                if edit.surface == RenameSurface::Tree {
                    let cursor = clamp_char_boundary(&edit.value, edit.cursor);
                    let (before, after) = edit.value.split_at(cursor);
                    let mut caret = div().w(px(1.0)).h(px(15.0)).flex_none();
                    if self.caret_visible {
                        caret = caret.bg(TEXT);
                    }
                    label = label
                        .flex()
                        .items_center()
                        .text_color(TEXT)
                        .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            let _ = this.commit_rename();
                            cx.notify();
                        }))
                        .child(before.to_owned())
                        .child(caret)
                        .child(after.to_owned());
                } else {
                    label = label.child(edit.value.clone());
                }
            } else {
                label = label.child(display_name);
            }
            let left = 4.0 + row.depth as f32 * 18.0;
            let mut line = div()
                .id(SharedString::from(format!("tree-{}", id.0)))
                .h(px(TREE_ROW_HEIGHT))
                .flex()
                .items_center()
                .gap_1()
                .pl(px(left))
                .pr_2()
                .text_size(px(13.5))
                .text_color(TEXT_CHROME)
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                .child(disclosure)
                .child(label);
            if selected {
                line = line.bg(BG_SELECTED);
            }
            line = line
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                        if event.click_count >= 2 {
                            this.on_tree_double_click(id, cx);
                        } else {
                            this.on_tree_click(id, window, cx);
                        }
                    }),
                )
                .on_mouse_down(MouseButton::Right, {
                    let weak = weak.clone();
                    move |event: &MouseDownEvent, _window, app| {
                        let _ = weak.update(app, |this, cx| {
                            if this.rename_edit.is_some() && !this.commit_rename() {
                                cx.notify();
                                return;
                            }
                            this.vault.selected_node = Some(id);
                            this.open_context_menu(ContextMenuTarget::Tree(id), event.position);
                            cx.notify();
                        });
                    }
                });
            tree = tree.child(line);
        }
        tree
    }

    fn render_sidebar(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let rail = div()
            .w(px(RAIL_WIDTH))
            .h_full()
            .border_r_1()
            .border_color(BORDER)
            .bg(BG_RAIL)
            .flex()
            .flex_col()
            .items_center()
            .pt_2()
            .gap_2()
            .child(self.rail_search_button(cx))
            .child(self.rail_new_note_button(cx))
            .child(self.rail_open_vault_button(cx));

        let content = if !self.app.sidebar_visible {
            div().w(px(0.0)).h_full()
        } else if self.search.mode == SearchMode::Global {
            self.render_global_search(cx)
        } else {
            let vault_name = self
                .vault
                .root
                .native
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("Vault")
                .to_owned();
            let toolbar = div()
                .h(px(SIDEBAR_TOOLBAR_HEIGHT))
                .flex_none()
                .flex()
                .items_center()
                .justify_end()
                .px_3()
                .border_b_1()
                .border_color(BORDER)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(self.new_note_button("sidebar-new-note", cx))
                        .child(self.new_folder_button("sidebar-new-folder", cx))
                        .child(self.tree_sort_button(cx))
                        .child(self.collapse_tree_button(cx)),
                );
            let footer = div()
                .h(px(34.0))
                .flex_none()
                .border_t_1()
                .border_color(BORDER)
                .px_3()
                .flex()
                .items_center()
                .text_size(px(11.5))
                .text_color(TEXT_MUTED)
                .child(
                    div()
                        .min_w(px(0.0))
                        .flex_1()
                        .text_ellipsis()
                        .child(vault_name),
                );
            div()
                .w(px(DEFAULT_TREE_WIDTH))
                .h_full()
                .bg(BG_SIDEBAR)
                .flex()
                .flex_col()
                .child(toolbar)
                .child(self.render_tree(cx))
                .child(footer)
        };
        div().h_full().flex().child(rail).child(content)
    }

    fn tree_sort_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("sidebar-sort")
            .size(px(26.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .on_click(cx.listener(|this, _, _, cx| {
                this.vault.tree_sort = this.vault.tree_sort.next();
                let label = this.vault.tree_sort.label();
                this.show_notice(format!("File tree sort: {label}"));
                this.mark_session_dirty();
                cx.notify();
            }))
            .child(icons::icon(icons::SORT, 16.0, TEXT_MUTED))
    }

    fn collapse_tree_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("sidebar-collapse")
            .size(px(26.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .on_click(cx.listener(|this, _, _, cx| {
                if !this.vault.expanded.is_empty() {
                    this.vault.expanded.clear();
                    this.mark_session_dirty();
                }
                cx.notify();
            }))
            .child(icons::icon(icons::COLLAPSE, 16.0, TEXT_MUTED))
    }

    fn rail_search_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("rail-search")
            .size(px(32.0))
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(15.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_click(cx.listener(|this, _, window, cx| this.activate_global_search(window, cx)))
            .child(icons::icon(icons::SEARCH, 17.0, TEXT_MUTED))
    }

    fn rail_open_vault_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("rail-open-vault")
            .size(px(32.0))
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(15.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_click(cx.listener(|this, _, _, cx| this.begin_open_vault(cx)))
            .child(icons::icon(icons::FOLDER, 17.0, TEXT_MUTED))
    }

    fn rail_new_note_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("rail-new-note")
            .size(px(32.0))
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(15.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_click(cx.listener(|this, _, _, cx| {
                this.spawn_create(false);
                this.show_notice("Creating note…");
                cx.notify();
            }))
            .child(icons::icon(icons::EDIT, 17.0, TEXT_MUTED))
    }

    fn new_note_button(
        &self,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .size(px(26.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(14.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_click(cx.listener(|this, _, _, cx| {
                this.spawn_create(false);
                this.show_notice("Creating note…");
                cx.notify();
            }))
            .child(icons::icon(icons::EDIT, 16.0, TEXT_MUTED))
    }

    fn new_folder_button(
        &self,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .size(px(26.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(14.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_click(cx.listener(|this, _, _, cx| {
                this.spawn_create(true);
                this.show_notice("Creating folder…");
                cx.notify();
            }))
            .child(icons::icon(icons::FOLDER_PLUS, 16.0, TEXT_MUTED))
    }

    fn top_open_vault_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("top-open-vault")
            .size(px(26.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(14.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_click(cx.listener(|this, _, _, cx| this.begin_open_vault(cx)))
            .child(icons::icon(icons::FOLDER, 17.0, TEXT_MUTED))
    }

    fn top_toggle_sidebar_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("top-toggle-sidebar")
            .size(px(26.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(14.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
            .child(icons::icon(icons::PANEL_LEFT, 16.0, TEXT_MUTED))
    }

    fn render_global_search(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let mut results = div()
            .id("global-search-scroll")
            .flex_1()
            .overflow_y_scroll();
        for (index, hit) in self.search.global_results.iter().enumerate() {
            let selected = index == self.search.selected;
            let snippet_text = single_line_snippet(&hit.snippet);
            let highlights = snippet_highlights(&snippet_text, &hit.terms)
                .into_iter()
                .map(|range| {
                    (
                        range,
                        HighlightStyle {
                            color: Some(Hsla::from(TEXT)),
                            background_color: Some(Hsla::from(SEARCH_MATCH_BG)),
                            ..Default::default()
                        },
                    )
                })
                .collect::<Vec<_>>();
            let snippet = StyledText::new(snippet_text).with_highlights(highlights);
            let mut row = div()
                .id(SharedString::from(format!("search-{index}")))
                .h(px(SEARCH_RESULT_HEIGHT))
                .px_3()
                .py_1()
                .border_b_1()
                .border_color(BORDER)
                .flex()
                .flex_col()
                .justify_center()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .child(
                    div()
                        .h(px(20.0))
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .text_ellipsis()
                        .text_size(px(13.5))
                        .text_color(TEXT)
                        .child(result_file_name(&hit.relative_path).to_owned()),
                )
                .child(
                    div()
                        .h(px(20.0))
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .text_ellipsis()
                        .text_size(px(12.0))
                        .text_color(TEXT_MUTED)
                        .child(snippet),
                );
            if selected {
                row = row.bg(BG_SELECTED);
            }
            let file_id = self
                .vault
                .tree
                .nodes
                .iter()
                .find(|node| node.relative_path.0.as_str() == hit.relative_path)
                .map(|node| node.id);
            let pending = PendingSearchJump {
                relative_path: hit.relative_path.clone(),
                terms: hit.terms.clone(),
            };
            row = row.on_click(cx.listener(move |this, _, _, cx| {
                if let Some(file_id) = file_id {
                    this.search.pending_jump = Some(pending.clone());
                    this.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
                    this.search.mode = SearchMode::None;
                    cx.notify();
                }
            }));
            results = results.child(row);
        }
        div()
            .w(px(DEFAULT_TREE_WIDTH))
            .h_full()
            .bg(BG_SIDEBAR)
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(SEARCH_INPUT_HEIGHT))
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_1()
                    .border_b_1()
                    .border_color(BORDER)
                    .text_size(px(13.0))
                    .text_color(TEXT)
                    .child(
                        div()
                            .id("search-back-to-tree")
                            .size(px(28.0))
                            .flex_none()
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.search.mode = SearchMode::None;
                                this.search.pending_jump = None;
                                this.reset_caret_blink();
                                window.focus(&this.focus_handle);
                                cx.notify();
                            }))
                            .child(icons::icon(icons::ARROW_LEFT, 15.0, TEXT_MUTED)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(format!(
                                "Search: {}{}",
                                self.search.query,
                                if self.caret_visible { "▏" } else { " " }
                            )),
                    ),
            )
            .child(results)
    }

    fn render_topbar(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let left_width = if self.app.sidebar_visible {
            RAIL_WIDTH + DEFAULT_TREE_WIDTH
        } else {
            104.0
        };
        let left_chrome = div()
            .w(px(left_width))
            .h_full()
            .flex_none()
            .border_r_1()
            .border_color(BORDER)
            .bg(BG_TAB)
            .pl(px(76.0))
            .pr_2()
            .flex()
            .items_center()
            .gap_1()
            .child(self.top_open_vault_button(cx))
            .child(div().flex_1())
            .child(self.top_toggle_sidebar_button(cx));

        let mut tabs = div()
            .h_full()
            .flex_1()
            .min_w(px(0.0))
            .overflow_hidden()
            .bg(BG_TAB)
            .flex()
            .items_end();
        if self.vault.tabs.is_empty() {
            tabs = tabs.child(
                div()
                    .h_full()
                    .min_w(px(0.0))
                    .max_w(px(220.0))
                    .px_3()
                    .flex()
                    .items_center()
                    .text_size(px(13.0))
                    .text_color(TEXT_MUTED)
                    .child("No open flow"),
            );
        } else {
            for tab in self.vault.tabs.clone() {
                let tab_id = tab.id;
                let file_id = tab.current_file;
                let active = self.vault.active_tab == Some(tab_id);
                let label = self
                    .vault
                    .file_to_document
                    .get(&file_id)
                    .and_then(|document_id| self.vault.documents.get(document_id))
                    .map(tab_label)
                    .or_else(|| {
                        self.vault.tree.node(file_id).map(|node| {
                            node.relative_path
                                .0
                                .file_stem()
                                .unwrap_or(node.name.as_str())
                                .to_owned()
                        })
                    })
                    .unwrap_or_else(|| "Missing note".into());
                let select = div()
                    .id(SharedString::from(format!("tab-select-{}", tab_id.0)))
                    .flex_1()
                    .min_w(px(0.0))
                    .h_full()
                    .pl_3()
                    .pr_1()
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.rename_edit.is_some() && !this.commit_rename() {
                            cx.notify();
                            return;
                        }
                        this.context_menu = None;
                        this.activate_tab_flow(tab_id);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .min_w(px(0.0))
                            .flex_1()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(label),
                    );
                let close = div()
                    .id(SharedString::from(format!("tab-close-{}", tab_id.0)))
                    .size(px(28.0))
                    .mr_1()
                    .rounded_sm()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(TEXT_MUTED)
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.request_close_tab(tab_id, cx);
                    }))
                    .child(icons::icon(icons::CLOSE, 13.5, TEXT_MUTED));
                let tab = div()
                    .id(SharedString::from(format!("tab-{}", tab_id.0)))
                    .h_full()
                    .flex_1()
                    .min_w(px(92.0))
                    .max_w(px(250.0))
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .border_r_1()
                    .border_color(BORDER)
                    .text_size(px(13.0))
                    .text_color(if active { TEXT } else { TEXT_MUTED })
                    .bg(if active { BG_ROOT } else { BG_TAB_INACTIVE })
                    .child(select)
                    .child(close);
                tabs = tabs.child(tab);
            }
        }

        div()
            .h(px(48.0))
            .w_full()
            .flex_none()
            .window_control_area(WindowControlArea::Drag)
            .bg(BG_TAB)
            .border_b_1()
            .border_color(BORDER)
            .flex()
            .items_center()
            .child(left_chrome)
            .child(tabs)
    }

    fn render_editor_toolbar(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let active = self.vault.active_file().and_then(|file_id| {
            self.vault
                .path_for_file(file_id)
                .map(|path| (file_id, path.0.to_string()))
        });
        let breadcrumb = active
            .as_ref()
            .map(|(_, path)| path.clone())
            .unwrap_or_else(|| "No note selected".to_owned());

        let mut title = div()
            .id("editor-title")
            .flex_1()
            .min_w(px(0.0))
            .max_w(px(720.0))
            .h(px(30.0))
            .px_3()
            .rounded_sm()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(12.5))
            .text_color(TEXT_CHROME);

        if let Some((file_id, _)) = active {
            if let Some(edit) = self
                .rename_edit
                .as_ref()
                .filter(|edit| edit.file_id == file_id)
            {
                title = title.text_color(TEXT);
                if edit.surface == RenameSurface::Header {
                    let cursor = clamp_char_boundary(&edit.value, edit.cursor);
                    let (before, after) = edit.value.split_at(cursor);
                    let mut caret = div().w(px(1.0)).h(px(16.0)).flex_none();
                    if self.caret_visible {
                        caret = caret.bg(TEXT);
                    }
                    title = title
                        .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            let _ = this.commit_rename();
                            cx.notify();
                        }))
                        .child(before.to_owned())
                        .child(caret)
                        .child(after.to_owned());
                } else {
                    title = title.child(
                        div()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(edit.value.clone()),
                    );
                }
            } else {
                title = title
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.begin_rename_on(file_id, RenameSurface::Header);
                        window.focus(&this.focus_handle);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(breadcrumb),
                    );
            }
        } else {
            title = title.child(breadcrumb);
        }

        div()
            .h(px(40.0))
            .w_full()
            .flex_none()
            .bg(BG_ROOT)
            .border_b_1()
            .border_color(BORDER)
            .px_3()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .w(px(68.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(self.history_button(
                        "editor-back",
                        icons::ARROW_LEFT,
                        self.vault.can_go_back(),
                        true,
                        cx,
                    ))
                    .child(self.history_button(
                        "editor-forward",
                        icons::ARROW_RIGHT,
                        self.vault.can_go_forward(),
                        false,
                        cx,
                    )),
            )
            .child(title)
            .child(div().w(px(68.0)).flex_none())
    }

    fn history_button(
        &self,
        id: &'static str,
        icon_path: &'static str,
        enabled: bool,
        back: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let color = if enabled { TEXT_CHROME } else { TEXT_MUTED };
        let mut button = div()
            .id(id)
            .size(px(28.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .child(icons::icon(icon_path, 15.0, color));
        if enabled {
            button = button
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.navigate_history(back);
                    cx.notify();
                }));
        }
        button
    }

    fn sync_editor_list(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        block_count: usize,
    ) {
        let old_count = self.editor_list.item_count();
        let document_changed = self.editor_list_document != Some(document_id);
        if document_changed {
            self.editor_list.reset(block_count);
        } else if old_count != block_count {
            self.editor_list.splice(0..old_count, block_count);
        } else if block_count > 0 {
            if self.editor_list_revision != Some(revision) {
                let index = self.editor.reveal_line.min(block_count - 1);
                self.editor_list.splice(index..index + 1, 1);
            }
            if self.editor_list_reveal_line != self.editor.reveal_line {
                let old = self.editor_list_reveal_line.min(block_count - 1);
                let new = self.editor.reveal_line.min(block_count - 1);
                if old != new {
                    self.editor_list.splice(old..old + 1, 1);
                    self.editor_list.splice(new..new + 1, 1);
                }
            }
        }
        self.editor_list_document = Some(document_id);
        self.editor_list_revision = Some(revision);
        self.editor_list_reveal_line = self.editor.reveal_line;
    }

    fn scroll_editor_to_top(&mut self) {
        if self.editor_list.item_count() > 0 {
            self.editor_list.scroll_to(ListOffset {
                item_ix: 0,
                offset_in_item: px(0.0),
            });
        }
        self.editor.top_visible_line = 0;
        self.editor.scrolled_from_top = false;
        if let Some(document_id) = self.vault.active_document
            && let Some(document) = self.vault.documents.get(&document_id)
            && self.vault.session.upsert_file_view_state(
                document.relative_path.clone(),
                document.editor.cursor_offset().0,
                0,
            )
        {
            self.schedule_session_write();
        }
    }

    fn render_editor(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let Some(document_id) = self.vault.active_document else {
            return div()
                .flex_1()
                .h_full()
                .bg(BG_ROOT)
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(14.0))
                .text_color(TEXT_MUTED)
                .child("Open a Markdown note from the file tree or press Cmd/Ctrl+P");
        };

        let Some(document) = self.vault.documents.get(&document_id) else {
            return div().flex_1();
        };
        let source = document.editor.source();
        let revision = document.editor.revision();
        let caret = document.editor.cursor_offset();
        let selection = document.editor.selection().and_then(|(a, b)| {
            (a != b).then_some(SourceOffset(a.0.min(b.0))..SourceOffset(a.0.max(b.0)))
        });
        let conflict = matches!(document.disk.save_state, SaveState::Conflict { .. });
        let map = self.editor.projection(document_id, revision, &source);
        self.sync_editor_list(document_id, revision, map.blocks.len());
        if let Some(line) = self.editor.pending_scroll_line.take() {
            let item_count = self.editor_list.item_count();
            if item_count == 0 {
                self.editor.top_visible_line = 0;
                self.editor.scrolled_from_top = false;
            } else {
                let line = line.min(item_count - 1);
                self.editor_list.scroll_to(ListOffset {
                    item_ix: line,
                    offset_in_item: px(0.0),
                });
                self.editor.top_visible_line = line;
                self.editor.scrolled_from_top = line > 0;
            }
        }

        let weak = cx.weak_entity();
        let focus_handle = self.focus_handle.clone();
        let map_for_list = map.clone();
        let source_for_list = Arc::new(source);
        let block_count = map.blocks.len();
        let caret_visible = self.caret_visible;
        let editor_list = list(self.editor_list.clone(), move |index, _window, _app| {
            let block = map_for_list.blocks[index].clone();
            let line_index = block.line_index;
            let decorations = editor_block::BlockDecorations {
                selection: selection.clone(),
                caret: Some(caret),
                caret_visible,
            };
            let (round_top, round_bottom) = code_block_rounding(&map_for_list, index);
            let copy_text = code_block_copy_text(&map_for_list, &source_for_list, index);
            let (element, text_layout) = render_editor_block(
                &block,
                index,
                block_count,
                &decorations,
                round_top,
                round_bottom,
                copy_text,
                weak.clone(),
            );

            let down_block = block.clone();
            let down_layout = text_layout.clone();
            let down_weak = weak.clone();
            let down_focus = focus_handle.clone();
            let move_block = block.clone();
            let move_layout = text_layout.clone();
            let move_weak = weak.clone();
            let up_weak = weak.clone();
            let out_weak = weak.clone();
            let context_weak = weak.clone();
            let context_focus = focus_handle.clone();

            element
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &MouseDownEvent, window, app| {
                        window.focus(&down_focus);
                        let offset = source_offset_for_pointer(
                            &down_block,
                            down_layout.as_ref(),
                            event.position,
                        );
                        let _ = down_weak.update(app, |this, cx| {
                            if this.rename_edit.is_some() && !this.commit_rename() {
                                cx.notify();
                                return;
                            }
                            this.begin_editor_selection(line_index, offset, event.modifiers.shift);
                            cx.notify();
                        });
                    },
                )
                .on_mouse_move(move |event: &MouseMoveEvent, _window, app| {
                    if event.pressed_button != Some(MouseButton::Left) {
                        return;
                    }
                    let offset = source_offset_for_pointer(
                        &move_block,
                        move_layout.as_ref(),
                        event.position,
                    );
                    let _ = move_weak.update(app, |this, cx| {
                        this.extend_editor_selection(line_index, offset);
                        cx.notify();
                    });
                })
                .on_mouse_up(MouseButton::Left, move |_, _, app| {
                    let _ = up_weak.update(app, |this, _| this.end_editor_selection());
                })
                .on_mouse_up_out(MouseButton::Left, move |_, _, app| {
                    let _ = out_weak.update(app, |this, _| this.end_editor_selection());
                })
                .on_mouse_down(
                    MouseButton::Right,
                    move |event: &MouseDownEvent, window, app| {
                        window.focus(&context_focus);
                        let _ = context_weak.update(app, |this, cx| {
                            if this.rename_edit.is_some() && !this.commit_rename() {
                                cx.notify();
                                return;
                            }
                            this.open_context_menu(ContextMenuTarget::Editor, event.position);
                            cx.notify();
                        });
                    },
                )
                .into_any_element()
        });

        let mut body = div()
            .relative()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .bg(BG_ROOT)
            .cursor(CursorStyle::IBeam)
            .child(editor_list.w_full().h_full());
        if self.editor.scrolled_from_top {
            body = body.child(
                div()
                    .id("editor-scroll-top")
                    .absolute()
                    .top(px(14.0))
                    .right(px(16.0))
                    .size(px(34.0))
                    .rounded_md()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.scroll_editor_to_top();
                        cx.notify();
                    }))
                    .child(icons::icon(icons::ARROW_UP, 17.0, TEXT_CHROME)),
            );
        }
        let mut root = div().flex_1().h_full().min_w(px(0.0)).flex().flex_col();
        if conflict {
            root = root.child(self.render_conflict_banner(cx));
        }
        root.child(body)
    }

    fn render_conflict_banner(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .w_full()
            .min_h(px(62.0))
            .px_4()
            .py_2()
            .bg(gpui::rgba(0x5a2630dd))
            .border_b_1()
            .border_color(gpui::rgb(0x8f3a50))
            .flex()
            .items_center()
            .gap_3()
            .text_size(px(13.0))
            .text_color(gpui::rgb(0xffd5df))
            .child(div().flex_1().child(CONFLICT_COPY))
            .child(
                div()
                    .id("conflict-keep-mine")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(BG_SELECTED)
                    .border_1()
                    .border_color(BORDER)
                    .cursor_pointer()
                    .hover(|s| s.bg(BG_HOVER))
                    .child("Keep Mine")
                    .on_click(cx.listener(|this, _, _, cx| this.keep_mine(cx))),
            )
            .child(
                div()
                    .id("conflict-reload-disk")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(BG_SELECTED)
                    .border_1()
                    .border_color(BORDER)
                    .cursor_pointer()
                    .hover(|s| s.bg(BG_HOVER))
                    .child("Reload Disk")
                    .on_click(cx.listener(|this, _, _, _| this.reload_disk())),
            )
            .child(
                div()
                    .id("conflict-save-copy")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(BG_SELECTED)
                    .border_1()
                    .border_color(BORDER)
                    .cursor_pointer()
                    .hover(|s| s.bg(BG_HOVER))
                    .child("Save Copy")
                    .on_click(cx.listener(|this, _, _, cx| this.save_copy(cx))),
            )
    }

    fn render_status(&self) -> gpui::Div {
        let save = self
            .vault
            .active_document
            .and_then(|id| self.vault.documents.get(&id))
            .map_or("Ready", |doc| save_label(&doc.disk.save_state));
        let index = self
            .search
            .indexing
            .map(|(done, total)| format!("Indexing {done}/{total}"))
            .unwrap_or_default();
        let document_stats = self
            .vault
            .active_document
            .and_then(|id| self.vault.documents.get(&id))
            .map(|doc| {
                let source = doc.editor.source();
                format!(
                    "Words: {}   Characters: {}",
                    source.split_whitespace().count(),
                    source.chars().count()
                )
            })
            .unwrap_or_default();
        div()
            .h(px(24.0))
            .w_full()
            .flex_none()
            .bg(BG_TAB)
            .border_t_1()
            .border_color(BORDER)
            .px_3()
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(10.5))
            .text_color(TEXT_MUTED)
            .child(
                self.app
                    .status_message
                    .clone()
                    .unwrap_or_else(|| save.to_owned()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(index)
                    .child(document_stats),
            )
    }

    fn render_quick_open(&self) -> gpui::Div {
        if self.search.mode != SearchMode::QuickOpen {
            return div();
        }
        let mut results = div()
            .id("quick-open-results")
            .max_h(px(480.0))
            .overflow_y_scroll();
        for (index, item) in self
            .search
            .quick_results
            .iter()
            .take(MAX_VISIBLE_RESULTS)
            .enumerate()
        {
            let selected = index == self.search.selected;
            let mut row = div()
                .h(px(38.0))
                .px_3()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(12.5))
                .text_color(TEXT)
                .child(item.file_name.clone())
                .child(
                    div()
                        .text_color(TEXT_MUTED)
                        .text_size(px(10.5))
                        .child(item.relative_path.0.to_string()),
                );
            if selected {
                row = row.bg(BG_SELECTED);
            }
            results = results.child(row);
        }
        div()
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .right(px(0.0))
            .bottom(px(24.0))
            .flex()
            .justify_center()
            .items_start()
            .pt(px(72.0))
            .child(
                div()
                    .w(px(MODAL_WIDTH))
                    .rounded_lg()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .overflow_hidden()
                    .child(
                        div()
                            .h(px(48.0))
                            .px_4()
                            .flex()
                            .items_center()
                            .border_b_1()
                            .border_color(BORDER)
                            .text_size(px(14.0))
                            .text_color(TEXT)
                            .child(format!(
                                "› {}{}",
                                self.search.query,
                                if self.caret_visible { "▏" } else { " " }
                            )),
                    )
                    .child(results),
            )
    }

    fn render_context_menu(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let Some(menu) = self.context_menu.clone() else {
            return div().id("context-menu-empty");
        };
        let item_base = || {
            div()
                .h(px(30.0))
                .w_full()
                .px_3()
                .rounded_sm()
                .flex()
                .items_center()
                .text_size(px(12.5))
                .text_color(TEXT_CHROME)
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
        };

        let mut panel = div()
            .id("context-menu")
            .absolute()
            .left(menu.position.x)
            .top(menu.position.y)
            .w(px(190.0))
            .p_1()
            .rounded_md()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .shadow_lg()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                if this.context_menu.take().is_some() {
                    cx.notify();
                }
            }));

        match menu.target {
            ContextMenuTarget::Editor => {
                panel =
                    panel
                        .child(
                            item_base()
                                .id("context-cut")
                                .child("Cut")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.context_menu = None;
                                    this.cut_editor_selection(cx);
                                    cx.notify();
                                })),
                        )
                        .child(
                            item_base()
                                .id("context-copy")
                                .child("Copy")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.context_menu = None;
                                    this.copy_editor_selection(cx);
                                    cx.notify();
                                })),
                        )
                        .child(item_base().id("context-paste").child("Paste").on_click(
                            cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.paste_editor_clipboard(cx);
                                cx.notify();
                            }),
                        ))
                        .child(div().h(px(1.0)).my_1().bg(BORDER))
                        .child(
                            item_base()
                                .id("context-select-all")
                                .child("Select All")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.context_menu = None;
                                    this.select_all_editor();
                                    cx.notify();
                                })),
                        );
            }
            ContextMenuTarget::Tree(file_id) => {
                let is_markdown = self
                    .vault
                    .tree
                    .node(file_id)
                    .is_some_and(|node| matches!(&node.kind, VaultNodeKind::Markdown));
                if is_markdown {
                    panel = panel
                        .child(
                            item_base()
                                .id("context-open-new-tab")
                                .child("Open in New Tab")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.search.pending_jump = None;
                                    this.navigate_to_file(file_id, NavigationDisposition::NewTab);
                                    cx.notify();
                                })),
                        )
                        .child(div().h(px(1.0)).my_1().bg(BORDER));
                }
                panel =
                    panel
                        .child(
                            item_base()
                                .id("context-new-note")
                                .child("New Note")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.vault.selected_node = Some(file_id);
                                    this.spawn_create(false);
                                    this.show_notice("Creating note…");
                                    cx.notify();
                                })),
                        )
                        .child(
                            item_base()
                                .id("context-new-folder")
                                .child("New Folder")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.vault.selected_node = Some(file_id);
                                    this.spawn_create(true);
                                    this.show_notice("Creating folder…");
                                    cx.notify();
                                })),
                        )
                        .child(div().h(px(1.0)).my_1().bg(BORDER))
                        .child(item_base().id("context-rename").child("Rename").on_click(
                            cx.listener(move |this, _, window, cx| {
                                this.context_menu = None;
                                this.begin_rename_on(file_id, RenameSurface::Tree);
                                window.focus(&this.focus_handle);
                                cx.notify();
                            }),
                        ))
                        .child(
                            item_base()
                                .id("context-move")
                                .child("Move…")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.begin_move(file_id, cx);
                                    cx.notify();
                                })),
                        )
                        .child(
                            item_base()
                                .id("context-trash")
                                .child("Move to Trash")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.begin_trash(file_id);
                                    cx.notify();
                                })),
                        )
                        .child(div().h(px(1.0)).my_1().bg(BORDER))
                        .child(
                            item_base()
                                .id("context-reveal")
                                .child("Reveal in File Manager")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.reveal_in_file_manager(file_id, cx);
                                    cx.notify();
                                })),
                        );
            }
        }
        panel
    }

    fn render_notice(&self) -> gpui::Div {
        let Some(notice) = &self.app.notice else {
            return div();
        };
        div()
            .absolute()
            .right(px(18.0))
            .bottom(px(42.0))
            .max_w(px(420.0))
            .px_3()
            .py_2()
            .rounded_md()
            .bg(BG_SELECTED)
            .border_1()
            .border_color(BORDER)
            .shadow_lg()
            .text_size(px(12.0))
            .text_color(TEXT)
            .child(notice.message.clone())
    }
}

impl Drop for WorkspaceWindow {
    fn drop(&mut self) {
        self.capture_active_view_state();
        self.sync_session_model();
        if let Some(handle) = self.session_write_thread.take() {
            if let Ok((snapshot, Ok(()))) = handle.join() {
                self.last_persisted_session = snapshot;
            }
        }
        if self.vault.session.persistence_writable()
            && self.vault.session != self.last_persisted_session
        {
            if let Err(error) =
                save_vault_session(&self.vault._instance_lock.cache_dir, &self.vault.session)
            {
                tracing::warn!(%error, "failed final vault session flush");
            }
        }
    }
}

impl Focusable for WorkspaceWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for WorkspaceWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let topbar = self.render_topbar(cx);
        let sidebar = self.render_sidebar(cx);
        let editor_toolbar = self.render_editor_toolbar(cx);
        let editor = self.render_editor(cx);
        let status = self.render_status();
        let quick_open = self.render_quick_open();
        let notice = self.render_notice();
        let context_menu = self.render_context_menu(cx);

        div()
            .size_full()
            .bg(BG_ROOT)
            .font_family(UI_FONT_FAMILY)
            .text_color(TEXT)
            .track_focus(&self.focus_handle)
            .key_context("Workspace")
            .on_key_down(cx.listener(Self::on_key_down))
            .on_action(cx.listener(Self::on_open_vault))
            .on_action(cx.listener(Self::on_toggle_sidebar))
            .on_action(cx.listener(Self::on_quick_open))
            .on_action(cx.listener(Self::on_search_all))
            .on_action(cx.listener(Self::on_save_note))
            .on_action(cx.listener(Self::on_new_note))
            .on_action(cx.listener(Self::on_new_folder))
            .on_action(cx.listener(Self::on_close_tab))
            .on_action(cx.listener(Self::on_rename_selected))
            .on_action(cx.listener(Self::on_undo))
            .on_action(cx.listener(Self::on_redo))
            .on_action(cx.listener(Self::on_cut))
            .on_action(cx.listener(Self::on_copy))
            .on_action(cx.listener(Self::on_paste))
            .on_action(cx.listener(Self::on_select_all))
            .on_action(cx.listener(Self::on_keep_mine))
            .on_action(cx.listener(Self::on_reload_disk))
            .on_action(cx.listener(Self::on_save_copy))
            .flex()
            .flex_col()
            .child(topbar)
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .flex()
                    .child(sidebar)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .h_full()
                            .flex()
                            .flex_col()
                            .child(editor_toolbar)
                            .child(editor)
                            .child(status),
                    ),
            )
            .child(quick_open)
            .child(notice)
            .child(context_menu)
    }
}

fn render_editor_block(
    block: &VisualBlock,
    index: usize,
    block_count: usize,
    decorations: &editor_block::BlockDecorations,
    round_top: bool,
    round_bottom: bool,
    copy_text: Option<String>,
    weak: gpui::WeakEntity<WorkspaceWindow>,
) -> (gpui::Stateful<gpui::Div>, Option<TextLayout>) {
    let prepared = editor_block::prepare(block, decorations);
    let style = prepared.primary_style;
    let is_code = prepared.is_code;
    let is_rule = prepared.is_rule;
    let is_blank = prepared.is_blank;
    let is_hidden_only = prepared.is_hidden_only;
    let caret_byte = prepared.caret_byte;
    let mut text_layout = None;

    let inner = if is_hidden_only {
        div().w_full().h(px(EDITOR_HIDDEN_LINE_HEIGHT))
    } else if is_code {
        let text = StyledText::new(prepared.text.clone()).with_highlights(prepared.highlights);
        let layout = text.layout().clone();
        text_layout = Some(layout.clone());
        let mut row = div()
            .relative()
            .w_full()
            .min_w(px(0.0))
            .min_h(px(31.0))
            .bg(BG_CODE)
            .px(px(18.0))
            .pt(px(if round_top { 10.0 } else { 3.0 }))
            .pb(px(if round_bottom { 10.0 } else { 3.0 }))
            .text_size(px(editor_block::font_px(style)))
            .line_height(px(editor_block::line_height_px(style)))
            .text_color(CODE)
            .whitespace_normal()
            .cursor(CursorStyle::IBeam)
            .child(text);
        if round_top {
            row = row.rounded_t_md();
        }
        if round_bottom {
            row = row.rounded_b_md();
        }
        if let Some(caret_byte) = caret_byte {
            if prepared.text.is_empty() {
                row = row.child(
                    div()
                        .absolute()
                        .left(px(18.0))
                        .top(px(if round_top { 11.0 } else { 4.0 }))
                        .w(px(1.0))
                        .h(px(20.0))
                        .bg(TEXT),
                );
            } else {
                let caret_layout = layout.clone();
                row = row.child(
                    canvas(
                        |_, _, _| (),
                        move |_, _, window, _| {
                            if let Some(position) = caret_layout.position_for_index(caret_byte) {
                                window.paint_quad(fill(
                                    gpui::Bounds::new(
                                        position,
                                        size(px(1.0), caret_layout.line_height()),
                                    ),
                                    TEXT,
                                ));
                            }
                        },
                    )
                    .absolute()
                    .top(px(0.0))
                    .right(px(0.0))
                    .bottom(px(0.0))
                    .left(px(0.0)),
                );
            }
        }
        if let Some(copy_text) = copy_text {
            let language = crate::ui::syntax::normalize_language(block.code_language.as_deref())
                .map(str::to_ascii_uppercase);
            row = row.child(
                div()
                    .absolute()
                    .top(px(7.0))
                    .right(px(10.0))
                    .flex()
                    .items_center()
                    .gap_1()
                    .when_some(language, |controls, language| {
                        controls.child(
                            div()
                                .h(px(22.0))
                                .px_2()
                                .rounded_sm()
                                .flex()
                                .items_center()
                                .text_size(px(9.5))
                                .text_color(TEXT_MUTED)
                                .child(language),
                        )
                    })
                    .child(
                        div()
                            .id(SharedString::from(format!("code-copy-{index}")))
                            .h(px(22.0))
                            .px_2()
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(10.0))
                            .text_color(TEXT_MUTED)
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                            .on_click(move |_, _, app| {
                                app.stop_propagation();
                                app.write_to_clipboard(ClipboardItem::new_string(
                                    copy_text.clone(),
                                ));
                                let _ = weak.update(app, |this, cx| {
                                    this.show_notice("Code copied");
                                    cx.notify();
                                });
                            })
                            .child("COPY"),
                    ),
            );
        }
        row
    } else if is_rule {
        div()
            .w_full()
            .h(px(38.0))
            .flex()
            .items_center()
            .child(div().w_full().border_t_1().border_color(BORDER))
    } else if is_blank {
        let mut blank = div()
            .relative()
            .w_full()
            .h(px(EDITOR_BLANK_LINE_HEIGHT))
            .cursor(CursorStyle::IBeam);
        if caret_byte == Some(0) {
            blank = blank.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(4.0))
                    .w(px(1.0))
                    .h(px(20.0))
                    .bg(TEXT),
            );
        }
        blank
    } else {
        let text = StyledText::new(prepared.text.clone()).with_highlights(prepared.highlights);
        let layout = text.layout().clone();
        text_layout = Some(layout.clone());
        let mut row = div()
            .relative()
            .w_full()
            .min_w(px(0.0))
            .text_size(px(editor_block::font_px(style)))
            .line_height(px(editor_block::line_height_px(style)))
            .text_color(editor_block::color(style))
            .cursor(CursorStyle::IBeam)
            .whitespace_normal()
            .child(text);
        if let Some(caret_byte) = caret_byte {
            let caret_layout = layout;
            row = row.child(
                canvas(
                    |_, _, _| (),
                    move |_, _, window, _| {
                        if let Some(position) = caret_layout.position_for_index(caret_byte) {
                            window.paint_quad(fill(
                                gpui::Bounds::new(
                                    position,
                                    size(px(1.0), caret_layout.line_height()),
                                ),
                                TEXT,
                            ));
                        }
                    },
                )
                .absolute()
                .top(px(0.0))
                .right(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0)),
            );
        }
        if style == inkvault_core::display_map::TextStyleId::Quote {
            row = row
                .border_l_2()
                .border_color(BORDER)
                .pl_3()
                .text_color(TEXT_MUTED);
        }
        row
    };

    let heading_top = match style {
        inkvault_core::display_map::TextStyleId::Heading1 => 18.0,
        inkvault_core::display_map::TextStyleId::Heading2 => 14.0,
        inkvault_core::display_map::TextStyleId::Heading3
        | inkvault_core::display_map::TextStyleId::Heading => 10.0,
        _ => 0.0,
    };
    let heading_bottom = match style {
        inkvault_core::display_map::TextStyleId::Heading1 => 8.0,
        inkvault_core::display_map::TextStyleId::Heading2 => 6.0,
        inkvault_core::display_map::TextStyleId::Heading3
        | inkvault_core::display_map::TextStyleId::Heading => 4.0,
        _ => 0.0,
    };

    let mut content = div()
        .w_full()
        .max_w(px(EDITOR_CONTENT_MAX_WIDTH))
        .mx_auto()
        .child(inner);
    let top_padding = if index == 0 {
        EDITOR_TOP_PADDING
    } else if is_code {
        0.0
    } else {
        heading_top
    };
    if top_padding > 0.0 {
        content = content.pt(px(top_padding));
    }
    let bottom_padding = if index + 1 == block_count {
        EDITOR_BOTTOM_PADDING
    } else if is_code {
        0.0
    } else {
        heading_bottom
    };
    if bottom_padding > 0.0 {
        content = content.pb(px(bottom_padding));
    }

    (
        div()
            .id(SharedString::from(format!(
                "editor-block-{}",
                block.line_index
            )))
            .w_full()
            .px(px(EDITOR_HORIZONTAL_PADDING))
            .child(content),
        text_layout,
    )
}

fn source_offset_for_pointer(
    block: &VisualBlock,
    layout: Option<&TextLayout>,
    position: Point<Pixels>,
) -> SourceOffset {
    let Some(layout) = layout else {
        return block.source.start;
    };
    let visible = layout
        .index_for_position(position)
        .unwrap_or_else(|nearest| nearest)
        .min(layout.len());
    visible_byte_to_source(block, visible)
}

fn clamp_char_boundary(text: &str, cursor: usize) -> usize {
    if cursor >= text.len() {
        return text.len();
    }
    text.char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index <= cursor)
        .last()
        .unwrap_or(0)
}

fn previous_char_boundary(text: &str, cursor: usize) -> usize {
    let cursor = clamp_char_boundary(text, cursor);
    text.char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index < cursor)
        .last()
        .unwrap_or(0)
}

fn next_char_boundary(text: &str, cursor: usize) -> usize {
    let cursor = clamp_char_boundary(text, cursor);
    text.char_indices()
        .map(|(index, _)| index)
        .find(|index| *index > cursor)
        .unwrap_or(text.len())
}

fn code_block_rounding(map: &DisplayMap, index: usize) -> (bool, bool) {
    let Some(block) = map.blocks.get(index) else {
        return (false, false);
    };
    let Some(part) = block.code_block else {
        return (false, false);
    };
    let visible = block_has_visible_content(block);
    let previous = index.checked_sub(1).and_then(|i| map.blocks.get(i));
    let next = map.blocks.get(index + 1);
    let round_top = match part {
        CodeBlockPart::OpeningFence => visible,
        CodeBlockPart::Body => previous.is_none_or(|previous| {
            previous.code_block != Some(CodeBlockPart::Body) && !block_has_visible_content(previous)
        }),
        CodeBlockPart::ClosingFence => false,
    };
    let round_bottom = match part {
        CodeBlockPart::ClosingFence => visible,
        CodeBlockPart::Body => next.is_none_or(|next| {
            next.code_block != Some(CodeBlockPart::Body) && !block_has_visible_content(next)
        }),
        CodeBlockPart::OpeningFence => false,
    };
    (round_top, round_bottom)
}

fn block_has_visible_content(block: &VisualBlock) -> bool {
    block.runs.iter().any(|run| match run {
        inkvault_core::display_map::VisualRun::Text { text, .. } => !text.is_empty(),
        inkvault_core::display_map::VisualRun::Replacement { label, .. } => !label.is_empty(),
        inkvault_core::display_map::VisualRun::Hidden { .. } => false,
    })
}

fn code_block_copy_text(map: &DisplayMap, source: &str, index: usize) -> Option<String> {
    let block = map.blocks.get(index)?;
    let opening_index = match block.code_block {
        Some(CodeBlockPart::OpeningFence) => index,
        Some(CodeBlockPart::Body) if index > 0 => {
            let previous = map.blocks.get(index - 1)?;
            if previous.code_block == Some(CodeBlockPart::OpeningFence)
                && !block_has_visible_content(previous)
            {
                index - 1
            } else {
                return None;
            }
        }
        _ => return None,
    };
    let opening = map.blocks.get(opening_index)?;
    let body_start = if source.as_bytes().get(opening.source.end.0) == Some(&b'\n') {
        opening.source.end.0 + 1
    } else {
        opening.source.end.0
    };
    let body_end = map.blocks[opening_index + 1..]
        .iter()
        .find(|block| block.code_block == Some(CodeBlockPart::ClosingFence))
        .map_or(source.len(), |block| block.source.start.0);
    if body_start > body_end || body_end > source.len() {
        return None;
    }
    let body = &source[body_start..body_end];
    Some(body.strip_suffix('\n').unwrap_or(body).to_owned())
}

fn start_watcher_service(
    root: inkvault_core::VaultRoot,
    mut tree: inkvault_core::vault::VaultTreeSnapshot,
    tx: Sender<AppEvent>,
) {
    thread::Builder::new()
        .name("inkvault-reconcile".into())
        .spawn(move || {
            let watcher = match VaultWatcher::start(&root.native) {
                Ok(watcher) => watcher,
                Err(error) => {
                    let _ = tx.send_blocking(AppEvent::WatcherFailed {
                        message: error.to_string(),
                    });
                    return;
                }
            };
            if watcher.using_polling {
                let _ = tx.try_send(AppEvent::WatcherUsingPolling);
            }
            while watcher.hints.recv_blocking().is_ok() {
                match full_reconcile(&root, &tree) {
                    Ok((next, deltas)) => {
                        tree = next.clone();
                        let _ = tx.send_blocking(AppEvent::VaultReconciled { tree: next, deltas });
                    }
                    Err(error) => {
                        let _ = tx.try_send(AppEvent::OperationFailed {
                            message: format!("Vault reconcile failed: {error}"),
                        });
                    }
                }
            }
        })
        .expect("failed to start reconcile thread");
}

fn start_initial_index(
    root: inkvault_core::VaultRoot,
    tree: inkvault_core::vault::VaultTreeSnapshot,
    commands: Sender<IndexCommand>,
    tx: Sender<AppEvent>,
) {
    thread::Builder::new().name("inkvault-initial-index".into()).spawn(move || {
        let notes = tree.nodes.iter().filter(|node| matches!(&node.kind, VaultNodeKind::Markdown)).cloned().collect::<Vec<_>>();
        let total = notes.len();
        let mut indexed = 0usize;
        let mut failed = 0usize;
        for (position, node) in notes.into_iter().enumerate() {
            let path = root.resolve(&node.relative_path);
            let loaded = match load_note_file(&path) {
                Ok(loaded) => loaded,
                Err(error) => {
                    failed += 1;
                    tracing::warn!(path = %path.display(), %error, "initial search indexing skipped unreadable note");
                    let processed = position + 1;
                    if processed % 32 == 0 || processed == total {
                        let _ = tx.try_send(AppEvent::IndexProgress { indexed: processed, total });
                    }
                    continue;
                }
            };
            let title = title_from_source(&loaded.decoded.text, &node.name);
            let mtime_ns = loaded.modified.and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos().min(i64::MAX as u128) as i64);
            let document = IndexDocument {
                relative_path: node.relative_path.0.to_string(),
                file_name: node.name,
                title: Some(title),
                body: loaded.decoded.text,
                mtime_ns,
                size_bytes: loaded.raw_len.min(i64::MAX as u64) as i64,
                content_hash: Some(loaded.fingerprint.blake3.to_vec()),
            };
            if commands.send_blocking(IndexCommand::Upsert(document)).is_ok() {
                indexed += 1;
            } else {
                failed += 1;
            }
            let processed = position + 1;
            if processed % 32 == 0 || processed == total {
                let _ = tx.try_send(AppEvent::IndexProgress { indexed: processed, total });
            }
        }
        let _ = tx.send_blocking(AppEvent::IndexFinished { indexed, total, failed });
    }).expect("failed to start initial index thread");
}

fn index_document(document: &Document, fingerprint: ContentFingerprint) -> IndexDocument {
    let body = document.editor.source();
    let title = title_from_source(&body, document.relative_path.file_name());
    IndexDocument {
        relative_path: document.relative_path.0.to_string(),
        file_name: document.relative_path.file_name().to_owned(),
        title: Some(title),
        body,
        mtime_ns: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
            .min(i64::MAX as u128) as i64,
        size_bytes: fingerprint.len.min(i64::MAX as u64) as i64,
        content_hash: Some(fingerprint.blake3.to_vec()),
    }
}

fn path_is_within(path: &VaultRelativePath, parent: &VaultRelativePath) -> bool {
    path.0.strip_prefix(&parent.0).is_ok()
}

fn rewritten_relative_path(
    path: &VaultRelativePath,
    from: &VaultRelativePath,
    to: &VaultRelativePath,
) -> Option<VaultRelativePath> {
    let suffix = path.0.strip_prefix(&from.0).ok()?;
    Some(if suffix.as_str().is_empty() {
        to.clone()
    } else {
        VaultRelativePath(to.0.join(suffix))
    })
}

fn is_markdown_path(path: &inkvault_core::VaultRelativePath) -> bool {
    path.0
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}
