//! Emphasis that spans source lines inside one paragraph (iteration 112, item 6).
//!
//! The report's sample is a list item whose bold text wraps over three source lines. The single-line
//! scanner never saw the opening `**` and its closing pair at once, so the markers stayed literal
//! and no weight was applied. CommonMark and Obsidian both read consecutive non-blank lines as one
//! inline context: a blank line ends the paragraph, while two trailing spaces or a backslash are hard
//! breaks *inside* it and do not end emphasis.
//!
//! The single-line ordered-list marker is covered here too, because the same report suspected the
//! two spaces after `1.`; they are not the cause.

use inkvault_core::{
    Revision,
    display_map::{TextStyleId, VisualRun, build_display_map},
};

fn runs(source: &str) -> Vec<(TextStyleId, String)> {
    build_display_map(source, Revision(1), 99).blocks[0]
        .runs
        .iter()
        .filter_map(|run| match run {
            VisualRun::Text { style, text, .. } => Some((*style, text.clone())),
            _ => None,
        })
        .collect()
}

fn visible(source: &str) -> Vec<String> {
    build_display_map(source, Revision(1), 99)
        .blocks
        .iter()
        .map(|block| block.visible_text())
        .collect()
}

#[test]
fn bold_spans_the_wrapped_lines_of_a_list_item() {
    let source = "1.  **MVP: 16 игроков в первом playable, 32 игрока — целевая вместимость\n    одного DGS после нагрузочных тестов.** 50–64 — следующий\n    эксперимент, а не обещание.\n";
    let visible = visible(source);
    assert_eq!(
        visible[0], "1.  MVP: 16 игроков в первом playable, 32 игрока — целевая вместимость",
        "the opening marker is hidden and the list marker's spacing stays as typed"
    );
    assert_eq!(
        visible[1], "    одного DGS после нагрузочных тестов. 50–64 — следующий",
        "the closing marker is hidden"
    );
    assert_eq!(visible[2], "    эксперимент, а не обещание.");

    let map = build_display_map(source, Revision(1), 99);
    let line0 = map.blocks[0]
        .runs
        .iter()
        .filter_map(|run| match run {
            VisualRun::Text { style, text, .. } => Some((*style, text.as_str())),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(
        line0
            .iter()
            .any(|(style, text)| *style == TextStyleId::Strong && text.contains("MVP:")),
        "the first line is bold: {line0:?}"
    );
    let line1 = map.blocks[1]
        .runs
        .iter()
        .filter_map(|run| match run {
            VisualRun::Text { style, text, .. } => Some((*style, text.as_str())),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(
        line1
            .iter()
            .any(|(style, text)| *style == TextStyleId::Strong
                && text.contains("одного DGS после нагрузочных тестов.")),
        "the continuation line is bold up to the closing marker: {line1:?}"
    );
    assert!(
        line1
            .iter()
            .any(|(style, text)| *style == TextStyleId::Body && text.contains("50–64")),
        "text after the closing marker is body again: {line1:?}"
    );
}

#[test]
fn a_blank_line_ends_the_paragraph_and_the_emphasis() {
    let source = "**bold\n\nstill** tail\n";
    let blocks = build_display_map(source, Revision(1), 99);
    assert_eq!(blocks.blocks[0].visible_text(), "**bold");
    assert_eq!(blocks.blocks[2].visible_text(), "still** tail");
    assert!(
        !blocks
            .blocks
            .iter()
            .flat_map(|block| &block.runs)
            .any(|run| matches!(
                run,
                VisualRun::Text {
                    style: TextStyleId::Strong,
                    ..
                }
            )),
        "an unclosed pair in a paragraph is literal text, not emphasis"
    );
}

/// CommonMark 0.31.2 §6.9: two trailing spaces are a hard line break — inline content, which an
/// emphasis span may contain. Obsidian's help says the same and its bug reports confirm the span
/// continues; only a blank line starts a new paragraph.
#[test]
fn a_hard_break_two_spaces_does_not_end_emphasis() {
    let source = "**bold  \nstill** tail\n";
    assert_eq!(visible(source)[0], "bold  ");
    let first = runs(source);
    assert!(
        first
            .iter()
            .any(|(style, text)| *style == TextStyleId::Strong && text == "bold  ")
    );
    let map = build_display_map(source, Revision(1), 99);
    assert!(map.blocks[1].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Strong,
            text,
            ..
        } if text == "still"
    )));
}

#[test]
fn a_backslash_hard_break_does_not_end_emphasis_either() {
    let source = "**bold\\\nstill** tail\n";
    let map = build_display_map(source, Revision(1), 99);
    assert!(map.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Strong,
            text,
            ..
        } if text == "bold"
    )));
    assert!(map.blocks[1].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Strong,
            text,
            ..
        } if text == "still"
    )));
}

/// The single-line case the report also mentioned: `1.  **x**` is bold, and the two spaces after
/// the marker are ordinary body text — the list marker is not the bug.
#[test]
fn a_single_line_ordered_item_is_bold_with_two_spaces_after_its_marker() {
    let source = "1.  **MVP: x** tail\n";
    assert_eq!(visible(source)[0], "1.  MVP: x tail");
    let runs = runs(source);
    assert!(
        runs.iter()
            .any(|(style, text)| *style == TextStyleId::Strong && text == "MVP: x")
    );
}
