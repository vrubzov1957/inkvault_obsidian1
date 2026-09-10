use super::commands::SpotlightCommandMatch;
use inkvault_core::quick_open::{PathItem, PathItemKind};
use inkvault_search_index::SearchHit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpotlightScopeKind {
    File,
    Folder,
    CurrentFile,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpotlightScope {
    pub relative_path: String,
    pub display_name: String,
    pub kind: SpotlightScopeKind,
}

impl SpotlightScope {
    #[must_use]
    pub fn from_path(item: &PathItem) -> Self {
        Self {
            relative_path: item.relative_path.0.to_string(),
            display_name: item.file_name.clone(),
            kind: match item.kind {
                PathItemKind::Markdown => SpotlightScopeKind::File,
                PathItemKind::Folder => SpotlightScopeKind::Folder,
            },
        }
    }

    #[must_use]
    pub fn current_file(relative_path: String, display_name: String) -> Self {
        Self {
            relative_path,
            display_name,
            kind: SpotlightScopeKind::CurrentFile,
        }
    }
}

#[derive(Clone, Debug)]
pub enum SpotlightItem {
    Command(SpotlightCommandMatch),
    Path(PathItem),
    Content(SearchHit),
    RecentQuery(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SpotlightItemKey {
    Command(&'static str),
    Path(String),
    Content {
        relative_path: String,
        match_start: Option<usize>,
    },
    RecentQuery(String),
}

impl SpotlightItem {
    #[must_use]
    pub fn key(&self) -> SpotlightItemKey {
        match self {
            Self::Command(command) => SpotlightItemKey::Command(command.spec.id),
            Self::Path(item) => SpotlightItemKey::Path(item.relative_path.0.to_string()),
            Self::Content(hit) => SpotlightItemKey::Content {
                relative_path: hit.relative_path.clone(),
                match_start: hit.match_range.as_ref().map(|range| range.start),
            },
            Self::RecentQuery(query) => SpotlightItemKey::RecentQuery(query.clone()),
        }
    }
}
