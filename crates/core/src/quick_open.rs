use crate::{FileId, VaultRelativePath};
use nucleo::{
    Config, Nucleo,
    pattern::{CaseMatching, Normalization},
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathItemKind {
    Markdown,
    Folder,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathItem {
    pub file_id: FileId,
    pub kind: PathItemKind,
    pub relative_path: VaultRelativePath,
    pub file_name: String,
    pub title: Option<String>,
}

pub struct QuickOpenMatcher {
    matcher: Nucleo<PathItem>,
}

impl QuickOpenMatcher {
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = PathItem>) -> Self {
        let matcher = Nucleo::new(Config::DEFAULT.match_paths(), Arc::new(|| {}), None, 1);
        let injector = matcher.injector();
        for item in items {
            injector.push(item, |item, columns| {
                columns[0] = item.relative_path.0.as_str().into();
            });
        }
        drop(injector);
        Self { matcher }
    }

    pub fn replace_items(&mut self, items: impl IntoIterator<Item = PathItem>) {
        self.matcher.restart(true);
        let injector = self.matcher.injector();
        for item in items {
            injector.push(item, |item, columns| {
                columns[0] = item.relative_path.0.as_str().into();
            });
        }
        drop(injector);
        let _ = self.matcher.tick(0);
    }

    pub fn query(&mut self, query: &str, limit: usize) -> Vec<PathItem> {
        self.matcher
            .pattern
            .reparse(0, query, CaseMatching::Smart, Normalization::Smart, false);
        let _ = self.matcher.tick(10);
        let snapshot = self.matcher.snapshot();
        let count = snapshot.matched_item_count().min(limit.min(100) as u32);
        snapshot
            .matched_items(0..count)
            .map(|item| item.data.clone())
            .collect()
    }
}
