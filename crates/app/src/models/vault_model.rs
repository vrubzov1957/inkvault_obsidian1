use inkvault_core::{
    DocumentId, FileId, VaultRelativePath, VaultRoot,
    document::Document,
    quick_open::{PathItem, PathItemKind, QuickOpenMatcher},
    save::SaveState,
    session::{SessionTab, TreeSortMode, VaultSession},
    vault::{VaultDecorations, VaultInstanceLock, VaultNodeKind, VaultTreeSnapshot},
};
use std::collections::{HashMap, HashSet};

const NAVIGATION_HISTORY_LIMIT: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabId(pub u64);

#[derive(Clone, Debug)]
pub struct NavigationTab {
    pub id: TabId,
    pub current_file: Option<FileId>,
    pub back: Vec<FileId>,
    pub forward: Vec<FileId>,
}

pub struct VaultModel {
    pub root: VaultRoot,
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

        self.quick_open.replace_items(path_items(&tree));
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

    pub fn go_back(&mut self) -> Option<FileId> {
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

    pub fn remove_files_from_navigation(&mut self, removed: &HashSet<FileId>) {
        self.tabs.retain(|tab| {
            tab.current_file
                .is_none_or(|file_id| !removed.contains(&file_id))
        });
        for tab in &mut self.tabs {
            tab.back.retain(|file_id| !removed.contains(file_id));
            tab.forward.retain(|file_id| !removed.contains(file_id));
        }
        if self
            .active_tab
            .is_some_and(|active| !self.tabs.iter().any(|tab| tab.id == active))
        {
            self.active_tab = self.tabs.last().map(|tab| tab.id);
        }
        self.sync_active_document();
    }

    pub fn prune_unreferenced_clean_documents(&mut self) -> Vec<DocumentId> {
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
                (!referenced.contains(&document.file_id)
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

    #[must_use]
    pub fn create_parent(&self) -> Option<VaultRelativePath> {
        if let Some(selected) = self.selected_node
            && let Some(node) = self.tree.node(selected)
        {
            return match &node.kind {
                VaultNodeKind::Folder => Some(node.relative_path.clone()),
                VaultNodeKind::Markdown | VaultNodeKind::Image(_) => node
                    .parent
                    .and_then(|parent_id| self.tree.node(parent_id))
                    .filter(|parent| matches!(&parent.kind, VaultNodeKind::Folder))
                    .map(|parent| parent.relative_path.clone()),
            };
        }

        self.active_file()
            .and_then(|file_id| self.path_for_file(file_id))
            .and_then(|path| {
                path.parent()
                    .filter(|parent| !parent.as_str().is_empty())
                    .map(|parent| VaultRelativePath(parent.to_path_buf()))
            })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_switches_content_inside_one_tab() {
        let mut tab = NavigationTab {
            id: TabId(1),
            current_file: Some(FileId(1)),
            back: Vec::new(),
            forward: Vec::new(),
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
        };
        tab.current_file = Some(FileId(9));
        assert!(tab.back.is_empty());
        assert_eq!(tab.current_file, Some(FileId(9)));
    }
}
