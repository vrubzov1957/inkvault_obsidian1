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
    Replacement {
        source: Range<SourceOffset>,
        label: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisualBlock {
    pub source: Range<SourceOffset>,
    pub line_index: usize,
    pub raw_reveal: bool,
    pub code_block: Option<CodeBlockPart>,
    /// Normalized fenced-code info-string language, propagated to every line in the block.
    pub code_language: Option<String>,
    /// Source byte where list item content begins after indentation, marker, and optional task box.
    /// Presentation uses this as a hanging-indent anchor for soft-wrapped list paragraphs.
    pub list_content_start: Option<SourceOffset>,
    /// Source range of `[ ]` / `[x]` / `[X]` for task-list rows.
    pub task_marker: Option<Range<SourceOffset>>,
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
                VisualRun::Hidden { .. } => {}
                VisualRun::Replacement { label, .. } => out.push_str(label),
            }
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct DisplayMap {
    pub revision: Revision,
    pub reveal_line: usize,
    pub blocks: Vec<VisualBlock>,
}
