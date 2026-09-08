use inkvault_core::QueryGeneration;
use inkvault_search_index::{IndexDocument, SearchDatabase};
use std::{env, fs, path::Path, time::Instant};

fn percentile(samples: &mut [u128], percentile: f64) -> u128 {
    samples.sort_unstable();
    if samples.is_empty() {
        return 0;
    }
    let index = ((samples.len() - 1) as f64 * percentile).round() as usize;
    samples[index]
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let root = args
        .next()
        .expect("usage: bench_search VAULT_PATH [ITERATIONS]");
    let iterations = args
        .next()
        .map(|value| value.parse::<usize>())
        .transpose()?
        .unwrap_or(60)
        .max(5);
    let temp = std::env::temp_dir().join("inkvault-bench-search.sqlite");
    for suffix in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(format!("{}{}", temp.display(), suffix));
    }
    let db = SearchDatabase::open(&temp)?;
    let start = Instant::now();
    let mut count = 0u64;
    let mut text_bytes = 0u64;
    let root = Path::new(&root);
    walk(root, root, &db, &mut count, &mut text_bytes)?;
    let indexed = start.elapsed();
    let db_bytes = fs::metadata(&temp)
        .map(|metadata| metadata.len())
        .unwrap_or(0);
    println!(
        "indexed_files={count} text_bytes={text_bytes} index_ms={} files_per_s={:.1} mib_per_s={:.1} db_bytes={db_bytes}",
        indexed.as_millis(),
        count as f64 / indexed.as_secs_f64().max(0.000_001),
        (text_bytes as f64 / 1_048_576.0) / indexed.as_secs_f64().max(0.000_001),
    );

    for (label, query) in [
        ("common", "architecture"),
        ("privileged-prefix-3", "arc"),
        ("privileged-prefix-4", "arch"),
        ("path-component", "folder-0042"),
        ("rare-id", "fixture_token_000042"),
        ("no-result", "inkvault_no_such_term_zzzz"),
    ] {
        let _ = db.search(QueryGeneration(1), query)?;
        let mut micros = Vec::with_capacity(iterations);
        let mut hits = 0usize;
        for generation in 0..iterations {
            let started = Instant::now();
            let result = db.search(QueryGeneration(generation as u64 + 2), query)?;
            micros.push(started.elapsed().as_micros());
            hits = result.len();
        }
        let mut p50_samples = micros.clone();
        let mut p95_samples = micros.clone();
        let p50 = percentile(&mut p50_samples, 0.50);
        let p95 = percentile(&mut p95_samples, 0.95);
        let p99 = percentile(&mut micros, 0.99);
        println!(
            "query={label} hits={hits} iterations={iterations} warm_p50_us={p50} warm_p95_us={p95} warm_p99_us={p99}"
        );
    }
    Ok(())
}

fn walk(
    base: &Path,
    root: &Path,
    db: &SearchDatabase,
    count: &mut u64,
    text_bytes: &mut u64,
) -> Result<(), Box<dyn std::error::Error>> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            walk(base, &path, db, count, text_bytes)?;
            continue;
        }
        if path.extension().and_then(|value| value.to_str()) != Some("md") {
            continue;
        }
        let body = fs::read_to_string(&path)?;
        let rel = path
            .strip_prefix(base)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("note.md")
            .to_owned();
        *text_bytes = text_bytes.saturating_add(body.len() as u64);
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
