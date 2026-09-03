use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(
        args.next()
            .unwrap_or_else(|| "fixtures/benchmark-vault".into()),
    );
    let count = args
        .next()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(20_000);
    generate(&root, count)?;
    println!("generated {count} Markdown files at {}", root.display());
    Ok(())
}

fn generate(root: &Path, count: usize) -> std::io::Result<()> {
    if root.exists() {
        fs::remove_dir_all(root)?;
    }
    fs::create_dir_all(root)?;
    for index in 0..count {
        let bucket = root.join(format!("group-{:03}", index % 128));
        fs::create_dir_all(&bucket)?;
        let mut file = fs::File::create(bucket.join(format!("note-{index:05}.md")))?;
        writeln!(file, "# Benchmark note {index}")?;
        writeln!(file)?;
        writeln!(
            file,
            "Rust GPUI Markdown vault search fixture number {index}."
        )?;
        writeln!(
            file,
            "Русский текст для поиска. 日本語の入力確認。 Emoji 👩‍💻✨."
        )?;
        writeln!(file)?;
        writeln!(file, "- item one")?;
        writeln!(file, "- item two with **bold** and `inline code`")?;
        writeln!(
            file,
            "- [[note-{:05}|linked note]]",
            (index + 1) % count.max(1)
        )?;
        if index % 13 == 0 {
            writeln!(
                file,
                "\n```rust\nfn fixture_{index}() -> usize {{ {index} }}\n```"
            )?;
        }
    }
    Ok(())
}
