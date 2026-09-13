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
fn rel_path_and_host_generated_body_prefix_are_both_retrievable() {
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
    // The host-generated prefix branch for a >=3-scalar final token applies to body text as well as
    // path/title, so both documents are retrievable. The path match still keeps the better rank and
    // has no body occurrence to jump to.
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].relative_path, "architecture/overview.md");
    assert!(!hits[0].rank.path_component_exact);
    assert!(hits[0].score.is_finite());
    assert_eq!(hits[0].match_range, None);
    assert_eq!(hits[1].relative_path, "notes/body-only.md");
    assert_eq!(
        hits[1].match_range.as_ref().map(|range| range.end),
        Some("archi".len())
    );
}

#[test]
fn global_search_publishes_one_ranked_row_per_body_occurrence() {
    let temp = tempfile::tempdir().expect("tempdir");
    let db = SearchDatabase::open(temp.path().join("index.sqlite")).expect("db");
    db.upsert(&IndexDocument {
        relative_path: "notes/repeated.md".into(),
        file_name: "repeated.md".into(),
        title: None,
        body: "needle first\nother text\nNeedle second\nneedle third".into(),
        mtime_ns: 1,
        size_bytes: 49,
        content_hash: None,
    })
    .expect("upsert");

    let hits = db.search(QueryGeneration(30), "needle").expect("search");
    // Iteration 41 publishes occurrence-granular rows while preserving the candidate file rank, so
    // three body occurrences become three rows of the same file rather than one row plus a count.
    assert_eq!(hits.len(), 3);
    assert!(
        hits.iter()
            .all(|hit| hit.relative_path == "notes/repeated.md")
    );
    assert_eq!(
        hits.iter().map(|hit| hit.match_index).collect::<Vec<_>>(),
        vec![Some(1), Some(2), Some(3)]
    );
    assert!(hits.iter().all(|hit| hit.match_count == Some(3)));
    assert_eq!(
        hits[0].match_range.as_ref().map(|range| range.start),
        Some(0)
    );
    assert!(
        hits.iter()
            .all(|hit| hit.snippet.to_lowercase().contains("needle"))
    );
}

#[test]
fn file_scoped_search_expands_every_occurrence_into_a_stable_candidate() {
    use inkvault_search_index::SearchScope;

    let temp = tempfile::tempdir().expect("tempdir");
    let db = SearchDatabase::open(temp.path().join("index.sqlite")).expect("db");
    let body = "alpha needle one\nneedle two\nlast NEEDLE three";
    db.upsert(&IndexDocument {
        relative_path: "notes/repeated.md".into(),
        file_name: "repeated.md".into(),
        title: None,
        body: body.into(),
        mtime_ns: 1,
        size_bytes: body.len() as i64,
        content_hash: None,
    })
    .expect("upsert");

    let hits = db
        .search_scoped(
            QueryGeneration(31),
            "needle",
            Some(&SearchScope::File("notes/repeated.md".into())),
        )
        .expect("file search");
    assert_eq!(hits.len(), 3);
    assert_eq!(
        hits.iter().map(|hit| hit.match_index).collect::<Vec<_>>(),
        vec![Some(1), Some(2), Some(3)]
    );
    assert!(hits.iter().all(|hit| hit.match_count == Some(3)));
    let starts = hits
        .iter()
        .map(|hit| hit.match_range.as_ref().expect("exact occurrence").start)
        .collect::<Vec<_>>();
    assert!(starts.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(
        hits.iter()
            .all(|hit| hit.snippet.to_lowercase().contains("needle"))
    );
}
