use inkvault_core::{
    DocumentId, FileId, VaultRelativePath, VaultRoot,
    document::Document,
    quick_open::{PathItem, PathItemKind, QuickOpenMatcher},
    save::SaveState,
    session::{SessionPane, SessionTab, TreeSortMode, VaultSession},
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

/// Soft cap on side-by-side panes in one tab (iteration 123, item 9).
///
/// The model stores any number of panes; the cap keeps a split readable and is enforced at the
/// "Open in Split" entry point.
pub const MAX_SPLIT_PANES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabId(pub u64);

/// Stable identity of one file pane inside a tab (iteration 123, item 9).
///
/// Panes outlive tab activation and tab reordering, so per-pane state (Read Aloud plans, the
/// player owner) is keyed by this id rather than by the tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PaneId(pub u64);

/// One file pane of a tab: its own file and its own back/forward history.
///
/// A tab with a single pane is the ordinary case and behaves exactly like the pre-split tab. A
/// split tab holds several panes left to right; exactly one of them is active and owns the window's
/// editor, the tab title and the sidebar highlight.
#[derive(Clone, Debug)]
pub struct TabPane {
    pub id: PaneId,
    pub current_file: Option<FileId>,
    pub back: Vec<FileId>,
    pub forward: Vec<FileId>,
}

#[derive(Clone, Debug)]
pub struct NavigationTab {
    pub id: TabId,
    /// The tab's panes, left to right. Never empty in normal operation.
    pub panes: Vec<TabPane>,
    /// Index into `panes` of the focused pane.
    pub active_pane: usize,
    /// A locked tab is pinned: it refuses to close, refuses to change its pane layout (no pane
    /// added, removed or moved), and refuses to change the file shown in any of its panes.
    /// Switching focus between panes of the same locked tab is allowed; it changes no file.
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

impl NavigationTab {
    /// The pane whose file owns the tab title and the sidebar highlight.
    #[must_use]
    pub fn active_pane(&self) -> Option<&TabPane> {
        self.panes
            .get(self.active_pane)
            .or_else(|| self.panes.first())
    }

    fn active_pane_mut(&mut self) -> Option<&mut TabPane> {
        let index = self.active_pane.min(self.panes.len().saturating_sub(1));
        self.panes.get_mut(index)
    }

    /// The file the tab title names: the active pane's file.
    #[must_use]
    pub fn current_file(&self) -> Option<FileId> {
        self.active_pane().and_then(|pane| pane.current_file)
    }

    /// Every file this tab references, panes and their histories alike.
    pub fn referenced_files(&self) -> impl Iterator<Item = FileId> + '_ {
        self.panes.iter().flat_map(|pane| {
            pane.current_file
                .into_iter()
                .chain(pane.back.iter().copied())
                .chain(pane.forward.iter().copied())
        })
    }

    /// Whether any pane of this tab shows `file_id`.
    #[must_use]
    pub fn shows_file(&self, file_id: FileId) -> bool {
        self.panes
            .iter()
            .any(|pane| pane.current_file == Some(file_id))
    }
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
    next_pane_id: u64,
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
        let (tabs, active_tab, next_tab_id, next_pane_id) = restore_tabs(&tree, &session);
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
            next_pane_id,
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
            for pane in &mut tab.panes {
                pane.current_file = pane
                    .current_file
                    .map(|file_id| remapped_file_id(file_id, &id_remap));
                for file_id in &mut pane.back {
                    *file_id = remapped_file_id(*file_id, &id_remap);
                }
                for file_id in &mut pane.forward {
                    *file_id = remapped_file_id(*file_id, &id_remap);
                }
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
            for pane in &mut tab.panes {
                if pane.current_file == Some(from) {
                    pane.current_file = Some(to);
                }
                for file_id in &mut pane.back {
                    if *file_id == from {
                        *file_id = to;
                    }
                }
                for file_id in &mut pane.forward {
                    if *file_id == from {
                        *file_id = to;
                    }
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
        self.active_tab().and_then(|tab| tab.current_file())
    }

    /// The focused pane of the active tab.
    #[must_use]
    pub fn active_pane(&self) -> Option<&TabPane> {
        self.active_tab().and_then(|tab| tab.active_pane())
    }

    /// Identity of the focused pane of the active tab.
    #[must_use]
    pub fn active_pane_id(&self) -> Option<PaneId> {
        self.active_pane().map(|pane| pane.id)
    }

    /// All panes of one tab, left to right.
    #[must_use]
    pub fn panes_of_tab(&self, tab_id: TabId) -> Option<&[TabPane]> {
        self.tabs
            .iter()
            .find(|tab| tab.id == tab_id)
            .map(|tab| tab.panes.as_slice())
    }

    /// The pane with `pane_id`, wherever it is.
    #[must_use]
    pub fn pane_by_id(&self, pane_id: PaneId) -> Option<&TabPane> {
        self.tabs
            .iter()
            .flat_map(|tab| tab.panes.iter())
            .find(|pane| pane.id == pane_id)
    }

    /// The tab that contains `pane_id`.
    #[must_use]
    pub fn tab_for_pane(&self, pane_id: PaneId) -> Option<TabId> {
        self.tabs
            .iter()
            .find(|tab| tab.panes.iter().any(|pane| pane.id == pane_id))
            .map(|tab| tab.id)
    }

    /// Whether `pane_id` still belongs to an open tab.
    #[must_use]
    pub fn pane_exists(&self, pane_id: PaneId) -> bool {
        self.pane_by_id(pane_id).is_some()
    }

    #[must_use]
    pub fn can_go_back(&self) -> bool {
        self.active_pane().is_some_and(|pane| !pane.back.is_empty())
    }

    #[must_use]
    pub fn can_go_forward(&self) -> bool {
        self.active_pane()
            .is_some_and(|pane| !pane.forward.is_empty())
    }

    pub fn navigate_active(&mut self, file_id: FileId) -> TabId {
        if self.active_tab.is_none() {
            return self.open_new_tab(file_id);
        }
        if self.active_file() == Some(file_id) {
            return self.active_tab.expect("active tab checked above");
        }
        let tab_id = self.active_tab.expect("active tab checked above");
        // One file, one pane per tab (iteration 123 follow-up): the active pane never navigates to
        // a file another pane of this tab already shows. The caller checks the same rule first to
        // raise the notice; this is the backstop for a path that forgets to.
        if self.active_tab_shows_file_in_other_pane(file_id) {
            return tab_id;
        }
        // Backstop for the lock: the caller checks first so it can show the corner notice, and
        // refusing here as well keeps a path that forgets from changing a locked tab's file.
        if self.active_tab_is_locked() {
            return tab_id;
        }
        if let Some(tab) = self.active_tab_mut()
            && let Some(pane) = tab.active_pane_mut()
        {
            if let Some(current_file) = pane.current_file {
                pane.back.push(current_file);
                trim_history(&mut pane.back);
            }
            pane.current_file = Some(file_id);
            pane.forward.clear();
        }
        self.sync_active_document();
        tab_id
    }

    fn allocate_pane_id(&mut self) -> PaneId {
        let id = PaneId(self.next_pane_id);
        self.next_pane_id += 1;
        id
    }

    pub fn open_new_tab(&mut self, file_id: FileId) -> TabId {
        let id = TabId(self.next_tab_id);
        self.next_tab_id += 1;
        let pane_id = self.allocate_pane_id();
        self.tabs.push(NavigationTab {
            id,
            panes: vec![TabPane {
                id: pane_id,
                current_file: Some(file_id),
                back: Vec::new(),
                forward: Vec::new(),
            }],
            active_pane: 0,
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
        let pane_id = self.allocate_pane_id();
        self.tabs.push(NavigationTab {
            id,
            panes: vec![TabPane {
                id: pane_id,
                current_file: None,
                back: Vec::new(),
                forward: Vec::new(),
            }],
            active_pane: 0,
            locked: false,
            color: None,
        });
        self.active_tab = Some(id);
        self.sync_active_document();
        id
    }

    /// Open `file_id` in a new pane of the active tab (context menu "Open in Split").
    ///
    /// Returns the pane that now shows the file. One file can be open only once inside a tab: a
    /// file already shown in any pane of this tab is refused rather than duplicated (iteration 123
    /// follow-up). A locked tab and a tab at [`MAX_SPLIT_PANES`] refuse the same way. Without an
    /// active tab a new tab is made.
    pub fn open_in_split(&mut self, file_id: FileId) -> Option<PaneId> {
        let Some(tab_id) = self.active_tab else {
            self.open_new_tab(file_id);
            return self.active_pane_id();
        };
        let tab = self.tabs.iter_mut().find(|tab| tab.id == tab_id)?;
        if tab.locked {
            return None;
        }
        if tab
            .panes
            .iter()
            .any(|pane| pane.current_file == Some(file_id))
        {
            return None;
        }
        if tab.panes.len() >= MAX_SPLIT_PANES {
            return None;
        }
        // An untouched empty tab fills its first pane rather than growing a second blank one.
        if tab.panes.len() == 1 {
            let pane = &mut tab.panes[0];
            if pane.current_file.is_none() && pane.back.is_empty() && pane.forward.is_empty() {
                pane.current_file = Some(file_id);
                let pane_id = pane.id;
                self.sync_active_document();
                return Some(pane_id);
            }
        }
        let pane_id = PaneId(self.next_pane_id);
        self.next_pane_id += 1;
        let tab = self.tabs.iter_mut().find(|tab| tab.id == tab_id)?;
        tab.panes.push(TabPane {
            id: pane_id,
            current_file: Some(file_id),
            back: Vec::new(),
            forward: Vec::new(),
        });
        tab.active_pane = tab.panes.len() - 1;
        self.sync_active_document();
        Some(pane_id)
    }

    /// Focus one pane inside its tab and make that tab active.
    pub fn activate_pane(&mut self, pane_id: PaneId) -> bool {
        let Some((tab_index, pane_index)) = self.tabs.iter().enumerate().find_map(|(ti, tab)| {
            tab.panes
                .iter()
                .position(|pane| pane.id == pane_id)
                .map(|pi| (ti, pi))
        }) else {
            return false;
        };
        let tab = &mut self.tabs[tab_index];
        let changed = tab.active_pane != pane_index || self.active_tab != Some(tab.id);
        tab.active_pane = pane_index;
        self.active_tab = Some(tab.id);
        self.sync_active_document();
        changed
    }

    /// Close one pane of a split tab. A locked tab and the last remaining pane are refused.
    pub fn close_pane(&mut self, pane_id: PaneId) -> bool {
        let Some(tab_index) = self
            .tabs
            .iter()
            .position(|tab| tab.panes.iter().any(|pane| pane.id == pane_id))
        else {
            return false;
        };
        let tab = &mut self.tabs[tab_index];
        if tab.locked || tab.panes.len() <= 1 {
            return false;
        }
        let Some(pane_index) = tab.panes.iter().position(|pane| pane.id == pane_id) else {
            return false;
        };
        tab.panes.remove(pane_index);
        if tab.active_pane > pane_index {
            tab.active_pane -= 1;
        } else if tab.active_pane == pane_index {
            tab.active_pane = tab.active_pane.min(tab.panes.len() - 1);
        }
        self.sync_active_document();
        true
    }

    /// Whether another pane of the active tab already shows `file_id` (iteration 123 follow-up).
    ///
    /// A tab may show a file in exactly one pane. Navigation and "Open in Split" ask this before
    /// replacing or adding a pane, so the attempt can be stopped with a notice instead of opening a
    /// second copy of the same note inside the tab.
    #[must_use]
    pub fn active_tab_shows_file_in_other_pane(&self, file_id: FileId) -> bool {
        let Some(tab) = self.active_tab() else {
            return false;
        };
        tab.panes
            .iter()
            .enumerate()
            .any(|(index, pane)| index != tab.active_pane && pane.current_file == Some(file_id))
    }

    /// The file the active pane's Back or Forward history would move to, without moving there.
    #[must_use]
    pub fn active_pane_history_target(&self, back: bool) -> Option<FileId> {
        let tab = self.active_tab()?;
        let pane = tab.panes.get(tab.active_pane)?;
        let history = if back { &pane.back } else { &pane.forward };
        history.last().copied()
    }

    /// The pane showing `file_id`, preferring the active tab and its active pane.
    #[must_use]
    pub fn pane_showing_file(&self, file_id: FileId) -> Option<(TabId, PaneId)> {
        let active_tab = self.active_tab();
        if let Some(tab) = active_tab
            && let Some(pane) = tab
                .panes
                .iter()
                .find(|pane| pane.current_file == Some(file_id))
        {
            return Some((tab.id, pane.id));
        }
        self.tabs.iter().find_map(|tab| {
            tab.panes
                .iter()
                .find(|pane| pane.current_file == Some(file_id))
                .map(|pane| (tab.id, pane.id))
        })
    }

    pub fn activate_tab(&mut self, tab_id: TabId) -> bool {
        if !self.tabs.iter().any(|tab| tab.id == tab_id) {
            return false;
        }
        self.active_tab = Some(tab_id);
        self.sync_active_document();
        true
    }

    /// Whether the active tab is locked. A lock pins the tab: it prevents closing, pane-layout
    /// changes, and changing the file shown in any pane.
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
    pub fn go_back(&mut self) -> Option<FileId> {
        if self.active_tab_is_locked() {
            return None;
        }
        let target = self.active_pane_history_target(true)?;
        if self.active_tab_shows_file_in_other_pane(target) {
            return None;
        }
        let tab = self.active_tab_mut()?;
        let pane = tab.active_pane_mut()?;
        let target = pane.back.pop()?;
        if let Some(current_file) = pane.current_file {
            pane.forward.push(current_file);
            trim_history(&mut pane.forward);
        }
        pane.current_file = Some(target);
        self.sync_active_document();
        Some(target)
    }

    pub fn go_forward(&mut self) -> Option<FileId> {
        if self.active_tab_is_locked() {
            return None;
        }
        let target = self.active_pane_history_target(false)?;
        if self.active_tab_shows_file_in_other_pane(target) {
            return None;
        }
        let tab = self.active_tab_mut()?;
        let pane = tab.active_pane_mut()?;
        let target = pane.forward.pop()?;
        if let Some(current_file) = pane.current_file {
            pane.back.push(current_file);
            trim_history(&mut pane.back);
        }
        pane.current_file = Some(target);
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
    for tab in &mut tabs {
        let previous_active = tab.active_pane;
        let active_id = tab.panes.get(previous_active).map(|pane| pane.id);
        tab.panes.retain(|pane| {
            pane.current_file
                .is_none_or(|file_id| !removed.contains(&file_id))
        });
        for pane in &mut tab.panes {
            pane.back.retain(|file_id| !removed.contains(file_id));
            pane.forward.retain(|file_id| !removed.contains(file_id));
        }
        if let Some(active_id) = active_id
            && let Some(index) = tab.panes.iter().position(|pane| pane.id == active_id)
        {
            tab.active_pane = index;
        } else {
            tab.active_pane = tab.active_pane.min(tab.panes.len().saturating_sub(1));
        }
    }
    tabs.retain(|tab| !tab.panes.is_empty());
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
        .flat_map(NavigationTab::referenced_files)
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
            .flat_map(NavigationTab::referenced_files)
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
            let mut panes = Vec::with_capacity(tab.panes.len());
            let mut active_pane = 0;
            for (index, pane) in tab.panes.iter().enumerate() {
                let Some(current_path) = pane
                    .current_file
                    .and_then(|file_id| self.path_for_file(file_id))
                else {
                    continue;
                };
                if index == tab.active_pane {
                    active_pane = panes.len();
                }
                panes.push(SessionPane {
                    current_path,
                    back: pane
                        .back
                        .iter()
                        .filter_map(|file_id| self.path_for_file(*file_id))
                        .collect(),
                    forward: pane
                        .forward
                        .iter()
                        .filter_map(|file_id| self.path_for_file(*file_id))
                        .collect(),
                });
            }
            let Some(active) = panes.get(active_pane).or_else(|| panes.last()) else {
                continue;
            };
            let current_path = active.current_path.clone();
            let back = active.back.clone();
            let forward = active.forward.clone();
            let active_pane = panes
                .iter()
                .position(|pane| pane.current_path == current_path)
                .unwrap_or(0);
            if self.active_tab == Some(tab.id) {
                active_index = Some(flows.len());
            }
            flows.push(SessionTab {
                current_path,
                back,
                forward,
                panes,
                active_pane,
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
) -> (Vec<NavigationTab>, Option<TabId>, u64, u64) {
    let source = if session.tab_flows.is_empty() {
        session
            .open_tabs
            .iter()
            .map(|path| SessionTab {
                current_path: path.clone(),
                back: Vec::new(),
                forward: Vec::new(),
                panes: vec![SessionPane {
                    current_path: path.clone(),
                    back: Vec::new(),
                    forward: Vec::new(),
                }],
                active_pane: 0,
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
    let mut next_pane_id = 1_u64;
    for flow in source {
        // `panes` is authoritative when present; a legacy flow has only the single-pane fields.
        let source_panes: Vec<SessionPane> = if flow.panes.is_empty() {
            vec![SessionPane {
                current_path: flow.current_path.clone(),
                back: flow.back.clone(),
                forward: flow.forward.clone(),
            }]
        } else {
            flow.panes.clone()
        };
        let mut panes = Vec::new();
        let mut active_pane = None;
        for (index, source_pane) in source_panes.iter().enumerate() {
            let Some(current_file) = tree.by_path(&source_pane.current_path).map(|node| node.id)
            else {
                continue;
            };
            if index == flow.active_pane {
                active_pane = Some(panes.len());
            }
            let pane_id = PaneId(next_pane_id);
            next_pane_id += 1;
            panes.push(TabPane {
                id: pane_id,
                current_file: Some(current_file),
                back: source_pane
                    .back
                    .iter()
                    .filter_map(|path| tree.by_path(path).map(|node| node.id))
                    .collect(),
                forward: source_pane
                    .forward
                    .iter()
                    .filter_map(|path| tree.by_path(path).map(|node| node.id))
                    .collect(),
            });
        }
        if panes.is_empty() {
            continue;
        }
        let active_pane = active_pane.unwrap_or(0);
        let id = TabId(tabs.len() as u64 + 1);
        tabs.push(NavigationTab {
            id,
            panes,
            active_pane,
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
                    tab.current_file()
                        .and_then(|file_id| tree.node(file_id))
                        .is_some_and(|node| &node.relative_path == path)
                })
            })
        })
        .or_else(|| (!tabs.is_empty()).then(|| tabs.len() - 1));
    let active_tab = active_index.and_then(|index| tabs.get(index).map(|tab| tab.id));
    let next_tab_id = tabs.len() as u64 + 1;
    (tabs, active_tab, next_tab_id, next_pane_id)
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
#[cfg(test)]
fn tab_showing_file_in(
    tabs: &[NavigationTab],
    active_tab: Option<TabId>,
    file_id: FileId,
) -> Option<TabId> {
    if active_tab.is_some_and(|id| {
        tabs.iter()
            .any(|tab| tab.id == id && tab.shows_file(file_id))
    }) {
        return active_tab;
    }
    tabs.iter()
        .find(|tab| tab.shows_file(file_id))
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
            panes: vec![TabPane {
                id: PaneId(id),
                current_file: file.map(FileId),
                back: Vec::new(),
                forward: Vec::new(),
            }],
            active_pane: 0,
            locked,
            color: None,
        }
    }

    #[test]
    fn history_switches_content_inside_one_tab() {
        let mut tab = tab(1, Some(1), false);
        let pane = tab.active_pane_mut().expect("the tab has a pane");
        pane.back
            .push(pane.current_file.expect("test tab has a file"));
        pane.current_file = Some(FileId(2));
        assert_eq!(tab.panes[0].back, vec![FileId(1)]);
        assert_eq!(tab.current_file(), Some(FileId(2)));
    }

    #[test]
    fn empty_tab_accepts_first_navigation_without_fake_history() {
        let mut tab = tab(1, None, false);
        tab.active_pane_mut()
            .expect("the tab has a pane")
            .current_file = Some(FileId(9));
        assert!(tab.panes[0].back.is_empty());
        assert_eq!(tab.current_file(), Some(FileId(9)));
    }

    /// A split tab keeps one history per pane, and the tab title follows the active pane only.
    #[test]
    fn split_panes_keep_independent_histories_and_the_active_one_names_the_tab() {
        let mut tab = NavigationTab {
            id: TabId(1),
            panes: vec![
                TabPane {
                    id: PaneId(1),
                    current_file: Some(FileId(1)),
                    back: Vec::new(),
                    forward: Vec::new(),
                },
                TabPane {
                    id: PaneId(2),
                    current_file: Some(FileId(2)),
                    back: vec![FileId(7)],
                    forward: Vec::new(),
                },
            ],
            active_pane: 1,
            locked: false,
            color: None,
        };
        assert_eq!(tab.current_file(), Some(FileId(2)));
        assert!(tab.shows_file(FileId(1)));
        assert!(tab.referenced_files().any(|file| file == FileId(7)));
        tab.active_pane = 0;
        assert_eq!(tab.current_file(), Some(FileId(1)));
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
        history.panes[0].back.push(FileId(7));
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
        survivor.panes[0].back = vec![FileId(7), FileId(6)];
        survivor.panes[0].forward = vec![FileId(7)];
        let survivors = tabs_after_file_removal(vec![survivor], &removal(7));
        assert_eq!(survivors.len(), 1);
        assert_eq!(survivors[0].panes[0].back, vec![FileId(6)]);
        assert!(survivors[0].panes[0].forward.is_empty());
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
