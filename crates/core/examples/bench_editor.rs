use inkvault_core::{SourceOffset, display_map::build_display_map, document::EditorAdapter};
use std::{env, fs, path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("fixtures/markdown/basic/live-preview.md"));
    let source = if path.is_dir() {
        let candidate =
            find_markdown(&path).ok_or("benchmark directory contains no Markdown file")?;
        fs::read_to_string(candidate)?
    } else {
        fs::read_to_string(path)?
    };

    let mut editor = EditorAdapter::new(&source);
    let start = Instant::now();
    let mut projection_micros = 0_u128;
    for index in 0..1_000usize {
        // The sample note is Cyrillic, so a byte offset derived from an index can land inside a
        // character, and `set_cursor` refuses that rather than corrupting the buffer. Step back to
        // the nearest character boundary instead of measuring nothing at all.
        let mut offset = editor.len().min(index % editor.len().max(1));
        while offset > 0 && !editor.source().is_char_boundary(offset) {
            offset -= 1;
        }
        editor.set_cursor(SourceOffset(offset), false)?;
        let insert_start = Instant::now();
        editor.insert("x")?;
        let _insert_elapsed = insert_start.elapsed();
        let projection_start = Instant::now();
        let reveal_line = editor.source()[..editor.cursor_offset().0]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        let map = build_display_map(&editor.source(), editor.revision(), reveal_line);
        projection_micros += projection_start.elapsed().as_micros();
        std::hint::black_box(map);
        editor.undo();
    }
    let elapsed = start.elapsed();
    println!(
        "iterations=1000 elapsed_ms={} projection_total_us={projection_micros}",
        elapsed.as_millis()
    );
    Ok(())
}

fn find_markdown(root: &std::path::Path) -> Option<PathBuf> {
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).ok()?.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
            {
                return Some(path);
            }
        }
    }
    None
}
