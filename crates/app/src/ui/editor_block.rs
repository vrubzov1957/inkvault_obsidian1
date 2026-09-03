use crate::ui::shell::{ACCENT, BG_CODE, CODE, LINK, TEXT, TEXT_MUTED};
use gpui::{FontStyle, FontWeight, HighlightStyle, Hsla, Rgba};
use inkvault_core::display_map::{TextStyleId, VisualBlock, VisualRun};
use std::ops::Range;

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
pub fn prepare(block: &VisualBlock) -> PreparedBlock {
    let block_style = block.runs.iter().find_map(|run| match run {
        VisualRun::Text { style, .. }
            if matches!(
                style,
                TextStyleId::Heading1
                    | TextStyleId::Heading2
                    | TextStyleId::Heading3
                    | TextStyleId::Heading
                    | TextStyleId::Quote
            ) =>
        {
            Some(*style)
        }
        _ => None,
    });
    let mut visible_text_runs = block.runs.iter().filter_map(|run| match run {
        VisualRun::Text { text, style, .. } if !text.is_empty() => Some(*style),
        _ => None,
    });
    let first_visible_style = visible_text_runs.next();
    let all_visible_text_is_code = first_visible_style == Some(TextStyleId::Code)
        && visible_text_runs.all(|style| style == TextStyleId::Code);
    let primary_style = block_style.unwrap_or(if all_visible_text_is_code {
        TextStyleId::Code
    } else {
        TextStyleId::Body
    });

    let has_source_content = block.source.start != block.source.end;
    let has_visible_run = block.runs.iter().any(|run| match run {
        VisualRun::Text { text, .. } => !text.is_empty(),
        VisualRun::Replacement { label, .. } => !label.is_empty(),
        VisualRun::Hidden { .. } => false,
    });

    let mut text = String::new();
    let mut highlights = Vec::new();
    for run in &block.runs {
        let (value, style) = match run {
            VisualRun::Text { text, style, .. } => (text.as_str(), *style),
            VisualRun::Hidden { .. } => continue,
            VisualRun::Replacement { label, .. } => (label.as_str(), TextStyleId::Dim),
        };
        let start = text.len();
        text.push_str(value);
        let end = text.len();
        if start == end {
            continue;
        }

        // Raw reveal exposes source markers, but it should not recolor the whole active line.
        // Inline styling remains the visual accent outside the reveal context.
        let run_color = if block.raw_reveal { TEXT } else { color(style) };
        let mut highlight = HighlightStyle {
            color: Some(Hsla::from(run_color)),
            ..Default::default()
        };
        if matches!(style, TextStyleId::Strong) {
            highlight.font_weight = Some(FontWeight::BOLD);
        }
        if matches!(style, TextStyleId::Emphasis) {
            highlight.font_style = Some(FontStyle::Italic);
        }
        if style == TextStyleId::Code && !all_visible_text_is_code && !block.raw_reveal {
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
    }

    let trimmed = text.trim();
    PreparedBlock {
        is_rule: !block.raw_reveal && matches!(trimmed, "---" | "***" | "___"),
        is_blank: !has_source_content || text.is_empty() && !has_visible_run,
        is_hidden_only: has_source_content && text.is_empty() && !has_visible_run,
        is_code: !block.raw_reveal && primary_style == TextStyleId::Code,
        text,
        highlights,
        primary_style,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::{SourceOffset, display_map::VisualBlock};

    #[test]
    fn inline_code_does_not_turn_the_entire_paragraph_into_a_code_block() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(12),
            line_index: 0,
            raw_reveal: false,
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

        let prepared = prepare(&block);
        assert_eq!(prepared.primary_style, TextStyleId::Body);
        assert!(!prepared.is_code);
    }

    #[test]
    fn a_fenced_code_body_row_keeps_code_block_treatment() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(9),
            line_index: 1,
            raw_reveal: false,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(9),
                text: "services:".into(),
                style: TextStyleId::Code,
            }],
        };

        let prepared = prepare(&block);
        assert_eq!(prepared.primary_style, TextStyleId::Code);
        assert!(prepared.is_code);
    }
}
