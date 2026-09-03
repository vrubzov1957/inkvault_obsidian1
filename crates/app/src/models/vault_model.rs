use inkvault_core::{
    DocumentId, FileId, VaultRelativePath, VaultRoot,
    document::Document,
    quick_open::{PathItem, QuickOpenMatcher},
    session::VaultSession,
    vault::{VaultInstanceLock, VaultNodeKind, VaultTreeSnapshot},
};
use std::collections::{HashMap, HashSet};

pub struct VaultModel {
    pub root: VaultRoot,
    pub tree: VaultTreeSnapshot,
    pub _instance_lock: VaultInstanceLock,
    pub session: VaultSession,
    pub documents: HashMap<DocumentId, Document>,
    pub file_to_document: HashMap<FileId, DocumentId>,
    pub tabs: Vec<DocumentId>,
    pub active_document: Option<DocumentId>,
    pub selected_node: Option<FileId>,
    pub expanded: HashSet<String>,
    pub quick_open: QuickOpenMatcher,
}

impl VaultModel {
    pub fn new(
        root: VaultRoot,
        tree: VaultTreeSnapshot,
        lock: VaultInstanceLock,
        session: VaultSession,
    ) -> Self {
        let items = path_items(&tree);
        let expanded = session
            .expanded_folders
            .iter()
            .map(|path| path.0.to_string())
            .collect();
        Self {
            root,
            tree,
            _instance_lock: lock,
            session,
            documents: HashMap::new(),
            file_to_document: HashMap::new(),
            tabs: Vec::new(),
            active_document: None,
            selected_node: None,
            expanded,
            quick_open: QuickOpenMatcher::new(items),
        }
    }

    pub fn replace_tree(&mut self, tree: VaultTreeSnapshot) {
        self.quick_open.replace_items(path_items(&tree));
        self.tree = tree;
    }

    pub fn add_document(&mut self, document: Document) {
        let id = document.id;
        self.file_to_document.insert(document.file_id, id);
        if !self.tabs.contains(&id) {
            self.tabs.push(id);
        }
        self.active_document = Some(id);
        self.documents.insert(id, document);
    }

    pub fn activate_file(&mut self, file_id: FileId) -> bool {
        let Some(document_id) = self.file_to_document.get(&file_id).copied() else {
            return false;
        };
        self.active_document = Some(document_id);
        true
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

        self.active_document
            .and_then(|id| self.documents.get(&id))
            .and_then(|document| document.relative_path.parent())
            .filter(|parent| !parent.as_str().is_empty())
            .map(|parent| VaultRelativePath(parent.to_path_buf()))
    }
}

fn path_items(tree: &VaultTreeSnapshot) -> Vec<PathItem> {
    tree.nodes
        .iter()
        .filter(|node| matches!(&node.kind, VaultNodeKind::Markdown))
        .map(|node| PathItem {
            file_id: node.id,
            relative_path: node.relative_path.clone(),
            file_name: node.name.clone(),
            title: None,
        })
        .collect()
}
