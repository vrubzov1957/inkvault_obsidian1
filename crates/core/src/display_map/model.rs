use crate::{Revision, SourceOffset};
use std::ops::Range;
use std::sync::Arc;

/// The label the projection substitutes for a collapsed unordered-list marker (`- `, `* `, `+ `).
///
/// One spelling shared by the projection that produces it and the app that styles it: the app keys
/// the accent [`TextStyleId::ListMarker`] off this exact label, so a second literal on either side
/// would let the bullet silently lose its colour.
pub const LIST_BULLET_LABEL: &str = "• ";

/// Whether a collapsed unordered-list marker is drawn as [`LIST_BULLET_LABEL`] or kept as the
/// literal `- ` / `* ` / `+ ` the note contains.
///
/// A **compile-time** switch, deliberately not a setting (iteration 86, item 2). The substitution is
/// a presentation choice of the whole editor, not a per-vault preference, and it has a cost the
/// reader can see: a `Replacement` run is one visible token standing for two source bytes, so the
/// marker cannot be selected from its left edge — a drag that starts on it does not extend, because
/// there is no byte to the left of the token to anchor on. With the constant off the marker is
/// ordinary text carrying [`TextStyleId::ListMarker`], so it is accented exactly as the bullet was
/// and selects like any other character.
///
/// Off is the reader's choice for iteration 86. Flipping it back is this one line, and every
/// consumer — the projection, the app's styling, the hit-test and the tests — follows it.
pub const LIST_BULLET_SUBSTITUTION: bool = false;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextStyleId {
    Body,
    Heading1,
    Heading2,
    Heading3,
    Heading,
    Strong,
    Emphasis,
    /// `**bold _and_ italic**` (`***text***`, or italic nested inside strong). A style of its own
    /// because [`TextStyleId`] is a single value per run: the emphasis run inside a strong run has to
    /// carry both weights or it would silently drop the outer one (iteration 112, item 5).
    StrongEmphasis,
    Strike,
    Code,
    Link,
    Quote,
    Dim,
    /// A Markdown list bullet: the literal `*`/`-`/`+` while the line is active, and the `•` the
    /// projection substitutes for it when the line is collapsed. Its own id (rather than `Dim`) so
    /// the reader can see the bullet in the theme's accent, the way Sublime Text marks a list
    /// marker, without dragging the quote/marker grey along with it (iteration 73).
    ListMarker,
    /// A line of the note's leading YAML frontmatter block — the note's *annotation*, not its prose
    /// (iteration 97, item 1).
    ///
    /// Its own id rather than `Dim` because three things have to agree about it and only one of them
    /// is a colour: the block is drawn in the code font (metadata is machine text, and Obsidian sets
    /// it that way), its `---` delimiters are **not** a thematic rule even though the characters are
    /// identical, and nothing inside it is Markdown — a `#` in YAML is a comment, not a heading. An
    /// id is what lets the app answer all three in one place instead of re-deriving "is this the
    /// first block" from the text.
    Frontmatter,
    /// A LaTeX formula's content, between its `$…$` / `$$…$$` delimiters (iteration 98, item 8).
    ///
    /// Its own id rather than `Code`: a formula is drawn in the code font — it is machine text, not
    /// prose — but it is not a code span, and the `$` markers are hidden the way every other
    /// construct's markers are. Sharing `Code` would also make the editor's "is this whole row code"
    /// logic claim a formula row.
    Math,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CodeBlockPart {
    OpeningFence,
    Body,
    ClosingFence,
}

/// Compact content identity computed while the DisplayMap already scans an embedded image target.
/// Keeping it in the projection avoids re-hashing multi-megabyte data URIs in the paint path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EmbeddedImageContentKey {
    pub hash_a: u64,
    pub hash_b: u64,
    pub len: usize,
}

/// The one identity function for image content, shared by the projection and by the app.
///
/// The projection hashes a `data:` target because that payload *is* the content. A file or URL
/// target is only an address, and the same address means different files in different notes — so
/// the app hashes the **resolved** identity (absolute path or URL) through this same function
/// instead of reusing the projection's answer. One hash means one cache key space.
#[must_use]
pub fn image_content_key(target: &str) -> EmbeddedImageContentKey {
    // Two independent deterministic streams are enough for an in-process derived-cache identity.
    let mut hash_a = 0xcbf2_9ce4_8422_2325_u64;
    let mut hash_b = 0x9e37_79b9_7f4a_7c15_u64;
    for byte in target.bytes() {
        hash_a ^= u64::from(byte);
        hash_a = hash_a.wrapping_mul(0x0000_0100_0000_01b3);
        hash_b ^= u64::from(byte).wrapping_add(0x517c_c1b7_2722_0a95);
        hash_b = hash_b.rotate_left(11).wrapping_mul(0x94d0_49bb_1331_11eb);
    }
    EmbeddedImageContentKey {
        hash_a,
        hash_b,
        len: target.len(),
    }
}

/// One line that is nothing but a LaTeX formula (`$…$` or `$$…$$`).
///
/// The projection records the formula rather than its rendered pixels because typesetting belongs
/// to the presentation layer: the map stays a pure text projection, and the app can cache one
/// picture per formula without giving the core a raster dependency (iteration 102, item 9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisualFormula {
    pub latex: String,
    /// `$$…$$` — the display style TeX uses for a formula set on its own line.
    pub display: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VisualRun {
    Text {
        source: Range<SourceOffset>,
        text: String,
        style: TextStyleId,
    },
    Hidden {
        source: Range<SourceOffset>,
    },
    /// Zero-width semantic boundary around `==highlight==` content. Presentation toggles the
    /// Obsidian-style background at these markers independently from raw delimiter visibility.
    HiddenHighlight {
        source: Range<SourceOffset>,
    },
    Replacement {
        source: Range<SourceOffset>,
        label: String,
    },
    /// Collapsed Markdown image. `target` points at the source bytes inside `(...)` / wiki target
    /// so large `data:image/...;base64,...` payloads are not duplicated in the projection.
    Image {
        source: Range<SourceOffset>,
        target: Range<SourceOffset>,
        label: String,
        /// Present for embedded `data:image/...` targets. Generated during projection so render
        /// frames do not rescan the payload just to address the decoded-image cache.
        content_key: Option<EmbeddedImageContentKey>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkdownTableAlignment {
    Default,
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkdownTableRowKind {
    Header,
    Separator,
    Body,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownTableCell {
    pub source: Range<SourceOffset>,
    pub text: String,
    /// Where this cell's text sits inside its row's visible text.
    ///
    /// A rendered row draws its cells, so the projection hides the pipes and the padding between
    /// them and the row's visible text is exactly the cells' texts concatenated. This is the range
    /// of it that one cell owns, and it is recorded by the projection because that is where the
    /// source→visible mapping exists: a cell holding `**bold**` draws four bytes fewer than it
    /// holds, so a caller that sliced the row by the cell's own text length would be wrong by
    /// exactly the hidden markers. `&block.visible_text()[cell.visible.clone()] == cell.text` holds
    /// for every cell of every rendered row.
    pub visible: Range<usize>,
    pub alignment: MarkdownTableAlignment,
}

/// One piece of a table cell for column measurement (iteration 126).
///
/// Plain text is measured as shaped; an inline formula is kept separately so the renderer can
/// substitute the rendered-width placeholder instead of reserving the LaTeX source width.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkdownTableMetricPart {
    Text(String),
    Math(String),
}

/// The two content widths one column contributes to the automatic table layout, expressed as the
/// strings that represent them.
///
/// They are kept as text rather than as pixels because the projection has no font: the renderer
/// measures each string once with the active text system, which keeps the result exact for the
/// user's typography instead of guessing from character counts. See
/// [`crate::display_map::table`] for how the measured pair turns into a width.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarkdownTableColumn {
    /// Longest run the cell cannot break inside — the CSS *min-content* proxy.
    pub longest_token: String,
    /// Widest cell in the column — the CSS *max-content* proxy.
    pub longest_cell: String,
    /// Every cell's metric parts in row order, so the renderer can measure formula cells with
    /// rendered widths instead of source text (iteration 126). Empty for legacy fixtures.
    pub metric_cells: Vec<Vec<MarkdownTableMetricPart>>,
}

/// Table-level column metrics shared by every row of one rendered Markdown table.
///
/// Column widths are a property of the whole table: all rows must agree, so no single row's
/// projection can decide them, and the renderer cannot derive them from the rows it happens to have
/// materialized either — a table scrolled so that only its body is visible must still lay out
/// exactly like the same table with its header on screen. The projection therefore computes these
/// once per table and every row of that table carries a clone of the same `Arc`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarkdownTableColumns {
    pub columns: Vec<MarkdownTableColumn>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownTableRow {
    pub kind: MarkdownTableRowKind,
    /// Identity of the semantic table this row belongs to. Rows of one table share it, which is what
    /// lets the projection group them when resolving [`Self::columns`].
    pub group: usize,
    pub cells: Vec<MarkdownTableCell>,
    /// Column metrics for the whole table. Shared with every other row of the same table.
    pub columns: Arc<MarkdownTableColumns>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisualBlock {
    pub source: Range<SourceOffset>,
    pub line_index: usize,
    pub raw_reveal: bool,
    pub code_block: Option<CodeBlockPart>,
    /// One-based line number inside a fenced code body. Fence rows are unnumbered.
    pub code_line_number: Option<usize>,
    /// Normalized fenced-code info-string language, propagated to every line in the block.
    pub code_language: Option<String>,
    /// Source byte where list item content begins after indentation, marker, and optional task box.
    /// Presentation uses this as a hanging-indent anchor for soft-wrapped list paragraphs.
    pub list_content_start: Option<SourceOffset>,
    /// Source range of `[ ]` / `[x]` / `[X]` for task-list rows.
    pub task_marker: Option<Range<SourceOffset>>,
    /// Parsed table-row metadata for rendered Markdown tables. Editing mode exposes this only
    /// while the caret is outside the table; entering any row reveals the whole table as source.
    pub table_row: Option<MarkdownTableRow>,
    /// Present when the line is exactly one formula and the source is collapsed. The runs still
    /// describe the formula as text, so the caret, selection, hit-testing and clipboard keep working;
    /// this field only tells the renderer that the row may draw a typeset picture instead.
    pub formula: Option<VisualFormula>,
    pub block_style: TextStyleId,
    pub runs: Vec<VisualRun>,
}

impl VisualBlock {
    #[must_use]
    pub fn visible_text(&self) -> String {
        let mut out = String::new();
        for run in &self.runs {
            match run {
                VisualRun::Text { text, .. } => out.push_str(text),
                VisualRun::Hidden { .. } | VisualRun::HiddenHighlight { .. } => {}
                VisualRun::Replacement { label, .. } => out.push_str(label),
                VisualRun::Image { label, .. } => out.push_str(label),
            }
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct DisplayMap {
    pub revision: Revision,
    pub reveal_line: usize,
    /// Number of physical source lines represented by this projection.
    ///
    /// Editing mode normally has one visual block per physical source line. Reading mode may
    /// collapse CommonMark soft line breaks so several source lines share one visual block. Keep
    /// the source-line cardinality explicit so navigation chrome (scrollbar/minimap/session
    /// anchors) can stay tied to the document instead of whichever presentation happens to be
    /// active.
    pub source_line_count: usize,
    pub blocks: Vec<VisualBlock>,
}

impl DisplayMap {
    /// Resolve a physical source line to the visual block that presents it.
    #[must_use]
    pub fn block_index_for_source_line(&self, source_line: usize) -> Option<usize> {
        if self.blocks.is_empty() {
            return None;
        }
        let upper = self
            .blocks
            .partition_point(|block| block.line_index <= source_line);
        Some(upper.saturating_sub(1).min(self.blocks.len() - 1))
    }

    /// Return the physical source-line interval covered by one visual block.
    #[must_use]
    pub fn source_line_range_for_block(&self, block_index: usize) -> Option<Range<usize>> {
        let block = self.blocks.get(block_index)?;
        let source_line_count = self.source_line_count.max(1);
        let start = block.line_index.min(source_line_count - 1);
        let next_start = self
            .blocks
            .get(block_index + 1)
            .map_or(source_line_count, |next| next.line_index);
        let end = next_start.max(start + 1).min(source_line_count);
        Some(start..end)
    }
}
