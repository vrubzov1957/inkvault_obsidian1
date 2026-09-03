use inkvault_core::QueryGeneration;
use inkvault_search_index::{IndexDocument, SearchDatabase};

#[test]
fn filename_match_is_ranked_ahead_of_body_only_match() {
    let temp = tempfile::tempdir().expect("tempdir");
    let db = SearchDatabase::open(temp.path().join("index.sqlite")).expect("db");
    for doc in [
        IndexDocument {
            relative_path: "rust.md".into(),
            file_name: "rust.md".into(),
            title: None,
            body: "notes".into(),
            mtime_ns: 1,
            size_bytes: 5,
            content_hash: None,
        },
        IndexDocument {
            relative_path: "other.md".into(),
            file_name: "other.md".into(),
            title: None,
            body: "rust rust rust".into(),
            mtime_ns: 1,
            size_bytes: 14,
            content_hash: None,
        },
    ] {
        db.upsert(&doc).expect("upsert");
    }
    let results = db.search(QueryGeneration(1), "rust").expect("search");
    assert_eq!(results.first().expect("result").relative_path, "rust.md");
}
