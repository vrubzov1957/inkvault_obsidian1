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

#[test]
fn scoped_search_limits_results_to_file_or_folder_without_a_schema_change() {
    use inkvault_search_index::SearchScope;

    let temp = tempfile::tempdir().expect("tempdir");
    let db = SearchDatabase::open(temp.path().join("index.sqlite")).expect("db");
    for relative_path in ["docs/a.md", "docs/nested/b.md", "other/c.md"] {
        db.upsert(&IndexDocument {
            relative_path: relative_path.into(),
            file_name: relative_path
                .rsplit('/')
                .next()
                .unwrap_or(relative_path)
                .into(),
            title: None,
            body: "shared needle".into(),
            mtime_ns: 1,
            size_bytes: 13,
            content_hash: None,
        })
        .expect("upsert");
    }

    let folder = SearchScope::Folder("docs".into());
    let hits = db
        .search_scoped(QueryGeneration(2), "needle", Some(&folder))
        .expect("folder search");
    assert_eq!(hits.len(), 2);
    assert!(
        hits.iter()
            .all(|hit| hit.relative_path.starts_with("docs/"))
    );

    let file = SearchScope::File("docs/a.md".into());
    let hits = db
        .search_scoped(QueryGeneration(3), "needle", Some(&file))
        .expect("file search");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].relative_path, "docs/a.md");
}

#[test]
fn folder_scope_escapes_sql_like_wildcards_in_paths() {
    use inkvault_search_index::SearchScope;

    let temp = tempfile::tempdir().expect("tempdir");
    let db = SearchDatabase::open(temp.path().join("index.sqlite")).expect("db");
    for relative_path in ["docs_100/a.md", "docsX100/b.md"] {
        db.upsert(&IndexDocument {
            relative_path: relative_path.into(),
            file_name: "note.md".into(),
            title: None,
            body: "needle".into(),
            mtime_ns: 1,
            size_bytes: 6,
            content_hash: None,
        })
        .expect("upsert");
    }
    let scope = SearchScope::Folder("docs_100".into());
    let hits = db
        .search_scoped(QueryGeneration(4), "needle", Some(&scope))
        .expect("scoped search");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].relative_path, "docs_100/a.md");
}

#[test]
fn rel_path_and_privileged_prefix_are_retrievable_but_body_prefix_is_not() {
    let temp = tempfile::tempdir().expect("tempdir");
    let db = SearchDatabase::open(temp.path().join("index.sqlite")).expect("db");
    for doc in [
        IndexDocument {
            relative_path: "architecture/overview.md".into(),
            file_name: "overview.md".into(),
            title: Some("System Overview".into()),
            body: "plain body".into(),
            mtime_ns: 1,
            size_bytes: 10,
            content_hash: None,
        },
        IndexDocument {
            relative_path: "notes/body-only.md".into(),
            file_name: "body-only.md".into(),
            title: None,
            body: "architecture lives only in body".into(),
            mtime_ns: 1,
            size_bytes: 31,
            content_hash: None,
        },
    ] {
        db.upsert(&doc).expect("upsert");
    }

    let hits = db
        .search(QueryGeneration(20), "archi")
        .expect("prefix search");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].relative_path, "architecture/overview.md");
    assert!(hits[0].rank.path_component_exact == false);
    assert!(hits[0].score.is_finite());
}
