use inkvault_core::{DocumentId, Revision, SourceOffset};
use std::{ops::Range, sync::Arc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FindOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
}

#[derive(Clone, Debug)]
pub struct FindState {
    pub open: bool,
    pub input_focused: bool,
    pub query: String,
    pub options: FindOptions,
    pub active_index: usize,
    pub generation: u64,
    pub last_request: Option<(DocumentId, Revision, String, FindOptions)>,
    pub document: Option<DocumentId>,
    pub revision: Option<Revision>,
    pub result_query: String,
    pub result_options: FindOptions,
    pub ranges: Arc<[Range<SourceOffset>]>,
    pub error: Option<String>,
}

impl Default for FindState {
    fn default() -> Self {
        Self {
            open: false,
            input_focused: false,
            query: String::new(),
            options: FindOptions::default(),
            active_index: 0,
            generation: 0,
            last_request: None,
            document: None,
            revision: None,
            result_query: String::new(),
            result_options: FindOptions::default(),
            ranges: Arc::from([]),
            error: None,
        }
    }
}
