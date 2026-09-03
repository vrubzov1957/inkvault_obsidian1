use crate::{Revision, SourceOffset};
use serde::{Deserialize, Serialize};
use std::ops::Range;
use tree_sitter_md::MarkdownTree;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyntaxKind {
    Document,
    Heading,
    Paragraph,
    Emphasis,
    Strong,
    Strikethrough,
    InlineCode,
    CodeBlock,
    Link,
    Image,
    List,
    ListItem,
    TaskMarker,
    BlockQuote,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyntaxSpan {
    pub range: Range<SourceOffset>,
    pub kind: SyntaxKind,
    pub node_kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyntaxSnapshot {
    pub revision: Revision,
    pub spans: Vec<SyntaxSpan>,
}

impl SyntaxSnapshot {
    #[must_use]
    pub fn from_tree(revision: Revision, tree: &MarkdownTree) -> Self {
        let mut spans = Vec::new();
        let mut cursor = tree.walk();
        loop {
            let node = cursor.node();
            if node.is_named() {
                spans.push(SyntaxSpan {
                    range: SourceOffset(node.start_byte())..SourceOffset(node.end_byte()),
                    kind: map_kind(node.kind()),
                    node_kind: node.kind().to_owned(),
                });
            }
            if cursor.goto_first_child() {
                continue;
            }
            loop {
                if cursor.goto_next_sibling() {
                    break;
                }
                if !cursor.goto_parent() {
                    return Self { revision, spans };
                }
            }
        }
    }
}

fn map_kind(kind: &str) -> SyntaxKind {
    let k = kind.to_ascii_lowercase();
    if k.contains("heading") {
        SyntaxKind::Heading
    } else if k.contains("fenced_code") || k.contains("code_block") {
        SyntaxKind::CodeBlock
    } else if k.contains("code_span") {
        SyntaxKind::InlineCode
    } else if k.contains("strong") {
        SyntaxKind::Strong
    } else if k.contains("strikethrough") {
        SyntaxKind::Strikethrough
    } else if k.contains("emphasis") {
        SyntaxKind::Emphasis
    } else if k.contains("image") {
        SyntaxKind::Image
    } else if k.contains("link") {
        SyntaxKind::Link
    } else if k.contains("task") {
        SyntaxKind::TaskMarker
    } else if k.contains("list_item") {
        SyntaxKind::ListItem
    } else if k.contains("list") {
        SyntaxKind::List
    } else if k.contains("quote") {
        SyntaxKind::BlockQuote
    } else if k.contains("paragraph") {
        SyntaxKind::Paragraph
    } else if k == "document" {
        SyntaxKind::Document
    } else {
        SyntaxKind::Other
    }
}
