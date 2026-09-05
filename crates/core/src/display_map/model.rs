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
    pub blocks: Vec<VisualBlock>,
}
