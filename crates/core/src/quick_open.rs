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
                columns[0] = item
                    .title
                    .as_deref()
                    .unwrap_or(item.relative_path.0.as_str())
                    .into();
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
                columns[0] = item
                    .title
                    .as_deref()
                    .unwrap_or(item.relative_path.0.as_str())
                    .into();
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

#[cfg(test)]
mod tests {
    use super::*;
    use camino::Utf8PathBuf;

    #[test]
    fn metadata_title_is_the_only_search_key_when_present() {
        let item = PathItem {
            file_id: FileId(7),
            kind: PathItemKind::Markdown,
            relative_path: VaultRelativePath(Utf8PathBuf::from("managed/opaque-1234.md")),
            file_name: "Quarterly Plan.md".into(),
            title: Some("Quarterly Plan.md".into()),
        };
        let mut matcher = QuickOpenMatcher::new([item]);

        assert_eq!(matcher.query("quarterly", 10).len(), 1);
        assert!(matcher.query("opaque-1234", 10).is_empty());
    }
}
