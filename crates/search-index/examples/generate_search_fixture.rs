use std::{env, fs, io::Write, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let output = PathBuf::from(
        args.next()
            .expect("usage: generate_search_fixture OUTPUT_DIR FILE_COUNT [BODY_BYTES]"),
    );
    let file_count = args.next().expect("missing FILE_COUNT").parse::<usize>()?;
    let body_bytes = args
        .next()
        .map(|value| value.parse::<usize>())
        .transpose()?
        .unwrap_or(512)
        .max(96);

    if output.exists() {
        fs::remove_dir_all(&output)?;
    }
    fs::create_dir_all(&output)?;

    let filler =
        " deterministic benchmark text architecture rust gpui markdown vault search indexing ";
    for index in 0..file_count {
        let bucket = index % 1_000;
        let directory = output.join(format!("folder-{bucket:04}"));
        fs::create_dir_all(&directory)?;
        let path = directory.join(format!("note-{index:06}.md"));
        let mut body = format!(
            "# Benchmark note {index}\n\nfixture_token_{index:06} folder_token_{bucket:04}\n\n"
        );
        while body.len() < body_bytes {
            body.push_str(filler);
        }
        body.truncate(body_bytes);
        let mut file = fs::File::create(path)?;
        file.write_all(body.as_bytes())?;
    }

    println!(
        "generated_files={file_count} body_bytes={} approx_text_bytes={}",
        body_bytes,
        file_count.saturating_mul(body_bytes)
    );
    Ok(())
}
