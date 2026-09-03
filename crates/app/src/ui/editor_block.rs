use crate::ui::shell::{ACCENT, BG_CODE, BG_SELECTED, CODE, LINK, TEXT, TEXT_MUTED};
use gpui::{FontStyle, FontWeight, HighlightStyle, Hsla, Rgba};
use inkvault_core::{
    SourceOffset,
    display_map::{TextStyleId, VisualBlock, VisualRun},
};
use std::ops::Range;

const CARET_GLYPH: &str = "\u{200a}";

#[derive(Clone, Debug, Default)]
pub struct BlockDecorations {
    pub selection: Option<Range<SourceOffset>>,
    pub caret: Option<SourceOffset>,
    pub caret_visible: bool,
}

pub struct PreparedBlock {
    pub text: String,
    pub highlights: Vec<(Range<usize>, HighlightStyle)>,
    pub primary_style: TextStyleId,
    pub is_rule: bool,
    pub is_blank: bool,
    pub is_hidden_only: bool,
    pub is_code: bool,
}

#[must_use]
pub fn color(style: TextStyleId) -> Rgba {
    match style {
        TextStyleId::Code => CODE,
        TextStyleId::Link | TextStyleId::Heading2 | TextStyleId::Heading3 => LINK,
        TextStyleId::Dim | TextStyleId::Quote => TEXT_MUTED,
        TextStyleId::Strong | TextStyleId::Emphasis | TextStyleId::Strike => ACCENT,
        TextStyleId::Heading1 | TextStyleId::Heading | TextStyleId::Body => TEXT,
    }
}

#[must_use]
pub fn font_px(style: TextStyleId) -> f32 {
    match style {
        TextStyleId::Heading1 => 28.0,
        TextStyleId::Heading2 => 22.0,
        TextStyleId::Heading3 | TextStyleId::Heading => 19.0,
        TextStyleId::Code => 16.0,
        _ => 17.0,
    }
}

#[must_use]
pub fn line_height_px(style: TextStyleId) -> f32 {
    match style {
        TextStyleId::Heading1 => 38.0,
        TextStyleId::Heading2 => 32.0,
        TextStyleId::Heading3 | TextStyleId::Heading => 29.0,
        TextStyleId::Code => 25.0,
        _ => 29.0,
    }
}

#[must_use]
pub fn prepare(block: &VisualBlock, decorations: &BlockDecorations) -> PreparedBlock {
    let mut visible_text_runs = block.runs.iter().filter_map(|run| match run {
        VisualRun::Text { text, style, .. } if !text.is_empty() => Some(*style),
        _ => None,
    });
    let first_visible_style = visible_text_runs.next();
    let all_visible_text_is_code = first_visible_style == Some(TextStyleId::Code)
        && visible_text_runs.all(|style| style == TextStyleId::Code);
    let primary_style = if block.code_block.is_some() {
        TextStyleId::Code
    } else {
        block.block_style
    };

    let has_source_content = block.source.start != block.source.end;
    let has_visible_run = block.runs.iter().any(|run| match run {
        VisualRun::Text { text, .. } => !text.is_empty(),
        VisualRun::Replacement { label, .. } => !label.is_empty(),
        VisualRun::Hidden { .. } => false,
    });

    let mut text = String::new();
    let mut highlights = Vec::new();
    let mut caret_byte = None;
    for run in &block.runs {
        let (value, style, source_range) = match run {
            VisualRun::Text {
                source,
                text,
                style,
            } => (text.as_str(), *style, Some(source.clone())),
            VisualRun::Hidden { .. } => continue,
            VisualRun::Replacement { label, .. } => (label.as_str(), TextStyleId::Dim, None),
        };
        let start = text.len();
        text.push_str(value);
        let end = text.len();
        if start == end {
            continue;
        }

        let mut highlight = HighlightStyle {
            color: Some(Hsla::from(color(style))),
            ..Default::default()
        };
        if matches!(style, TextStyleId::Strong) {
            highlight.font_weight = Some(FontWeight::BOLD);
        }
        if matches!(style, TextStyleId::Emphasis) {
            highlight.font_style = Some(FontStyle::Italic);
        }
        if style == TextStyleId::Code && !all_visible_text_is_code {
            highlight.background_color = Some(Hsla::from(BG_CODE));
        }
        if matches!(
            style,
            TextStyleId::Heading1
                | TextStyleId::Heading2
                | TextStyleId::Heading3
                | TextStyleId::Heading
        ) {
            highlight.font_weight = Some(FontWeight::BOLD);
        }
        highlights.push((start..end, highlight));

        if let Some(source_range) = source_range {
            if let Some(selection) = &decorations.selection {
                let selection_start = selection.start.0.max(source_range.start.0);
                let selection_end = selection.end.0.min(source_range.end.0);
                if selection_start < selection_end
                    && source_range.end.0.saturating_sub(source_range.start.0) == value.len()
                {
                    highlights.push((
                        start + selection_start - source_range.start.0
                            ..start + selection_end - source_range.start.0,
                        HighlightStyle {
                            background_color: Some(Hsla::from(BG_SELECTED)),
                            ..Default::default()
                        },
                    ));
                }
            }
            if caret_byte.is_none()
                && source_range.end.0.saturating_sub(source_range.start.0) == value.len()
                && decorations.caret.is_some_and(|caret| {
                    caret.0 >= source_range.start.0 && caret.0 <= source_range.end.0
                })
            {
                let caret = decorations.caret.expect("checked above");
                caret_byte = Some(start + caret.0 - source_range.start.0);
            }
        }
    }

    if caret_byte.is_none()
        && decorations.caret == Some(block.source.end)
        && block.raw_reveal
        && text.len() == block.source.end.0.saturating_sub(block.source.start.0)
    {
        caret_byte = Some(text.len());
    }
    if text.is_empty() && decorations.caret == Some(block.source.start) {
        caret_byte = Some(0);
    }
    if let Some(caret_byte) = caret_byte {
        insert_caret(
            &mut text,
            &mut highlights,
            caret_byte,
            decorations.caret_visible,
        );
    }

    let trimmed = text.trim();
    PreparedBlock {
        is_rule: !block.raw_reveal && matches!(trimmed, "---" | "***" | "___"),
        is_blank: text.is_empty() && (!has_source_content || !has_visible_run),
        is_hidden_only: has_source_content && text.is_empty() && !has_visible_run,
        is_code: block.code_block.is_some(),
        text,
        highlights,
        primary_style,
    }
}

fn insert_caret(
    text: &mut String,
    highlights: &mut Vec<(Range<usize>, HighlightStyle)>,
    caret_byte: usize,
    visible: bool,
) {
    let caret_byte = caret_byte.min(text.len());
    text.insert_str(caret_byte, CARET_GLYPH);
    let width = CARET_GLYPH.len();
    for (range, _) in highlights.iter_mut() {
        if range.start >= caret_byte {
            range.start += width;
            range.end += width;
        } else if range.end > caret_byte {
            range.end += width;
        }
    }
    if visible {
        highlights.push((
            caret_byte..caret_byte + width,
            HighlightStyle {
                background_color: Some(Hsla::from(TEXT)),
                color: Some(Hsla::from(TEXT)),
                ..Default::default()
            },
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::display_map::{CodeBlockPart, VisualBlock};

    #[test]
    fn inline_code_does_not_turn_the_entire_paragraph_into_a_code_block() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(12),
            line_index: 0,
            raw_reveal: false,
            code_block: None,
            block_style: TextStyleId::Body,
            runs: vec![
                VisualRun::Text {
                    source: SourceOffset(0)..SourceOffset(4),
                    text: "Use ".into(),
                    style: TextStyleId::Body,
                },
                VisualRun::Text {
                    source: SourceOffset(5)..SourceOffset(11),
                    text: "export".into(),
                    style: TextStyleId::Code,
                },
                VisualRun::Text {
                    source: SourceOffset(11)..SourceOffset(12),
                    text: ".".into(),
                    style: TextStyleId::Body,
                },
            ],
        };

        let prepared = prepare(&block, &BlockDecorations::default());
        assert_eq!(prepared.primary_style, TextStyleId::Body);
        assert!(!prepared.is_code);
    }

    #[test]
    fn a_fenced_code_body_row_keeps_code_block_treatment_when_revealed() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(9),
            line_index: 1,
            raw_reveal: true,
            code_block: Some(CodeBlockPart::Body),
            block_style: TextStyleId::Code,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(9),
                text: "services:".into(),
                style: TextStyleId::Code,
            }],
        };

        let prepared = prepare(&block, &BlockDecorations::default());
        assert_eq!(prepared.primary_style, TextStyleId::Code);
        assert!(prepared.is_code);
    }

    #[test]
    fn raw_heading_keeps_heading_primary_style() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(7),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            block_style: TextStyleId::Heading1,
            runs: vec![
                VisualRun::Text {
                    source: SourceOffset(0)..SourceOffset(2),
                    text: "# ".into(),
                    style: TextStyleId::Dim,
                },
                VisualRun::Text {
                    source: SourceOffset(2)..SourceOffset(7),
                    text: "Title".into(),
                    style: TextStyleId::Heading1,
                },
            ],
        };
        let prepared = prepare(&block, &BlockDecorations::default());
        assert_eq!(prepared.primary_style, TextStyleId::Heading1);
        assert_eq!(prepared.text, "# Title");
    }

    #[test]
    fn selection_and_caret_are_projected_into_visible_source_runs() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(5),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            block_style: TextStyleId::Body,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(5),
                text: "hello".into(),
                style: TextStyleId::Body,
            }],
        };
        let decorations = BlockDecorations {
            selection: Some(SourceOffset(1)..SourceOffset(4)),
            caret: Some(SourceOffset(4)),
            caret_visible: true,
        };
        let prepared = prepare(&block, &decorations);
        assert!(prepared.text.contains(CARET_GLYPH));
        assert!(prepared.highlights.iter().any(|(_, style)| style.background_color.is_some()));
    }
}
