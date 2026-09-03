use inkvault_core::QueryGeneration;
use inkvault_search_index::{IndexDocument, SearchDatabase};
use std::{env, fs, path::Path, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = env::args().nth(1).expect("usage: bench_search VAULT_PATH");
    let temp = std::env::temp_dir().join("inkvault-bench-search.sqlite");
    let _ = fs::remove_file(&temp);
    let db = SearchDatabase::open(&temp)?;
    let start = Instant::now();
    let mut count = 0u64;
    let root = Path::new(&root);
    walk(root, root, &db, &mut count)?;
    let indexed = start.elapsed();
    let query = Instant::now();
    let hits = db.search(QueryGeneration(1), "inkvault")?;
    println!(
        "indexed_files={count} index_ms={} query_us={} hits={}",
        indexed.as_millis(),
        query.elapsed().as_micros(),
        hits.len()
    );
    Ok(())
}

fn walk(
    base: &Path,
    root: &Path,
    db: &SearchDatabase,
    count: &mut u64,
) -> Result<(), Box<dyn std::error::Error>> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            walk(base, &path, db, count)?;
            continue;
        }
        if path.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        let body = fs::read_to_string(&path)?;
        let rel = path
            .strip_prefix(base)
            .unwrap_or(&path)
            .to_string_lossy()
            .into_owned();
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("note.md")
            .to_owned();
        db.upsert(&IndexDocument {
            relative_path: rel,
            file_name: name.clone(),
            title: None,
            body,
            mtime_ns: 0,
            size_bytes: 0,
            content_hash: None,
        })?;
        *count += 1;
    }
    Ok(())
}
