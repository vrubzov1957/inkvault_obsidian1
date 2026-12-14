use inkvault_core::{
    DocumentId, FileId, VaultRelativePath, VaultRoot,
    document::Document,
    quick_open::{PathItem, PathItemKind, QuickOpenMatcher},
    save::SaveState,
    session::{SessionTab, TreeSortMode, VaultSession},
    vault::{
        TreeLabelColor, VaultDecorations, VaultInstanceLock, VaultNodeKind, VaultTreeSnapshot,
        storage::VaultStorage,
    },
};
use inkvault_search_index::EncryptedSearchDatabase;
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

const NAVIGATION_HISTORY_LIMIT: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabId(pub u64);

#[derive(Clone, Debug)]
pub struct NavigationTab {
    pub id: TabId,
    pub current_file: Option<FileId>,
    pub back: Vec<FileId>,
    pub forward: Vec<FileId>,
    /// A locked tab is pinned: it refuses to close and refuses to change which file it shows.
    ///
    /// The flag lives on the tab rather than in a side table so a tab cannot be moved, closed and
    /// reopened while leaving a stale lock behind. Persisted in the session, so a lock survives a
    /// restart the way the tab order does.
    pub locked: bool,
    /// The tab's colour label, if the reader gave it one.
    ///
    /// The same enum the file list's labels use, because it is the same *choice* — a fixed swatch a
    /// reader picks from — even though it is kept somewhere different: on the tab, not on a path. A
    /// tab is not a path, and the colour has to travel with the tab through close, reopen and
    /// reorder exactly as the lock does. Persisted in the session for the same reason.
    pub color: Option<TreeLabelColor>,
}

pub struct VaultModel {
    pub root: VaultRoot,
    /// The only user-data I/O boundary used by the editor-facing application layer.
    pub storage: Arc<dyn VaultStorage>,
    /// Encrypted derived state (search index, session, metadata and decorations) shares this
    /// SQLCipher database. It is absent for ordinary folder vaults.
    pub private_state: Option<Arc<Mutex<EncryptedSearchDatabase>>>,
    pub tree: VaultTreeSnapshot,
    pub _instance_lock: VaultInstanceLock,
    pub session: VaultSession,
    pub decorations: VaultDecorations,
    pub documents: HashMap<DocumentId, Document>,
    pub file_to_document: HashMap<FileId, DocumentId>,
    pub loading_files: HashSet<FileId>,
    pub tabs: Vec<NavigationTab>,
    pub active_tab: Option<TabId>,
    pub active_document: Option<DocumentId>,
    pub selected_node: Option<FileId>,
    pub expanded: HashSet<String>,
    pub tree_sort: TreeSortMode,
    pub flat_file_sort: TreeSortMode,
    pub quick_open: QuickOpenMatcher,
    next_tab_id: u64,
}

impl VaultModel {
    pub fn new(
        root: VaultRoot,
        tree: VaultTreeSnapshot,
        lock: VaultInstanceLock,
        session: VaultSession,
        decorations: VaultDecorations,
        storage: Arc<dyn VaultStorage>,
        private_state: Option<Arc<Mutex<EncryptedSearchDatabase>>>,
    ) -> Self {
        let items = path_items(&tree);
        let expanded = session
            .expanded_folders
            .iter()
            .map(|path| path.0.to_string())
            .collect();
        let (tabs, active_tab, next_tab_id) = restore_tabs(&tree, &session);
        let mut model = Self {
            root,
            storage,
            private_state,
            tree,
            _instance_lock: lock,
            tree_sort: session.tree_sort,
            flat_file_sort: session.flat_file_sort,
            session,
            decorations,
            documents: HashMap::new(),
            file_to_document: HashMap::new(),
            loading_files: HashSet::new(),
            tabs,
            active_tab,
            active_document: None,
            selected_node: None,
            expanded,
            quick_open: QuickOpenMatcher::new(items),
            next_tab_id,
        };
        model.selected_node = model.active_file();
        model
    }

    pub fn replace_tree(&mut self, tree: VaultTreeSnapshot) {
        // FileId values are scan-snapshot identities. A watcher reconciliation after a local
        // rename may legitimately assign a fresh FileId to the same relative path; carrying the
        // stale id in a tab/document makes the freshly renamed note look impossible to reopen.
        // Remap every navigation/document identity by the old authoritative path before swapping
        // snapshots. Relative paths remain the durable cross-reconcile identity.
        //
        // Snapshot lookups are O(1) now, so the whole remap is one linear pass over the old nodes
        // instead of the quadratic path scan that froze a 54k-node vault on the first reconcile.
        let mut id_remap = self
            .tree
            .nodes
            .iter()
            .filter_map(|old| {
                tree.by_path(&old.relative_path)
                    .map(|new| (old.id, new.id))
                    .filter(|(old_id, new_id)| old_id != new_id)
            })
            .collect::<HashMap<_, _>>();
        // `handle_external_deltas` intentionally rewrites a loaded document's path before this
        // snapshot swap. That lets a local rename bridge old-id -> new-path -> new-id even though
        // the old snapshot no longer has the renamed path.
        for document in self.documents.values() {
            if let Some(new) = tree.by_path(&document.relative_path)
                && new.id != document.file_id
            {
                id_remap.insert(document.file_id, new.id);
            }
        }

        for tab in &mut self.tabs {
            tab.current_file = tab
                .current_file
                .map(|file_id| remapped_file_id(file_id, &id_remap));
            for file_id in &mut tab.back {
                *file_id = remapped_file_id(*file_id, &id_remap);
            }
            for file_id in &mut tab.forward {
                *file_id = remapped_file_id(*file_id, &id_remap);
            }
        }
        if let Some(selected) = self.selected_node {
            self.selected_node = Some(remapped_file_id(selected, &id_remap));
        }
        if !id_remap.is_empty() {
            self.loading_files = self
                .loading_files
                .drain()
                .map(|file_id| remapped_file_id(file_id, &id_remap))
                .collect();
            for document in self.documents.values_mut() {
                document.file_id = remapped_file_id(document.file_id, &id_remap);
            }
            self.file_to_document = self
                .documents
                .iter()
                .map(|(document_id, document)| (document.file_id, *document_id))
                .collect();
        }

        if !quick_open_projection_unchanged(&self.tree, &tree) {
            self.quick_open.replace_items(path_items(&tree));
        }
        self.tree = tree;
        self.sync_active_document();
    }

    /// Rebind one scan-local FileId while preserving tabs, loaded document ownership and the
    /// current selection. Used by rename reconciliation before the replacement tree becomes the
    /// active snapshot.
    pub fn remap_file_identity(&mut self, from: FileId, to: FileId) {
        if from == to {
            return;
        }
        for tab in &mut self.tabs {
            if tab.current_file == Some(from) {
                tab.current_file = Some(to);
            }
            for file_id in &mut tab.back {
                if *file_id == from {
                    *file_id = to;
                }
            }
            for file_id in &mut tab.forward {
                if *file_id == from {
                    *file_id = to;
                }
            }
        }
        if self.selected_node == Some(from) {
            self.selected_node = Some(to);
        }
        if self.loading_files.remove(&from) {
            self.loading_files.insert(to);
        }
        if let Some(document_id) = self.file_to_document.remove(&from) {
            if let Some(document) = self.documents.get_mut(&document_id) {
                document.file_id = to;
            }
            self.file_to_document.insert(to, document_id);
        }
        self.sync_active_document();
    }

    pub fn replace_quick_open_items(&mut self, items: impl IntoIterator<Item = PathItem>) {
        self.quick_open.replace_items(items);
    }

    pub fn attach_document(&mut self, document: Document) {
        let id = document.id;
        self.loading_files.remove(&document.file_id);
        self.file_to_document.insert(document.file_id, id);
        self.documents.insert(id, document);
        self.sync_active_document();
    }

    #[must_use]
    pub fn active_tab(&self) -> Option<&NavigationTab> {
        let id = self.active_tab?;
        self.tabs.iter().find(|tab| tab.id == id)
    }

    fn active_tab_mut(&mut self) -> Option<&mut NavigationTab> {
        let id = self.active_tab?;
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    #[must_use]
    pub fn active_file(&self) -> Option<FileId> {
        self.active_tab().and_then(|tab| tab.current_file)
    }

    #[must_use]
    pub fn can_go_back(&self) -> bool {
        self.active_tab().is_some_and(|tab| !tab.back.is_empty())
    }

    #[must_use]
    pub fn can_go_forward(&self) -> bool {
        self.active_tab().is_some_and(|tab| !tab.forward.is_empty())
    }

    pub fn navigate_active(&mut self, file_id: FileId) -> TabId {
        if self.active_tab.is_none() {
            return self.open_new_tab(file_id);
        }
        if self.active_file() == Some(file_id) {
            return self.active_tab.expect("active tab checked above");
        }
        let tab_id = self.active_tab.expect("active tab checked above");
        // Backstop for the lock. The caller is expected to check `active_tab_is_locked` first so it
        // can tell the user why nothing happened; refusing here as well is what stops a future call
        // site from quietly switching the file inside a pinned tab.
        if self.active_tab_is_locked() {
            return tab_id;
        }
        if let Some(tab) = self.active_tab_mut() {
            if let Some(current_file) = tab.current_file {
                tab.back.push(current_file);
                trim_history(&mut tab.back);
            }
            tab.current_file = Some(file_id);
            tab.forward.clear();
        }
        self.sync_active_document();
        tab_id
    }

    pub fn open_new_tab(&mut self, file_id: FileId) -> TabId {
        let id = TabId(self.next_tab_id);
        self.next_tab_id += 1;
        self.tabs.push(NavigationTab {
            id,
            current_file: Some(file_id),
            back: Vec::new(),
            forward: Vec::new(),
            locked: false,
            color: None,
        });
        self.active_tab = Some(id);
        self.sync_active_document();
        id
    }

    /// Open an empty navigation flow. The tab exists independently from any file until the user
    /// selects a note; normal navigation then fills this flow without creating or mutating a file.
    pub fn open_empty_tab(&mut self) -> TabId {
        let id = TabId(self.next_tab_id);
        self.next_tab_id += 1;
        self.tabs.push(NavigationTab {
            id,
            current_file: None,
            back: Vec::new(),
            forward: Vec::new(),
            locked: false,
            color: None,
        });
        self.active_tab = Some(id);
        self.sync_active_document();
        id
    }

    pub fn activate_tab(&mut self, tab_id: TabId) -> bool {
        if !self.tabs.iter().any(|tab| tab.id == tab_id) {
            return false;
        }
        self.active_tab = Some(tab_id);
        self.sync_active_document();
        true
    }

    /// Whether the active tab refuses to change which file it shows.
    ///
    /// The lock pins a tab's *content*, not the user's ability to look at it: focusing a locked tab
    /// is always allowed, and this is what the navigation entry points check before replacing the
    /// file inside it.
    #[must_use]
    pub fn active_tab_is_locked(&self) -> bool {
        self.active_tab().is_some_and(|tab| tab.locked)
    }

    /// The tab currently showing `file_id`, preferring the active one.
    ///
    /// A file can be open in more than one tab; the active tab wins when it is one of them, because
    /// "go to this file" must never move the reader off a tab that is already showing it. The
    /// fallback is the first match in tab order, which is stable across renders and is the tab a
    /// reader scanning the strip would name.
    ///
    /// This answers "is this file already on screen somewhere", which is the question a navigation
    /// request has to ask before it decides to replace the current tab: replacing a tab when the
    /// file is already open in another one silently throws away the reader's place in the file in
    /// front of them.
    #[must_use]
    pub fn tab_showing_file(&self, file_id: FileId) -> Option<TabId> {
        tab_showing_file_in(&self.tabs, self.active_tab, file_id)
    }

    pub fn go_back(&mut self) -> Option<FileId> {
        if self.active_tab_is_locked() {
            return None;
        }
        let tab = self.active_tab_mut()?;
        let target = tab.back.pop()?;
        if let Some(current_file) = tab.current_file {
            tab.forward.push(current_file);
            trim_history(&mut tab.forward);
        }
        tab.current_file = Some(target);
        self.sync_active_document();
        Some(target)
    }

    pub fn go_forward(&mut self) -> Option<FileId> {
        if self.active_tab_is_locked() {
            return None;
        }
        let tab = self.active_tab_mut()?;
        let target = tab.forward.pop()?;
        if let Some(current_file) = tab.current_file {
            tab.back.push(current_file);
            trim_history(&mut tab.back);
        }
        tab.current_file = Some(target);
        self.sync_active_document();
        Some(target)
    }

    pub fn close_tab(&mut self, tab_id: TabId) -> bool {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == tab_id) else {
            return false;
        };
        // Backstop for the lock. The caller is expected to check `tab_is_locked` first so it can
        // tell the user why nothing happened; refusing here as well is what stops a future close
        // path from quietly dropping a pinned tab.
        if self.tabs[index].locked {
            return false;
        }
        let was_active = self.active_tab == Some(tab_id);
        self.tabs.remove(index);
        if was_active {
            self.active_tab = self
                .tabs
                .get(index.min(self.tabs.len().saturating_sub(1)))
                .map(|tab| tab.id);
        }
        self.sync_active_document();
        true
    }

    /// Whether this tab refuses to close and refuses to change the file it shows.
    #[must_use]
    pub fn tab_is_locked(&self, tab_id: TabId) -> bool {
        self.tabs
            .iter()
            .find(|tab| tab.id == tab_id)
            .is_some_and(|tab| tab.locked)
    }

    /// Lock or unlock one tab. Returns whether the flag changed.
    pub fn set_tab_locked(&mut self, tab_id: TabId, locked: bool) -> bool {
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == tab_id) else {
            return false;
        };
        if tab.locked == locked {
            return false;
        }
        tab.locked = locked;
        true
    }

    /// This tab's colour label, if the reader gave it one.
    #[must_use]
    pub fn tab_color(&self, tab_id: TabId) -> Option<TreeLabelColor> {
        tab_color_in(&self.tabs, tab_id)
    }

    /// Set or clear one tab's colour label. Returns whether the label changed.
    ///
    /// `None` clears it. A no-op when the label is already the requested one, so a click on the
    /// swatch a tab already wears does not dirty the session.
    pub fn set_tab_color(&mut self, tab_id: TabId, color: Option<TreeLabelColor>) -> bool {
        set_tab_color_in(&mut self.tabs, tab_id, color)
    }

    /// The tab's position in the strip, or `None` when it is not open.
    #[must_use]
    pub fn tab_index(&self, tab_id: TabId) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.id == tab_id)
    }

    /// Move one tab to `to_index`, clamped into the strip. Returns whether the order changed.
    ///
    /// A locked tab *may* be reordered: the lock is about closing and about which file the tab
    /// shows, not about where the strip puts it. Reordering changes neither.
    ///
    /// There is **one** order. The horizontal strip and the vertical list are two drawings of
    /// `self.tabs`, and both reorder gestures end in [`finish_tab_drag`] on the window, so a tab
    /// dragged in either surface is what the other paints on the next frame — nothing has to be
    /// invalidated, because nothing else holds a copy. The move itself is the free function below so
    /// that "one list" is a thing a test can state rather than a thing a reader has to believe.
    ///
    /// [`finish_tab_drag`]: crate::ui::window::WorkspaceWindow
    pub fn move_tab(&mut self, tab_id: TabId, to_index: usize) -> bool {
        move_tab_in(&mut self.tabs, tab_id, to_index)
    }

    /// The tabs "Close Others" would close: every tab but `keep`, skipping locked ones.
    ///
    /// Returned rather than applied, so the caller runs each close through the same
    /// save-confirmation path a single close uses. Applying the list here would discard unsaved
    /// edits without ever asking, which is the one thing a bulk close must not do.
    #[must_use]
    pub fn tabs_for_close_others(&self, keep: TabId) -> Vec<TabId> {
        closable_tab_ids(&self.tabs, keep, TabCloseScope::Others)
    }

    /// The tabs "Close to the Right" would close: everything after `anchor`, skipping locked ones.
    ///
    /// Returned rather than applied, for the same reason as [`Self::tabs_for_close_others`].
    #[must_use]
    pub fn tabs_for_close_to_the_right(&self, anchor: TabId) -> Vec<TabId> {
        closable_tab_ids(&self.tabs, anchor, TabCloseScope::ToTheRight)
    }

    /// Activate the tab after (or, at the end, before) the active one.
    ///
    /// Locked tabs are **not** skipped. [`Self::active_tab_is_locked`] states the invariant: the
    /// lock pins a tab's content, not the user's ability to reach it. Skipping would make a pinned
    /// tab unreachable from the keyboard, which is a reachability bug dressed up as protection —
    /// and it would let a lock on one tab change how the keyboard moves between all the others.
    pub fn activate_next_tab(&mut self, delta: isize) -> bool {
        let Some(active) = self.active_tab else {
            return false;
        };
        let Some(index) = self.tab_index(active) else {
            return false;
        };
        let Some(target) = cycled_tab_index(self.tabs.len(), index, delta) else {
            return false;
        };
        self.activate_tab(self.tabs[target].id)
    }

    pub fn remove_files_from_navigation(&mut self, removed: &HashSet<FileId>) {
        self.tabs = tabs_after_file_removal(std::mem::take(&mut self.tabs), removed);
        if self
            .active_tab
            .is_some_and(|active| !self.tabs.iter().any(|tab| tab.id == active))
        {
            self.active_tab = self.tabs.last().map(|tab| tab.id);
        }
        self.sync_active_document();
    }
}

/// The tabs that survive `removed`.
///
/// A tab showing a removed file is closed **even when it is pinned**. A lock means "do not close this
/// because the reader navigated somewhere else"; it does not mean "keep showing a file that no longer
/// exists". Honouring the lock here would leave a tab that shows a dead file *and* refuses to close —
/// the reader could not dismiss it at all, which is worse than the thing the lock protects (iteration
/// 110, case A6). History entries for a removed file are dropped from the tabs that survive, for the
/// same reason: walking back must not reopen what the trash holds.
#[must_use]
fn tabs_after_file_removal(
    mut tabs: Vec<NavigationTab>,
    removed: &HashSet<FileId>,
) -> Vec<NavigationTab> {
    tabs.retain(|tab| {
        tab.current_file
            .is_none_or(|file_id| !removed.contains(&file_id))
    });
    for tab in &mut tabs {
        tab.back.retain(|file_id| !removed.contains(file_id));
        tab.forward.retain(|file_id| !removed.contains(file_id));
    }
    tabs
}

/// The tombstones no tab shows (iteration 110, item 2).
///
/// A `Missing` document is what a note deleted outside the app leaves behind: the file is gone, the
/// buffer is still here, and the document still owns the path. It is a tombstone, and it is *visible*
/// only through a tab — so once no tab shows it, nothing can act on it again and nothing should keep
/// its name reserved. The caller drops these, which is also what frees the path for the naming rule.
///
/// `back` and `forward` count as references: a document the reader can walk back to is still on
/// screen in the only sense that matters — they can reach it.
#[must_use]
pub fn unreferenced_tombstones(
    documents: &HashMap<DocumentId, Document>,
    tabs: &[NavigationTab],
) -> Vec<DocumentId> {
    let referenced = tabs
        .iter()
        .flat_map(|tab| {
            tab.current_file
                .into_iter()
                .chain(tab.back.iter().copied())
                .chain(tab.forward.iter().copied())
        })
        .collect::<HashSet<_>>();
    documents
        .iter()
        .filter_map(|(document_id, document)| {
            (matches!(document.disk.save_state, SaveState::Missing { .. })
                && !referenced.contains(&document.file_id))
            .then_some(*document_id)
        })
        .collect()
}

impl VaultModel {
    pub fn prune_unreferenced_clean_documents(
        &mut self,
        keep: &HashSet<DocumentId>,
    ) -> Vec<DocumentId> {
        let referenced = self
            .tabs
            .iter()
            .flat_map(|tab| {
                tab.current_file
                    .into_iter()
                    .chain(tab.back.iter().copied())
                    .chain(tab.forward.iter().copied())
            })
            .collect::<HashSet<_>>();
        let removable = self
            .documents
            .iter()
            .filter_map(|(document_id, document)| {
                (!keep.contains(document_id)
                    && !referenced.contains(&document.file_id)
                    && matches!(document.disk.save_state, SaveState::Clean))
                .then_some((*document_id, document.file_id))
            })
            .collect::<Vec<_>>();
        for (document_id, file_id) in &removable {
            self.documents.remove(document_id);
            self.file_to_document.remove(file_id);
        }
        self.sync_active_document();
        removable
            .into_iter()
            .map(|(document_id, _)| document_id)
            .collect()
    }

    #[must_use]
    pub fn path_for_file(&self, file_id: FileId) -> Option<VaultRelativePath> {
        self.tree
            .node(file_id)
            .map(|node| node.relative_path.clone())
            .or_else(|| {
                self.file_to_document
                    .get(&file_id)
                    .and_then(|id| self.documents.get(id))
                    .map(|document| document.relative_path.clone())
            })
    }

    pub fn sync_session_navigation(&mut self) {
        let mut flows = Vec::with_capacity(self.tabs.len());
        let mut active_index = None;
        for tab in &self.tabs {
            let Some(current_file) = tab.current_file else {
                continue;
            };
            let Some(current_path) = self.path_for_file(current_file) else {
                continue;
            };
            if self.active_tab == Some(tab.id) {
                active_index = Some(flows.len());
            }
            flows.push(SessionTab {
                current_path,
                back: tab
                    .back
                    .iter()
                    .filter_map(|file_id| self.path_for_file(*file_id))
                    .collect(),
                forward: tab
                    .forward
                    .iter()
                    .filter_map(|file_id| self.path_for_file(*file_id))
                    .collect(),
                locked: tab.locked,
                color: tab.color,
            });
        }

        self.session.tab_flows = flows;
        self.session.active_tab_index = active_index;
        self.session.open_tabs = self
            .session
            .tab_flows
            .iter()
            .map(|tab| tab.current_path.clone())
            .collect();
        self.session.active_tab = active_index
            .and_then(|index| self.session.tab_flows.get(index))
            .map(|tab| tab.current_path.clone());
        self.session.tree_sort = self.tree_sort;
        self.session.flat_file_sort = self.flat_file_sort;
    }

    fn sync_active_document(&mut self) {
        self.active_document = self
            .active_file()
            .and_then(|file_id| self.file_to_document.get(&file_id).copied());
    }
}

fn remapped_file_id(file_id: FileId, remap: &HashMap<FileId, FileId>) -> FileId {
    remap.get(&file_id).copied().unwrap_or(file_id)
}

fn restore_tabs(
    tree: &VaultTreeSnapshot,
    session: &VaultSession,
) -> (Vec<NavigationTab>, Option<TabId>, u64) {
    let source = if session.tab_flows.is_empty() {
        session
            .open_tabs
            .iter()
            .map(|path| SessionTab {
                current_path: path.clone(),
                back: Vec::new(),
                forward: Vec::new(),
                locked: false,
                // A legacy `open_tabs` session predates both locking and colours; a tab it restores
                // has never been given one.
                color: None,
            })
            .collect::<Vec<_>>()
    } else {
        session.tab_flows.clone()
    };

    let mut tabs = Vec::new();
    for flow in source {
        let Some(current_file) = tree.by_path(&flow.current_path).map(|node| node.id) else {
            continue;
        };
        let id = TabId(tabs.len() as u64 + 1);
        tabs.push(NavigationTab {
            id,
            current_file: Some(current_file),
            back: flow
                .back
                .iter()
                .filter_map(|path| tree.by_path(path).map(|node| node.id))
                .collect(),
            forward: flow
                .forward
                .iter()
                .filter_map(|path| tree.by_path(path).map(|node| node.id))
                .collect(),
            locked: flow.locked,
            color: flow.color,
        });
    }

    let active_index = session
        .active_tab_index
        .filter(|index| *index < tabs.len())
        .or_else(|| {
            session.active_tab.as_ref().and_then(|path| {
                tabs.iter().position(|tab| {
                    tab.current_file
                        .and_then(|file_id| tree.node(file_id))
                        .is_some_and(|node| &node.relative_path == path)
                })
            })
        })
        .or_else(|| (!tabs.is_empty()).then(|| tabs.len() - 1));
    let active_tab = active_index.and_then(|index| tabs.get(index).map(|tab| tab.id));
    let next_tab_id = tabs.len() as u64 + 1;
    (tabs, active_tab, next_tab_id)
}

fn trim_history(history: &mut Vec<FileId>) {
    if history.len() > NAVIGATION_HISTORY_LIMIT {
        let excess = history.len() - NAVIGATION_HISTORY_LIMIT;
        history.drain(0..excess);
    }
}

/// The tab showing `file_id`, preferring the active one.
///
/// A file can be open in more than one tab; the active tab wins when it is one of them, because
/// "go to this file" must never move the reader off a tab that is already showing it. The fallback
/// is the first match in tab order, which is stable across renders and is the tab a reader scanning
/// the strip would name.
///
/// This answers "is this file already on screen somewhere", which is the question a navigation
/// request has to ask before it decides to replace the current tab: replacing a tab when the file is
/// already open in another one silently throws away the reader's place in the file in front of them.
fn tab_showing_file_in(
    tabs: &[NavigationTab],
    active_tab: Option<TabId>,
    file_id: FileId,
) -> Option<TabId> {
    if active_tab.is_some_and(|id| {
        tabs.iter()
            .any(|tab| tab.id == id && tab.current_file == Some(file_id))
    }) {
        return active_tab;
    }
    tabs.iter()
        .find(|tab| tab.current_file == Some(file_id))
        .map(|tab| tab.id)
}

fn path_items(tree: &VaultTreeSnapshot) -> Vec<PathItem> {
    tree.nodes
        .iter()
        .filter_map(|node| {
            let kind = match &node.kind {
                VaultNodeKind::Markdown => PathItemKind::Markdown,
                VaultNodeKind::Folder => PathItemKind::Folder,
                VaultNodeKind::Image(_) => return None,
            };
            Some(PathItem {
                file_id: node.id,
                kind,
                relative_path: node.relative_path.clone(),
                file_name: node.name.clone(),
                title: None,
            })
        })
        .collect()
}

/// Whether two snapshots project to the same Quick Open items for plain vaults.
///
/// A watcher full reconcile rebuilds the snapshot even when no path, name, kind or identity that
/// Quick Open reads has changed. Re-injecting 54k items into Nucleo on the UI thread for an
/// unchanged projection was pure latency; image-only changes do not affect Quick Open because
/// images are intentionally absent from `path_items`.
fn quick_open_projection_unchanged(old: &VaultTreeSnapshot, new: &VaultTreeSnapshot) -> bool {
    fn path_kind(kind: &VaultNodeKind) -> Option<PathItemKind> {
        match kind {
            VaultNodeKind::Markdown => Some(PathItemKind::Markdown),
            VaultNodeKind::Folder => Some(PathItemKind::Folder),
            VaultNodeKind::Image(_) => None,
        }
    }
    let mut old_quick = 0usize;
    for node in old.nodes.iter() {
        let Some(kind) = path_kind(&node.kind) else {
            continue;
        };
        old_quick += 1;
        let Some(candidate) = new.by_path(&node.relative_path) else {
            return false;
        };
        if candidate.id != node.id
            || candidate.name != node.name
            || path_kind(&candidate.kind) != Some(kind)
        {
            return false;
        }
    }
    let new_quick = new
        .nodes
        .iter()
        .filter(|node| path_kind(&node.kind).is_some())
        .count();
    old_quick == new_quick
}

/// Which tabs a bulk close is aimed at, relative to the tab the gesture started from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TabCloseScope {
    /// Every tab except the anchor.
    Others,
    /// Every tab after the anchor.
    ToTheRight,
}

/// The tabs a bulk close removes: `scope` limited to `anchor`, skipping locked tabs.
///
/// Pure, so the rule can be tested without a vault, and so both bulk commands share one definition
/// of "which tabs does this close". Two loops would be two chances for the two menus to disagree
/// about whether a locked tab counts.
fn closable_tab_ids(tabs: &[NavigationTab], anchor: TabId, scope: TabCloseScope) -> Vec<TabId> {
    let Some(anchor_index) = tabs.iter().position(|tab| tab.id == anchor) else {
        return Vec::new();
    };
    tabs.iter()
        .enumerate()
        .filter(|(index, tab)| match scope {
            TabCloseScope::Others => tab.id != anchor,
            TabCloseScope::ToTheRight => *index > anchor_index,
        })
        .filter(|(_, tab)| !tab.locked)
        .map(|(_, tab)| tab.id)
        .collect()
}

/// The index `delta` steps from `index` in a strip of `len`, wrapping at both ends.
///
/// `None` when there is nowhere to go: an empty or single-tab strip, or an `index` outside it. Only
/// the sign of `delta` is meaningful, which is what lets the two keyboard directions share one
/// definition of "the neighbour" instead of two off-by-one candidates.
fn cycled_tab_index(len: usize, index: usize, delta: isize) -> Option<usize> {
    if len < 2 || index >= len {
        return None;
    }
    Some(if delta < 0 {
        index.checked_sub(1).unwrap_or(len - 1)
    } else {
        (index + 1) % len
    })
}

/// One tab's colour label, if it has one.
///
/// Free rather than a method body so the rule is testable without a vault: a `VaultModel` needs a
/// root, a tree snapshot and an instance lock, none of which this question is about.
#[must_use]
fn tab_color_in(tabs: &[NavigationTab], tab_id: TabId) -> Option<TreeLabelColor> {
    tabs.iter()
        .find(|tab| tab.id == tab_id)
        .and_then(|tab| tab.color)
}

/// Move one tab to `to_index` inside the list the strip and the list both draw.
///
/// Free for the same reason [`tab_color_in`] is, and for one more: the *only* thing that makes the
/// two tab surfaces agree is that there is one `Vec`. A test that reorders this list and reads the
/// order back is a statement about that, and it cannot be written against a `VaultModel` without
/// building a vault.
///
/// `to_index` is clamped, so a drop past the last row lands at the end rather than being refused.
fn move_tab_in(tabs: &mut Vec<NavigationTab>, tab_id: TabId, to_index: usize) -> bool {
    let Some(from_index) = tabs.iter().position(|tab| tab.id == tab_id) else {
        return false;
    };
    let to_index = to_index.min(tabs.len().saturating_sub(1));
    if from_index == to_index {
        return false;
    }
    let tab = tabs.remove(from_index);
    tabs.insert(to_index, tab);
    true
}

/// Set or clear one tab's colour label. Returns whether the label actually changed.
///
/// A click on the swatch a tab already wears is not a change, so it must not dirty the session — the
/// session write is what makes the colour survive a restart, and an unchanged strip should not
/// schedule one.
fn set_tab_color_in(
    tabs: &mut [NavigationTab],
    tab_id: TabId,
    color: Option<TreeLabelColor>,
) -> bool {
    let Some(tab) = tabs.iter_mut().find(|tab| tab.id == tab_id) else {
        return false;
    };
    if tab.color == color {
        return false;
    }
    tab.color = color;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(id: u64, file: Option<u64>, locked: bool) -> NavigationTab {
        NavigationTab {
            id: TabId(id),
            current_file: file.map(FileId),
            back: Vec::new(),
            forward: Vec::new(),
            locked,
            color: None,
        }
    }

    #[test]
    fn history_switches_content_inside_one_tab() {
        let mut tab = NavigationTab {
            id: TabId(1),
            current_file: Some(FileId(1)),
            back: Vec::new(),
            forward: Vec::new(),
            locked: false,
            color: None,
        };
        tab.back
            .push(tab.current_file.expect("test tab has a file"));
        tab.current_file = Some(FileId(2));
        assert_eq!(tab.back, vec![FileId(1)]);
        assert_eq!(tab.current_file, Some(FileId(2)));
    }

    #[test]
    fn empty_tab_accepts_first_navigation_without_fake_history() {
        let mut tab = NavigationTab {
            id: TabId(1),
            current_file: None,
            back: Vec::new(),
            forward: Vec::new(),
            locked: false,
            color: None,
        };
        tab.current_file = Some(FileId(9));
        assert!(tab.back.is_empty());
        assert_eq!(tab.current_file, Some(FileId(9)));
    }

    #[test]
    fn closing_others_spares_the_anchor_and_every_locked_tab() {
        let tabs = [
            tab(1, Some(1), false),
            tab(2, Some(2), true),
            tab(3, Some(3), false),
        ];
        assert_eq!(
            closable_tab_ids(&tabs, TabId(1), TabCloseScope::Others),
            vec![TabId(3)],
            "the anchor and the pinned tab must both survive"
        );
    }

    #[test]
    fn closing_to_the_right_never_reaches_left_and_skips_locked_tabs() {
        let tabs = [
            tab(1, Some(1), false),
            tab(2, Some(2), false),
            tab(3, Some(3), true),
            tab(4, Some(4), false),
        ];
        assert_eq!(
            closable_tab_ids(&tabs, TabId(2), TabCloseScope::ToTheRight),
            vec![TabId(4)],
            "tabs to the left are out of scope and the pinned tab is spared"
        );
        assert_eq!(
            closable_tab_ids(&tabs, TabId(1), TabCloseScope::ToTheRight),
            vec![TabId(2), TabId(4)]
        );
    }

    #[test]
    fn a_bulk_close_from_an_unknown_anchor_removes_nothing() {
        let tabs = [tab(1, Some(1), false), tab(2, Some(2), false)];
        assert!(closable_tab_ids(&tabs, TabId(99), TabCloseScope::Others).is_empty());
        assert!(closable_tab_ids(&tabs, TabId(99), TabCloseScope::ToTheRight).is_empty());
    }

    #[test]
    fn a_fully_locked_strip_closes_nothing() {
        let tabs = [tab(1, Some(1), true), tab(2, Some(2), true)];
        assert!(closable_tab_ids(&tabs, TabId(1), TabCloseScope::Others).is_empty());
        assert!(closable_tab_ids(&tabs, TabId(1), TabCloseScope::ToTheRight).is_empty());
    }

    #[test]
    fn cycling_wraps_in_both_directions() {
        assert_eq!(cycled_tab_index(3, 0, 1), Some(1));
        assert_eq!(
            cycled_tab_index(3, 2, 1),
            Some(0),
            "forward wraps to the first tab"
        );
        assert_eq!(
            cycled_tab_index(3, 0, -1),
            Some(2),
            "backward wraps to the last tab"
        );
        assert_eq!(cycled_tab_index(3, 2, -1), Some(1));
    }

    #[test]
    fn cycling_has_nowhere_to_go_in_a_strip_shorter_than_two() {
        assert_eq!(cycled_tab_index(0, 0, 1), None);
        assert_eq!(
            cycled_tab_index(1, 0, 1),
            None,
            "a single tab is already the only stop"
        );
        assert_eq!(
            cycled_tab_index(3, 3, 1),
            None,
            "an index outside the strip has no neighbour"
        );
    }

    #[test]
    fn a_file_open_in_a_tab_is_found_before_a_tab_is_replaced() {
        let tabs = [tab(1, Some(7), false), tab(2, Some(9), false)];
        assert_eq!(
            tab_showing_file_in(&tabs, Some(TabId(1)), FileId(9)),
            Some(TabId(2)),
            "the tab already showing the file is the one to focus"
        );
        assert_eq!(
            tab_showing_file_in(&tabs, Some(TabId(1)), FileId(5)),
            None,
            "a file in no tab has no tab to focus"
        );
    }

    #[test]
    fn the_active_tab_wins_when_it_already_shows_the_file() {
        let tabs = [tab(1, Some(7), false), tab(2, Some(7), false)];
        assert_eq!(
            tab_showing_file_in(&tabs, Some(TabId(2)), FileId(7)),
            Some(TabId(2)),
            "focusing the file must not move the reader off the tab they are on"
        );
        assert_eq!(
            tab_showing_file_in(&tabs, None, FileId(7)),
            Some(TabId(1)),
            "with no active tab the first match in tab order is named"
        );
    }

    #[test]
    fn an_empty_tab_shows_no_file() {
        let tabs = [tab(1, None, false)];
        assert_eq!(tab_showing_file_in(&tabs, Some(TabId(1)), FileId(7)), None);
    }

    /// A tab's colour label is set once, cleared once, and reports honestly in between — the report
    /// is what decides whether the session is written, so a redundant click must not schedule one.
    #[test]
    fn a_tab_colour_is_set_cleared_and_reports_only_real_changes() {
        let mut tabs = [tab(1, Some(1), false), tab(2, Some(2), true)];
        assert_eq!(tab_color_in(&tabs, TabId(1)), None);
        assert!(set_tab_color_in(
            &mut tabs,
            TabId(1),
            Some(TreeLabelColor::Purple)
        ));
        assert_eq!(tab_color_in(&tabs, TabId(1)), Some(TreeLabelColor::Purple));
        assert!(
            !set_tab_color_in(&mut tabs, TabId(1), Some(TreeLabelColor::Purple)),
            "clicking the swatch a tab already wears is not a change"
        );
        assert!(set_tab_color_in(
            &mut tabs,
            TabId(1),
            Some(TreeLabelColor::Green)
        ));
        assert_eq!(tab_color_in(&tabs, TabId(1)), Some(TreeLabelColor::Green));
        assert!(set_tab_color_in(&mut tabs, TabId(1), None));
        assert_eq!(tab_color_in(&tabs, TabId(1)), None);
        assert!(
            !set_tab_color_in(&mut tabs, TabId(1), None),
            "clearing an uncoloured tab is not a change"
        );
        // A colour is the tab's own: labelling one leaves the other alone.
        assert_eq!(tab_color_in(&tabs, TabId(2)), None);
        // An unknown tab is refused rather than silently creating one.
        assert!(!set_tab_color_in(
            &mut tabs,
            TabId(99),
            Some(TreeLabelColor::Red)
        ));
        assert_eq!(tab_color_in(&tabs, TabId(99)), None);
    }

    fn order(tabs: &[NavigationTab]) -> Vec<TabId> {
        tabs.iter().map(|tab| tab.id).collect()
    }

    /// The two tab surfaces are two drawings of one list (iteration 98, item 4).
    ///
    /// The horizontal strip and the vertical list each build their rows from `self.vault.tabs`, and
    /// both drag gestures end in the same drop handler, so this is the whole of "a reorder in one
    /// surface shows in the other": there is nothing else to invalidate. The test reorders the list
    /// and reads the order back, which is exactly what each surface does on the next frame.
    #[test]
    fn a_reorder_moves_the_one_list_both_tab_surfaces_draw() {
        let mut tabs = vec![
            tab(1, Some(1), false),
            tab(2, Some(2), false),
            tab(3, Some(3), true),
        ];
        // Dragged right: the strip aims one slot lower because the source is removed first, which is
        // the arithmetic `finish_tab_drag` does before it calls this.
        assert!(move_tab_in(&mut tabs, TabId(1), 1));
        assert_eq!(order(&tabs), vec![TabId(2), TabId(1), TabId(3)]);
        // Dragged left: the index is already the destination.
        assert!(move_tab_in(&mut tabs, TabId(3), 0));
        assert_eq!(order(&tabs), vec![TabId(3), TabId(2), TabId(1)]);
        // A locked tab moves like any other: the lock is about closing, not about the order.
        assert!(move_tab_in(&mut tabs, TabId(3), 2));
        assert_eq!(order(&tabs), vec![TabId(2), TabId(1), TabId(3)]);
        // A drop past the end lands at the end; a drop on the tab's own slot changes nothing.
        assert!(move_tab_in(&mut tabs, TabId(2), 99));
        assert_eq!(order(&tabs), vec![TabId(1), TabId(3), TabId(2)]);
        assert!(!move_tab_in(&mut tabs, TabId(2), 2));
        assert!(!move_tab_in(&mut tabs, TabId(99), 0));
        assert_eq!(order(&tabs), vec![TabId(1), TabId(3), TabId(2)]);
    }

    /// A document in a given save state, for the tombstone rule.
    fn document(file: u64, path: &str, state: SaveState) -> Document {
        let text = "body";
        let mut document = Document::from_decoded(
            FileId(file),
            VaultRelativePath(path.into()),
            None,
            inkvault_core::document::DecodedText {
                text: text.into(),
                line_ending: inkvault_core::document::LineEnding::Lf,
                had_utf8_bom: false,
            },
            inkvault_core::save::ContentFingerprint::from_bytes(text.as_bytes()),
            inkvault_core::vault::storage::StorageVersion::Plain(
                inkvault_core::save::ContentFingerprint::from_bytes(text.as_bytes()),
            ),
        );
        document.disk.save_state = state;
        document
    }

    fn missing() -> SaveState {
        SaveState::Missing {
            local_revision: inkvault_core::Revision(0),
            dirty: true,
        }
    }

    /// A `Missing` document is a tombstone — and a tombstone the reader can see is not dropped: the
    /// tab is the only thing that makes it reachable (iteration 110, item 2).
    #[test]
    fn a_missing_document_a_tab_shows_is_not_dropped() {
        let mut documents = HashMap::new();
        documents.insert(DocumentId(1), document(7, "gone.md", missing()));
        let tabs = vec![tab(1, Some(7), false)];
        assert!(unreferenced_tombstones(&documents, &tabs).is_empty());
    }

    #[test]
    fn a_missing_document_no_tab_shows_is_a_tombstone() {
        let mut documents = HashMap::new();
        documents.insert(DocumentId(1), document(7, "gone.md", missing()));
        let tabs = vec![tab(1, Some(8), false)];
        assert_eq!(
            unreferenced_tombstones(&documents, &tabs),
            vec![DocumentId(1)]
        );
    }

    /// The history counts: a document the reader can walk back to is reachable, so its name stays
    /// reserved and its buffer stays alive.
    #[test]
    fn a_tombstone_reachable_through_the_history_is_still_referenced() {
        let mut documents = HashMap::new();
        documents.insert(DocumentId(1), document(7, "gone.md", missing()));
        let mut history = tab(1, Some(8), false);
        history.back.push(FileId(7));
        assert!(unreferenced_tombstones(&documents, &[history]).is_empty());
    }

    /// A clean document is not a tombstone: it has a file, and the ordinary prune decides about it.
    #[test]
    fn a_clean_document_is_never_a_tombstone() {
        let mut documents = HashMap::new();
        documents.insert(DocumentId(1), document(7, "note.md", SaveState::Clean));
        assert!(unreferenced_tombstones(&documents, &[]).is_empty());
    }

    fn removal(file: u64) -> HashSet<FileId> {
        HashSet::from([FileId(file)])
    }

    /// Case A6: trashing the note a **pinned** tab shows closes that tab.
    ///
    /// The lock says "do not close this because the reader navigated elsewhere". It cannot mean
    /// "keep showing a file the trash now holds": that tab would show a dead file *and* refuse to
    /// close, so the reader could not get rid of it at all.
    #[test]
    fn trashing_a_note_closes_the_pinned_tab_that_showed_it() {
        let tabs = vec![tab(1, Some(7), true), tab(2, Some(8), false)];
        let survivors = tabs_after_file_removal(tabs, &removal(7));
        assert_eq!(survivors.len(), 1);
        assert_eq!(survivors[0].id, TabId(2));
    }

    /// The same rule, seen from the other side: a pinned tab showing something else is untouched, so
    /// the rule is about the *file*, not about locks.
    #[test]
    fn trashing_one_note_leaves_a_pinned_tab_on_another_file_alone() {
        let tabs = vec![tab(1, Some(7), true), tab(2, Some(8), true)];
        let survivors = tabs_after_file_removal(tabs, &removal(9));
        assert_eq!(
            survivors.iter().map(|tab| tab.id).collect::<Vec<_>>(),
            vec![TabId(1), TabId(2)]
        );
        assert!(survivors.iter().all(|tab| tab.locked));
    }

    /// Walking back must not reopen what the trash holds, so the removed file leaves the history too.
    #[test]
    fn a_removed_file_leaves_the_history_of_the_tabs_that_survive() {
        let mut survivor = tab(1, Some(8), false);
        survivor.back = vec![FileId(7), FileId(6)];
        survivor.forward = vec![FileId(7)];
        let survivors = tabs_after_file_removal(vec![survivor], &removal(7));
        assert_eq!(survivors.len(), 1);
        assert_eq!(survivors[0].back, vec![FileId(6)]);
        assert!(survivors[0].forward.is_empty());
    }

    /// An empty tab (no file yet) has no file to match, so it is never closed by a removal.
    #[test]
    fn an_empty_tab_survives_every_removal() {
        let tabs = vec![tab(1, None, false), tab(2, Some(7), false)];
        let survivors = tabs_after_file_removal(tabs, &removal(7));
        assert_eq!(survivors.len(), 1);
        assert_eq!(survivors[0].id, TabId(1));
    }

    /// Trashing the last note leaves no tabs at all — which is a state the caller must handle, and
    /// which this function is allowed to return.
    #[test]
    fn removing_every_open_file_leaves_no_tabs() {
        let tabs = vec![tab(1, Some(7), true), tab(2, Some(7), false)];
        assert!(tabs_after_file_removal(tabs, &removal(7)).is_empty());
    }

    fn projection_node(
        id: u64,
        path: &str,
        kind: VaultNodeKind,
    ) -> inkvault_core::vault::VaultNode {
        inkvault_core::vault::VaultNode {
            id: FileId(id),
            parent: None,
            name: path.rsplit('/').next().unwrap_or(path).to_owned(),
            relative_path: VaultRelativePath(path.into()),
            kind,
            flags: inkvault_core::vault::VaultNodeFlags::None,
            created: None,
            modified: None,
            size: 0,
        }
    }

    #[test]
    fn quick_open_projection_reuses_only_when_every_relevant_item_is_identical() {
        let old = VaultTreeSnapshot::from_parts(
            1,
            vec![
                projection_node(1, "folder", VaultNodeKind::Folder),
                projection_node(2, "folder/note.md", VaultNodeKind::Markdown),
                projection_node(
                    3,
                    "folder/picture.png",
                    VaultNodeKind::Image(inkvault_core::vault::ImageKind::Png),
                ),
            ],
            Vec::new(),
            Vec::new(),
        );
        let same_projection = VaultTreeSnapshot::from_parts(
            2,
            vec![
                projection_node(1, "folder", VaultNodeKind::Folder),
                projection_node(2, "folder/note.md", VaultNodeKind::Markdown),
                projection_node(
                    3,
                    "folder/picture.png",
                    VaultNodeKind::Image(inkvault_core::vault::ImageKind::Png),
                ),
            ],
            Vec::new(),
            Vec::new(),
        );
        assert!(quick_open_projection_unchanged(&old, &same_projection));

        let renamed = VaultTreeSnapshot::from_parts(
            3,
            vec![
                projection_node(1, "folder", VaultNodeKind::Folder),
                projection_node(2, "folder/renamed.md", VaultNodeKind::Markdown),
                projection_node(
                    3,
                    "folder/picture.png",
                    VaultNodeKind::Image(inkvault_core::vault::ImageKind::Png),
                ),
            ],
            Vec::new(),
            Vec::new(),
        );
        assert!(!quick_open_projection_unchanged(&old, &renamed));

        let mut added_image = same_projection.nodes.to_vec();
        added_image.push(projection_node(
            4,
            "folder/second.png",
            VaultNodeKind::Image(inkvault_core::vault::ImageKind::Png),
        ));
        let added_image = VaultTreeSnapshot::from_parts(4, added_image, Vec::new(), Vec::new());
        assert!(
            quick_open_projection_unchanged(&old, &added_image),
            "image-only changes do not alter Quick Open items"
        );

        let mut added_note = same_projection.nodes.to_vec();
        added_note.push(projection_node(
            5,
            "folder/another.md",
            VaultNodeKind::Markdown,
        ));
        let added_note = VaultTreeSnapshot::from_parts(5, added_note, Vec::new(), Vec::new());
        assert!(!quick_open_projection_unchanged(&old, &added_note));
    }
}
