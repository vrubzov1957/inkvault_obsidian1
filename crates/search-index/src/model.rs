use crate::ranking::RankComponents;
use inkvault_core::QueryGeneration;
use std::{ops::Range, sync::Arc};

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexExpectedDocument {
    pub relative_path: String,
    pub mtime_ns: i64,
    pub size_bytes: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexAudit {
    pub indexed_documents: usize,
    pub indexed_fts_documents: usize,
    pub missing_paths: Vec<String>,
    pub outdated_paths: Vec<String>,
    pub stale_paths: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct SearchHit {
    pub generation: QueryGeneration,
    pub index_file_id: i64,
    pub relative_path: String,
    pub title: Option<String>,
    pub snippet: String,
    pub terms: Arc<[String]>,
    /// Exact indexed-body occurrence used as a jump hint. Iteration 41 emits occurrence-granular
    /// rows for global/folder/file content results while preserving the candidate file rank.
    pub match_range: Option<Range<usize>>,
    /// One-based occurrence ordinal within this file when body occurrences are expanded.
    pub match_index: Option<usize>,
    /// Number of literal indexed-body occurrences found in this file.
    pub match_count: Option<usize>,
    /// Search-index-normalized lexical score. Higher is better.
    pub score: f64,
    pub rank: RankComponents,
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
    Flush(std::sync::mpsc::SyncSender<()>),
    AuditDocuments {
        expected_documents: Vec<IndexExpectedDocument>,
        reply: std::sync::mpsc::SyncSender<Result<IndexAudit, String>>,
    },
    Shutdown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchScope {
    File(String),
    Folder(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QueryInterpretationKind {
    #[default]
    Raw,
    LayoutCorrection,
    TypoSuggestion,
    TypoFallback,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueryInterpretation {
    pub raw_query: String,
    pub effective_query: String,
    pub suggestion: Option<String>,
    pub kind: QueryInterpretationKind,
    pub forced_raw: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchOptions {
    /// Interpret the user query as a Rust-regex pattern rather than a literal FTS query.
    pub regex: bool,
    /// Require exact Unicode scalar case in host-side occurrence verification.
    pub case_sensitive: bool,
    /// Require both sides of a match to be outside Unicode word characters.
    pub whole_word: bool,
    /// Enable keyboard-layout and conservative typo correction. Ignored while regex is active.
    pub smart_match: bool,
    /// Treat the whole query as one phrase rather than a set of terms (iteration 95, item 2).
    ///
    /// The palette's leading `/` is the reader's way of saying "these words, in this order, with
    /// these spaces". `literal_fts_query` then emits a single quoted FTS5 string — which *is* a
    /// phrase query — and the host-side verifier stops treating the last term as a prefix, because a
    /// phrase that may end mid-word is not a phrase. Ignored while regex is active.
    pub phrase: bool,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            regex: false,
            case_sensitive: false,
            whole_word: false,
            smart_match: true,
            phrase: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchStats {
    pub candidate_files: usize,
    pub matched_files: usize,
    pub occurrences: usize,
    pub truncated: bool,
}

#[derive(Clone, Debug)]
pub struct SearchRequest {
    pub generation: QueryGeneration,
    pub user_query: String,
    pub scope: Option<SearchScope>,
    pub options: SearchOptions,
    pub forced_raw: bool,
    /// Emit detailed index/query cardinality diagnostics for an explicitly diagnostic app run.
    pub diagnostics: bool,
}

#[derive(Clone, Debug)]
pub enum SearchWorkerResult {
    Results {
        generation: QueryGeneration,
        hits: Vec<SearchHit>,
        interpretation: QueryInterpretation,
        /// Number of committed file rows visible to the reader connection for this query.
        indexed_documents: usize,
        stats: SearchStats,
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
