use super::{
    CodeBlockPart, DisplayMap, EmbeddedImageContentKey, MarkdownTableAlignment, MarkdownTableCell,
    MarkdownTableColumn, MarkdownTableColumns, MarkdownTableMetricPart, MarkdownTableRow,
    MarkdownTableRowKind, TextStyleId, VisualBlock, VisualFormula, VisualRun, display_width_proxy,
    image_content_key, longest_unbreakable_token,
};
use crate::{
    Revision, SourceOffset,
    markdown::{
        FrontmatterPart, LineStyle, classify_line, frontmatter, is_thematic_break,
        projection::markdown_list_prefix,
    },
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
struct FenceMarker {
    byte: u8,
    width: usize,
}

#[derive(Clone, Debug)]
struct SourceLine<'a> {
    raw: &'a str,
    start: usize,
    end: usize,
    code_block: Option<(usize, CodeBlockPart)>,
    code_line_number: Option<usize>,
    code_language: Option<String>,
    /// Which part of a leading frontmatter block this line is, if any (iteration 97, item 1).
    frontmatter: Option<FrontmatterPart>,
}

#[derive(Clone, Debug)]
struct TableLineInfo {
    group: usize,
    kind: MarkdownTableRowKind,
    alignments: Vec<MarkdownTableAlignment>,
}

/// One rendered table row, resolved as the pair the block needs: the row's cell metadata and the
/// row's own runs.
///
/// The two are produced together because they define each other. A cell's visible range is where
/// its own projection landed among the runs, and the runs *are* those projections -- so building
/// the cells without the runs is exactly what let the drawn row and the row's visible text
/// disagree, which is the defect this replaced.
struct TableRowProjection {
    row: MarkdownTableRow,
    runs: Vec<VisualRun>,
}

#[derive(Clone, Copy)]
struct VisualBlockContext {
    reveal_line: usize,
    reveal_cursor: Option<SourceOffset>,
    active_code_group: Option<usize>,
    show_source: bool,
}

#[must_use]
pub fn build_display_map(source: &str, revision: Revision, reveal_line: usize) -> DisplayMap {
    build_display_map_with_cursor(source, revision, reveal_line, None)
}

#[must_use]
pub fn build_display_map_with_cursor(
    source: &str,
    revision: Revision,
    reveal_line: usize,
    reveal_cursor: Option<SourceOffset>,
) -> DisplayMap {
    build_display_map_with_source_mode(source, revision, reveal_line, reveal_cursor, false)
}

/// Build the editing projection, optionally preserving all Markdown source markers.
///
/// `show_source` is a presentation policy only: source offsets and visual block identity stay
/// unchanged, so toggling it does not mutate the document or navigation state.
#[must_use]
pub fn build_display_map_with_source_mode(
    source: &str,
    revision: Revision,
    reveal_line: usize,
    reveal_cursor: Option<SourceOffset>,
    show_source: bool,
) -> DisplayMap {
    let trace = projection_trace_enabled();
    let t0 = std::time::Instant::now();
    let mut lines = source_lines(source);
    let t1 = t0.elapsed();
    classify_fenced_code(&mut lines);
    let t2 = t0.elapsed();
    let source_line_count = lines.len().max(1);
    let table_lines = classify_markdown_tables(&lines);
    let t3 = t0.elapsed();
    let active_code_group = lines
        .get(reveal_line)
        .and_then(|line| line.code_block.map(|(group, _)| group));
    let mut blocks = Vec::with_capacity(lines.len().max(1));
    // Emphasis pairs that span lines are resolved once for the whole document, then handed to the
    // line projection that owns each half (iteration 112, item 6). Editing only: Reading mode folds
    // paragraphs itself and keeps its own inline pass.
    let carried = classify_carried_emphasis(&lines, &table_lines);
    let context = VisualBlockContext {
        reveal_line,
        reveal_cursor,
        active_code_group,
        show_source,
    };
    for (line_index, line) in lines.iter().enumerate() {
        blocks.push(build_visual_block(
            line_index,
            line,
            table_lines.get(line_index).and_then(Option::as_ref),
            context,
            carried.get(line_index).copied().flatten(),
        ));
    }
    let t4 = t0.elapsed();

    if source.is_empty() {
        blocks.push(VisualBlock {
            source: SourceOffset(0)..SourceOffset(0),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: Vec::new(),
        });
    }
    attach_table_column_metrics(&mut blocks);
    if trace {
        eprintln!(
            "projection: lines={}us fences={}us tables={}us blocks={}us metrics={}us total={}us",
            t1.as_micros(),
            (t2 - t1).as_micros(),
            (t3 - t2).as_micros(),
            (t4 - t3).as_micros(),
            t0.elapsed().as_micros() - t4.as_micros(),
            t0.elapsed().as_micros(),
        );
    }
    DisplayMap {
        revision,
        reveal_line,
        source_line_count,
        blocks,
    }
}

/// Whether the projection prints its phase breakdown.
///
/// `INKVAULT_PROJECTION_TRACE=1` turns it on. The answer is read once and cached: this function is
/// called on every projection, which is every keystroke, and an environment lookup per keystroke is
/// a cost paid for a diagnostic that is off in every normal run.
fn projection_trace_enabled() -> bool {
    static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *TRACE.get_or_init(|| std::env::var_os("INKVAULT_PROJECTION_TRACE").is_some())
}

/// Build an exact source projection for plain-text and programming-language documents.
///
/// Managed external files keep an opaque `.md` mirror for vault identity, but their original
/// language is metadata. This projection deliberately performs no Markdown transformations: one
/// physical source line stays one visual block and every byte remains directly editable. Syntax
/// coloring, when applicable, is a renderer concern keyed by the stored document language.
#[must_use]
pub fn build_plain_display_map(source: &str, revision: Revision) -> DisplayMap {
    let lines = source_lines(source);
    let source_line_count = lines.len().max(1);
    let mut blocks = Vec::with_capacity(source_line_count);
    for (line_index, line) in lines.iter().enumerate() {
        blocks.push(VisualBlock {
            source: SourceOffset(line.start)..SourceOffset(line.end),
            line_index,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: if line.raw.is_empty() {
                Vec::new()
            } else {
                vec![VisualRun::Text {
                    source: SourceOffset(line.start)..SourceOffset(line.end),
                    text: line.raw.to_owned(),
                    style: TextStyleId::Body,
                }]
            },
        });
    }
    if source.is_empty() {
        blocks.push(VisualBlock {
            source: SourceOffset(0)..SourceOffset(0),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: Vec::new(),
        });
    }
    DisplayMap {
        revision,
        reveal_line: usize::MAX,
        source_line_count,
        blocks,
    }
}

/// Build the read-only Markdown projection used by Reading mode.
///
/// Editing/Live Preview deliberately remains source-line-addressable, while Reading mode follows
/// CommonMark paragraph semantics: an ordinary line ending inside a paragraph is a soft break and
/// is rendered as a single space; two trailing spaces or an unescaped trailing backslash are a
/// hard break. Blank lines and true block starts stay as visual boundaries. Quote paragraphs may
/// continue across repeated `>` markers or a CommonMark lazy continuation line. This keeps the
/// editor's mutation model untouched while making the read-only presentation behave like rendered
/// Markdown.
#[must_use]
pub fn build_reading_display_map(source: &str, revision: Revision) -> DisplayMap {
    let mut lines = source_lines(source);
    classify_fenced_code(&mut lines);
    let table_lines = classify_markdown_tables(&lines);
    let source_line_count = lines.len().max(1);

    if source.is_empty() {
        return DisplayMap {
            revision,
            reveal_line: usize::MAX,
            source_line_count,
            blocks: vec![VisualBlock {
                source: SourceOffset(0)..SourceOffset(0),
                line_index: 0,
                raw_reveal: false,
                code_block: None,
                code_line_number: None,
                code_language: None,
                list_content_start: None,
                task_marker: None,
                table_row: None,
                formula: None,
                block_style: TextStyleId::Body,
                runs: Vec::new(),
            }],
        };
    }

    let mut blocks = Vec::with_capacity(lines.len());
    let mut line_index = 0usize;
    let mut strip_leading_from_hard_break = false;

    while line_index < lines.len() {
        let line = &lines[line_index];

        // Tables are semantic blocks too: Reading mode keeps one projected row per source row
        // instead of collapsing their newlines as paragraph soft breaks.
        if let Some(table_info) = table_lines.get(line_index).and_then(Option::as_ref) {
            blocks.push(build_visual_block(
                line_index,
                line,
                Some(table_info),
                VisualBlockContext {
                    reveal_line: usize::MAX,
                    reveal_cursor: None,
                    active_code_group: None,
                    show_source: false,
                },
                None,
            ));
            line_index += 1;
            strip_leading_from_hard_break = false;
            continue;
        }

        // The frontmatter is its own block, one row per line, and Reading mode must not fold it into
        // the paragraph below it: `name: x` and the body's first line are not one sentence.
        if line.frontmatter.is_some() {
            blocks.push(build_visual_block(
                line_index,
                line,
                None,
                VisualBlockContext {
                    reveal_line: usize::MAX,
                    reveal_cursor: None,
                    active_code_group: None,
                    show_source: false,
                },
                None,
            ));
            line_index += 1;
            strip_leading_from_hard_break = false;
            continue;
        }

        // Fenced code keeps exact physical rows. Soft/hard Markdown break rules do not apply
        // inside code blocks, and preserving per-row blocks keeps syntax highlighting/code chrome
        // identical between editing and Reading mode.
        if line.code_block.is_some() {
            blocks.push(build_visual_block(
                line_index,
                line,
                None,
                VisualBlockContext {
                    reveal_line: usize::MAX,
                    reveal_cursor: None,
                    active_code_group: None,
                    show_source: false,
                },
                None,
            ));
            line_index += 1;
            strip_leading_from_hard_break = false;
            continue;
        }

        let first_prefix = markdown_list_prefix(line.raw);
        let list_content_start = first_prefix
            .as_ref()
            .map(|prefix| SourceOffset(line.start + prefix.content_start));
        let task_marker = first_prefix.as_ref().and_then(|prefix| {
            prefix.task_marker.as_ref().map(|range| {
                SourceOffset(line.start + range.start)..SourceOffset(line.start + range.end)
            })
        });
        let block_style = line_text_style(line.raw);
        let block_start = line.start;
        let first_line_index = line_index;
        let mut block_end = line.end;
        let first_break = lines
            .get(line_index + 1)
            .map(|next| reading_line_break(line, next))
            .unwrap_or(ReadingLineBreak::None);
        let mut runs = reading_line_runs(line, strip_leading_from_hard_break, first_break);
        strip_leading_from_hard_break = false;

        loop {
            let current = &lines[line_index];
            let Some(next) = lines.get(line_index + 1) else {
                break;
            };
            match reading_line_break(current, next) {
                ReadingLineBreak::None => break,
                ReadingLineBreak::Hard => {
                    // A hard break consumes its Markdown marker, but remains a physical visual
                    // row. The following source line becomes its own row with indentation
                    // stripped as required by CommonMark's hard-break rule.
                    strip_leading_from_hard_break = true;
                    break;
                }
                ReadingLineBreak::Soft => {}
            }

            // Soft break: collapse the source newline plus surrounding horizontal whitespace to
            // one display space, then append the next line's projected inline content. The source
            // range remains explicit so find/highlight/source mapping still has an addressable
            // boundary even though Reading mode itself is read-only.
            let separator_start = current.end;
            let separator_end = next.start;
            if separator_end > separator_start {
                runs.push(VisualRun::Replacement {
                    source: SourceOffset(separator_start)..SourceOffset(separator_end),
                    label: " ".to_owned(),
                });
            }
            let next_break = lines
                .get(line_index + 2)
                .map(|after| reading_line_break(next, after))
                .unwrap_or(ReadingLineBreak::None);
            runs.extend(reading_line_runs(next, true, next_break));
            block_end = next.end;
            line_index += 1;
        }

        blocks.push(VisualBlock {
            source: SourceOffset(block_start)..SourceOffset(block_end),
            line_index: first_line_index,
            raw_reveal: false,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start,
            task_marker,
            table_row: None,
            // A paragraph whose whole source is one formula is the same picture Reading mode draws
            // in the editor. A multi-line paragraph cannot pass `lone_formula` (its body starts or
            // ends with whitespace), so a paragraph that merely *contains* a formula stays prose.
            formula: lone_formula(&source[block_start..block_end]),
            block_style,
            runs,
        });
        line_index += 1;
    }

    attach_table_column_metrics(&mut blocks);
    DisplayMap {
        revision,
        reveal_line: usize::MAX,
        source_line_count,
        blocks,
    }
}

fn build_visual_block(
    line_index: usize,
    line: &SourceLine<'_>,
    table_info: Option<&TableLineInfo>,
    context: VisualBlockContext,
    carry: Option<CarriedEmphasis>,
) -> VisualBlock {
    let VisualBlockContext {
        reveal_line,
        reveal_cursor,
        active_code_group,
        show_source,
    } = context;
    // A table row is never revealed by the caret or the pointer (iteration 102, item 4b). New
    // Obsidian keeps the rendered table while the reader works in a cell, and the source is one
    // explicit switch away (`show_markdown_source`). Revealing the whole table on a click made
    // every cell edit a source edit and moved the row under the pointer, which is the opposite of
    // what the reader asked for. The global source mode still wins for every line, table included.
    let raw_reveal = show_source || (table_info.is_none() && line_index == reveal_line);
    let code_block = line.code_block.map(|(_, part)| part);
    let code_language = line.code_language.clone();
    let is_frontmatter = line.frontmatter.is_some();
    // A frontmatter body is YAML, not Markdown: `- name: x` is a mapping entry rather than a list
    // item, so no list prefix is resolved and no hanging indent is offered.
    let list_prefix = (code_block.is_none() && !is_frontmatter)
        .then(|| markdown_list_prefix(line.raw))
        .flatten();
    let list_content_start = list_prefix
        .as_ref()
        .map(|prefix| SourceOffset(line.start + prefix.content_start));
    let task_marker = list_prefix.as_ref().and_then(|prefix| {
        prefix.task_marker.as_ref().map(|range| {
            SourceOffset(line.start + range.start)..SourceOffset(line.start + range.end)
        })
    });
    let block_style = if is_frontmatter {
        TextStyleId::Frontmatter
    } else if code_block.is_some() {
        TextStyleId::Code
    } else {
        line_text_style(line.raw)
    };
    // A rendered table row is projected from its cells rather than from its source, because the row
    // *draws* the cells and the pipes between them are chrome. The cells and the runs are therefore
    // resolved together, and the `match` below covers only the rows that are not a rendered table.
    let (table_row, runs) = if is_frontmatter {
        // One raw run, whatever the reveal state: the annotation is not Markdown, so `**x**` must not
        // lose its asterisks, `# note` must not become a heading, and `---` must not become a rule.
        // It is still ordinary text for the caret, the selection and the clipboard — the block is a
        // *classification*, not a rendering trick.
        let runs = if line.raw.is_empty() {
            Vec::new()
        } else {
            vec![VisualRun::Text {
                source: SourceOffset(line.start)..SourceOffset(line.end),
                text: line.raw.to_owned(),
                style: TextStyleId::Frontmatter,
            }]
        };
        (None, runs)
    } else if let Some(info) = table_info.filter(|_| !raw_reveal && code_block.is_none()) {
        // A row of a rendered table never reveals as source, but the cell the caret touches still
        // reveals its own inline markers (iteration 106, item 3). The caret is passed on only when it
        // is on this row; `project_table_row` then reveals exactly the one cell it is in, so
        // `**bold**` in a cell behaves like `**bold**` in a paragraph.
        let cell_caret = (line_index == reveal_line)
            .then_some(reveal_cursor)
            .flatten();
        let projection = project_table_row(line, info, cell_caret);
        (Some(projection.row), projection.runs)
    } else {
        // A revealed table line keeps its Markdown, but its structural characters are chrome: the
        // pipes and the delimiter row are drawn in the muted marker colour instead of reading as
        // prose (iteration 102, item 4d). A header/body row still gets its inline projection, so
        // `**bold**` in a cell is bold; only the pipes are re-coloured.
        let table_source = table_info.is_some() && raw_reveal && code_block.is_none();
        let runs = if table_source {
            project_table_source_line(line.raw, line.start, table_info.map(|info| info.kind))
        } else {
            match line.code_block {
                Some((group, CodeBlockPart::OpeningFence | CodeBlockPart::ClosingFence)) => {
                    if show_source || active_code_group == Some(group) {
                        vec![VisualRun::Text {
                            source: SourceOffset(line.start)..SourceOffset(line.end),
                            text: line.raw.to_owned(),
                            style: TextStyleId::Code,
                        }]
                    } else {
                        vec![VisualRun::Hidden {
                            source: SourceOffset(line.start)..SourceOffset(line.end),
                        }]
                    }
                }
                Some((_, CodeBlockPart::Body)) => vec![VisualRun::Text {
                    source: SourceOffset(line.start)..SourceOffset(line.end),
                    text: line.raw.to_owned(),
                    style: TextStyleId::Code,
                }],
                None if raw_reveal => {
                    if show_source {
                        project_line_as_source(line.raw, line.start)
                    } else {
                        project_line_carried(
                            line.raw,
                            line.start,
                            RevealMode::active(reveal_cursor),
                            carry,
                        )
                    }
                }
                None => project_line_carried(line.raw, line.start, RevealMode::inactive(), carry),
            }
        };
        (None, runs)
    };
    // A formula is only a picture while its source is collapsed. With the caret on the line (or
    // the global source mode on) the row is ordinary revealed Markdown, so the reader can edit the
    // LaTeX with its `$` delimiters in front of them.
    let formula = if raw_reveal || table_row.is_some() || code_block.is_some() || is_frontmatter {
        None
    } else {
        lone_formula(line.raw)
    };
    VisualBlock {
        source: SourceOffset(line.start)..SourceOffset(line.end),
        line_index,
        raw_reveal,
        code_block,
        code_line_number: line.code_line_number,
        code_language,
        list_content_start,
        task_marker,
        table_row,
        formula,
        block_style,
        runs,
    }
}

fn classify_markdown_tables(lines: &[SourceLine<'_>]) -> Vec<Option<TableLineInfo>> {
    let mut output = vec![None; lines.len()];
    let mut line_index = 0usize;
    let mut group = 0usize;

    while line_index + 1 < lines.len() {
        let header = &lines[line_index];
        let separator = &lines[line_index + 1];
        // A `| a | b |` pair inside frontmatter is YAML, and the row below it is not a separator.
        if header.code_block.is_some()
            || separator.code_block.is_some()
            || header.frontmatter.is_some()
            || separator.frontmatter.is_some()
        {
            line_index += 1;
            continue;
        }
        let Some(header_cells) = split_table_cells(header.raw) else {
            line_index += 1;
            continue;
        };
        let Some(separator_cells) = split_table_cells(separator.raw) else {
            line_index += 1;
            continue;
        };
        if header_cells.len() != separator_cells.len() || header_cells.is_empty() {
            line_index += 1;
            continue;
        }
        let alignments = separator_cells
            .iter()
            .map(|range| table_separator_alignment(&separator.raw[range.clone()]))
            .collect::<Option<Vec<_>>>();
        let Some(alignments) = alignments else {
            line_index += 1;
            continue;
        };

        output[line_index] = Some(TableLineInfo {
            group,
            kind: MarkdownTableRowKind::Header,
            alignments: alignments.clone(),
        });
        output[line_index + 1] = Some(TableLineInfo {
            group,
            kind: MarkdownTableRowKind::Separator,
            alignments: alignments.clone(),
        });

        let mut next = line_index + 2;
        while next < lines.len()
            && lines[next].code_block.is_none()
            && lines[next].frontmatter.is_none()
            && !lines[next].raw.trim().is_empty()
            && split_table_cells(lines[next].raw).is_some()
        {
            output[next] = Some(TableLineInfo {
                group,
                kind: MarkdownTableRowKind::Body,
                alignments: alignments.clone(),
            });
            next += 1;
        }
        group += 1;
        line_index = next;
    }

    output
}

/// Split a pipe-table row while ignoring escaped pipes and pipes inside inline code spans. The
/// returned byte ranges are trimmed cell contents and exclude optional outer pipes.
fn split_table_cells(line: &str) -> Option<Vec<std::ops::Range<usize>>> {
    // No pipe at all is no table, and `memchr` answers that in one pass over the line instead of
    // the byte-at-a-time scan below. It matters because this runs for the header *and* the
    // separator of every adjacent line pair on every projection: on a two-megabyte line — a pasted
    // base64 image — the loop cost 2 ms per call, which is most of a frame for a question whose
    // answer is "no" (measured, iteration 109).
    if !line.as_bytes().contains(&b'|') {
        return None;
    }
    let mut segments = Vec::new();
    let mut start = 0usize;
    let mut escaped = false;
    let mut code_ticks = 0usize;
    let bytes = line.as_bytes();
    let mut index = 0usize;
    let mut saw_pipe = false;

    while index < bytes.len() {
        match bytes[index] {
            b'\\' if !escaped => {
                escaped = true;
                index += 1;
                continue;
            }
            b'`' if !escaped => {
                let width = bytes[index..]
                    .iter()
                    .take_while(|byte| **byte == b'`')
                    .count();
                if code_ticks == 0 {
                    code_ticks = width;
                } else if code_ticks == width {
                    code_ticks = 0;
                }
                index += width;
                escaped = false;
                continue;
            }
            b'|' if !escaped && code_ticks == 0 => {
                segments.push(start..index);
                start = index + 1;
                saw_pipe = true;
            }
            _ => {}
        }
        escaped = false;
        index += 1;
    }
    if !saw_pipe {
        return None;
    }
    segments.push(start..line.len());

    if segments
        .first()
        .is_some_and(|range| line[range.clone()].trim().is_empty())
    {
        segments.remove(0);
    }
    if segments
        .last()
        .is_some_and(|range| line[range.clone()].trim().is_empty())
    {
        segments.pop();
    }
    if segments.is_empty() {
        return None;
    }

    Some(
        segments
            .into_iter()
            .map(|range| trim_table_cell_range(line, range))
            .collect(),
    )
}

fn trim_table_cell_range(line: &str, mut range: std::ops::Range<usize>) -> std::ops::Range<usize> {
    while range.start < range.end
        && line[range.start..range.end]
            .chars()
            .next()
            .is_some_and(char::is_whitespace)
    {
        range.start += line[range.start..range.end]
            .chars()
            .next()
            .map_or(1, char::len_utf8);
    }
    while range.start < range.end
        && line[range.start..range.end]
            .chars()
            .next_back()
            .is_some_and(char::is_whitespace)
    {
        range.end -= line[range.start..range.end]
            .chars()
            .next_back()
            .map_or(1, char::len_utf8);
    }
    range
}

fn table_separator_alignment(cell: &str) -> Option<MarkdownTableAlignment> {
    let cell = cell.trim();
    let left = cell.starts_with(':');
    let right = cell.ends_with(':');
    // GFM's delimiter cell is `:?-+:?` — **one or more** hyphens, not the three a hand-written
    // table usually has. Requiring three made `|:-|--:|` a paragraph instead of a table, which is
    // the field report: only `---` appeared to work (iteration 102, item 4a).
    let core = cell.trim_matches(':');
    if core.is_empty() || !core.bytes().all(|byte| byte == b'-') {
        return None;
    }
    Some(match (left, right) {
        (true, true) => MarkdownTableAlignment::Center,
        (true, false) => MarkdownTableAlignment::Left,
        (false, true) => MarkdownTableAlignment::Right,
        (false, false) => MarkdownTableAlignment::Default,
    })
}

/// Project one rendered table row into the row's cells and the row's own runs.
///
/// A rendered row draws its cells, not its source: the pipes and the padding around them are chrome
/// the reader never sees. The row's runs therefore carry each cell's own inline projection and hide
/// the chrome between them, so the row's visible text is exactly the cells' texts concatenated.
/// That is the one property the renderer needs -- it draws each cell by slicing the prepared row --
/// and the one the pointer needs to map a position inside a cell back to a source byte.
///
/// Each cell records where its text landed ([`MarkdownTableCell::visible`]). The offsets cannot be
/// recovered from the cell texts alone, because a cell holding `**bold**` draws four bytes fewer
/// than it holds.
///
/// `caret` is the caret's source offset when it is on this row (iteration 106, item 3), and only the
/// cell that owns it reveals its inline markers. The cell is chosen by the same rule the table's keys
/// use: the last cell that starts at or before the caret, because an insertion at the end of a cell
/// leaves the caret in the chrome between two cells rather than inside either of them.
fn project_table_row(
    line: &SourceLine<'_>,
    info: &TableLineInfo,
    caret: Option<SourceOffset>,
) -> TableRowProjection {
    let ranges = split_table_cells(line.raw).unwrap_or_default();
    let reveal_cell = caret
        .filter(|caret| caret.0 >= line.start && caret.0 <= line.end)
        .map(|caret| {
            ranges
                .iter()
                .rposition(|range| line.start + range.start <= caret.0)
                .unwrap_or(0)
        });
    let mut runs: Vec<VisualRun> = Vec::new();
    let mut cells = Vec::with_capacity(info.alignments.len());
    let mut cursor = 0usize;
    let mut visible = 0usize;
    for (index, alignment) in info.alignments.iter().enumerate() {
        let relative = ranges
            .get(index)
            .cloned()
            .unwrap_or(line.raw.len()..line.raw.len());
        // Everything between the previous cell and this one is chrome: the closing pipe of the
        // previous cell, the padding on either side of it and this cell's opening pipe. Hidden
        // rather than dropped, so the bytes stay addressable for the mapping in the other
        // direction -- a selection that spans two cells covers the pipe in source space even
        // though there is nothing to paint for it.
        if relative.start > cursor {
            runs.push(VisualRun::Hidden {
                source: SourceOffset(line.start + cursor)
                    ..SourceOffset(line.start + relative.start),
            });
        }
        let text = line.raw.get(relative.clone()).unwrap_or("");
        let cell_runs = project_table_cell(
            text,
            line.start + relative.start,
            if reveal_cell == Some(index) {
                RevealMode::active(caret)
            } else {
                RevealMode::inactive()
            },
        );
        let cell_text = visible_run_text(&cell_runs);
        let end = visible + cell_text.len();
        runs.extend(cell_runs);
        cells.push(MarkdownTableCell {
            source: SourceOffset(line.start + relative.start)
                ..SourceOffset(line.start + relative.end),
            text: cell_text,
            visible: visible..end,
            alignment: *alignment,
        });
        visible = end;
        cursor = relative.end;
    }
    if cursor < line.raw.len() {
        runs.push(VisualRun::Hidden {
            source: SourceOffset(line.start + cursor)..SourceOffset(line.start + line.raw.len()),
        });
    }
    TableRowProjection {
        row: MarkdownTableRow {
            kind: info.kind,
            group: info.group,
            cells,
            // Filled in by `attach_table_column_metrics` once every row of every table exists.
            columns: Arc::new(MarkdownTableColumns::default()),
        },
        runs,
    }
}

/// Project one table cell, hiding the `\|` escape as the pipe it stands for.
///
/// The row splitter reads `\|` as a literal pipe inside a cell instead of as a delimiter, and a
/// rendered table draws the pipe and not the backslash -- so the backslash is Markdown syntax and
/// has to be hidden like any other delimiter. Inline projection knows nothing about tables and
/// would keep both bytes as text, which would make the drawn cell one byte wider than the cell's
/// own text and would let a selection cover a backslash nobody can see. A replacement run says
/// exactly that: two source bytes, one visible pipe.
fn project_table_cell(text: &str, start: usize, reveal: RevealMode) -> Vec<VisualRun> {
    let mut runs = Vec::new();
    for run in project_inline(text, start, TextStyleId::Body, reveal) {
        let VisualRun::Text {
            source,
            text,
            style,
        } = run
        else {
            runs.push(run);
            continue;
        };
        // Only a run whose text is its source verbatim can be split by byte: a run that already
        // collapsed something has no per-byte rendering to split. Inline projection never produces
        // such a run, so this is a guard against a future projector rather than a case in the data.
        if source.end.0.saturating_sub(source.start.0) != text.len() {
            runs.push(VisualRun::Text {
                source,
                text,
                style,
            });
            continue;
        }
        let mut cursor = 0usize;
        while let Some((at, len, label)) = table_cell_marker(&text, cursor) {
            if at > cursor {
                runs.push(VisualRun::Text {
                    source: SourceOffset(source.start.0 + cursor)
                        ..SourceOffset(source.start.0 + at),
                    text: text[cursor..at].to_owned(),
                    style,
                });
            }
            runs.push(VisualRun::Replacement {
                source: SourceOffset(source.start.0 + at)..SourceOffset(source.start.0 + at + len),
                label: label.to_owned(),
            });
            cursor = at + len;
        }
        if cursor < text.len() {
            runs.push(VisualRun::Text {
                source: SourceOffset(source.start.0 + cursor)..SourceOffset(source.end.0),
                text: text[cursor..].to_owned(),
                style,
            });
        }
    }
    collapse_escaped_pipes(runs)
}

/// An escaped pipe stays one construct whether or not the cell is revealed.
///
/// `RevealMode::active` shows the backslash of `\|` as an ordinary character, which is right for
/// prose — the reader is looking at the source of what they typed. Inside a table cell it is not:
/// the backslash is the only thing standing between a cell and a delimiter, and iteration 105's
/// atomic delete recognises the pair as one construct by the hidden-backslash-then-pipe shape. A
/// revealed backslash would let one `Backspace` split the pair, and the bare pipe would end the row.
/// The projection therefore keeps the pair collapsed in every state, exactly as the `<br>` tag stays
/// a replacement run (see [`table_cell_marker`]).
fn collapse_escaped_pipes(runs: Vec<VisualRun>) -> Vec<VisualRun> {
    let mut output = Vec::with_capacity(runs.len());
    let mut pending = runs.into_iter().peekable();
    while let Some(run) = pending.next() {
        let escaped = match &run {
            VisualRun::Text { text, .. } => text.as_str() == "\\"
                && pending.peek().is_some_and(
                    |next| matches!(next, VisualRun::Text { text, .. } if text.starts_with('|')),
                ),
            _ => false,
        };
        if escaped {
            if let VisualRun::Text { source, .. } = run {
                output.push(VisualRun::Hidden { source });
            }
            continue;
        }
        output.push(run);
    }
    output
}

/// The next place inside a cell where the drawn text stops matching the source.
///
/// Two markers, one scan. `\|` is a cell showing a pipe instead of the escape that wrote it, and
/// `<br>` is a cell showing a **line break** instead of the tag (iteration 105, item 2b). Both are
/// [`VisualRun::Replacement`], so the source bytes stay addressable and only the drawn label
/// changes — which is what lets the reader put the caret between the two halves of a broken cell
/// and still see `<br>` the moment the table is revealed as source.
fn table_cell_marker(text: &str, from: usize) -> Option<(usize, usize, &'static str)> {
    let mut at = from;
    while at < text.len() {
        if text[at..].starts_with("\\|") {
            return Some((at, 2, "|"));
        }
        if let Some(len) = table_line_break_len(&text[at..]) {
            return Some((at, len, TABLE_CELL_LINE_BREAK_LABEL));
        }
        at += text[at..].chars().next().map_or(1, char::len_utf8);
    }
    None
}

/// The label a `<br>` inside a table cell is drawn as.
///
/// A newline, because the cell is drawn as a column of text elements and this is the byte the row's
/// visible text splits on. It is one byte standing for four, exactly like the escaped pipe above it.
pub const TABLE_CELL_LINE_BREAK_LABEL: &str = "\n";

/// The byte length of a `<br>` tag at the start of `text`, if one starts there.
///
/// The three spellings a writer actually types — `<br>`, `<br/>`, `<br />` — in either case. A
/// longer tail (`<break>`, `<br class="x">`) is not a break: it is a tag this projection does not
/// claim to understand, and drawing half of it would be worse than drawing all of it.
fn table_line_break_len(text: &str) -> Option<usize> {
    let rest = text.strip_prefix('<')?;
    let mut chars = rest.chars();
    if !chars.next()?.eq_ignore_ascii_case(&'b') || !chars.next()?.eq_ignore_ascii_case(&'r') {
        return None;
    }
    let mut tail = &rest[2..];
    let mut len = 3;
    if let Some(after) = tail.strip_prefix(' ') {
        tail = after;
        len += 1;
    }
    if let Some(after) = tail.strip_prefix('/') {
        tail = after;
        len += 1;
    }
    tail.starts_with('>').then_some(len + 1)
}

/// Project one table line while its source is visible.
///
/// The delimiter row (`| --- | :---: |`) is pure structure: every byte of it is the muted marker
/// style. A header or body row keeps its inline projection, so `**bold**` inside a cell is still
/// bold, and only the `|` bytes are re-coloured — a table read as source should look like Markdown
/// whose table chrome is quiet, not like a paragraph of pipes (iteration 102, item 4d).
fn project_table_source_line(
    text: &str,
    start: usize,
    kind: Option<MarkdownTableRowKind>,
) -> Vec<VisualRun> {
    if kind == Some(MarkdownTableRowKind::Separator) {
        return vec![VisualRun::Text {
            source: SourceOffset(start)..SourceOffset(start + text.len()),
            text: text.to_owned(),
            style: TextStyleId::Dim,
        }];
    }
    let mut out = Vec::new();
    for run in project_line_revealed(text, start, None) {
        let VisualRun::Text {
            source,
            text,
            style,
        } = run
        else {
            out.push(run);
            continue;
        };
        // Only a run whose text is its source verbatim can be split by byte. A run that already
        // collapsed a marker has no per-byte rendering to split; it keeps its style.
        if source.end.0.saturating_sub(source.start.0) != text.len()
            || !(text.contains('|') || text.contains('<'))
        {
            out.push(VisualRun::Text {
                source,
                text,
                style,
            });
            continue;
        }
        let mut cursor = 0usize;
        while let Some((at, len, is_break)) = table_source_marker(&text, cursor) {
            if at > cursor {
                out.push(VisualRun::Text {
                    source: SourceOffset(source.start.0 + cursor)
                        ..SourceOffset(source.start.0 + at),
                    text: text[cursor..at].to_owned(),
                    style,
                });
            }
            out.push(VisualRun::Text {
                source: SourceOffset(source.start.0 + at)..SourceOffset(source.start.0 + at + len),
                text: text[at..at + len].to_owned(),
                // A `<br>` is drawn in the code colour rather than the muted one: it is a construct
                // the reader put there to mean "line break", not table chrome, and the source view
                // is the only place it is visible at all (iteration 105, item 2d). The pipes stay
                // muted — they *are* chrome.
                style: if is_break {
                    TextStyleId::Code
                } else {
                    TextStyleId::Dim
                },
            });
            cursor = at + len;
        }
        if cursor < text.len() {
            out.push(VisualRun::Text {
                source: SourceOffset(source.start.0 + cursor)..source.end,
                text: text[cursor..].to_owned(),
                style,
            });
        }
    }
    out
}

/// The next byte of a revealed table line whose style differs from the text around it.
///
/// Two markers, one scan: a `|` (the table's chrome) and a `<br>` tag (a construct that means a line
/// break inside a cell). `(at, len, is_break)`.
fn table_source_marker(text: &str, from: usize) -> Option<(usize, usize, bool)> {
    let mut at = from;
    while at < text.len() {
        if text[at..].starts_with('|') {
            return Some((at, 1, false));
        }
        if let Some(len) = table_line_break_len(&text[at..]) {
            return Some((at, len, true));
        }
        at += text[at..].chars().next().map_or(1, char::len_utf8);
    }
    None
}

/// Resolve table-level column metrics and share them across the rows of each table.
///
/// A row cannot know its siblings' widths, and the renderer must not derive them from whichever
/// rows happen to be materialized, so this runs once per projection after all blocks exist. Rows of
/// one table then hold clones of a single `Arc`, which also means the renderer can cache its
/// measurements on that allocation instead of on the row.
///
/// The separator row is skipped: it is rendered as table chrome, so its `---` cells are syntax and
/// would otherwise dominate every column's max-content width.
fn attach_table_column_metrics(blocks: &mut [VisualBlock]) {
    let group_count = blocks
        .iter()
        .filter_map(|block| block.table_row.as_ref())
        .map(|row| row.group.saturating_add(1))
        .max()
        .unwrap_or(0);
    if group_count == 0 {
        return;
    }

    let mut per_group: Vec<Vec<Option<TableColumnMetrics>>> = vec![Vec::new(); group_count];
    for block in blocks.iter() {
        let Some(row) = block.table_row.as_ref() else {
            continue;
        };
        if row.kind == MarkdownTableRowKind::Separator {
            continue;
        }
        let Some(columns) = per_group.get_mut(row.group) else {
            continue;
        };
        for (index, cell) in row.cells.iter().enumerate() {
            if index >= columns.len() {
                columns.resize_with(index + 1, || None);
            }
            let parts = table_cell_metric_parts(&block.runs, &cell.visible);
            if let Some(metrics) = columns[index].as_mut() {
                metrics.observe(&cell.text, parts);
            } else {
                columns[index] = Some(TableColumnMetrics::from_cell(&cell.text, parts));
            }
        }
    }

    let shared = per_group
        .into_iter()
        .map(|columns| {
            Arc::new(MarkdownTableColumns {
                columns: columns
                    .into_iter()
                    .map(|metrics| metrics.unwrap_or_default().into_column())
                    .collect(),
            })
        })
        .collect::<Vec<_>>();

    for block in blocks.iter_mut() {
        let Some(row) = block.table_row.as_mut() else {
            continue;
        };
        if let Some(columns) = shared.get(row.group) {
            row.columns = columns.clone();
        }
    }
}

/// Accumulator for one column while the projection walks the table's rows.
#[derive(Clone, Debug, Default)]
struct TableColumnMetrics {
    longest_token: String,
    longest_token_width: usize,
    longest_cell: String,
    longest_cell_width: usize,
    metric_cells: Vec<Vec<MarkdownTableMetricPart>>,
}

impl TableColumnMetrics {
    fn from_cell(text: &str, parts: Vec<MarkdownTableMetricPart>) -> Self {
        let mut metrics = Self::default();
        metrics.observe(text, parts);
        metrics
    }

    /// Fold one cell into the column's min-content and max-content candidates.
    ///
    /// Candidates are ranked by [`display_width_proxy`] rather than by `char` count, because the
    /// winner is later measured exactly: a full-width CJK cell of eight characters is wider than ten
    /// Latin ones, and picking the Latin cell would reserve a column that is too narrow.
    fn observe(&mut self, text: &str, parts: Vec<MarkdownTableMetricPart>) {
        self.metric_cells.push(parts);
        let token = longest_unbreakable_token(text);
        let token_width = display_width_proxy(token);
        if token_width > self.longest_token_width {
            self.longest_token.clear();
            self.longest_token.push_str(token);
            self.longest_token_width = token_width;
        }
        let cell_width = display_width_proxy(text);
        if cell_width > self.longest_cell_width {
            self.longest_cell.clear();
            self.longest_cell.push_str(text);
            self.longest_cell_width = cell_width;
        }
    }

    fn into_column(self) -> MarkdownTableColumn {
        MarkdownTableColumn {
            longest_token: self.longest_token,
            longest_cell: self.longest_cell,
            metric_cells: self.metric_cells,
        }
    }
}

/// Split one rendered table cell's visible bytes into metric parts.
///
/// The cell's visible range points into the row's visible text, which is exactly the runs'
/// rendered text concatenated. A Math run becomes [`MarkdownTableMetricPart::Math`] so the
/// renderer can swap its source for a rendered-width placeholder during column measurement;
/// everything else is plain text (including replacement labels such as an escaped pipe or a
/// `<br>` newline).
fn table_cell_metric_parts(
    runs: &[VisualRun],
    visible: &std::ops::Range<usize>,
) -> Vec<MarkdownTableMetricPart> {
    let mut parts: Vec<MarkdownTableMetricPart> = Vec::new();
    let mut cursor = 0usize;
    for run in runs {
        let (label, is_math): (&str, bool) = match run {
            VisualRun::Text { text, style, .. } => (text.as_str(), *style == TextStyleId::Math),
            VisualRun::Replacement { label, .. } | VisualRun::Image { label, .. } => {
                (label.as_str(), false)
            }
            VisualRun::Hidden { .. } | VisualRun::HiddenHighlight { .. } => continue,
        };
        let run_end = cursor + label.len();
        let start = cursor.max(visible.start);
        let end = run_end.min(visible.end);
        if start < end {
            let slice = &label[start - cursor..end - cursor];
            if is_math {
                parts.push(MarkdownTableMetricPart::Math(slice.to_owned()));
            } else if let Some(MarkdownTableMetricPart::Text(existing)) = parts.last_mut() {
                existing.push_str(slice);
            } else {
                parts.push(MarkdownTableMetricPart::Text(slice.to_owned()));
            }
        }
        cursor = run_end;
        if cursor >= visible.end {
            break;
        }
    }
    parts
}

fn visible_run_text(runs: &[VisualRun]) -> String {
    let mut output = String::new();
    for run in runs {
        match run {
            VisualRun::Text { text, .. } => output.push_str(text),
            VisualRun::Replacement { label, .. } | VisualRun::Image { label, .. } => {
                output.push_str(label);
            }
            VisualRun::Hidden { .. } | VisualRun::HiddenHighlight { .. } => {}
        }
    }
    output
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReadingLineBreak {
    None,
    Soft,
    Hard,
}

fn reading_line_break(current: &SourceLine<'_>, next: &SourceLine<'_>) -> ReadingLineBreak {
    if !reading_paragraph_continues(current, next) {
        return ReadingLineBreak::None;
    }
    if reading_hard_break_marker(current.raw).is_some() {
        ReadingLineBreak::Hard
    } else {
        ReadingLineBreak::Soft
    }
}

fn reading_line_runs(
    line: &SourceLine<'_>,
    strip_leading: bool,
    line_break: ReadingLineBreak,
) -> Vec<VisualRun> {
    let raw = line.raw;
    let mut start = 0usize;
    if strip_leading {
        start = raw
            .char_indices()
            .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
            .unwrap_or(raw.len());
    }

    let mut end = raw
        .strip_suffix('\r')
        .map_or(raw.len(), |trimmed| trimmed.len());
    match line_break {
        ReadingLineBreak::Hard => {
            if let Some(marker) = reading_hard_break_marker(&raw[..end]) {
                end = marker.start;
            }
        }
        ReadingLineBreak::Soft => {
            end = raw[..end].trim_end_matches([' ', '\t']).len();
        }
        ReadingLineBreak::None => {}
    }
    end = end.max(start).min(raw.len());

    let mut runs = Vec::new();
    if start > 0 {
        runs.push(VisualRun::Hidden {
            source: SourceOffset(line.start)..SourceOffset(line.start + start),
        });
    }
    runs.extend(project_line(&raw[start..end], line.start + start));
    if end < raw.len() {
        runs.push(VisualRun::Hidden {
            source: SourceOffset(line.start + end)..SourceOffset(line.end),
        });
    }
    runs
}

fn reading_hard_break_marker(line: &str) -> Option<std::ops::Range<usize>> {
    let line = line.strip_suffix('\r').unwrap_or(line);
    let trailing_spaces = line.bytes().rev().take_while(|byte| *byte == b' ').count();
    if trailing_spaces >= 2 {
        return Some(line.len() - trailing_spaces..line.len());
    }

    let trailing_backslashes = line.bytes().rev().take_while(|byte| *byte == b'\\').count();
    if trailing_backslashes % 2 == 1 {
        Some(line.len() - 1..line.len())
    } else {
        None
    }
}

fn reading_paragraph_continues(current: &SourceLine<'_>, next: &SourceLine<'_>) -> bool {
    if current.code_block.is_some()
        || next.code_block.is_some()
        || current.raw.trim().is_empty()
        || next.raw.trim().is_empty()
    {
        return false;
    }

    let current_style = classify_line(current.raw);
    let next_style = classify_line(next.raw);
    if matches!(
        current_style,
        LineStyle::Heading1
            | LineStyle::Heading2
            | LineStyle::Heading3
            | LineStyle::Heading
            | LineStyle::CodeFence
    ) || matches!(
        next_style,
        LineStyle::Heading1
            | LineStyle::Heading2
            | LineStyle::Heading3
            | LineStyle::Heading
            | LineStyle::List
            | LineStyle::CodeFence
    ) {
        return false;
    }

    // A new `>` marker cannot be absorbed by an ordinary/list paragraph, but consecutive quote
    // lines are the same open block quote paragraph. CommonMark also permits the immediately
    // following unmarked body line as a lazy continuation of that quote paragraph.
    if matches!(next_style, LineStyle::Quote) && !matches!(current_style, LineStyle::Quote) {
        return false;
    }

    if reading_thematic_break(current.raw)
        || reading_thematic_break(next.raw)
        || reading_indented_code(next.raw)
    {
        return false;
    }

    matches!(
        (current_style, next_style),
        (LineStyle::Body, LineStyle::Body)
            | (LineStyle::List, LineStyle::Body)
            | (LineStyle::Quote, LineStyle::Quote)
            | (LineStyle::Quote, LineStyle::Body)
    )
}

fn reading_indented_code(line: &str) -> bool {
    if line.starts_with('\t') {
        return true;
    }
    line.bytes().take_while(|byte| *byte == b' ').count() >= 4
}

fn reading_thematic_break(line: &str) -> bool {
    is_thematic_break(line)
}

fn source_lines(source: &str) -> Vec<SourceLine<'_>> {
    let mut lines = Vec::new();
    let mut byte = 0usize;
    for raw_with_newline in source.split_inclusive('\n') {
        let raw = raw_with_newline
            .strip_suffix('\n')
            .unwrap_or(raw_with_newline);
        let start = byte;
        let end = start + raw.len();
        lines.push(SourceLine {
            raw,
            start,
            end,
            code_block: None,
            code_line_number: None,
            code_language: None,
            frontmatter: None,
        });
        byte += raw_with_newline.len();
    }
    if !source.is_empty() && source.ends_with('\n') {
        lines.push(SourceLine {
            raw: "",
            start: source.len(),
            end: source.len(),
            code_block: None,
            code_line_number: None,
            code_language: None,
            frontmatter: None,
        });
    }
    classify_frontmatter(&mut lines, source);
    lines
}

/// Mark the lines of the note's leading YAML frontmatter block.
///
/// The rule is [`frontmatter::block_line_count`], which is also what the spelling pass uses, so
/// "which lines are metadata" cannot be answered two ways. This runs before the fence classifier
/// because a ```` ``` ```` inside a frontmatter body is YAML content, not the start of a code block.
fn classify_frontmatter(lines: &mut [SourceLine<'_>], source: &str) {
    let Some(count) = frontmatter::block_line_count(source) else {
        return;
    };
    for (index, line) in lines.iter_mut().take(count).enumerate() {
        line.frontmatter = Some(if index == 0 {
            FrontmatterPart::OpeningDelimiter
        } else if index + 1 == count {
            FrontmatterPart::ClosingDelimiter
        } else {
            FrontmatterPart::Body
        });
    }
}

fn classify_fenced_code(lines: &mut [SourceLine<'_>]) {
    let mut open: Option<(usize, FenceMarker, Option<String>, usize)> = None;
    let mut next_group = 0usize;
    for line in lines {
        // A frontmatter body is YAML: a fence marker inside it is a string, and letting one open a
        // code block would paint the rest of the annotation as code.
        if line.frontmatter.is_some() {
            continue;
        }
        let marker = fence_marker(line.raw);
        match open.clone() {
            None => {
                if let Some(marker) = marker.filter(|marker| is_opening_fence(line.raw, *marker)) {
                    let group = next_group;
                    next_group += 1;
                    let language = fence_language(line.raw, marker);
                    line.code_block = Some((group, CodeBlockPart::OpeningFence));
                    line.code_line_number = None;
                    line.code_language = language.clone();
                    open = Some((group, marker, language, 0));
                }
            }
            Some((group, opening, language, body_line)) => {
                if marker.is_some_and(|candidate| is_closing_fence(line.raw, opening, candidate)) {
                    line.code_block = Some((group, CodeBlockPart::ClosingFence));
                    line.code_line_number = None;
                    line.code_language = language;
                    open = None;
                } else {
                    let body_line = body_line.saturating_add(1);
                    line.code_block = Some((group, CodeBlockPart::Body));
                    line.code_line_number = Some(body_line);
                    line.code_language = language.clone();
                    open = Some((group, opening, language, body_line));
                }
            }
        }
    }
}

fn fence_language(line: &str, marker: FenceMarker) -> Option<String> {
    let trimmed = trim_fence_indent(line)?;
    let info = trimmed.get(marker.width..)?.trim();
    let language = info.split_whitespace().next()?.trim();
    (!language.is_empty()).then(|| language.to_ascii_lowercase())
}

fn trim_fence_indent(line: &str) -> Option<&str> {
    // Obsidian is permissive about fenced code indentation in nested visual contexts.
    // Treat any leading horizontal whitespace as presentation indentation and classify
    // the fence from the first non-whitespace byte. The opening marker kind/width still
    // governs which closing fence can terminate the block.
    let leading = line
        .char_indices()
        .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
        .unwrap_or(line.len());
    line.get(leading..)
}

fn fence_marker(line: &str) -> Option<FenceMarker> {
    let trimmed = trim_fence_indent(line)?;
    let byte = *trimmed.as_bytes().first()?;
    if !matches!(byte, b'`' | b'~') {
        return None;
    }
    let width = trimmed
        .bytes()
        .take_while(|candidate| *candidate == byte)
        .count();
    (width >= 3).then_some(FenceMarker { byte, width })
}

fn is_opening_fence(line: &str, marker: FenceMarker) -> bool {
    let Some(trimmed) = trim_fence_indent(line) else {
        return false;
    };
    let info = &trimmed[marker.width..];
    marker.byte != b'`' || !info.contains('`')
}

fn is_closing_fence(line: &str, opening: FenceMarker, candidate: FenceMarker) -> bool {
    if candidate.byte != opening.byte || candidate.width < opening.width {
        return false;
    }
    let Some(trimmed) = trim_fence_indent(line) else {
        return false;
    };
    trimmed[candidate.width..].trim().is_empty()
}

/// Emphasis that opens on one source line and closes on a later one (iteration 112, item 6).
///
/// The editing projection is line-addressable, so a delimiter pair that spans lines has to be
/// carried into each line's projection. This is what a paragraph means in CommonMark: consecutive
/// non-blank lines are one inline context, and a hard break (two trailing spaces or a backslash) is
/// content *inside* it, not a boundary — only a blank line, a heading, a table or a fence ends it.
#[derive(Clone, Copy, Debug)]
struct CarriedEmphasis {
    style: TextStyleId,
    /// The opening marker's byte offset in this line, when it opens here.
    open_at: Option<usize>,
    /// The closing marker's byte offset in this line, when it closes here.
    close_at: Option<usize>,
    /// The line starts inside the span because a previous line opened it.
    continued: bool,
}

/// Find `**` pairs that cross a line boundary, one `CarriedEmphasis` per affected line.
///
/// Deliberately narrower than the inline scanner: only `**`, only pairs whose opening and closing
/// run each hug their text, and never a run that is part of `***` (that case is handled inside a
/// line by [`project_delimited`]). That is exactly the shape the report showed, and keeping the
/// cross-line pass this small means it cannot disagree with the single-line rules about anything
/// else. Unpaired delimiters stay literal, as they do in a paragraph that ends before closing them.
fn classify_carried_emphasis(
    lines: &[SourceLine<'_>],
    table_lines: &[Option<TableLineInfo>],
) -> Vec<Option<CarriedEmphasis>> {
    let mut carried = vec![None; lines.len()];
    let mut line_index = 0usize;
    while line_index < lines.len() {
        let line = &lines[line_index];
        let starts_block = line.raw.trim().is_empty()
            || line.code_block.is_some()
            || line.frontmatter.is_some()
            || table_lines.get(line_index).is_some_and(Option::is_some)
            || line.raw.trim_start().starts_with('#');
        if starts_block {
            line_index += 1;
            continue;
        }
        // One paragraph: every following line until a block boundary. Blank lines are block
        // boundaries here because they end the paragraph the emphasis lives in.
        let first = line_index;
        while line_index < lines.len() {
            let line = &lines[line_index];
            if line.raw.trim().is_empty()
                || line.code_block.is_some()
                || line.frontmatter.is_some()
                || table_lines.get(line_index).is_some_and(Option::is_some)
                || line.raw.trim_start().starts_with('#')
            {
                break;
            }
            line_index += 1;
        }
        classify_paragraph_emphasis(&lines[first..line_index], first, &mut carried);
    }
    carried
}

fn classify_paragraph_emphasis(
    paragraph: &[SourceLine<'_>],
    first_line: usize,
    carried: &mut [Option<CarriedEmphasis>],
) {
    // The paragraph as one string, with each line's start recorded so an absolute byte can be
    // turned back into `(line, offset in line)`.
    let mut text = String::new();
    let mut line_starts = Vec::with_capacity(paragraph.len());
    for (index, line) in paragraph.iter().enumerate() {
        line_starts.push((text.len(), index));
        text.push_str(line.raw);
        if index + 1 < paragraph.len() {
            text.push('\n');
        }
    }
    let bytes = text.as_bytes();
    let mut open: Option<usize> = None;
    let mut at = 0usize;
    while at + 2 <= text.len() {
        if !text.is_char_boundary(at) {
            at += 1;
            continue;
        }
        if &bytes[at..at + 2] != b"**" || is_escaped(&text, at) {
            at += 1;
            continue;
        }
        // `***` is the single-line nesting's business, and a run of three is not two markers.
        if bytes.get(at + 2) == Some(&b'*')
            || at
                .checked_sub(1)
                .is_some_and(|before| bytes[before] == b'*')
        {
            at += 1;
            continue;
        }
        let hugs_next = text
            .get(at + 2..)
            .and_then(|rest| rest.chars().next())
            .is_some_and(|ch| !ch.is_whitespace());
        let hugs_previous = text
            .get(..at)
            .and_then(|before| before.chars().next_back())
            .is_some_and(|ch| !ch.is_whitespace());
        match open {
            None if hugs_next => open = Some(at),
            Some(start) if hugs_previous && at > start + 2 => {
                open = None;
                let open_line = line_at(&line_starts, start);
                let close_line = line_at(&line_starts, at);
                let (Some(open_line), Some(close_line)) = (open_line, close_line) else {
                    at += 2;
                    continue;
                };
                if open_line == close_line {
                    at += 2;
                    continue;
                }
                carried[first_line + open_line] = Some(CarriedEmphasis {
                    style: TextStyleId::Strong,
                    open_at: Some(start - line_starts[open_line].0),
                    close_at: None,
                    continued: false,
                });
                for line in open_line + 1..close_line {
                    carried[first_line + line] = Some(CarriedEmphasis {
                        style: TextStyleId::Strong,
                        open_at: None,
                        close_at: None,
                        continued: true,
                    });
                }
                carried[first_line + close_line] = Some(CarriedEmphasis {
                    style: TextStyleId::Strong,
                    open_at: None,
                    close_at: Some(at - line_starts[close_line].0),
                    continued: true,
                });
            }
            _ => {}
        }
        at += 2;
    }
}

/// The paragraph line a paragraph-relative byte offset falls on.
fn line_at(line_starts: &[(usize, usize)], offset: usize) -> Option<usize> {
    line_starts.iter().rposition(|(start, _)| *start <= offset)
}

fn project_line(line: &str, base: usize) -> Vec<VisualRun> {
    project_line_with_reveal(line, base, RevealMode::inactive())
}

fn project_line_revealed(
    line: &str,
    base: usize,
    reveal_cursor: Option<SourceOffset>,
) -> Vec<VisualRun> {
    project_line_with_reveal(line, base, RevealMode::active(reveal_cursor))
}

/// The one exception to "a caret on a line reveals its Markdown": a picture.
///
/// A picture is not a sentence and its target is not prose — a pasted base64 image puts a
/// multi-megabyte string into the line, and revealing it puts that string through projection,
/// preparation and shaping on every frame the caret is on the row. The picture therefore stays an
/// atomic [`VisualRun::Image`] while editing, whatever the caret does; the source is the `</>`
/// control's business, and reading the whole document as source is the one mode that shows the
/// bytes (ADR-0249, which replaced the caret-reveals-images rule of ADR-0097 for every image, not
/// only for a `data:` one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ImageReveal {
    Collapsed,
    Revealed,
}

#[derive(Clone, Copy, Debug)]
struct RevealMode {
    line_active: bool,
    cursor: Option<SourceOffset>,
    images: ImageReveal,
}

/// The mode used when the reader explicitly asks for the whole document as source (`</>` in the
/// header). There the pixels are not drawn at all, so the source has to be real text even when it is
/// a base64 payload; this is the one path allowed to pay for it.
fn project_line_as_source(line: &str, base: usize) -> Vec<VisualRun> {
    project_line_with_reveal(
        line,
        base,
        RevealMode {
            line_active: true,
            cursor: None,
            images: ImageReveal::Revealed,
        },
    )
}

impl RevealMode {
    const fn inactive() -> Self {
        Self {
            line_active: false,
            cursor: None,
            images: ImageReveal::Collapsed,
        }
    }

    const fn active(cursor: Option<SourceOffset>) -> Self {
        Self {
            line_active: true,
            cursor,
            images: ImageReveal::Collapsed,
        }
    }

    /// Whether the caret **touches** the hidden run `start..end` and the run must be shown.
    ///
    /// Touching includes both edges, not only the inside: the closing `**` of a line that ends with
    /// it has no character after it, so the only caret positions that can reach the stars are the
    /// one inside the run and the one at its end. The end used to be excluded, and that is the
    /// reader's report (iteration 90, item 5): `**Proxy**` could be clicked past the glyphs
    /// (iteration 89 made that position reachable) but the stars stayed hidden there, so the end of
    /// the line was reachable and uneditable. A caret exactly at a run's end is behind its last
    /// character, which is as "touching" as being inside it.
    fn reveals(self, start: usize, end: usize) -> bool {
        if !self.line_active {
            return false;
        }
        self.cursor
            .is_none_or(|cursor| cursor.0 >= start && cursor.0 <= end)
    }
}

fn line_text_style(line: &str) -> TextStyleId {
    match classify_line(line) {
        LineStyle::Heading1 => TextStyleId::Heading1,
        LineStyle::Heading2 => TextStyleId::Heading2,
        LineStyle::Heading3 => TextStyleId::Heading3,
        LineStyle::Heading => TextStyleId::Heading,
        LineStyle::Quote => TextStyleId::Quote,
        LineStyle::CodeFence => TextStyleId::Code,
        _ => TextStyleId::Body,
    }
}

/// Project a line that begins, continues or closes emphasis opened on another line.
///
/// The marker pair itself is hidden exactly like a same-line pair (a caret touching it reveals it),
/// and the carried style is passed as the line's **default** so nested constructs inside the span are
/// still parsed rather than flattened. Only plain body lines are handled; a heading, quote, table or
/// bullet line keeps its existing single-line projection, because those are separate inline
/// contexts in Markdown and the report is about a list item's body text.
fn project_line_carried(
    line: &str,
    base: usize,
    reveal: RevealMode,
    carry: Option<CarriedEmphasis>,
) -> Vec<VisualRun> {
    let Some(carry) = carry else {
        return project_line_with_reveal(line, base, reveal);
    };
    if line_text_style(line) != TextStyleId::Body || unordered_list_marker(line).is_some() {
        return project_line_with_reveal(line, base, reveal);
    }
    let mut runs = Vec::new();
    if let Some(open) = carry.open_at {
        if open > 0 {
            runs.extend(project_inline(
                &line[..open],
                base,
                TextStyleId::Body,
                reveal,
            ));
        }
        push_marker_or_hidden(
            &mut runs,
            line,
            open,
            open + 2,
            base,
            reveal.reveals(base + open, base + open + 2),
        );
        runs.extend(project_inline(
            &line[open + 2..],
            base + open + 2,
            carry.style,
            reveal,
        ));
    } else if let Some(close) = carry.close_at {
        runs.extend(project_inline(&line[..close], base, carry.style, reveal));
        push_marker_or_hidden(
            &mut runs,
            line,
            close,
            close + 2,
            base,
            reveal.reveals(base + close, base + close + 2),
        );
        if close + 2 < line.len() {
            runs.extend(project_inline(
                &line[close + 2..],
                base + close + 2,
                TextStyleId::Body,
                reveal,
            ));
        }
    } else if carry.continued {
        runs.extend(project_inline(line, base, carry.style, reveal));
    } else {
        return project_line_with_reveal(line, base, reveal);
    }
    runs
}

fn project_line_with_reveal(line: &str, base: usize, reveal: RevealMode) -> Vec<VisualRun> {
    let style = line_text_style(line);
    let mut prefix_hidden = 0usize;
    let trimmed = line.trim_start();
    let leading = line.len() - trimmed.len();
    if trimmed.starts_with('#') {
        let hashes = trimmed.bytes().take_while(|byte| *byte == b'#').count();
        if trimmed.as_bytes().get(hashes) == Some(&b' ') {
            prefix_hidden = leading + hashes + 1;
        }
    } else if trimmed.starts_with("> ") {
        prefix_hidden = leading + 2;
    }
    if prefix_hidden > 0 {
        let mut runs = Vec::new();
        push_marker_or_hidden(&mut runs, line, 0, prefix_hidden, base, reveal.line_active);
        runs.extend(project_inline(
            &line[prefix_hidden..],
            base + prefix_hidden,
            style,
            reveal,
        ));
        return runs;
    }
    // The marker is always split out of the inline projection so it can carry the accent style on
    // its own — otherwise the whole line, marker included, is body-coloured (iteration 73). Whether
    // it is *substituted* is [`super::LIST_BULLET_SUBSTITUTION`], a compile-time choice: with it on,
    // an inactive line's marker collapses to `• `; with it off (iteration 86) the literal `-`/`*`/`+`
    // stays as ordinary text, which is what lets a drag starting on the marker select it.
    if let Some((marker_start, marker_end)) = unordered_list_marker(line) {
        let mut runs = Vec::new();
        if marker_start > 0 {
            push_text(&mut runs, line, 0, marker_start, base, style);
        }
        if !reveal.line_active && super::LIST_BULLET_SUBSTITUTION {
            runs.push(VisualRun::Replacement {
                source: SourceOffset(base + marker_start)..SourceOffset(base + marker_end),
                label: super::LIST_BULLET_LABEL.to_owned(),
            });
        } else {
            push_text(
                &mut runs,
                line,
                marker_start,
                marker_end,
                base,
                TextStyleId::ListMarker,
            );
        }
        runs.extend(project_inline(
            &line[marker_end..],
            base + marker_end,
            style,
            reveal,
        ));
        return runs;
    }
    project_inline(line, base, style, reveal)
}

fn unordered_list_marker(line: &str) -> Option<(usize, usize)> {
    let leading = line
        .char_indices()
        .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
        .unwrap_or(line.len());
    let rest = &line[leading..];
    (rest.starts_with("- ") || rest.starts_with("* ") || rest.starts_with("+ "))
        .then_some((leading, leading + 2))
}

fn project_inline(
    text: &str,
    base: usize,
    default_style: TextStyleId,
    reveal: RevealMode,
) -> Vec<VisualRun> {
    // Four runs covers a heading marker, a paragraph and the common `**bold**` in the middle of it;
    // a line that needs more grows once. Measured on a 748 KB note this is worth a few percent of
    // the projection — the growth it avoids on every line — and no more than that: the allocation
    // that remains is the run's own text.
    let mut out = Vec::with_capacity(4);
    let mut cursor = 0usize;
    while cursor < text.len() {
        // A backslash escape comes first (iteration 91, item 10): it decides that the byte after it
        // is *text*, so every construct below must see the escape consumed rather than the byte.
        if let Some(consumed) = project_escape(text, base, cursor, default_style, reveal, &mut out)
        {
            cursor = consumed;
            continue;
        }
        if let Some(consumed) = project_wikilink(text, base, cursor, reveal, &mut out) {
            cursor = consumed;
            continue;
        }
        // A comment comes before everything else so `%% **bold** %%` is one hidden remark rather
        // than a comment that starts and then a bold run inside it (iteration 98, item 8).
        if let Some(consumed) = project_comment(text, base, cursor, reveal, &mut out) {
            cursor = consumed;
            continue;
        }
        if let Some(consumed) = project_math(text, base, cursor, reveal, &mut out) {
            cursor = consumed;
            continue;
        }
        if let Some(consumed) =
            project_highlight(text, base, cursor, default_style, reveal, &mut out)
        {
            cursor = consumed;
            continue;
        }
        if let Some(consumed) = project_markdown_link_or_image(text, base, cursor, reveal, &mut out)
        {
            cursor = consumed;
            continue;
        }
        if let Some(consumed) = project_delimited(
            text,
            base,
            cursor,
            InlineDelimiter {
                marker: "**",
                style: TextStyleId::Strong,
            },
            default_style,
            reveal,
            &mut out,
        )
        .or_else(|| {
            project_delimited(
                text,
                base,
                cursor,
                InlineDelimiter {
                    marker: "~~",
                    style: TextStyleId::Strike,
                },
                default_style,
                reveal,
                &mut out,
            )
        })
        .or_else(|| {
            project_delimited(
                text,
                base,
                cursor,
                InlineDelimiter {
                    marker: "`",
                    style: TextStyleId::Code,
                },
                default_style,
                reveal,
                &mut out,
            )
        })
        .or_else(|| {
            // Underscore spellings are the same two constructs as their asterisk forms (iteration
            // 117, item 6). `__` is checked before `_` for the same reason `**` is checked before
            // `*`: a single-underscore delimiter must never consume one byte of a double.
            project_delimited(
                text,
                base,
                cursor,
                InlineDelimiter {
                    marker: "__",
                    style: TextStyleId::Strong,
                },
                default_style,
                reveal,
                &mut out,
            )
        })
        .or_else(|| {
            project_delimited(
                text,
                base,
                cursor,
                InlineDelimiter {
                    marker: "*",
                    style: TextStyleId::Emphasis,
                },
                default_style,
                reveal,
                &mut out,
            )
        })
        .or_else(|| {
            project_delimited(
                text,
                base,
                cursor,
                InlineDelimiter {
                    marker: "_",
                    style: TextStyleId::Emphasis,
                },
                default_style,
                reveal,
                &mut out,
            )
        }) {
            cursor = consumed;
            continue;
        }

        let next = next_special(text, cursor).unwrap_or(text.len());
        let end = if next == cursor {
            cursor + text[cursor..].chars().next().map_or(1, char::len_utf8)
        } else {
            next
        };
        push_text(&mut out, text, cursor, end, base, default_style);
        cursor = end;
    }
    if text.is_empty() {
        out.push(VisualRun::Text {
            source: SourceOffset(base)..SourceOffset(base),
            text: String::new(),
            style: default_style,
        });
    }
    out
}

fn project_wikilink(
    text: &str,
    base: usize,
    cursor: usize,
    reveal: RevealMode,
    out: &mut Vec<VisualRun>,
) -> Option<usize> {
    let (embed, open_len) = if text[cursor..].starts_with("![[") {
        (true, 3)
    } else if text[cursor..].starts_with("[[") {
        (false, 2)
    } else {
        return None;
    };
    let content_start = cursor + open_len;
    let close_rel = text[content_start..].find("]]")?;
    let close = content_start + close_rel;
    let end = close + 2;
    let content = &text[content_start..close];
    let (target, alias) = content
        .split_once('|')
        .map_or((content, None), |(target, alias)| (target, Some(alias)));
    let reveal_markers = reveal.reveals(base + cursor, base + end);
    // A picture is caret-independent here too (ADR-0249, iteration 129): `![[…]]` renders as one
    // image run whatever the caret does, just like `![](…)`. Only a document read as source (where
    // `images` is `Revealed`) turns the embed back into wikilink text.
    if embed && reveal.images == ImageReveal::Collapsed {
        let target_start = content_start;
        let target_end = content_start + target.len();
        out.push(VisualRun::Image {
            source: SourceOffset(base + cursor)..SourceOffset(base + end),
            target: SourceOffset(base + target_start)..SourceOffset(base + target_end),
            label: format!("IMAGE · {}", alias.unwrap_or(target).trim()),
            content_key: None,
        });
        return Some(end);
    }

    push_marker_or_hidden(out, text, cursor, content_start, base, reveal_markers);
    if let Some(alias) = alias {
        let separator = content_start + target.len();
        if reveal_markers {
            push_text(
                out,
                text,
                content_start,
                separator + 1,
                base,
                TextStyleId::Dim,
            );
        } else {
            out.push(VisualRun::Hidden {
                source: SourceOffset(base + content_start)..SourceOffset(base + separator + 1),
            });
        }
        let alias_start = separator + 1;
        let alias_end = alias_start + alias.len();
        push_text(out, text, alias_start, alias_end, base, TextStyleId::Link);
    } else if reveal_markers {
        push_text(out, text, content_start, close, base, TextStyleId::Link);
    } else {
        // A collapsed wikilink reads as the **name**, the way Obsidian draws it (iteration 98,
        // item 2): a folder prefix and a `.md` suffix are addressing, not prose, so they are hidden
        // alongside the `[[ ]]` that wrapped them. The name keeps its own source range, so the
        // caret can still be placed on it and the prefix is revealed by touching any part of the
        // link exactly as the brackets are.
        let prefix_len = content.rfind('/').map_or(0, |slash| slash + 1);
        let name = &content[prefix_len..];
        let name_len = name.strip_suffix(".md").map_or(name.len(), str::len);
        if prefix_len == 0 && name_len == content.len() {
            push_text(out, text, content_start, close, base, TextStyleId::Link);
        } else {
            let display_start = content_start + prefix_len;
            let display_end = display_start + name_len;
            if prefix_len > 0 {
                out.push(VisualRun::Hidden {
                    source: SourceOffset(base + content_start)..SourceOffset(base + display_start),
                });
            }
            push_text(
                out,
                text,
                display_start,
                display_end,
                base,
                TextStyleId::Link,
            );
            if display_end < close {
                out.push(VisualRun::Hidden {
                    source: SourceOffset(base + display_end)..SourceOffset(base + close),
                });
            }
        }
    }
    push_marker_or_hidden(out, text, close, end, base, reveal_markers);
    Some(end)
}

// `lone_embedded_image` lived here from iteration 97 until ADR-0249. It answered "is this whole
// line one embed, and what is its target?" by projecting the line a second time, because the
// projection dropped the image run the moment the caret landed on it and the renderer still had to
// draw the picture under the source text. Since ADR-0249 the run is there whatever the caret does,
// so the projection answers the question itself and the second rule is gone — a duplicate answer
// that would drift from the projection the first time either side changed.

fn embedded_image_content_key(target: &str) -> Option<EmbeddedImageContentKey> {
    if !target.starts_with("data:image/") {
        // Only a data URI carries its content in the address. A file path or a URL is an address
        // whose meaning depends on the note that contains it, so the app resolves it and hashes
        // the resolved identity through `image_content_key` instead.
        return None;
    }
    Some(image_content_key(target))
}

fn project_markdown_link_or_image(
    text: &str,
    base: usize,
    cursor: usize,
    reveal: RevealMode,
    out: &mut Vec<VisualRun>,
) -> Option<usize> {
    let (image, open) = if text[cursor..].starts_with("![") {
        (true, cursor + 2)
    } else if text[cursor..].starts_with('[') {
        (false, cursor + 1)
    } else {
        return None;
    };
    let label_close = open + text[open..].find("](")?;
    // CommonMark opens a link at the *innermost* unmatched bracket, so `[[1](url)]` is a literal
    // `[`, a link labelled `1`, and a literal `]`. Taking the outer bracket as the opener instead
    // paints `[1` as the link and leaves the closing `]` outside it -- the reader's "the second
    // square bracket is not link-coloured" defect, visible in every `[[1](url), [2](url)]`
    // citation block. A label carrying an unmatched `[` of its own therefore means this bracket
    // is not the opener; the scan advances one byte and finds the right one.
    if !label_brackets_are_balanced(&text[open..label_close]) {
        return None;
    }
    let target_start = label_close + 2;
    let target_close = target_start + text[target_start..].find(')')?;
    let end = target_close + 1;
    let reveal_markers = reveal.reveals(base + cursor, base + end);
    let label = text[open..label_close].trim();
    let target = text[target_start..target_close].trim();
    // A picture is caret-independent (ADR-0249): the caret never reveals its Markdown, so the row
    // is one `VisualRun::Image` whether the caret is on it or not. Only a document read as source
    // — where there are no pictures at all — puts the bytes back.
    let data_image = image && target.starts_with("data:image/");
    if image && reveal.images == ImageReveal::Collapsed {
        // Where the trimmed target starts inside the untrimmed one, by arithmetic rather than by a
        // search: `find` would search a two-megabyte haystack for a two-megabyte needle, which is
        // the single most expensive thing this function can do (measured at 35 ms of a 40 ms
        // projection for a pasted 2 MB image). The offset is the leading whitespace's length.
        let raw_target = &text[target_start..target_close];
        let trimmed_start = target_start + (raw_target.len() - raw_target.trim_start().len());
        let display_label = if label.is_empty() {
            if data_image {
                "IMAGE".to_owned()
            } else {
                format!("IMAGE · {target}")
            }
        } else {
            format!("IMAGE · {label}")
        };
        out.push(VisualRun::Image {
            source: SourceOffset(base + cursor)..SourceOffset(base + end),
            target: SourceOffset(base + trimmed_start)
                ..SourceOffset(base + trimmed_start + target.len()),
            label: display_label,
            content_key: embedded_image_content_key(target),
        });
        return Some(end);
    }

    push_marker_or_hidden(out, text, cursor, open, base, reveal_markers);
    push_text(out, text, open, label_close, base, TextStyleId::Link);
    if reveal_markers {
        push_text(out, text, label_close, target_start, base, TextStyleId::Dim);
        push_text(
            out,
            text,
            target_start,
            target_close,
            base,
            TextStyleId::Dim,
        );
        push_text(out, text, target_close, end, base, TextStyleId::Dim);
    } else {
        out.push(VisualRun::Hidden {
            source: SourceOffset(base + label_close)..SourceOffset(base + end),
        });
    }
    Some(end)
}

/// Whether every `[` in a link label is closed inside that label.
///
/// CommonMark allows balanced brackets in link text (`[a [b] c](url)`) and refuses an opener whose
/// label leaves one open, because the `]` that follows closes that inner bracket instead of the
/// outer one.
fn label_brackets_are_balanced(label: &str) -> bool {
    let mut depth = 0usize;
    for ch in label.chars() {
        match ch {
            '[' => depth += 1,
            ']' => {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    depth == 0
}

fn project_highlight(
    text: &str,
    base: usize,
    cursor: usize,
    default_style: TextStyleId,
    reveal: RevealMode,
    out: &mut Vec<VisualRun>,
) -> Option<usize> {
    if !text[cursor..].starts_with("==") {
        return None;
    }
    let content_start = cursor + 2;
    let close = content_start + text[content_start..].find("==")?;
    if close == content_start {
        return None;
    }
    let end = close + 2;
    let reveal_markers = reveal.reveals(base + cursor, base + end);
    // Keep highlight semantics independent from marker visibility. Zero-width semantic boundaries
    // let the renderer retain the yellow background even when the exact active construct reveals
    // its raw `==` markers, without overlapping source ranges in hit-testing/caret mapping.
    out.push(VisualRun::HiddenHighlight {
        source: SourceOffset(base + cursor)..SourceOffset(base + cursor),
    });
    push_marker_or_hidden(out, text, cursor, content_start, base, reveal_markers);
    out.extend(project_inline(
        &text[content_start..close],
        base + content_start,
        default_style,
        reveal,
    ));
    push_marker_or_hidden(out, text, close, end, base, reveal_markers);
    out.push(VisualRun::HiddenHighlight {
        source: SourceOffset(base + end)..SourceOffset(base + end),
    });
    Some(end)
}

/// `%%…%%` is Obsidian's comment: invisible in the note, kept in the file (iteration 98, item 8).
///
/// The whole construct — delimiters and body — is hidden while the caret is away and shown while the
/// caret touches it, so the reader can edit a remark but never has to read past one. Obsidian does
/// the same in reading mode and dims it in live preview; hiding it outright is the cheaper, honest
/// reading of the same rule and needs no second colour.
fn project_comment(
    text: &str,
    base: usize,
    cursor: usize,
    reveal: RevealMode,
    out: &mut Vec<VisualRun>,
) -> Option<usize> {
    if !text[cursor..].starts_with("%%") || is_escaped(text, cursor) {
        return None;
    }
    let content_start = cursor + 2;
    let close = content_start + text[content_start..].find("%%")?;
    let end = close + 2;
    let reveal_markers = reveal.reveals(base + cursor, base + end);
    if reveal_markers {
        push_marker_or_hidden(out, text, cursor, content_start, base, true);
        push_text(out, text, content_start, close, base, TextStyleId::Dim);
        push_marker_or_hidden(out, text, close, end, base, true);
    } else {
        out.push(VisualRun::Hidden {
            source: SourceOffset(base + cursor)..SourceOffset(base + end),
        });
    }
    Some(end)
}

/// LaTeX math delimiters — the cheap half of Obsidian's formula support (iteration 98, item 8).
///
/// The `$…$` (and `$$…$$`) markers behave exactly like `==…==`: hidden while the caret is away,
/// shown while it touches the construct, and the content between them carries [`TextStyleId::Math`].
/// Typesetting the formula is the **expensive** half and is deliberately not done here — it needs a
/// math engine in the paint path — so this is the structural step that makes a formula read as one
/// run in the code font instead of a run of dollar signs.
///
/// A `$` only opens when the content does not begin or end with whitespace, which is what keeps
/// `costs $5 and $6 total` from becoming one long formula: the first candidate's close has a space
/// before it, and a space next to a delimiter means "not math".
/// A line that is **only** a formula: `$x$` or `$$x$$`, with optional surrounding whitespace.
///
/// This is deliberately stricter than the inline `project_math`, which may find a formula inside a
/// sentence. A block formula has to be set on its own line or typesetting it would silently swallow
/// the prose around it; Obsidian draws the same distinction by centring a lone formula.
///
/// `$$` is the display marker and `$` the text marker. The content must not begin or end with
/// whitespace (the same rule that keeps `costs $5 and $6` prose), and it must not contain its own
/// closing marker, so `$a$ and $b$` is not one formula.
#[must_use]
pub fn lone_formula(text: &str) -> Option<VisualFormula> {
    let trimmed = text.trim();
    let (marker, display) = if trimmed.starts_with("$$") {
        ("$$", true)
    } else if trimmed.starts_with('$') {
        ("$", false)
    } else {
        return None;
    };
    let body = trimmed.strip_prefix(marker)?.strip_suffix(marker)?;
    if body.is_empty()
        || body.starts_with(char::is_whitespace)
        || body.ends_with(char::is_whitespace)
    {
        return None;
    }
    if body.contains(marker) || (!display && body.contains('$')) {
        return None;
    }
    Some(VisualFormula {
        latex: body.to_owned(),
        display,
    })
}

fn project_math(
    text: &str,
    base: usize,
    cursor: usize,
    reveal: RevealMode,
    out: &mut Vec<VisualRun>,
) -> Option<usize> {
    if !text[cursor..].starts_with('$') || is_escaped(text, cursor) {
        return None;
    }
    let (open_len, marker) = if text[cursor..].starts_with("$$") {
        (2usize, "$$")
    } else {
        (1usize, "$")
    };
    let content_start = cursor + open_len;
    let close = content_start + text[content_start..].find(marker)?;
    let content = &text[content_start..close];
    if content.is_empty()
        || content.starts_with(char::is_whitespace)
        || content.ends_with(char::is_whitespace)
    {
        return None;
    }
    let end = close + marker.len();
    let reveal_markers = reveal.reveals(base + cursor, base + end);
    push_marker_or_hidden(out, text, cursor, content_start, base, reveal_markers);
    push_text(out, text, content_start, close, base, TextStyleId::Math);
    push_marker_or_hidden(out, text, close, end, base, reveal_markers);
    Some(end)
}

/// One inline delimiter pair: what it looks like in source and what it styles its body as.
struct InlineDelimiter {
    marker: &'static str,
    style: TextStyleId,
}

fn project_delimited(
    text: &str,
    base: usize,
    cursor: usize,
    delimiter: InlineDelimiter,
    // The style the enclosing run already carries, so nesting can combine weights instead of
    // replacing them (iteration 112, item 5).
    default_style: TextStyleId,
    reveal: RevealMode,
    out: &mut Vec<VisualRun>,
) -> Option<usize> {
    let InlineDelimiter { marker, style } = delimiter;
    if !text[cursor..].starts_with(marker) {
        return None;
    }
    // A backslash escapes the delimiter (iteration 91, item 10): `\*not italic\*` is literal text,
    // and the escaped byte is not a delimiter at either edge. `project_escape` normally consumes the
    // pair before this runs, so this is the guard for a delimiter that is itself the second byte of
    // an escape the scan entered from a construct.
    if is_escaped(text, cursor) {
        return None;
    }
    // A single-asterisk emphasis delimiter must never consume one byte from a strong `**`
    // delimiter. Besides rendering bold text as italic for a frame, doing so changed source/
    // visible mapping under the mouse and could make a subsequent click reveal only one `*`.
    if marker == "*" && !is_isolated_asterisk(text, cursor) {
        return None;
    }
    // Underscore delimiters cannot open a run inside a word (CommonMark's intraword rule):
    // `snake_case_word` is an identifier, not emphasis (iteration 117, item 6).
    if marker.starts_with('_') && !underscore_delimiter_can_open(text, cursor, marker) {
        return None;
    }
    let content_start = cursor + marker.len();
    // A delimiter only opens when it **hugs** its text (iteration 91, item 10). `a * b * c` is
    // arithmetic, not emphasis, and every editor the reader compared against draws it as
    // arithmetic: the opening marker may not be followed by whitespace and the closing one may not
    // be preceded by it. A code span is the exception — `` ` code ` `` is a code span in CommonMark
    // and in every renderer, so the backtick keeps its old rule.
    if marker != "`" && !delimiter_hugs_its_text(text, content_start, false) {
        return None;
    }
    let close = find_closing_delimiter(text, content_start, marker)?;
    if close == content_start {
        return None;
    }
    let end = close + marker.len();
    let reveal_markers = reveal.reveals(base + cursor, base + end);
    push_marker_or_hidden(out, text, cursor, content_start, base, reveal_markers);
    // The body is projected, not painted flat (iteration 112, item 5): `**bold *title***` holds an
    // emphasis inside a strong run, and a flat run could only carry one of the two. The recursion
    // also means the inner delimiter pair is consumed by the inner construct instead of being left
    // as visible asterisks inside bold text.
    // A code span owns its bytes literally: `` `$a$` `` is code, not a formula, and `` `**x**` ``
    // is not bold. Only the emphasis-family spans recurse.
    if style == TextStyleId::Code {
        push_text(out, text, content_start, close, base, style);
    } else {
        let body_style = nested_text_style(default_style, style);
        out.extend(project_inline(
            &text[content_start..close],
            base + content_start,
            body_style,
            reveal,
        ));
    }
    push_marker_or_hidden(out, text, close, end, base, reveal_markers);
    Some(end)
}

/// Whether the byte at `offset` is escaped by an odd run of backslashes.
///
/// Two backslashes are one literal backslash followed by a delimiter, so only an **odd** run
/// escapes. This is CommonMark's rule and the one a reader types by hand: `\\*` is a backslash and
/// then emphasis, `\*` is a star.
fn is_escaped(text: &str, offset: usize) -> bool {
    let bytes = text.as_bytes();
    let mut index = offset;
    let mut backslashes = 0usize;
    while index > 0 && bytes.get(index - 1) == Some(&b'\\') {
        backslashes += 1;
        index -= 1;
    }
    backslashes % 2 == 1
}

/// The character a backslash at `cursor` protects, when it protects one at all.
///
/// Only ASCII punctuation is escapable (CommonMark's rule). `\n` as two characters is a backslash
/// and an `n`, not a newline, and must stay visible text.
fn escaped_character(text: &str, cursor: usize) -> Option<char> {
    let rest = text.get(cursor..)?;
    if !rest.starts_with('\\') {
        return None;
    }
    let next = rest.get(1..)?.chars().next()?;
    next.is_ascii_punctuation().then_some(next)
}

/// Whether a delimiter hugs the text it delimits, asked from one of its two edges.
///
/// `at_close` asks about the byte *before* the delimiter (the closing edge); otherwise about the
/// byte *after* it (the opening edge). A delimiter at the very start or end of the line hugs
/// nothing, so it is not a delimiter.
fn delimiter_hugs_its_text(text: &str, offset: usize, at_close: bool) -> bool {
    let neighbour = if at_close {
        text.get(..offset)
            .and_then(|before| before.chars().next_back())
    } else {
        text.get(offset..).and_then(|after| after.chars().next())
    };
    neighbour.is_some_and(|character| !character.is_whitespace())
}

/// The first closing delimiter at or after `content_start`, honouring escapes and the closing
/// flanking rule.
fn find_closing_delimiter(text: &str, content_start: usize, marker: &str) -> Option<usize> {
    let mut candidate = content_start;
    while candidate + marker.len() <= text.len() {
        // `candidate` is a byte offset and the content is UTF-8: an offset inside a multi-byte
        // character cannot start a delimiter, and slicing there would panic.
        if !text.is_char_boundary(candidate) {
            candidate += 1;
            continue;
        }
        if text[candidate..].starts_with(marker)
            && !is_escaped(text, candidate)
            && delimiter_hugs_its_text(text, candidate, true)
            && (marker != "*" || is_isolated_asterisk(text, candidate))
            && (!marker.starts_with('_') || underscore_delimiter_can_close(text, candidate, marker))
        {
            // A run of three stars closes **both** an inner emphasis and the outer strong:
            // `**bold *title***`. The outer strong must take the run's **last** two stars, leaving
            // the first to the inner construct, or the closing `**` would swallow the inner one and
            // the last star would be left visible as text. When the content holds no such inner
            // delimiter (`**a***`), the first two stars close the strong and the third is literal.
            if marker == "**" && text.as_bytes().get(candidate + 2) == Some(&b'*') {
                let inner = text[content_start..candidate]
                    .bytes()
                    .filter(|byte| *byte == b'*')
                    .count();
                if inner % 2 == 1 {
                    candidate += 1;
                    continue;
                }
            }
            return Some(candidate);
        }
        candidate += 1;
    }
    None
}

/// What a run inside another run is painted as. `*` inside `**` (and the reverse) is both, and a
/// single id cannot express that, so nesting reaches for the combined one (iteration 112, item 5).
fn nested_text_style(outer: TextStyleId, inner: TextStyleId) -> TextStyleId {
    match (outer, inner) {
        (TextStyleId::Strong, TextStyleId::Emphasis)
        | (TextStyleId::Emphasis, TextStyleId::Strong)
        | (TextStyleId::StrongEmphasis, TextStyleId::Emphasis | TextStyleId::Strong) => {
            TextStyleId::StrongEmphasis
        }
        (_, inner) => inner,
    }
}

fn is_isolated_asterisk(text: &str, offset: usize) -> bool {
    text.as_bytes().get(offset) == Some(&b'*')
        && !is_escaped(text, offset)
        && offset
            .checked_sub(1)
            .and_then(|previous| text.as_bytes().get(previous))
            != Some(&b'*')
        && text.as_bytes().get(offset + 1) != Some(&b'*')
}

/// Whether a `_` or `__` delimiter may open at `offset`.
///
/// CommonMark treats `_` differently from `*`: it cannot open inside a word, so `snake_case_name` is
/// one identifier and not an emphasis run (iteration 117, item 6). A single underscore also must not
/// take a byte from `__`, the same isolation rule the two asterisk spellings follow.
fn underscore_delimiter_can_open(text: &str, offset: usize, marker: &str) -> bool {
    let bytes = text.as_bytes();
    if marker == "_" {
        if bytes.get(offset) != Some(&b'_') {
            return false;
        }
        if offset
            .checked_sub(1)
            .and_then(|previous| bytes.get(previous))
            == Some(&b'_')
            || bytes.get(offset + 1) == Some(&b'_')
        {
            return false;
        }
    } else if marker == "__" {
        if !text[offset..].starts_with("__") {
            return false;
        }
        if offset
            .checked_sub(1)
            .and_then(|previous| bytes.get(previous))
            == Some(&b'_')
            || bytes.get(offset + 2) == Some(&b'_')
        {
            return false;
        }
    } else {
        return false;
    }
    !text
        .get(..offset)
        .and_then(|before| before.chars().next_back())
        .is_some_and(char::is_alphanumeric)
}

/// Whether a `_` or `__` delimiter may close at `offset`; the mirror of
/// [`underscore_delimiter_can_open`] for the byte after the marker.
fn underscore_delimiter_can_close(text: &str, offset: usize, marker: &str) -> bool {
    let bytes = text.as_bytes();
    if marker == "_" {
        if offset
            .checked_sub(1)
            .and_then(|previous| bytes.get(previous))
            == Some(&b'_')
            || bytes.get(offset + 1) == Some(&b'_')
        {
            return false;
        }
    } else if marker == "__" {
        if offset
            .checked_sub(1)
            .and_then(|previous| bytes.get(previous))
            == Some(&b'_')
            || bytes.get(offset + 2) == Some(&b'_')
        {
            return false;
        }
    } else {
        return false;
    }
    !text
        .get(offset + marker.len()..)
        .and_then(|after| after.chars().next())
        .is_some_and(char::is_alphanumeric)
}

/// Consume a backslash-escaped punctuation character as the literal it names (iteration 91, item
/// 10).
///
/// The backslash is **hidden**, not deleted: the visible text is the escaped character, and the
/// reader who puts the caret on it sees the backslash come back — the same reveal contract the
/// emphasis markers have. That is why the pair is pushed through
/// [`push_marker_or_hidden`] rather than as plain text: a hidden run keeps the source/visible
/// mapping, so a click on the escaped character lands on the right byte and the cache key
/// (`construct_end_at`) can name the pair.
fn project_escape(
    text: &str,
    base: usize,
    cursor: usize,
    default_style: TextStyleId,
    reveal: RevealMode,
    out: &mut Vec<VisualRun>,
) -> Option<usize> {
    let escaped = escaped_character(text, cursor)?;
    let end = cursor + 1 + escaped.len_utf8();
    let reveal_backslash = reveal.reveals(base + cursor, base + end);
    push_marker_or_hidden(out, text, cursor, cursor + 1, base, reveal_backslash);
    push_text(out, text, cursor + 1, end, base, default_style);
    Some(end)
}

fn next_special(text: &str, cursor: usize) -> Option<usize> {
    // The backslash is special (iteration 91, item 10): a plain-text run that swallowed one would
    // never reach `project_escape`, so `\*` would render as a backslash and then start emphasis.
    //
    // One byte pass, not twelve `find`s (iteration 105). This used to be
    // `["![[", "[[", "![", "[", "==", "%%", "$", "**", "~~", "`", "*", "\\"].filter_map(find).min()`,
    // which scans the rest of the line once **per needle** — twelve full scans of every line, for
    // every run the inline loop emits. On a 748 KB note that was 9.5 ms per keystroke, more than half
    // of the projection. The answer is the same one: the first byte at which any of those constructs
    // could begin. Every needle starts with one of the bytes below, and the two-byte constructs are
    // checked by looking at their second byte, so no position is reported that the twelve searches
    // would not have reported.
    let bytes = text.as_bytes();
    let mut at = cursor;
    while at < bytes.len() {
        let byte = bytes[at];
        match byte {
            // `_` is an emphasis delimiter since iteration 117, item 6.
            b'[' | b'$' | b'*' | b'_' | b'`' | b'\\' => return Some(at),
            // `![[` and `![` open an embed; `==`, `%%` and `~~` are two identical bytes. Both
            // questions are about the *next* byte, so they share one arm and one lookup.
            b'!' if bytes.get(at + 1) == Some(&b'[') => return Some(at),
            b'=' | b'%' | b'~' if bytes.get(at + 1) == Some(&byte) => return Some(at),
            _ => {}
        }
        at += 1;
    }
    None
}

/// Returns the inline Markdown construct ranges whose projection changes for `cursor`.
///
/// The editor uses this tiny current-line scan as a projection-cache key. Moving the caret inside
/// ordinary text therefore does not trigger O(document) reprojection, while crossing into/out of
/// a link, highlight, emphasis, code or wikilink does.
///
/// ## The scan is bounded by the line's markup, never by its payload
///
/// This runs **every frame**, before the cache is even consulted, so its cost has to be a function
/// of how much markup the caret's line holds — not of how long the line is. The first version
/// stepped one character at a time and asked [`construct_end_at`] at every byte, which on a note
/// holding a two-megabyte base64 image meant two million calls per frame and the editor fell under
/// 10 fps while the caret was on that line (iteration 109, measured).
///
/// Three rules make the cost independent of the payload:
///
/// 1. **Jump to the next opener.** Only nine bytes can begin a construct, so plain text — and the
///    base64 alphabet, which contains none of them but `=` — is skipped in one scan instead of one
///    call per character.
/// 2. **Jump over a finished construct.** A construct that ends at or before the caret cannot
///    contain it, and neither can anything inside it, so the scan resumes after it.
/// 3. **Walk into a body only when the body is Markdown.** A link target, an image payload, a code
///    span, a wikilink and a formula are projected as one run, so no caret position inside them can
///    reveal a nested construct. Emphasis and highlight are the opposite, and are walked.
///
/// An **image** never enters the key at all: since ADR-0249 a picture is caret-independent — its
/// source is shown only by the `</>` control, never by the caret — so a caret entering or leaving
/// one must not invalidate the projection. That is what keeps the 2 MB line free even on the frame
/// the caret arrives.
#[must_use]
pub fn inline_reveal_spans_at(
    source: &str,
    _reveal_line: usize,
    cursor: SourceOffset,
) -> Vec<std::ops::Range<SourceOffset>> {
    let cursor_byte = cursor.0.min(source.len());
    let line_start = source[..cursor_byte]
        .rfind('\n')
        .map_or(0, |index| index.saturating_add(1));
    let line_end = source[cursor_byte..]
        .find('\n')
        .map_or(source.len(), |offset| cursor_byte + offset);
    let Some(line) = source.get(line_start..line_end) else {
        return Vec::new();
    };
    let caret = cursor_byte - line_start;
    let mut spans = Vec::new();
    let mut offset = 0usize;
    while offset < line.len() && offset <= caret {
        let Some(opener) = next_construct_opener(line, offset) else {
            break;
        };
        offset = opener;
        // A construct has to start at or before the caret to contain it, so the scan is over.
        if offset > caret {
            break;
        }
        let Some(end) = construct_end_at(line, offset) else {
            offset += char_len_at(line, offset);
            continue;
        };
        let start_abs = line_start + offset;
        let end_abs = line_start + end;
        // The same edges [`RevealMode::reveals`] accepts: the end of a construct is a position
        // that touches it (iteration 90, item 5). If this key used `<` while the builder used
        // `<=`, a caret exactly at a closing marker would keep the previous projection and the
        // markers would stay hidden until some other edit invalidated it.
        let contains_caret = cursor_byte >= start_abs && cursor_byte <= end_abs;
        if contains_caret && !construct_is_caret_independent(line, offset) {
            spans.push(SourceOffset(start_abs)..SourceOffset(end_abs));
        }
        let opaque = construct_body_is_opaque(line, offset);
        if contains_caret && opaque {
            // Nothing inside an opaque body can be revealed on its own, and nothing after the
            // construct can contain a caret that is *inside* it — so the scan is over. This is the
            // case that matters: a caret in a two-megabyte payload is answered by the two scans
            // that found the construct's end, and by nothing else.
            if cursor_byte < end_abs {
                break;
            }
            offset = end;
            continue;
        }
        offset = if contains_caret {
            offset + char_len_at(line, offset)
        } else {
            end.max(offset + 1)
        };
    }
    spans.sort_by_key(|range| (range.start.0, range.end.0));
    spans.dedup();
    spans
}

/// The length of the character at `offset`, and `1` for an offset that is not a boundary.
fn char_len_at(text: &str, offset: usize) -> usize {
    text[offset..].chars().next().map_or(1, char::len_utf8)
}

/// Whether the byte at `offset` can begin an inline construct.
///
/// The set is the projection's own opener set (`\`, `%%`, `$`, `[[`, `![`, `[`, `==`, `**`, `~~`,
/// a backtick) as bytes, so the scan can skip plain text — including a base64 payload — without
/// asking [`construct_end_at`] at every position.
fn is_construct_opener(byte: u8) -> bool {
    matches!(
        byte,
        b'\\' | b'%' | b'$' | b'!' | b'[' | b'=' | b'*' | b'_' | b'~' | b'`'
    )
}

fn next_construct_opener(text: &str, from: usize) -> Option<usize> {
    text.as_bytes()
        .get(from..)?
        .iter()
        .position(|byte| is_construct_opener(*byte))
        .map(|relative| from + relative)
}

/// Whether nothing inside the construct that starts at `offset` can be revealed on its own.
///
/// The projection pushes each of these bodies as **one run**: a link's target, an image's payload,
/// a code span, a wikilink and a formula have no nested construct that a caret could reveal
/// separately. Emphasis, highlight and a comment are walked instead, because their bodies are
/// ordinary Markdown.
fn construct_body_is_opaque(text: &str, offset: usize) -> bool {
    let rest = &text[offset..];
    rest.starts_with("![")
        || rest.starts_with('[')
        || rest.starts_with('`')
        || rest.starts_with('$')
        || rest.starts_with("%%")
        || rest.starts_with('\\')
}

/// Whether a caret can never change how this construct is projected.
///
/// One construct has that property: an image. Since ADR-0249 a picture is drawn whatever the caret
/// is doing, and its source is revealed by the `</>` control alone, so an image span in the
/// projection key would only cause a full reprojection every time the caret crossed one — and a
/// note with a base64 picture is exactly the note that cannot afford it.
fn construct_is_caret_independent(text: &str, offset: usize) -> bool {
    text[offset..].starts_with("![")
}

fn construct_end_at(text: &str, cursor: usize) -> Option<usize> {
    // An escape is a construct for the cache key's purposes (iteration 91, item 10): the backslash
    // is hidden while the caret is away and shown while it touches the pair, so crossing it has to
    // invalidate the projection exactly as crossing an emphasis marker does.
    if let Some(escaped) = escaped_character(text, cursor) {
        return Some(cursor + 1 + escaped.len_utf8());
    }
    if text[cursor..].starts_with("%%") {
        let content_start = cursor + 2;
        return text[content_start..]
            .find("%%")
            .map(|relative| content_start + relative + 2);
    }
    if text[cursor..].starts_with('$') {
        let (open, marker) = if text[cursor..].starts_with("$$") {
            (2usize, "$$")
        } else {
            (1usize, "$")
        };
        let content_start = cursor + open;
        return text[content_start..]
            .find(marker)
            .map(|relative| content_start + relative + marker.len());
    }
    if text[cursor..].starts_with("![[") || text[cursor..].starts_with("[[") {
        let open = if text[cursor..].starts_with("![[") {
            3
        } else {
            2
        };
        let content_start = cursor + open;
        return text[content_start..]
            .find("]]")
            .map(|relative| content_start + relative + 2);
    }
    if text[cursor..].starts_with("![") || text[cursor..].starts_with('[') {
        let open = if text[cursor..].starts_with("![") {
            cursor + 2
        } else {
            cursor + 1
        };
        let label_close = open + text[open..].find("](")?;
        let target_start = label_close + 2;
        return Some(target_start + text[target_start..].find(')')? + 1);
    }
    for marker in ["==", "**", "__", "~~", "`", "*", "_"] {
        if !text[cursor..].starts_with(marker) {
            continue;
        }
        if is_escaped(text, cursor) {
            continue;
        }
        if marker == "*" && !is_isolated_asterisk(text, cursor) {
            continue;
        }
        if marker.starts_with('_') && !underscore_delimiter_can_open(text, cursor, marker) {
            continue;
        }
        let content_start = cursor + marker.len();
        if marker != "`" && !delimiter_hugs_its_text(text, content_start, false) {
            continue;
        }
        let Some(close) = find_closing_delimiter(text, content_start, marker) else {
            continue;
        };
        if close > content_start {
            return Some(close + marker.len());
        }
    }
    None
}

fn push_marker_or_hidden(
    out: &mut Vec<VisualRun>,
    text: &str,
    start: usize,
    end: usize,
    base: usize,
    reveal_markers: bool,
) {
    if start >= end {
        return;
    }
    if reveal_markers {
        push_text(out, text, start, end, base, TextStyleId::Dim);
    } else {
        out.push(VisualRun::Hidden {
            source: SourceOffset(base + start)..SourceOffset(base + end),
        });
    }
}

fn push_text(
    out: &mut Vec<VisualRun>,
    text: &str,
    start: usize,
    end: usize,
    base: usize,
    style: TextStyleId,
) {
    if start >= end {
        return;
    }
    out.push(VisualRun::Text {
        source: SourceOffset(base + start)..SourceOffset(base + end),
        text: text[start..end].to_owned(),
        style,
    });
}

#[cfg(test)]
mod cell_reveal_tests {
    use super::*;

    fn map(source: &str, reveal_line: usize, caret: Option<SourceOffset>) -> DisplayMap {
        build_display_map_with_source_mode(source, Revision(1), reveal_line, caret, false)
    }

    /// Iteration 106, item 3: a cell reveals its own emphasis markers when the caret touches them,
    /// and its neighbours stay collapsed. Before this every cell was projected with
    /// `RevealMode::inactive`, so `**bold**` in a table behaved unlike `**bold**` in a paragraph.
    #[test]
    fn a_cell_reveals_its_emphasis_markers_when_the_caret_touches_them() {
        let source = "| a | b |\n| --- | --- |\n| **bold** | *it* |\n";
        let collapsed = map(source, usize::MAX, None);
        let row = collapsed.blocks[2]
            .table_row
            .as_ref()
            .expect("a rendered row");
        assert_eq!(row.cells[0].text, "bold");

        // The caret inside `**bold**`: the whole construct reveals, exactly as `RevealMode` does for
        // prose — touching any byte of the construct shows both markers.
        let caret = SourceOffset(source.find("**bold**").expect("the bold cell") + 4);
        let revealed = map(source, 2, Some(caret));
        let row = revealed.blocks[2]
            .table_row
            .as_ref()
            .expect("a rendered row");
        assert_eq!(row.cells[0].text, "**bold**");
        assert_eq!(
            row.cells[1].text, "it",
            "the cell the caret is not in stays collapsed"
        );
        // The drawn text and the cell text are the same thing, which is what the renderer slices.
        let runs_text = visible_run_text(&revealed.blocks[2].runs);
        assert!(runs_text.contains("**bold**"));
    }

    /// The collapsed constructs of a cell stay collapsed in a revealed cell: `\|` and `<br>` are one
    /// glyph each, and iteration 105's atomic delete reads them as replacement/hidden runs.
    #[test]
    fn a_revealed_cell_keeps_the_collapsed_line_break_and_escape() {
        let source = "| a | b |\n| --- | --- |\n| x<br>y \\| z | w |\n";
        let caret = SourceOffset(source.find('x').expect("the cell"));
        let map = map(source, 2, Some(caret));
        let row = map.blocks[2].table_row.as_ref().expect("a rendered row");
        assert_eq!(
            row.cells[0].text, "x\ny | z",
            "the tag is still one line break and the escape still one pipe"
        );
        assert!(
            map.blocks[2]
                .runs
                .iter()
                .any(|run| matches!(run, VisualRun::Replacement { .. })),
            "the `<br>` tag must stay a replacement run: {:?}",
            map.blocks[2].runs
        );
    }
}

/// The projection's one exception to "a caret on a line reveals its Markdown" (ADR-0249).
///
/// A picture is not prose. Revealing a `data:` payload puts a multi-megabyte string through
/// projection, preparation and shaping on every frame the caret is on the row — the reader's "two
/// frames per second while the caret is on a pasted picture" — and revealing a file image replaces
/// the picture with a link the reader did not ask for. The rule is asserted here, in the module
/// that owns it, because the app's render path cannot test it: by the time the renderer runs, the
/// projection has already decided.
#[cfg(test)]
mod image_reveal_tests {
    use super::*;

    /// A two-megabyte payload, which is the size the reader pasted.
    const PAYLOAD_BYTES: usize = 2 * 1024 * 1024;

    fn data_line() -> String {
        format!("![](data:image/png;base64,{})", "A".repeat(PAYLOAD_BYTES))
    }

    fn run_text(run: &VisualRun) -> Option<&str> {
        match run {
            VisualRun::Text { text, .. } => Some(text),
            VisualRun::Replacement { label, .. } | VisualRun::Image { label, .. } => Some(label),
            VisualRun::Hidden { .. } | VisualRun::HiddenHighlight { .. } => None,
        }
    }

    fn assert_no_payload_in_the_runs(block: &VisualBlock) {
        for run in &block.runs {
            let Some(text) = run_text(run) else { continue };
            assert!(
                !text.contains("base64"),
                "a payload reached a visual run, so every frame would shape it: {run:?}"
            );
        }
        assert!(
            block.visible_text().len() <= 128,
            "the row's visible text is the picture, not its bytes: {} bytes",
            block.visible_text().len()
        );
    }

    /// The caret on the line does **not** reveal a `data:` payload; the row stays one picture.
    #[test]
    fn a_data_image_stays_collapsed_while_the_caret_is_on_its_line() {
        let source = format!("intro\n{}\ntail\n", data_line());
        let caret = SourceOffset(source.find("data:").expect("the payload"));
        let map = build_display_map_with_cursor(&source, Revision(1), 1, Some(caret));
        let block = &map.blocks[1];
        assert_no_payload_in_the_runs(block);
        assert_eq!(block.visible_text(), "IMAGE");
        let image = block
            .runs
            .iter()
            .find_map(|run| match run {
                VisualRun::Image {
                    source,
                    target,
                    content_key,
                    ..
                } => Some((source.clone(), target.clone(), *content_key)),
                _ => None,
            })
            .expect("the row is still one image run");
        // The construct and the target keep their own source ranges, so the renderer can resolve
        // the picture and place the caret at either edge without ever holding the payload.
        assert_eq!(&source[image.0.start.0..image.0.end.0], data_line());
        assert!(source[image.1.start.0..image.1.end.0].starts_with("data:image/png;base64,"));
        assert!(
            image.2.is_some(),
            "a data URI carries its own content key, which is what the image cache is keyed by"
        );
    }

    /// The rule is **every** picture, not only a base64 one (ADR-0249).
    ///
    /// The caret used to reveal an image's Markdown — the generic "a caret on a line shows the
    /// syntax it is standing in" rule. For a picture that gesture is wrong twice over: the row
    /// replaces the picture the reader asked to see with a link, and on a pasted payload it puts
    /// megabytes through projection on every frame. The source is the `</>` control's business.
    #[test]
    fn a_file_image_never_reveals_its_source_under_the_caret() {
        let source = "intro\n![](media/photo.png)\ntail\n";
        let caret = SourceOffset(source.find("media/").expect("the target"));
        let map = build_display_map_with_cursor(source, Revision(1), 1, Some(caret));
        assert_eq!(
            map.blocks[1].visible_text(),
            "IMAGE · media/photo.png",
            "the row still paints the picture, not its link"
        );
        assert!(
            map.blocks[1]
                .runs
                .iter()
                .any(|run| matches!(run, VisualRun::Image { .. })),
            "a picture is one image run whatever the caret is doing: {:?}",
            map.blocks[1].runs
        );
    }

    /// A wikilink embed is a picture too, caret-independent since iteration 129.
    ///
    /// The `![[…]]` path used to fall through to wikilink source whenever the caret touched the
    /// construct, even though `![](…)` had been caret-independent since ADR-0249. The new Obsidian
    /// Live Preview keeps the picture while editing; source is the `</>` control's business.
    #[test]
    fn a_wikilink_embed_stays_an_image_while_the_caret_is_on_its_line() {
        let source =
            "intro\n![[media/project_schoolboy_starlink/comms_stage2_snr_lora_qam.svg]]\ntail\n";
        let target = "media/project_schoolboy_starlink/comms_stage2_snr_lora_qam.svg";
        for needle in [target, "![[", "]]"] {
            let caret = SourceOffset(source.find(needle).expect("caret position"));
            let map = build_display_map_with_cursor(source, Revision(1), 1, Some(caret));
            let block = &map.blocks[1];
            assert_eq!(
                block.visible_text(),
                format!("IMAGE · {target}"),
                "the wikilink embed stays one picture at caret {needle:?}: {:?}",
                block.runs
            );
            let (construct, image_target) = block
                .runs
                .iter()
                .find_map(|run| match run {
                    VisualRun::Image { source, target, .. } => {
                        Some((source.clone(), target.clone()))
                    }
                    _ => None,
                })
                .expect("the embed is an image run");
            assert_eq!(
                &source[construct.start.0..construct.end.0],
                format!("![[{target}]]")
            );
            assert_eq!(&source[image_target.start.0..image_target.end.0], target);
            assert!(
                inline_reveal_spans_at(source, 1, caret).is_empty(),
                "a picture never enters the caret reveal key"
            );
        }
    }

    /// Source mode shows raw Markdown only: a wikilink embed is text there, not a picture.
    /// This matches Obsidian's Source mode, where images are not rendered (`show_source`).
    #[test]
    fn source_mode_shows_a_wikilink_embed_as_source() {
        let source = "![[media/photo.svg]]\n";
        let map = build_display_map_with_source_mode(source, Revision(1), 0, None, true);
        assert_eq!(map.blocks[0].visible_text(), "![[media/photo.svg]]");
        assert!(
            !map.blocks[0]
                .runs
                .iter()
                .any(|run| matches!(run, VisualRun::Image { .. })),
            "source mode has no pictures at all"
        );
    }

    /// The cache key ignores pictures entirely, and that is the fix for the 2 fps note.
    ///
    /// A caret on the image line used to make the key change, which reprojected the whole document;
    /// and computing the key itself walked the line one character at a time. Both are asserted here
    /// without a clock: the key is empty on an image line, and a 2 MB payload costs a bounded
    /// number of scans rather than two million calls.
    #[test]
    fn an_image_is_not_part_of_the_reveal_key() {
        let source = format!("intro\n{}\ntail\n", data_line());
        let inside = SourceOffset(source.find("base64").expect("the payload"));
        assert!(
            inline_reveal_spans_at(&source, 1, inside).is_empty(),
            "a picture never changes the projection, so it never enters the cache key"
        );
        // A caret anywhere on the same line agrees with one anywhere else: no key, no reprojection.
        let at_end = SourceOffset(source.find("\ntail").expect("the line end"));
        assert!(inline_reveal_spans_at(&source, 1, at_end).is_empty());

        // The constructs that *do* reveal still enter the key, and nesting still produces both.
        let nested = "**bold `code` end**";
        let caret = SourceOffset(nested.find("code").expect("the code span"));
        let spans = inline_reveal_spans_at(nested, 0, caret);
        assert_eq!(spans.len(), 2, "bold and the code inside it: {spans:?}");
        assert_eq!(spans[0], SourceOffset(0)..SourceOffset(nested.len()));
        let link = "a [label](https://example.test) b";
        let caret = SourceOffset(link.find("example").expect("the target"));
        assert_eq!(
            inline_reveal_spans_at(link, 0, caret),
            vec![SourceOffset(2)..SourceOffset(link.len() - 2)]
        );
    }

    /// A payload line is answered in a bounded number of scans, not one call per character.
    ///
    /// Wall-clock, so it is a release-only ceiling like the projection budget: `cargo test` runs
    /// unoptimised. 8 ms is one half of a frame at 60 Hz, which leaves the rest of the frame its
    /// budget — the number is a ceiling with a wide margin, and the minimum of several runs is the
    /// measurement.
    #[test]
    #[ignore = "wall-clock budget: run in release, see docs/working/inkvault-iteration-109-worklog.md"]
    fn the_reveal_key_of_a_two_megabyte_line_stays_inside_a_frame() {
        let source = format!("intro\n{}\ntail\n", data_line());
        let caret = SourceOffset(source.find("base64").expect("the payload"));
        let mut best = std::time::Duration::from_secs(u64::MAX);
        for _ in 0..5 {
            let started = std::time::Instant::now();
            let spans = inline_reveal_spans_at(&source, 1, caret);
            best = best.min(started.elapsed());
            assert!(spans.is_empty());
        }
        assert!(
            best.as_millis() < 8,
            "the reveal key of a 2 MB line took {best:?}; it runs on every frame"
        );
    }

    /// Reading the whole document as source is the one path allowed to pay for the payload.
    ///
    /// The reader asked for the bytes; there is no picture in that mode, so the bytes are what the
    /// row must show. The rule is asserted rather than assumed because it is the *only* path that
    /// can still put a megabyte through shaping, and the report says so.
    #[test]
    fn reading_the_document_as_source_reveals_the_payload() {
        let source = format!("{}\n", data_line());
        let map = build_display_map_with_source_mode(source.as_str(), Revision(1), 0, None, true);
        assert!(
            map.blocks[0].visible_text().contains("base64"),
            "source mode shows the source"
        );
        assert!(
            !map.blocks[0]
                .runs
                .iter()
                .any(|run| matches!(run, VisualRun::Image { .. })),
            "a document read as source has no pictures at all"
        );
    }

    /// The projection is O(payload) once per edit, not once per frame — and it stays inside one
    /// frame for a two-megabyte payload.
    ///
    /// This is a wall-clock assertion, so it is stated as a ceiling with a wide margin and it is
    /// `#[ignore]`d: `cargo test` runs unoptimised, where the same work costs an order of magnitude
    /// more, and a timing test that fails on a loaded CI machine teaches nobody anything. Run it
    /// with `cargo test -p inkvault-core --release -- --ignored`.
    ///
    /// The **minimum** of several runs is the measurement, not the mean: a scheduler that takes the
    /// core away mid-projection says nothing about the projection, and every machine this runs on
    /// has such moments.
    #[test]
    #[ignore = "wall-clock budget: run in release, see docs/working/inkvault-iteration-109-worklog.md"]
    fn projecting_a_two_megabyte_payload_stays_within_one_frame() {
        let source = format!("intro\n{}\ntail\n", data_line());
        let caret = SourceOffset(source.find("data:").expect("the payload"));
        let mut best = std::time::Duration::from_secs(u64::MAX);
        for _ in 0..5 {
            let started = std::time::Instant::now();
            let map = build_display_map_with_cursor(&source, Revision(1), 1, Some(caret));
            best = best.min(started.elapsed());
            assert_eq!(map.blocks[1].visible_text(), "IMAGE");
        }
        assert!(
            best.as_millis() < 16,
            "one projection of a 2 MB image line took {best:?}, which is a whole frame"
        );
    }
}
