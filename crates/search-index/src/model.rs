use inkvault_core::QueryGeneration;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct IndexDocument {
    pub relative_path: String,
    pub file_name: String,
    pub title: Option<String>,
    pub body: String,
    pub mtime_ns: i64,
    pub size_bytes: i64,
    pub content_hash: Option<Vec<u8>>,
}

#[derive(Clone, Debug)]
pub struct SearchHit {
    pub generation: QueryGeneration,
    pub index_file_id: i64,
    pub relative_path: String,
    pub title: Option<String>,
    pub snippet: String,
    pub terms: Arc<[String]>,
    pub score: f64,
}

#[derive(Clone, Debug)]
pub enum IndexCommand {
    Upsert(IndexDocument),
    DeleteByPath(String),
    Rename {
        old_path: String,
        new_path: String,
        new_name: String,
        title: Option<String>,
    },
    Flush,
    Shutdown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchScope {
    File(String),
    Folder(String),
}

#[derive(Clone, Debug)]
pub struct SearchRequest {
    pub generation: QueryGeneration,
    pub user_query: String,
    pub scope: Option<SearchScope>,
}

#[derive(Clone, Debug)]
pub enum SearchWorkerResult {
    Results {
        generation: QueryGeneration,
        hits: Vec<SearchHit>,
    },
    InvalidQuery {
        generation: QueryGeneration,
        message: String,
    },
    Failed {
        generation: QueryGeneration,
        message: String,
    },
    Cancelled {
        generation: QueryGeneration,
    },
}
