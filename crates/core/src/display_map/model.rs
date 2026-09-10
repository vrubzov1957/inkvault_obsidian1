use crate::{Revision, SourceOffset};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextStyleId {
    Body,
    Heading1,
    Heading2,
    Heading3,
    Heading,
    Strong,
    Emphasis,
    Strike,
    Code,
    Link,
    Quote,
    Dim,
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
    pub alignment: MarkdownTableAlignment,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownTableRow {
    pub kind: MarkdownTableRowKind,
    pub cells: Vec<MarkdownTableCell>,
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
