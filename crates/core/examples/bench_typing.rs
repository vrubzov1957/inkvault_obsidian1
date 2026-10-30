//! What one keystroke costs in a large note, stage by stage.
//!
//! The reader's report is "typing in a big file loads the CPU and the response degrades", and the
//! previous iteration could not answer it with a number: the render telemetry measures *frames*, and
//! the whole per-keystroke pipeline outside a frame — the source snapshot, the projection, the
//! outline, the word counts, the prose exclusions — was invisible. This example is that measurement.
//!
//! It is deliberately headless and deterministic: no window, no font, no GPU. It drives the same
//! functions the window drives on the keystroke path and reports each stage separately, so a change
//! can be attributed to a stage rather than to "the editor".
//!
//! ```text
//! cargo run -p inkvault-core --release --locked --example bench_typing -- <file-or-dir> [--keys N]
//! ```
//!
//! The default corpus is one note: a directory is answered by its largest Markdown file, because the
//! question is about big notes.

use inkvault_core::{
    SourceOffset,
    display_map::build_display_map_with_source_mode,
    document::EditorAdapter,
    markdown::{non_prose_ranges, outline_headings},
};
use std::{env, fs, path::PathBuf, time::Instant};

/// One stage's samples, in microseconds.
#[derive(Default)]
struct Samples {
    values: Vec<u128>,
}

impl Samples {
    fn push(&mut self, micros: u128) {
        self.values.push(micros);
    }

    fn report(&mut self, label: &str) -> u128 {
        if self.values.is_empty() {
            println!("  {label:<22} (no samples)");
            return 0;
        }
        self.values.sort_unstable();
        let count = self.values.len();
        let total: u128 = self.values.iter().sum();
        let mean = total / count as u128;
        let median = self.values[count / 2];
        let p95 = self.values[(count * 95 / 100).min(count - 1)];
        let max = *self.values.last().unwrap_or(&0);
        println!(
            "  {label:<22} mean={mean:>7}us  median={median:>7}us  p95={p95:>7}us  max={max:>8}us"
        );
        mean
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("fixtures/markdown/basic/live-preview.md"));
    let mut keys = 60usize;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--keys" => {
                if let Some(value) = args.next() {
                    keys = value.parse().unwrap_or(keys);
                }
            }
            other => return Err(format!("unknown argument {other:?}").into()),
        }
    }

    let source = read_corpus(&path)?;
    let line_count = source.bytes().filter(|byte| *byte == b'\n').count() + 1;
    println!(
        "corpus: {} bytes, {line_count} lines, {} blocks",
        source.len(),
        build_display_map_with_source_mode(
            &source,
            inkvault_core::Revision(0),
            usize::MAX,
            None,
            false
        )
        .blocks
        .len()
    );
    println!("keystrokes: {keys}");

    let mut editor = EditorAdapter::new(&source);
    // A caret in the middle of the note, where the reader types: the first and last lines are the
    // two places a stage could accidentally be free.
    let mut caret = source.len() / 2;
    while caret > 0 && !source.is_char_boundary(caret) {
        caret -= 1;
    }
    editor.set_cursor(SourceOffset(caret), false)?;

    let mut edit = Samples::default();
    let mut source_copy = Samples::default();
    let mut line_lookup = Samples::default();
    let mut projection = Samples::default();
    let mut outline = Samples::default();
    let mut plain_projection = Samples::default();
    let mut stats = Samples::default();
    let mut non_prose = Samples::default();

    for _ in 0..keys {
        let started = Instant::now();
        editor.insert("x")?;
        edit.push(started.elapsed().as_micros());

        // What the window does per keystroke: a full copy of the note to read one byte range.
        let started = Instant::now();
        let copy = editor.source();
        source_copy.push(started.elapsed().as_micros());
        std::hint::black_box(&copy);
        drop(copy);

        // The line the caret is on, which is all three reveal paths actually need.
        let started = Instant::now();
        let line = editor.source_line_for_offset(editor.cursor_offset().0);
        line_lookup.push(started.elapsed().as_micros());
        std::hint::black_box(line);

        let started = Instant::now();
        let map = build_display_map_with_source_mode(
            &editor.source(),
            editor.revision(),
            line,
            Some(editor.cursor_offset()),
            false,
        );
        projection.push(started.elapsed().as_micros());
        std::hint::black_box(&map);
        drop(map);

        let started = Instant::now();
        let headings = outline_headings(&editor.source());
        outline.push(started.elapsed().as_micros());
        std::hint::black_box(headings);

        // The floor under the projection: one block per line with no Markdown parsing at all. The
        // difference between this and `projection` is what the inline parser costs.
        let started = Instant::now();
        let plain = inkvault_core::display_map::build_plain_display_map(
            &editor.source(),
            editor.revision(),
        );
        plain_projection.push(started.elapsed().as_micros());
        std::hint::black_box(&plain);
        drop(plain);

        let started = Instant::now();
        let text = editor.source();
        let words = text.split_whitespace().count();
        let characters = text.chars().count();
        stats.push(started.elapsed().as_micros());
        std::hint::black_box((words, characters));

        let started = Instant::now();
        let exclusions = non_prose_ranges(&editor.source());
        non_prose.push(started.elapsed().as_micros());
        std::hint::black_box(exclusions);
    }

    println!("\nper keystroke:");
    let mut total = 0u128;
    total += edit.report("edit (rope)");
    total += source_copy.report("source copy");
    total += line_lookup.report("line lookup");
    total += projection.report("projection");
    total += outline.report("outline");
    total += plain_projection.report("plain projection");
    total += stats.report("word/char stats");
    total += non_prose.report("prose exclusions");
    println!(
        "  {:<22} {total:>7}us  ({:.2}ms of a 16.7ms frame)",
        "TOTAL",
        total as f64 / 1000.0
    );
    println!(
        "\nnote: `source copy` is what a stage pays to ask the rope for the whole note; it is listed\n\
         once here although the window pays it once per stage that reads a line."
    );
    Ok(())
}

fn read_corpus(path: &std::path::Path) -> Result<String, Box<dyn std::error::Error>> {
    if path.is_file() {
        return Ok(fs::read_to_string(path)?);
    }
    let mut best: Option<(u64, PathBuf)> = None;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
            {
                let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
                if best.as_ref().is_none_or(|(best_size, _)| size > *best_size) {
                    best = Some((size, path));
                }
            }
        }
    }
    let (_, path) = best.ok_or("the corpus directory holds no Markdown file")?;
    Ok(fs::read_to_string(path)?)
}
