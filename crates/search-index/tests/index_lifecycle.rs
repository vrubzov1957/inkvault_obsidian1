use inkvault_core::QueryGeneration;
use inkvault_search_index::{IndexDocument, SearchDatabase};

#[test]
fn upsert_search_rename_delete_lifecycle() {
    let temp = tempfile::tempdir().expect("tempdir");
    let db = SearchDatabase::open(temp.path().join("index.sqlite")).expect("db");
    let id = db
        .upsert(&IndexDocument {
            relative_path: "notes/vault.md".into(),
            file_name: "vault.md".into(),
            title: Some("HashiCorp Vault".into()),
            body: "production secrets and development mode".into(),
            mtime_ns: 1,
            size_bytes: 39,
            content_hash: None,
        })
        .expect("upsert");
    let results = db.search(QueryGeneration(1), "production").expect("search");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].index_file_id, id);
    db.rename(id, "archive/vault.md", "vault.md", "HashiCorp Vault")
        .expect("rename");
    assert_eq!(
        db.search(QueryGeneration(2), "production").expect("search")[0].relative_path,
        "archive/vault.md"
    );
    db.delete(id).expect("delete");
    assert!(
        db.search(QueryGeneration(3), "production")
            .expect("search")
            .is_empty()
    );
}

#[test]
fn schema_mismatch_is_rebuilt_without_user_data_assumptions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("index.sqlite");
    {
        let connection = rusqlite::Connection::open(&path).unwrap();
        connection.execute_batch(
            "CREATE TABLE legacy(value TEXT);\nPRAGMA user_version=99;\nINSERT INTO legacy(value) VALUES('derived');",
        ).unwrap();
    }

    let db = SearchDatabase::open(&path).unwrap();
    db.upsert(&IndexDocument {
        relative_path: "fresh.md".into(),
        file_name: "fresh.md".into(),
        title: Some("Fresh".into()),
        body: "reindexed content".into(),
        mtime_ns: 0,
        size_bytes: 17,
        content_hash: None,
    })
    .unwrap();

    let hits = db.search(QueryGeneration(1), "reindexed").unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].relative_path, "fresh.md");
}
