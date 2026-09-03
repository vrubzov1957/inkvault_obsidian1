use crate::{
    app_events::AppEvent,
    bootstrap::{self, WorkspaceInit},
    commands::*,
    models::{AppModel, EditorViewState, PendingSearchJump, SearchMode, SearchState, VaultModel},
    platform::paths::vault_prompt_options,
    ui::{
        conflict_banner::CONFLICT_COPY,
        editor::{EDITOR_HORIZONTAL_PADDING, EDITOR_LINE_HEIGHT, EDITOR_TOP_PADDING},
        editor_block,
        file_tree::visible_rows,
        quick_open::{MAX_VISIBLE_RESULTS, MODAL_WIDTH},
        search_panel::{SEARCH_INPUT_HEIGHT, SEARCH_RESULT_HEIGHT},
        shell::{BG_HOVER, BG_ROOT, BG_SELECTED, BG_SIDEBAR, BG_TAB, BORDER, TEXT, TEXT_MUTED},
        sidebar::{DEFAULT_TREE_WIDTH, RAIL_WIDTH, TREE_ROW_HEIGHT},
        status_bar::save_label,
        tab_bar::tab_label,
    },
};
use async_channel::{Receiver, Sender};
use gpui::{
    App, ClipboardItem, Context, CursorStyle, FocusHandle, Focusable, KeyDownEvent, Render, SharedString,
    Timer, Window, div, prelude::*, px,
};
use inkvault_core::{
    DocumentId, FileId, SourceOffset,
    display_map::{TextStyleId, VisualRun, build_display_map},
    document::{Document, encode_utf8, load_note_file},
    save::{ConflictObservation, ConflictToken, ContentFingerprint, SaveBase, SaveFailure, SaveIntent, SaveRequest, SaveResult, SaveState, SaveWorker, worker::write_copy_atomic},
    session::{AppSettings, save_settings, save_vault_session},
    vault::{VaultDelta, VaultNodeKind, VaultWatcher, create_folder, create_note, full_reconcile},
};
use inkvault_search_index::{IndexCommand, IndexDocument, IndexWriter, SearchRequest, SearchWorker, SearchWorkerResult, query::locate_current_match, title_from_source};
use std::{
    sync::Arc,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const EVENT_PUMP: Duration = Duration::from_millis(32);
const AUTOSAVE_DELAY: Duration = Duration::from_millis(500);
const SEARCH_DELAY: Duration = Duration::from_millis(75);

pub struct LandingWindow {
    settings: AppSettings,
    diagnostics: bool,
    error: Option<String>,
}

impl LandingWindow {
    #[must_use]
    pub fn new(settings: AppSettings, diagnostics: bool) -> Self { Self { settings, diagnostics, error: None } }
    #[must_use]
    pub fn with_error(settings: AppSettings, diagnostics: bool, error: String) -> Self { Self { settings, diagnostics, error: Some(error) } }

    fn open_vault(&mut self, _: &gpui::ClickEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(vault_prompt_options());
        let settings = self.settings.clone();
        let diagnostics = self.diagnostics;
        cx.spawn(async move |_, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = cx.update(|cx| bootstrap::prepare_and_open(path, settings, diagnostics, false, cx));
            }
        }).detach();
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
            .text_color(TEXT)
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_4()
            .child(div().text_size(px(34.0)).child("InkVault"))
            .child(div().text_color(TEXT_MUTED).text_size(px(15.0)).child("Local Markdown. Native editor. No web runtime."))
            .child(button)
            .when_some(self.error.clone(), |this, error| {
                this.child(div().max_w(px(500.0)).p_3().rounded_md().bg(gpui::rgba(0x5a2630aa)).text_color(gpui::rgb(0xffb3c4)).child(error))
            })
    }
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
}

impl WorkspaceWindow {
    pub fn new(init: WorkspaceInit, mut app: AppModel, window: &mut Window, cx: &mut Context<Self>) -> Self {
        app.settings.last_vault = Some(init.root.native.clone());
        if let Err(error) = save_settings(&app.settings) { tracing::warn!(%error, "failed to persist last vault"); }
        let (events_tx, events_rx) = async_channel::bounded::<AppEvent>(4096);
        start_watcher_service(init.root.clone(), init.tree.clone(), events_tx.clone());
        start_initial_index(init.root.clone(), init.tree.clone(), init.index_writer.commands.clone(), events_tx.clone());

        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);
        cx.spawn(async move |this, cx| loop {
            Timer::after(EVENT_PUMP).await;
            if this.update(cx, |workspace, cx| {
                workspace.tick();
                cx.notify();
            }).is_err() { break; }
        }).detach();

        let restore_tabs = init.session.open_tabs.clone();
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
        };
        for path in restore_tabs {
            if let Some(node) = workspace.vault.tree.by_path(&path) {
                workspace.spawn_open_note(node.id);
            }
        }
        workspace
    }

    fn tick(&mut self) {
        while let Ok(event) = self.events_rx.try_recv() { self.apply_event(event); }
        while let Ok(result) = self.save_worker.results.try_recv() { self.apply_save_result(result); }
        while let Ok(result) = self.search_worker.results.try_recv() { self.apply_search_result(result); }
        self.maybe_autosave();
        self.maybe_dispatch_search();
    }

    fn apply_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::VaultReconciled { tree, deltas } => {
                self.handle_external_deltas(&deltas);
                self.vault.replace_tree(tree);
            }
            AppEvent::NoteLoaded { file_id, relative_path, native_path, decoded, fingerprint } => {
                if self.vault.activate_file(file_id) {
                    if let Some(document_id) = self.vault.active_document { self.apply_pending_search_jump(document_id); }
                    return;
                }
                let document = Document::from_decoded(file_id, relative_path, native_path, decoded, fingerprint);
                let document_id = document.id;
                self.vault.add_document(document);
                self.editor.reveal_line = 0;
                self.apply_pending_search_jump(document_id);
                self.persist_session();
            }
            AppEvent::NoteLoadFailed { path: _, message } | AppEvent::OperationFailed { message } => self.app.status_message = Some(message),
            AppEvent::ExternalObserved { document_id, decoded, fingerprint } => {
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    if document.disk.base_fingerprint == Some(fingerprint) { return; }
                    let dirty = matches!(document.disk.save_state, SaveState::Dirty { .. } | SaveState::Saving { .. } | SaveState::Conflict { .. });
                    if dirty {
                        document.disk.save_state = SaveState::Conflict {
                            local_revision: document.editor.revision(),
                            observed_disk: ConflictObservation { fingerprint: Some(fingerprint), path: document.native_path.clone(), message: "File changed outside InkVault".into() },
                        };
                    } else {
                        document.reload_from_decoded(decoded, fingerprint);
                    }
                }
            }
            AppEvent::DiskReloaded { document_id, decoded, fingerprint } => {
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.reload_from_decoded(decoded, fingerprint);
                    self.editor.dirty_since.remove(&document_id);
                    self.editor.save_in_flight.remove(&document_id);
                    self.app.status_message = Some("Reloaded disk version".into());
                }
            }
            AppEvent::IndexProgress { indexed, total } => self.search.indexing = Some((indexed, total)),
            AppEvent::IndexFinished { indexed } => { self.search.indexing = None; self.app.status_message = Some(format!("Indexed {indexed} notes")); }
            AppEvent::WatcherFailed { message } => self.app.status_message = Some(format!("File watching unavailable: {message}")),
            AppEvent::WatcherUsingPolling => self.app.status_message = Some("Using polling for file changes".into()),
            AppEvent::OperationSucceeded { message } => self.app.status_message = Some(message),
        }
    }

    fn handle_external_deltas(&mut self, deltas: &[VaultDelta]) {
        for delta in deltas {
            if let VaultDelta::Changed(observation) = delta {
                let document_id = self.vault.documents.iter().find_map(|(id, doc)| (&doc.relative_path == &observation.path).then_some(*id));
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
        }
    }

    fn spawn_open_note(&mut self, file_id: FileId) {
        if self.vault.activate_file(file_id) { return; }
        let Some(node) = self.vault.tree.node(file_id).cloned() else { return; };
        if !matches!(node.kind, VaultNodeKind::Markdown) { return; }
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
            let event = result.unwrap_or_else(|message| AppEvent::NoteLoadFailed { path, message });
            let _ = tx.send_blocking(event);
        });
    }

    fn on_tree_click(&mut self, file_id: FileId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(node) = self.vault.tree.node(file_id).cloned() else { return; };
        match node.kind {
            VaultNodeKind::Folder => {
                let key = node.relative_path.0.to_string();
                if !self.vault.expanded.remove(&key) { self.vault.expanded.insert(key); }
                self.persist_session();
            }
            VaultNodeKind::Markdown => {
                self.spawn_open_note(file_id);
                window.focus(&self.focus_handle);
            }
            VaultNodeKind::Image(_) => cx.open_with_system(&self.vault.root.resolve(&node.relative_path)),
        }
        cx.notify();
    }

    fn on_editor_line(&mut self, line: usize, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document_id) = self.vault.active_document else { return; };
        if let Some(document) = self.vault.documents.get_mut(&document_id) {
            let safe = offset.min(document.editor.len());
            let _ = document.editor.set_cursor(SourceOffset(safe), false);
            self.editor.reveal_line = line;
            window.focus(&self.focus_handle);
            cx.notify();
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if self.search.mode != SearchMode::None {
            self.handle_search_key(event);
            cx.notify();
            return;
        }
        let Some(document_id) = self.vault.active_document else { return; };
        let Some(document) = self.vault.documents.get_mut(&document_id) else { return; };
        let key = event.keystroke.key.as_str();
        let edited = match key {
            "backspace" => document.editor.backspace().ok().flatten().is_some(),
            "delete" => document.editor.delete_forward().ok().flatten().is_some(),
            "enter" => document.editor.insert("\n").is_ok(),
            "tab" => document.editor.insert("    ").is_ok(),
            "left" => { let _ = document.editor.move_grapheme(false, event.keystroke.modifiers.shift); false }
            "right" => { let _ = document.editor.move_grapheme(true, event.keystroke.modifiers.shift); false }
            _ => {
                if !event.keystroke.modifiers.platform && !event.keystroke.modifiers.control && !event.keystroke.modifiers.alt {
                    event.keystroke.key_char.as_deref().is_some_and(|text| !text.is_empty() && document.editor.insert(text).is_ok())
                } else { false }
            }
        };
        if edited {
            document.mark_edited();
            self.editor.dirty_since.insert(document_id, Instant::now());
            self.editor.reveal_line = document.editor.source()[..document.editor.cursor_offset().0].bytes().filter(|b| *b == b'\n').count();
            self.app.status_message = None;
            cx.notify();
        }
    }

    fn handle_search_key(&mut self, event: &KeyDownEvent) {
        match event.keystroke.key.as_str() {
            "escape" => { self.search.mode = SearchMode::None; return; }
            "up" => { self.search.selected = self.search.selected.saturating_sub(1); return; }
            "down" => { self.search.selected = self.search.selected.saturating_add(1).min(self.current_search_len().saturating_sub(1)); return; }
            "enter" => { self.activate_search_selection(); return; }
            "backspace" => { self.search.query.pop(); }
            _ => {
                if !event.keystroke.modifiers.platform && !event.keystroke.modifiers.control && !event.keystroke.modifiers.alt {
                    if let Some(text) = event.keystroke.key_char.as_deref() { self.search.query.push_str(text); }
                } else { return; }
            }
        }
        self.search.selected = 0;
        self.search.changed_at = Some(Instant::now());
        if self.search.mode == SearchMode::QuickOpen {
            self.search.quick_results = self.vault.quick_open.query(&self.search.query, 100);
        }
    }

    fn current_search_len(&self) -> usize {
        match self.search.mode { SearchMode::QuickOpen => self.search.quick_results.len(), SearchMode::Global => self.search.global_results.len(), SearchMode::None => 0 }
    }

    fn activate_search_selection(&mut self) {
        let file_id = match self.search.mode {
            SearchMode::QuickOpen => self.search.quick_results.get(self.search.selected).map(|item| item.file_id),
            SearchMode::Global => {
                let hit = self.search.global_results.get(self.search.selected).cloned();
                hit.and_then(|hit| {
                    self.search.pending_jump = Some(PendingSearchJump {
                        relative_path: hit.relative_path.clone(),
                        terms: hit.terms.clone(),
                    });
                    self.vault.tree.nodes.iter().find(|node| node.relative_path.0.as_str() == hit.relative_path).map(|node| node.id)
                })
            }
            SearchMode::None => None,
        };
        if let Some(file_id) = file_id {
            if self.vault.activate_file(file_id) {
                if let Some(document_id) = self.vault.active_document { self.apply_pending_search_jump(document_id); }
            } else {
                self.spawn_open_note(file_id);
            }
            self.search.mode = SearchMode::None;
        }
    }

    fn apply_pending_search_jump(&mut self, document_id: DocumentId) {
        let Some(pending) = self.search.pending_jump.clone() else { return; };
        let Some(document) = self.vault.documents.get_mut(&document_id) else { return; };
        if document.relative_path.0.as_str() != pending.relative_path { return; }
        let source = document.editor.source();
        if let Some(range) = locate_current_match(&source, &pending.terms) {
            let _ = document.editor.select(SourceOffset(range.start), SourceOffset(range.end));
            self.editor.reveal_line = source[..range.start].bytes().filter(|byte| *byte == b'\n').count();
            self.app.status_message = Some(format!("Search match: {}", pending.relative_path));
        }
        self.search.pending_jump = None;
    }

    fn maybe_dispatch_search(&mut self) {
        if self.search.mode != SearchMode::Global { return; }
        let Some(changed_at) = self.search.changed_at else { return; };
        if changed_at.elapsed() < SEARCH_DELAY || self.search.query == self.search.last_dispatched_query { return; }
        self.search_worker.interrupt.interrupt();
        self.search.generation.0 = self.search.generation.0.wrapping_add(1);
        let request = SearchRequest { generation: self.search.generation, user_query: self.search.query.clone() };
        if self.search_worker.requests.try_send(request).is_ok() {
            self.search.last_dispatched_query = self.search.query.clone();
        }
    }

    fn apply_search_result(&mut self, result: SearchWorkerResult) {
        match result {
            SearchWorkerResult::Results { generation, hits } if generation == self.search.generation => self.search.global_results = hits,
            SearchWorkerResult::InvalidQuery { generation, message } | SearchWorkerResult::Failed { generation, message } if generation == self.search.generation => self.app.status_message = Some(message),
            SearchWorkerResult::Cancelled { .. } | SearchWorkerResult::Results { .. } | SearchWorkerResult::InvalidQuery { .. } | SearchWorkerResult::Failed { .. } => {}
        }
    }

    fn maybe_autosave(&mut self) {
        let now = Instant::now();
        let due = self.editor.dirty_since.iter().filter_map(|(id, since)| (now.duration_since(*since) >= AUTOSAVE_DELAY).then_some(*id)).collect::<Vec<_>>();
        for document_id in due {
            if self.editor.save_in_flight.contains_key(&document_id) { continue; }
            self.queue_save(document_id, SaveIntent::Autosave, None);
        }
    }

    fn queue_save(&mut self, document_id: DocumentId, intent: SaveIntent, forced_base: Option<SaveBase>) {
        let Some(document) = self.vault.documents.get_mut(&document_id) else { return; };
        if matches!(document.disk.save_state, SaveState::Conflict { .. }) && forced_base.is_none() { return; }
        let revision = document.editor.revision();
        let raw = encode_utf8(&document.editor.source(), document.disk.line_ending, document.disk.had_utf8_bom);
        let expected_base = forced_base.unwrap_or_else(|| document.disk.base_fingerprint.map_or(SaveBase::Missing, SaveBase::Existing));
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
        document.disk.save_state = SaveState::Saving { snapshot_revision: revision, current_revision: revision };
        if self.save_worker.requests.try_send(request).is_ok() {
            self.editor.save_in_flight.insert(document_id, revision.0);
            self.editor.dirty_since.remove(&document_id);
        } else {
            document.disk.save_state = SaveState::Error { local_revision: revision, error: SaveFailure::Io("save queue is full".into()) };
        }
    }

    fn apply_save_result(&mut self, result: SaveResult) {
        match result {
            SaveResult::Committed { document_id, revision, fingerprint } => {
                self.editor.save_in_flight.remove(&document_id);
                let mut close_after_save = false;
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.disk.base_fingerprint = Some(fingerprint);
                    document.last_saved_revision = revision;
                    if document.editor.revision() == revision {
                        document.disk.save_state = SaveState::Clean;
                        let doc = index_document(document, fingerprint);
                        let _ = self.index_writer.commands.try_send(IndexCommand::Upsert(doc));
                        close_after_save = self.editor.pending_close.remove(&document_id);
                    } else {
                        document.disk.save_state = SaveState::Dirty { revision: document.editor.revision() };
                        self.editor.dirty_since.insert(document_id, Instant::now());
                    }
                }
                if close_after_save {
                    self.close_document(document_id);
                }
            }
            SaveResult::Conflict { document_id, revision: _, observed } => {
                self.editor.save_in_flight.remove(&document_id);
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.disk.save_state = SaveState::Conflict {
                        local_revision: document.editor.revision(),
                        observed_disk: ConflictObservation { fingerprint: observed, path: document.native_path.clone(), message: "File changed on disk during save".into() },
                    };
                }
            }
            SaveResult::Failed { document_id, revision: _, message } => {
                self.editor.save_in_flight.remove(&document_id);
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.disk.save_state = SaveState::Error { local_revision: document.editor.revision(), error: SaveFailure::Io(message) };
                }
            }
        }
    }

    fn on_open_vault(&mut self, _: &OpenVault, _window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(vault_prompt_options());
        let settings = self.app.settings.clone();
        let diagnostics = self.app.diagnostics;
        cx.spawn(async move |_, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = cx.update(|cx| bootstrap::prepare_and_open(path, settings, diagnostics, false, cx));
            }
        }).detach();
    }

    fn on_toggle_sidebar(&mut self, _: &ToggleSidebar, _: &mut Window, cx: &mut Context<Self>) { self.app.sidebar_visible = !self.app.sidebar_visible; cx.notify(); }
    fn on_quick_open(&mut self, _: &QuickOpen, window: &mut Window, cx: &mut Context<Self>) {
        self.search.mode = SearchMode::QuickOpen; self.search.query.clear(); self.search.selected = 0; self.search.quick_results = self.vault.quick_open.query("", 100); window.focus(&self.focus_handle); cx.notify();
    }
    fn on_search_all(&mut self, _: &SearchAll, window: &mut Window, cx: &mut Context<Self>) {
        self.search.mode = SearchMode::Global; self.search.selected = 0; self.search.changed_at = Some(Instant::now()); window.focus(&self.focus_handle); cx.notify();
    }
    fn on_save_note(&mut self, _: &SaveNote, _: &mut Window, cx: &mut Context<Self>) { if let Some(id) = self.vault.active_document { self.queue_save(id, SaveIntent::Explicit, None); cx.notify(); } }
    fn on_undo(&mut self, _: &Undo, _: &mut Window, cx: &mut Context<Self>) { self.edit_history(true); cx.notify(); }
    fn on_redo(&mut self, _: &Redo, _: &mut Window, cx: &mut Context<Self>) { self.edit_history(false); cx.notify(); }
    fn on_copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.vault.active_document else { return; };
        let Some(document) = self.vault.documents.get(&id) else { return; };
        let Some((a, b)) = document.editor.selection().filter(|(a, b)| a != b) else { return; };
        let source = document.editor.source();
        let range = a.0.min(b.0)..a.0.max(b.0);
        cx.write_to_clipboard(ClipboardItem::new_string(source[range].to_owned()));
    }
    fn on_cut(&mut self, _: &Cut, _: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.vault.active_document else { return; };
        let Some(document) = self.vault.documents.get_mut(&id) else { return; };
        let Some((a, b)) = document.editor.selection().filter(|(a, b)| a != b) else { return; };
        let source = document.editor.source();
        let range = a.0.min(b.0)..a.0.max(b.0);
        cx.write_to_clipboard(ClipboardItem::new_string(source[range.clone()].to_owned()));
        if document.editor.replace(range, "").is_ok() {
            document.mark_edited();
            self.editor.dirty_since.insert(id, Instant::now());
            cx.notify();
        }
    }
    fn on_paste(&mut self, _: &Paste, _: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else { return; };
        let Some(id) = self.vault.active_document else { return; };
        let Some(document) = self.vault.documents.get_mut(&id) else { return; };
        if document.editor.insert(&text).is_ok() {
            document.mark_edited();
            self.editor.dirty_since.insert(id, Instant::now());
            cx.notify();
        }
    }
    fn on_select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.vault.active_document else { return; };
        let Some(document) = self.vault.documents.get_mut(&id) else { return; };
        let len = document.editor.len();
        if document.editor.select(SourceOffset(0), SourceOffset(len)).is_ok() { cx.notify(); }
    }
    fn edit_history(&mut self, undo: bool) {
        let Some(id) = self.vault.active_document else { return; };
        if let Some(document) = self.vault.documents.get_mut(&id) {
            let changed = if undo { document.editor.undo() } else { document.editor.redo() };
            if changed { document.mark_edited(); self.editor.dirty_since.insert(id, Instant::now()); }
        }
    }
    fn on_close_tab(&mut self, _: &CloseTab, _: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.vault.active_document else { return; };
        if let Some(document) = self.vault.documents.get(&id) {
            if matches!(document.disk.save_state, SaveState::Conflict { .. }) {
                self.app.status_message = Some("Resolve the disk conflict before closing this tab".into());
                cx.notify();
                return;
            }
            if !matches!(document.disk.save_state, SaveState::Clean) {
                self.editor.pending_close.insert(id);
                self.queue_save(id, SaveIntent::CloseFlush, None);
                self.app.status_message = Some("Close requested; waiting for durable save".into());
                cx.notify();
                return;
            }
        }
        self.close_document(id);
        cx.notify();
    }

    fn on_new_note(&mut self, _: &NewNote, _: &mut Window, _: &mut Context<Self>) { self.spawn_create(false); }
    fn on_new_folder(&mut self, _: &NewFolder, _: &mut Window, _: &mut Context<Self>) { self.spawn_create(true); }
    fn spawn_create(&self, folder: bool) {
        let root = self.vault.root.clone();
        let tx = self.events_tx.clone();
        thread::spawn(move || {
            let result = if folder { create_folder(&root, None) } else { create_note(&root, None) };
            let event = match result {
                Ok(path) => AppEvent::OperationSucceeded { message: format!("Created {}", path.file_name().and_then(|n| n.to_str()).unwrap_or("item")) },
                Err(error) => AppEvent::OperationFailed { message: error.to_string() },
            };
            let _ = tx.send_blocking(event);
        });
    }

    fn on_keep_mine(&mut self, _: &KeepMine, _: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.vault.active_document else { return; };
        let base = self.vault.documents.get(&id).and_then(|document| match &document.disk.save_state {
            SaveState::Conflict { observed_disk, .. } => Some(observed_disk.fingerprint.map_or(SaveBase::Missing, |observed| SaveBase::ConflictConfirmed { observed })),
            _ => None,
        });
        if let Some(base) = base {
            let intent = match base { SaveBase::ConflictConfirmed { observed } => SaveIntent::ConflictKeepMine { confirmed_against: ConflictToken { observed } }, _ => SaveIntent::Explicit };
            self.queue_save(id, intent, Some(base));
            cx.notify();
        }
    }

    fn on_reload_disk(&mut self, _: &ReloadDisk, _: &mut Window, _: &mut Context<Self>) {
        let Some(id) = self.vault.active_document else { return; };
        let Some(document) = self.vault.documents.get(&id) else { return; };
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
            Err(error) => { let _ = tx.send_blocking(AppEvent::OperationFailed { message: error.to_string() }); }
        });
    }

    fn on_save_copy(&mut self, _: &SaveCopy, _: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.vault.active_document else { return; };
        let Some(document) = self.vault.documents.get(&id) else { return; };
        let suggested = format!("{}-local-copy.md", document.relative_path.0.file_stem().unwrap_or("note"));
        let receiver = cx.prompt_for_new_path(&self.vault.root.native, Some(&suggested));
        let raw = encode_utf8(&document.editor.source(), document.disk.line_ending, document.disk.had_utf8_bom);
        let tx = self.events_tx.clone();
        cx.spawn(async move |_, _cx| {
            if let Ok(Ok(Some(path))) = receiver.await {
                thread::spawn(move || {
                    let event = match write_copy_atomic(&path, &raw) {
                        Ok(()) => AppEvent::OperationSucceeded { message: format!("Saved copy to {}", path.display()) },
                        Err(message) => AppEvent::OperationFailed { message },
                    };
                    let _ = tx.send_blocking(event);
                });
            }
        }).detach();
    }

    fn close_document(&mut self, id: DocumentId) {
        self.vault.tabs.retain(|tab| *tab != id);
        if let Some(document) = self.vault.documents.remove(&id) {
            self.vault.file_to_document.remove(&document.file_id);
        }
        self.vault.active_document = self.vault.tabs.last().copied();
        self.persist_session();
    }

    fn persist_session(&mut self) {
        self.vault.session.schema = 1;
        self.vault.session.open_tabs = self
            .vault
            .tabs
            .iter()
            .filter_map(|id| self.vault.documents.get(id).map(|document| document.relative_path.clone()))
            .collect();
        self.vault.session.active_tab = self
            .vault
            .active_document
            .and_then(|id| self.vault.documents.get(&id).map(|document| document.relative_path.clone()));
        self.vault.session.expanded_folders = self
            .vault
            .expanded
            .iter()
            .filter_map(|path| self.vault.tree.nodes.iter().find(|node| node.relative_path.0.as_str() == path).map(|node| node.relative_path.clone()))
            .collect();
        if let Err(error) = save_vault_session(&self.vault._instance_lock.cache_dir, &self.vault.session) {
            tracing::warn!(%error, "failed to persist vault session");
        }
    }

    fn render_tree(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let rows = visible_rows(&self.vault.tree, &self.vault.expanded);
        let mut list = div().id("file-tree-scroll").flex_1().overflow_y_scroll().py_2();
        for row in rows {
            let id = row.node.id;
            let selected = self.vault.active_document.and_then(|doc| self.vault.documents.get(&doc)).is_some_and(|doc| doc.file_id == id);
            let icon = match row.node.kind { VaultNodeKind::Folder => if self.vault.expanded.contains(row.node.relative_path.0.as_str()) { "⌄" } else { "›" }, VaultNodeKind::Markdown => "•", VaultNodeKind::Image(_) => "◇" };
            let left = 10.0 + row.depth as f32 * 18.0;
            let mut line = div().id(SharedString::from(format!("tree-{}", id.0))).h(px(TREE_ROW_HEIGHT)).flex().items_center().gap_2().pl(px(left)).pr_2().text_size(px(14.0)).text_color(TEXT).cursor_pointer().hover(|s| s.bg(BG_HOVER)).child(div().w(px(16.0)).text_color(TEXT_MUTED).child(icon)).child(div().flex_1().text_ellipsis().child(row.node.name));
            if selected { line = line.bg(BG_SELECTED); }
            line = line.on_click(cx.listener(move |this, _, window, cx| this.on_tree_click(id, window, cx)));
            list = list.child(line);
        }
        list
    }

    fn render_sidebar(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let rail = div().w(px(RAIL_WIDTH)).h_full().border_r_1().border_color(BORDER).bg(BG_SIDEBAR).flex().flex_col().items_center().py_3().gap_3()
            .child(self.rail_button("⌕", SearchAll, cx))
            .child(self.rail_button("+", NewNote, cx))
            .child(self.rail_button("▣", OpenVault, cx));

        let content = if self.search.mode == SearchMode::Global { self.render_global_search(cx) } else {
            div().w(px(DEFAULT_TREE_WIDTH)).h_full().bg(BG_SIDEBAR).flex().flex_col()
                .child(div().h(px(48.0)).flex().items_center().justify_between().px_3().border_b_1().border_color(BORDER).child(div().text_size(px(14.0)).text_color(TEXT_MUTED).child(self.vault.root.native.file_name().and_then(|s| s.to_str()).unwrap_or("Vault").to_owned())).child(div().flex().gap_2().child("+").child("⌕")))
                .child(self.render_tree(cx))
        };
        div().h_full().flex().child(rail).child(content)
    }

    fn rail_button<A: gpui::Action + Clone>(&self, label: &'static str, action: A, _cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div().id(SharedString::from(format!("rail-{label}"))).size(px(32.0)).rounded_md().flex().items_center().justify_center().text_color(TEXT_MUTED).cursor_pointer().hover(|s| s.bg(BG_HOVER).text_color(TEXT)).on_click(move |_, _, cx| cx.dispatch_action(&action)).child(label)
    }

    fn render_global_search(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let mut results = div().id("global-search-scroll").flex_1().overflow_y_scroll();
        for (index, hit) in self.search.global_results.iter().enumerate() {
            let selected = index == self.search.selected;
            let mut row = div().id(SharedString::from(format!("search-{index}"))).min_h(px(SEARCH_RESULT_HEIGHT)).px_3().py_2().border_b_1().border_color(BORDER).flex().flex_col().gap_1().cursor_pointer().hover(|s| s.bg(BG_HOVER)).child(div().text_size(px(14.0)).text_color(TEXT).child(hit.title.clone().unwrap_or_else(|| hit.relative_path.clone()))).child(div().text_size(px(12.0)).text_color(TEXT_MUTED).child(hit.relative_path.clone())).child(div().text_size(px(13.0)).text_color(TEXT_MUTED).child(hit.snippet.clone()));
            if selected { row = row.bg(BG_SELECTED); }
            let file_id = self.vault.tree.nodes.iter().find(|node| node.relative_path.0.as_str() == hit.relative_path).map(|node| node.id);
            row = row.on_click(cx.listener(move |this, _, _, cx| { if let Some(file_id) = file_id { this.spawn_open_note(file_id); this.search.mode = SearchMode::None; cx.notify(); } }));
            results = results.child(row);
        }
        div().w(px(DEFAULT_TREE_WIDTH)).h_full().bg(BG_SIDEBAR).flex().flex_col().child(div().h(px(SEARCH_INPUT_HEIGHT)).px_3().flex().items_center().border_b_1().border_color(BORDER).text_color(TEXT).child(format!("Search: {}", self.search.query))).child(results)
    }

    fn render_tabs(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let mut bar = div().h(px(44.0)).w_full().bg(BG_TAB).border_b_1().border_color(BORDER).flex().items_end().pl(px(RAIL_WIDTH));
        if self.vault.tabs.is_empty() {
            return bar.child(div().h_full().flex().items_center().px_4().text_color(TEXT_MUTED).child("No note open"));
        }
        for id in self.vault.tabs.clone() {
            if let Some(document) = self.vault.documents.get(&id) {
                let active = self.vault.active_document == Some(id);
                let mut tab = div().id(SharedString::from(format!("tab-{}", id.0))).h(px(38.0)).min_w(px(170.0)).max_w(px(280.0)).px_3().flex().items_center().border_r_1().border_color(BORDER).text_size(px(13.0)).text_color(if active { TEXT } else { TEXT_MUTED }).cursor_pointer().child(tab_label(document));
                if active { tab = tab.bg(BG_ROOT); }
                tab = tab.on_click(cx.listener(move |this, _, _, cx| { this.vault.active_document = Some(id); this.persist_session(); cx.notify(); }));
                bar = bar.child(tab);
            }
        }
        bar
    }

    fn render_editor(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let Some(document_id) = self.vault.active_document else {
            return div().flex_1().h_full().bg(BG_ROOT).flex().items_center().justify_center().text_color(TEXT_MUTED).child("Open a Markdown note from the file tree or press Cmd/Ctrl+P");
        };
        let Some(document) = self.vault.documents.get(&document_id) else { return div().flex_1(); };
        let map = build_display_map(&document.editor.source(), document.editor.revision(), self.editor.reveal_line);
        let mut blocks = div().w_full().max_w(px(920.0)).mx_auto().pt(px(EDITOR_TOP_PADDING)).pb(px(120.0));
        for block in map.blocks {
            let line_index = block.line_index;
            let offset = block.source.end.0;
            let raw = block.raw_reveal;
            let mut line = div().id(SharedString::from(format!("line-{line_index}"))).min_h(px(EDITOR_LINE_HEIGHT)).w_full().flex().flex_wrap().items_baseline().text_color(TEXT).cursor(CursorStyle::IBeam).px(px(2.0)).on_click(cx.listener(move |this, _, window, cx| this.on_editor_line(line_index, offset, window, cx)));
            for run in block.runs {
                match run {
                    VisualRun::Text { text, style, .. } => {
                        let mut span = div().text_size(px(editor_block::font_px(style))).text_color(editor_block::color(style)).child(text);
                        if matches!(style, TextStyleId::Strong) { span = span.font_weight(gpui::FontWeight::BOLD); }
                        if raw { span = span.text_color(editor_block::accent_for_active(true)); }
                        line = line.child(span);
                    }
                    VisualRun::Hidden { .. } => {}
                    VisualRun::Replacement { label, .. } => line = line.child(div().px_2().rounded_sm().bg(BG_SELECTED).text_color(TEXT_MUTED).child(label)),
                }
            }
            blocks = blocks.child(line);
        }
        let body = div().id("editor-scroll").flex_1().h_full().overflow_y_scroll().bg(BG_ROOT).px(px(EDITOR_HORIZONTAL_PADDING)).child(blocks);
        let mut root = div().flex_1().h_full().flex().flex_col();
        if matches!(document.disk.save_state, SaveState::Conflict { .. }) {
            root = root.child(self.render_conflict_banner(cx));
        }
        root.child(body)
    }

    fn render_conflict_banner(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        div().w_full().min_h(px(62.0)).px_4().py_2().bg(gpui::rgba(0x5a2630dd)).border_b_1().border_color(gpui::rgb(0x8f3a50)).flex().items_center().gap_3().text_size(px(13.0)).text_color(gpui::rgb(0xffd5df)).child(div().flex_1().child(CONFLICT_COPY)).child(action_button("Keep Mine", KeepMine, cx)).child(action_button("Reload Disk", ReloadDisk, cx)).child(action_button("Save Copy", SaveCopy, cx))
    }

    fn render_status(&self) -> gpui::Div {
        let save = self.vault.active_document.and_then(|id| self.vault.documents.get(&id)).map_or("Ready", |doc| save_label(&doc.disk.save_state));
        let index = self.search.indexing.map(|(done, total)| format!("Indexing {done}/{total}")).unwrap_or_default();
        div().h(px(24.0)).w_full().bg(BG_TAB).border_t_1().border_color(BORDER).px_3().flex().items_center().justify_between().text_size(px(11.0)).text_color(TEXT_MUTED).child(self.app.status_message.clone().unwrap_or_else(|| save.to_owned())).child(index)
    }

    fn render_quick_open(&self) -> gpui::Div {
        if self.search.mode != SearchMode::QuickOpen { return div(); }
        let mut results = div().id("quick-open-results").max_h(px(480.0)).overflow_y_scroll();
        for (index, item) in self.search.quick_results.iter().take(MAX_VISIBLE_RESULTS).enumerate() {
            let selected = index == self.search.selected;
            let mut row = div().h(px(38.0)).px_3().flex().items_center().justify_between().text_size(px(13.0)).text_color(TEXT).child(item.file_name.clone()).child(div().text_color(TEXT_MUTED).text_size(px(11.0)).child(item.relative_path.0.to_string()));
            if selected { row = row.bg(BG_SELECTED); }
            results = results.child(row);
        }
        div().absolute().top(px(72.0)).left(px(420.0)).w(px(MODAL_WIDTH)).rounded_lg().bg(BG_TAB).border_1().border_color(BORDER).shadow_lg().overflow_hidden().child(div().h(px(48.0)).px_4().flex().items_center().border_b_1().border_color(BORDER).text_size(px(15.0)).text_color(TEXT).child(format!("› {}", self.search.query))).child(results)
    }
}

impl Focusable for WorkspaceWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle { self.focus_handle.clone() }
}

impl Render for WorkspaceWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar = if self.app.sidebar_visible { self.render_sidebar(cx) } else { div().w(px(0.0)) };
        div()
            .size_full()
            .bg(BG_ROOT)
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
            .child(self.render_tabs(cx))
            .child(div().flex_1().min_h(px(0.0)).w_full().flex().child(sidebar).child(self.render_editor(cx)))
            .child(self.render_status())
            .child(self.render_quick_open())
    }
}

fn action_button<A: gpui::Action + Clone>(label: &'static str, action: A, _cx: &mut Context<WorkspaceWindow>) -> gpui::Stateful<gpui::Div> {
    div().id(SharedString::from(format!("action-{label}"))).px_3().py_1().rounded_md().bg(BG_SELECTED).border_1().border_color(BORDER).cursor_pointer().hover(|s| s.bg(BG_HOVER)).child(label).on_click(move |_, _, cx| cx.dispatch_action(&action))
}

fn start_watcher_service(root: inkvault_core::VaultRoot, mut tree: inkvault_core::vault::VaultTreeSnapshot, tx: Sender<AppEvent>) {
    thread::Builder::new().name("inkvault-reconcile".into()).spawn(move || {
        let watcher = match VaultWatcher::start(&root.native) {
            Ok(watcher) => watcher,
            Err(error) => { let _ = tx.send_blocking(AppEvent::WatcherFailed { message: error.to_string() }); return; }
        };
        if watcher.using_polling {
            let _ = tx.try_send(AppEvent::WatcherUsingPolling);
        }
        while watcher.hints.recv_blocking().is_ok() {
            match full_reconcile(&root, &tree) {
                Ok((next, deltas)) => { tree = next.clone(); let _ = tx.send_blocking(AppEvent::VaultReconciled { tree: next, deltas }); }
                Err(error) => { let _ = tx.try_send(AppEvent::OperationFailed { message: format!("Vault reconcile failed: {error}") }); }
            }
        }
    }).expect("failed to start reconcile thread");
}

fn start_initial_index(root: inkvault_core::VaultRoot, tree: inkvault_core::vault::VaultTreeSnapshot, commands: Sender<IndexCommand>, tx: Sender<AppEvent>) {
    thread::Builder::new().name("inkvault-initial-index".into()).spawn(move || {
        let notes = tree.nodes.iter().filter(|node| matches!(node.kind, VaultNodeKind::Markdown)).cloned().collect::<Vec<_>>();
        let total = notes.len();
        let mut indexed = 0usize;
        for node in notes {
            let path = root.resolve(&node.relative_path);
            let Ok(loaded) = load_note_file(&path) else { continue; };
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
            if commands.send_blocking(IndexCommand::Upsert(document)).is_ok() { indexed += 1; }
            if indexed % 32 == 0 || indexed == total { let _ = tx.try_send(AppEvent::IndexProgress { indexed, total }); }
        }
        let _ = tx.send_blocking(AppEvent::IndexFinished { indexed });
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
        mtime_ns: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos().min(i64::MAX as u128) as i64,
        size_bytes: fingerprint.len.min(i64::MAX as u64) as i64,
        content_hash: Some(fingerprint.blake3.to_vec()),
    }
}
