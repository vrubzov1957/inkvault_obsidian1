use inkvault_core::{
    Revision, SourceOffset,
    display_map::{
        CodeBlockPart, MarkdownTableAlignment, MarkdownTableRowKind, TextStyleId, VisualRun,
        build_display_map, build_display_map_with_source_mode, build_reading_display_map,
        cell_visible_byte_to_source, visible_byte_to_source,
    },
};

#[test]
fn a_collapsed_wikilink_reads_as_its_name() {
    let map = build_display_map("See [[folder/Untitled 50.md]] now.\n", Revision(1), 99);
    assert_eq!(map.blocks[0].visible_text(), "See Untitled 50 now.");
    assert!(map.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Link,
            text,
            ..
        } if text == "Untitled 50"
    )));
    // The prefix and the extension are hidden, not deleted: the link's bytes stay addressable, so a
    // click on the name still lands on the link and `Cmd`+click can navigate to it.
    assert!(
        map.blocks[0]
            .runs
            .iter()
            .any(|run| matches!(run, VisualRun::Hidden { .. }))
    );
}

#[test]
fn an_active_line_still_shows_the_whole_wikilink_path() {
    let map = build_display_map("[[folder/Untitled 50]]\n", Revision(1), 0);
    assert_eq!(map.blocks[0].visible_text(), "[[folder/Untitled 50]]");
}

#[test]
fn a_comment_is_hidden_until_the_caret_touches_it() {
    let collapsed = build_display_map("a %%hidden%% b\n", Revision(1), 99);
    assert_eq!(collapsed.blocks[0].visible_text(), "a  b");
    let active = build_display_map("a %%hidden%% b\n", Revision(1), 0);
    assert_eq!(active.blocks[0].visible_text(), "a %%hidden%% b");
}

#[test]
fn a_formula_hides_its_dollars_and_styles_its_body() {
    let map = build_display_map("energy $E = mc^2$ here\n", Revision(1), 99);
    assert_eq!(map.blocks[0].visible_text(), "energy E = mc^2 here");
    assert!(map.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Math,
            ..
        }
    )));
}

#[test]
fn a_dollar_sign_that_is_not_math_stays_text() {
    let map = build_display_map("costs $5 and $6 total\n", Revision(1), 99);
    assert_eq!(map.blocks[0].visible_text(), "costs $5 and $6 total");
}

/// Iteration 112, item 4: the `$` rules the reader compares against Obsidian and CommonMark's
/// inline-math siblings — a delimiter hugs its formula, does not cross a line, is skipped inside a
/// code span, and an escaped dollar is money, not math.
#[test]
fn dollar_math_follows_the_hugging_and_escaping_rules() {
    for source in ["a $ x$ b", "a $x $ b", "a $$ b"] {
        let map = build_display_map(source, Revision(70), 99);
        assert_eq!(map.blocks[0].visible_text(), source);
        assert!(
            !map.blocks[0].runs.iter().any(|run| matches!(
                run,
                VisualRun::Text {
                    style: TextStyleId::Math,
                    ..
                }
            )),
            "{source:?} must stay prose"
        );
    }

    let escaped = build_display_map("costs \\$5 total", Revision(71), 99);
    assert_eq!(escaped.blocks[0].visible_text(), "costs $5 total");
    assert!(!escaped.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Math,
            ..
        }
    )));

    // A code span owns its dollars: `` `$a$` `` is code, never a formula.
    let code = build_display_map("`$a$`", Revision(72), 99);
    assert_eq!(code.blocks[0].visible_text(), "$a$");
    assert!(code.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Code,
            ..
        }
    )));
    assert!(!code.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Math,
            ..
        }
    )));

    // Math and emphasis next to each other do not steal each other's delimiters.
    let adjacent = build_display_map("$a$**b**", Revision(73), 99);
    assert_eq!(adjacent.blocks[0].visible_text(), "ab");
    assert!(adjacent.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Math,
            ..
        }
    )));
    assert!(adjacent.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Strong,
            ..
        }
    )));
}

#[test]
fn hides_heading_and_strong_delimiters_off_active_line() {
    let map = build_display_map("# Title\nThis is **bold**.\n", Revision(1), 99);
    assert_eq!(map.blocks[0].visible_text(), "Title");
    assert_eq!(map.blocks[1].visible_text(), "This is bold.");
    assert!(map.blocks[1].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Strong,
            ..
        }
    )));
}

#[test]
fn active_line_is_raw_source_without_losing_semantic_style() {
    let map = build_display_map("# **Title**\n", Revision(1), 0);
    let block = &map.blocks[0];
    assert_eq!(block.visible_text(), "# **Title**");
    assert_eq!(block.block_style, TextStyleId::Heading1);
    assert!(block.runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Dim,
            text,
            ..
        } if text.contains('#')
    )));
}

#[test]
fn inactive_links_hide_markers_and_embeds_become_replacements() {
    let source = "See [guide](docs/guide.md), [[Note|alias]], and ![[diagram.png]].";
    let map = build_display_map(source, Revision(4), 99);
    let visible = map.blocks[0].visible_text();
    assert!(visible.contains("guide"));
    assert!(visible.contains("alias"));
    assert!(visible.contains("IMAGE · diagram.png"));
    assert!(!visible.contains("docs/guide.md"));
    assert!(!visible.contains("[["));
}

#[test]
fn a_link_inside_literal_brackets_paints_only_its_label() {
    // `[[1](url)]` is a literal bracket, a link labelled `1`, and a literal bracket: CommonMark
    // opens the link at the second bracket. Taking the outer one painted `[1` as the link and left
    // the closing `]` outside it -- the "second square bracket is not link-coloured" defect that
    // every `[[1](url), [2](url)]` citation block showed.
    let map = build_display_map("[[1](https://example.com)]", Revision(6), 99);
    let block = &map.blocks[0];
    assert_eq!(block.visible_text(), "[1]");
    let link_text: String = block
        .runs
        .iter()
        .filter_map(|run| match run {
            VisualRun::Text {
                style: TextStyleId::Link,
                text,
                ..
            } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(link_text, "1", "only the label may carry the link style");
    assert!(
        block.runs.iter().any(|run| matches!(
            run,
            VisualRun::Text {
                style: TextStyleId::Body,
                text,
                ..
            } if text == "["
        )),
        "the leading bracket must stay plain text"
    );
}

#[test]
fn two_links_inside_one_literal_bracket_pair_paint_both_labels_only() {
    // The shape a browser emits for a citation list: `[[1](a), [2](b)]`. Both labels are links and
    // both bracket pairs are text, so nothing is left half-coloured.
    let map = build_display_map("[[1](https://a), [2](https://b)]", Revision(7), 99);
    let block = &map.blocks[0];
    assert_eq!(block.visible_text(), "[1, 2]");
    let link_text: String = block
        .runs
        .iter()
        .filter_map(|run| match run {
            VisualRun::Text {
                style: TextStyleId::Link,
                text,
                ..
            } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(link_text, "12");
}

#[test]
fn a_balanced_bracket_inside_link_text_is_still_a_link() {
    // CommonMark allows balanced brackets in the label, so this one must keep working.
    let map = build_display_map("[a [b] c](https://example.com)", Revision(8), 99);
    let block = &map.blocks[0];
    assert_eq!(block.visible_text(), "a [b] c");
    assert!(block.runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Link,
            ..
        }
    )));
}

#[test]
fn active_inline_markdown_reveals_markers_and_keeps_styles() {
    let source = "See **bold**, [guide](docs/guide.md), and [[Note|alias]].";
    let map = build_display_map(source, Revision(5), 0);
    assert_eq!(map.blocks[0].visible_text(), source);
    assert!(map.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Strong,
            text,
            ..
        } if text == "bold"
    )));
    assert!(map.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Link,
            text,
            ..
        } if text == "guide" || text == "alias"
    )));
}

#[test]
fn show_source_mode_keeps_markdown_markers_and_fences_visible_without_caret_focus() {
    let source = "# **Title**\n```rust\nlet value = *literal*;\n```\n";
    let map = build_display_map_with_source_mode(source, Revision(51), usize::MAX, None, true);

    assert_eq!(map.blocks[0].visible_text(), "# **Title**");
    assert_eq!(map.blocks[1].visible_text(), "```rust");
    assert_eq!(map.blocks[2].visible_text(), "let value = *literal*;");
    assert_eq!(map.blocks[3].visible_text(), "```");
    assert_eq!(map.blocks[1].code_block, Some(CodeBlockPart::OpeningFence));
    assert_eq!(map.blocks[3].code_block, Some(CodeBlockPart::ClosingFence));
}

#[test]
fn fenced_code_body_is_projected_as_code_style() {
    let source = "```yaml\nservices:\n  vault: latest\n```\n";
    let map = build_display_map(source, Revision(1), 99);
    let services = &map.blocks[1];
    assert_eq!(services.code_block, Some(CodeBlockPart::Body));
    assert!(services.runs.iter().any(|run| matches!(run, VisualRun::Text { style: TextStyleId::Code, text, .. } if text == "services:")));
    let body = &map.blocks[2];
    assert!(body.runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Code,
            ..
        }
    )));
}

#[test]
fn inactive_code_fence_markers_are_hidden() {
    let source = "```yaml\nservices:\n```\n";
    let map = build_display_map(source, Revision(9), 99);
    assert_eq!(map.blocks[0].visible_text(), "");
    assert_eq!(map.blocks[1].visible_text(), "services:");
    assert_eq!(map.blocks[2].visible_text(), "");
}

#[test]
fn focusing_code_body_reveals_both_fences_without_unstyling_body() {
    let source = "```yaml\nservices:\n  image: **literal**\n```\n";
    let map = build_display_map(source, Revision(10), 1);
    assert_eq!(map.blocks[0].visible_text(), "```yaml");
    assert_eq!(map.blocks[3].visible_text(), "```");
    assert_eq!(map.blocks[0].code_block, Some(CodeBlockPart::OpeningFence));
    assert_eq!(map.blocks[1].code_block, Some(CodeBlockPart::Body));
    assert_eq!(map.blocks[3].code_block, Some(CodeBlockPart::ClosingFence));
    assert!(map.blocks[1].runs.iter().all(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Code,
            ..
        }
    )));
    assert_eq!(map.blocks[2].visible_text(), "  image: **literal**");
    assert!(map.blocks[2].runs.iter().all(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Code,
            ..
        }
    )));
}

#[test]
fn closing_fence_must_match_opening_marker() {
    let source = "```\n~~~ is code\n```\n";
    let map = build_display_map(source, Revision(11), 1);
    assert_eq!(map.blocks[1].code_block, Some(CodeBlockPart::Body));
    assert_eq!(map.blocks[2].code_block, Some(CodeBlockPart::ClosingFence));
}

#[test]
fn trailing_newline_exposes_an_editable_empty_last_line() {
    let source = "line\n";
    let map = build_display_map(source, Revision(12), 1);
    assert_eq!(map.blocks.len(), 2);
    assert_eq!(map.blocks[1].source.start.0, source.len());
    assert!(map.blocks[1].raw_reveal);
}

#[test]
fn fenced_code_keeps_blank_lines_in_one_block_and_propagates_language() {
    let source = "```rust\nfn main() {\n\n    println!(\"ok\");\n}\n```\n";
    let map = build_display_map(source, Revision(13), 99);
    assert_eq!(map.blocks[0].code_language.as_deref(), Some("rust"));
    assert_eq!(map.blocks[1].code_block, Some(CodeBlockPart::Body));
    assert_eq!(map.blocks[1].code_line_number, Some(1));
    assert_eq!(map.blocks[2].code_block, Some(CodeBlockPart::Body));
    assert_eq!(map.blocks[2].code_line_number, Some(2));
    assert_eq!(map.blocks[2].visible_text(), "");
    assert_eq!(map.blocks[2].code_language.as_deref(), Some("rust"));
    assert_eq!(map.blocks[3].code_line_number, Some(3));
    assert_eq!(map.blocks[4].code_line_number, Some(4));
    assert_eq!(map.blocks[5].code_block, Some(CodeBlockPart::ClosingFence));
    assert_eq!(map.blocks[5].code_language.as_deref(), Some("rust"));
}

#[test]
fn editor_gutter_uses_physical_source_lines_while_code_keeps_local_numbers() {
    let source = "before\n```rust\nlet a = 1;\nlet b = 2;\n```\nafter\n";
    let map = build_display_map(source, Revision(131), 99);

    assert_eq!(
        map.blocks
            .iter()
            .map(|block| block.line_index)
            .collect::<Vec<_>>(),
        vec![0, 1, 2, 3, 4, 5, 6]
    );
    assert_eq!(map.blocks[1].code_block, Some(CodeBlockPart::OpeningFence));
    assert_eq!(map.blocks[2].code_line_number, Some(1));
    assert_eq!(map.blocks[3].code_line_number, Some(2));
    assert_eq!(map.blocks[4].code_block, Some(CodeBlockPart::ClosingFence));
}

#[test]
fn reading_projection_keeps_code_local_numbers_separate_from_source_line_identity() {
    let source = "alpha\nbeta\n\n```txt\nfirst\nsecond\n```\nomega\n";
    let map = build_reading_display_map(source, Revision(132));
    let code_body = map
        .blocks
        .iter()
        .filter_map(|block| block.code_line_number)
        .collect::<Vec<_>>();
    assert_eq!(code_body, vec![1, 2]);
    assert!(
        map.blocks
            .windows(2)
            .all(|pair| pair[0].line_index <= pair[1].line_index)
    );
}

#[test]
fn fenced_code_only_closes_with_matching_marker_and_sufficient_width() {
    let source = "````python\n```\n~~~\nprint('still code')\n````\n";
    let map = build_display_map(source, Revision(14), 99);
    assert_eq!(map.blocks[1].code_block, Some(CodeBlockPart::Body));
    assert_eq!(map.blocks[2].code_block, Some(CodeBlockPart::Body));
    assert_eq!(map.blocks[3].code_block, Some(CodeBlockPart::Body));
    assert_eq!(map.blocks[4].code_block, Some(CodeBlockPart::ClosingFence));
    assert_eq!(map.blocks[3].code_language.as_deref(), Some("python"));
}

#[test]
fn fenced_code_accepts_indented_fences_but_rejects_backticks_in_info_string() {
    let source =
        "    ```rust\nindented\n    ```\n\t~~~yaml\nbody\n\t~~~\n```bad`info\nnot fenced\n";
    let map = build_display_map(source, Revision(15), 99);

    assert_eq!(map.blocks[0].code_block, Some(CodeBlockPart::OpeningFence));
    assert_eq!(map.blocks[0].code_line_number, None);
    assert_eq!(map.blocks[0].code_language.as_deref(), Some("rust"));
    assert_eq!(map.blocks[1].code_block, Some(CodeBlockPart::Body));
    assert_eq!(map.blocks[1].code_line_number, Some(1));
    assert_eq!(map.blocks[2].code_block, Some(CodeBlockPart::ClosingFence));
    assert_eq!(map.blocks[2].code_line_number, None);

    assert_eq!(map.blocks[3].code_block, Some(CodeBlockPart::OpeningFence));
    assert_eq!(map.blocks[3].code_language.as_deref(), Some("yaml"));
    assert_eq!(map.blocks[4].code_block, Some(CodeBlockPart::Body));
    assert_eq!(map.blocks[4].code_line_number, Some(1));
    assert_eq!(map.blocks[5].code_block, Some(CodeBlockPart::ClosingFence));

    assert_eq!(map.blocks[6].code_block, None);
    assert_eq!(map.blocks[7].code_block, None);
}

/// The marker of an inactive list line always addresses its own two source bytes, whether it is
/// drawn as the literal `- ` or collapsed to the typographic bullet (ADR-0124, iteration 86).
///
/// This used to pin the `Replacement` alone. The invariant it names is "source addressable", and a
/// `Replacement` is only one of the two ways to satisfy it: with substitution off the marker is a
/// `Text` run over the same bytes, which is *more* addressable, not less. Pinning the run kind
/// instead of the address made the constant unflippable.
#[test]
fn inactive_unordered_list_marker_keeps_its_source_range() {
    let source = "  - item\n";
    let map = build_display_map(source, Revision(20), 99);
    let marker = map.blocks[0]
        .runs
        .iter()
        .find(|run| match run {
            VisualRun::Replacement { label, .. } => {
                label.as_str() == inkvault_core::display_map::LIST_BULLET_LABEL
            }
            VisualRun::Text {
                style: TextStyleId::ListMarker,
                ..
            } => true,
            _ => false,
        })
        .expect("the marker is split out of the line so it can carry the accent");
    let range = match marker {
        VisualRun::Replacement { source, .. } | VisualRun::Text { source, .. } => source,
        _ => unreachable!("filtered above"),
    };
    assert_eq!(
        range.start,
        SourceOffset(2),
        "the marker starts after the indentation"
    );
    assert_eq!(range.end, SourceOffset(4), "and covers `- `");
}

#[test]
fn reading_mode_collapses_commonmark_soft_line_breaks_to_spaces() {
    let map = build_reading_display_map("alpha\nbeta\ngamma", Revision(30));
    assert_eq!(map.source_line_count, 3);
    assert_eq!(map.blocks.len(), 1);
    assert_eq!(map.blocks[0].visible_text(), "alpha beta gamma");
    assert_eq!(map.source_line_range_for_block(0), Some(0..3));
    assert_eq!(map.block_index_for_source_line(0), Some(0));
    assert_eq!(map.block_index_for_source_line(2), Some(0));
    // Git-history and session restoration deliberately ask for the same physical line even when
    // the target snapshot has fewer source lines; the projection must clamp to its last block.
    assert_eq!(map.block_index_for_source_line(999), Some(0));
}

#[test]
fn reading_mode_preserves_commonmark_hard_line_breaks_without_markers() {
    let spaces = build_reading_display_map("alpha  \nbeta", Revision(31));
    assert_eq!(spaces.blocks.len(), 2);
    assert_eq!(spaces.blocks[0].visible_text(), "alpha");
    assert_eq!(spaces.blocks[1].visible_text(), "beta");

    let backslash = build_reading_display_map("alpha\\\n  beta", Revision(32));
    assert_eq!(backslash.blocks.len(), 2);
    assert_eq!(backslash.blocks[0].visible_text(), "alpha");
    assert_eq!(backslash.blocks[1].visible_text(), "beta");
}

#[test]
fn reading_mode_keeps_blank_and_block_starts_as_visual_boundaries() {
    let source = "alpha\n\nbeta\n- item\ncontinuation\n# heading\n> quote\n> continued\nlazy quote continuation";
    let map = build_reading_display_map(source, Revision(33));
    let visible = map
        .blocks
        .iter()
        .map(|block| block.visible_text())
        .collect::<Vec<_>>();
    // The list marker is whichever of the two spellings the projection constant asks for; the
    // boundaries themselves are what this test is about (ADR-0124).
    let list = if inkvault_core::display_map::LIST_BULLET_SUBSTITUTION {
        "• item continuation"
    } else {
        "- item continuation"
    };
    assert_eq!(
        visible,
        vec![
            "alpha",
            "",
            "beta",
            list,
            "heading",
            "quote continued lazy quote continuation"
        ]
    );
}

#[test]
fn reading_mode_keeps_fenced_code_on_physical_rows() {
    let source = "```rust\nlet x = 1;\n```";
    let map = build_reading_display_map(source, Revision(34));
    assert_eq!(map.blocks.len(), 3);
    assert_eq!(map.blocks[0].code_block, Some(CodeBlockPart::OpeningFence));
    assert_eq!(map.blocks[1].code_block, Some(CodeBlockPart::Body));
    assert_eq!(map.blocks[2].code_block, Some(CodeBlockPart::ClosingFence));
}

#[test]
fn active_unordered_list_line_reveals_markdown_marker() {
    let source = "* item\n";
    let map = build_display_map(source, Revision(21), 0);
    let visible = map.blocks[0]
        .runs
        .iter()
        .filter_map(|run| match run {
            VisualRun::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect::<String>();
    assert_eq!(visible, "* item");
}

#[test]
fn strong_delimiters_are_never_reinterpreted_as_single_emphasis() {
    for reveal_line in [0, 99] {
        let map = build_display_map("before **bold** after", Revision(17), reveal_line);
        assert!(map.blocks[0].runs.iter().any(|run| matches!(
            run,
            VisualRun::Text {
                style: TextStyleId::Strong,
                text,
                ..
            } if text == "bold"
        )));
        assert!(!map.blocks[0].runs.iter().any(|run| matches!(
            run,
            VisualRun::Text {
                style: TextStyleId::Emphasis,
                text,
                ..
            } if text.contains("bold")
        )));
    }
}

/// Iteration 117, item 6: the underscore spellings are the same constructs as the asterisk ones, and
/// an intraword underscore is still an identifier rather than a delimiter.
#[test]
fn underscore_emphasis_and_strong_match_their_asterisk_spellings() {
    let map = build_display_map("_italic_ and __bold__ after", Revision(18), 99);
    assert_eq!(map.blocks[0].visible_text(), "italic and bold after");
    assert!(map.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Emphasis,
            text,
            ..
        } if text == "italic"
    )));
    assert!(map.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Strong,
            text,
            ..
        } if text == "bold"
    )));

    // CommonMark: `_` cannot open or close inside a word.
    let identifier = build_display_map("call snake_case_name here", Revision(19), 99);
    assert_eq!(
        identifier.blocks[0].visible_text(),
        "call snake_case_name here"
    );
    assert!(!identifier.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text {
            style: TextStyleId::Emphasis | TextStyleId::Strong,
            ..
        }
    )));
}

/// The caret reveal contract is the delimiters', not the asterisk's: touching `_` shows it, and a
/// caret away from the pair keeps the italic run without its markers.
#[test]
fn underscore_markers_reveal_when_the_caret_touches_them() {
    use inkvault_core::display_map::build_display_map_with_cursor;

    let source = "_italic_ tail";
    let away = build_display_map_with_cursor(source, Revision(20), 99, Some(SourceOffset(10)));
    assert_eq!(away.blocks[0].visible_text(), "italic tail");
    let touching = build_display_map_with_cursor(source, Revision(20), 0, Some(SourceOffset(4)));
    assert_eq!(touching.blocks[0].visible_text(), source);
}

/// Iteration 90, item 5: the closing stars of a line that ends with them have no glyph after them,
/// so the only caret positions that can reach them are the one inside the run and the one at its
/// end. The end used to be excluded, which left `**Proxy**` clickable past the glyphs and impossible
/// to edit. A caret that touches either edge shows the run.
#[test]
fn a_caret_at_the_end_of_a_hidden_run_reveals_it() {
    use inkvault_core::display_map::build_display_map_with_cursor;

    let source = "**Proxy**";
    let inactive = build_display_map_with_cursor(source, Revision(40), 99, Some(SourceOffset(4)));
    assert_eq!(inactive.blocks[0].visible_text(), "Proxy");

    let end = SourceOffset(source.len());
    let revealed = build_display_map_with_cursor(source, Revision(40), 0, Some(end));
    assert_eq!(
        revealed.blocks[0].visible_text(),
        source,
        "the caret at the very end is behind the closing stars, so they must be shown"
    );

    // The same rule for a run that is followed by text: the caret immediately after the closing
    // markers touches them, the caret after the separating space does not.
    let source = "**bold** tail";
    let touching = build_display_map_with_cursor(source, Revision(41), 0, Some(SourceOffset(8)));
    assert_eq!(touching.blocks[0].visible_text(), "**bold** tail");
    let past = build_display_map_with_cursor(source, Revision(41), 0, Some(SourceOffset(9)));
    assert_eq!(past.blocks[0].visible_text(), "bold tail");
}

#[test]
fn cursor_reveals_only_the_inline_construct_it_is_inside() {
    use inkvault_core::display_map::build_display_map_with_cursor;

    let source = "before **bold** [one](https://one.test) after [two](https://two.test)";
    let one_cursor = SourceOffset(source.find("https://one").unwrap() + 3);
    let map = build_display_map_with_cursor(source, Revision(30), 0, Some(one_cursor));
    let visible = map.blocks[0].visible_text();
    assert!(visible.contains("[one](https://one.test)"));
    assert!(visible.contains("bold"));
    assert!(!visible.contains("**bold**"));
    assert!(visible.contains("two"));
    assert!(!visible.contains("https://two.test"));
}

#[test]
fn cursor_reveal_cache_signature_changes_only_at_inline_boundaries() {
    use inkvault_core::display_map::inline_reveal_spans_at;

    let source = "plain [label](https://example.com) tail";
    let plain_a = inline_reveal_spans_at(source, 0, SourceOffset(1));
    let plain_b = inline_reveal_spans_at(source, 0, SourceOffset(4));
    assert_eq!(plain_a, plain_b);
    assert!(plain_a.is_empty());

    let link_a = inline_reveal_spans_at(source, 0, SourceOffset(source.find("label").unwrap()));
    let link_b = inline_reveal_spans_at(source, 0, SourceOffset(source.find("example").unwrap()));
    assert_eq!(link_a, link_b);
    assert_eq!(link_a.len(), 1);
}

#[test]
fn highlight_delimiters_hide_without_destroying_nested_strong_projection() {
    use inkvault_core::display_map::build_display_map_with_cursor;

    let source = "==**important** text==";
    let map = build_display_map_with_cursor(source, Revision(31), 99, None);
    assert_eq!(map.blocks[0].visible_text(), "important text");
    assert!(map.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text { style: TextStyleId::Strong, text, .. } if text == "important"
    )));
}

#[test]
fn a_data_image_stays_collapsed_even_with_the_caret_inside_its_source_range() {
    use inkvault_core::display_map::build_display_map_with_cursor;

    let source = "    ![](data:image/png;base64,AAAA)";
    let indent_cursor = SourceOffset(2);
    let collapsed = build_display_map_with_cursor(source, Revision(32), 0, Some(indent_cursor));
    let (image_source, target, label) = collapsed.blocks[0]
        .runs
        .iter()
        .find_map(|run| match run {
            VisualRun::Image {
                source,
                target,
                label,
                content_key,
            } => {
                assert!(
                    content_key.is_some(),
                    "data image receives a projection-time content key"
                );
                Some((source.clone(), target.clone(), label.as_str()))
            }
            _ => None,
        })
        .expect("collapsed image run");
    assert_eq!(
        &source[image_source.start.0..image_source.end.0],
        "![](data:image/png;base64,AAAA)"
    );
    assert_eq!(
        &source[target.start.0..target.end.0],
        "data:image/png;base64,AAAA"
    );
    assert_eq!(label, "IMAGE");
    let first_key = collapsed.blocks[0]
        .runs
        .iter()
        .find_map(|run| match run {
            VisualRun::Image { content_key, .. } => *content_key,
            _ => None,
        })
        .expect("content key");
    let changed = build_display_map_with_cursor(
        "    ![](data:image/png;base64,AAAB)",
        Revision(33),
        0,
        Some(indent_cursor),
    );
    let changed_key = changed.blocks[0]
        .runs
        .iter()
        .find_map(|run| match run {
            VisualRun::Image { content_key, .. } => *content_key,
            _ => None,
        })
        .expect("changed content key");
    assert_ne!(first_key, changed_key);

    // The rule changed in iteration 109: a picture stays **one picture** even when the caret is
    // inside its source range (ADR-0249). Revealing a `data:` payload put megabytes through
    // projection, preparation and shaping on every frame the caret was on the row, and the reader
    // saw a base64 column instead of the picture they pasted; revealing a file image replaced the
    // picture with a link. The source is the `</>` control's business, and reading the document as
    // source still shows the bytes — both covered in `display_map::builder`'s own tests.
    let image_cursor = SourceOffset(source.find("base64").unwrap());
    let revealed = build_display_map_with_cursor(source, Revision(32), 0, Some(image_cursor));
    assert!(
        revealed.blocks[0]
            .runs
            .iter()
            .any(|run| matches!(run, VisualRun::Image { .. })),
        "a caret inside a data payload must not turn the picture into a base64 column"
    );
    let visible = revealed.blocks[0].visible_text();
    assert!(
        visible.contains("IMAGE"),
        "the row still paints the picture: {visible:?}"
    );
    assert!(
        !visible.contains("base64"),
        "the payload never reaches the row's text: {visible:?}"
    );
}

#[test]
fn inactive_markdown_table_projects_cells_and_alignment_metadata() {
    let source = "| Name | Count |\n| :--- | ---: |\n| **Vault** | 2 |\n";
    let map = build_display_map(source, Revision(40), usize::MAX);

    let header = map.blocks[0].table_row.as_ref().expect("rendered header");
    assert_eq!(header.kind, MarkdownTableRowKind::Header);
    assert_eq!(header.cells.len(), 2);
    assert_eq!(header.cells[0].text, "Name");
    assert_eq!(header.cells[0].alignment, MarkdownTableAlignment::Left);
    assert_eq!(header.cells[1].alignment, MarkdownTableAlignment::Right);

    let separator = map.blocks[1].table_row.as_ref().expect("separator row");
    assert_eq!(separator.kind, MarkdownTableRowKind::Separator);
    let body = map.blocks[2].table_row.as_ref().expect("rendered body");
    assert_eq!(body.kind, MarkdownTableRowKind::Body);
    assert_eq!(body.cells[0].text, "Vault");
    assert_eq!(body.cells[1].text, "2");
}

#[test]
fn a_br_tag_inside_a_cell_is_a_line_break_and_not_four_letters() {
    // Iteration 105, item 2b: the reader pressed `Shift+Enter` in a cell and the table drew the tag
    // `<br>` instead of a break. A pipe-table row *is* a line, so the break has to be spelled as a
    // tag in the source and drawn as a break in the cell: one visible newline standing for the four
    // bytes of the tag, exactly like the escaped pipe beside it.
    let source = "| A | B |\n| --- | --- |\n| one<br>two | x |\n";
    let map = build_display_map(source, Revision(42), usize::MAX);
    let body = map.blocks[2].table_row.as_ref().expect("rendered body");
    assert_eq!(body.cells[0].text, "one\ntwo");
    assert_eq!(body.cells[1].text, "x");
    let tag = source.find("<br>").expect("the tag");
    assert!(
        map.blocks[2].runs.iter().any(|run| matches!(
            run,
            VisualRun::Replacement { source, label }
                if label == "\n" && source.start.0 == tag && source.end.0 == tag + 4
        )),
        "the break keeps the tag's bytes addressable: {:?}",
        map.blocks[2].runs
    );
    // Every spelling a writer actually types is a break, and a longer tag is not.
    for spelling in ["<br>", "<br/>", "<br />", "<BR>"] {
        let source = format!("| A | B |\n| --- | --- |\n| one{spelling}two | x |\n");
        let map = build_display_map(&source, Revision(43), usize::MAX);
        let body = map.blocks[2].table_row.as_ref().expect("rendered body");
        assert_eq!(body.cells[0].text, "one\ntwo", "{spelling} is a break");
    }
    for spelling in ["<break>", "<br class=\"x\">"] {
        let source = format!("| A | B |\n| --- | --- |\n| one{spelling}two | x |\n");
        let map = build_display_map(&source, Revision(44), usize::MAX);
        let body = map.blocks[2].table_row.as_ref().expect("rendered body");
        assert_eq!(
            body.cells[0].text,
            format!("one{spelling}two"),
            "{spelling} is a tag this projection does not claim to understand"
        );
    }
}

#[test]
fn a_br_tag_is_the_literal_text_when_the_table_is_revealed_as_source() {
    // The other half of the rule: the tag is hidden by the *rendered* table, not by the projection.
    // In source mode the reader edits the bytes, so they must see the bytes.
    let source = "| A | B |\n| --- | --- |\n| one<br>two | x |\n";
    let map = build_display_map_with_source_mode(source, Revision(45), usize::MAX, None, true);
    assert_eq!(map.blocks[2].visible_text(), "| one<br>two | x |");
    // And it is drawn in the code colour, not the muted chrome colour: the tag is a construct the
    // reader put there to mean "line break", and the source view is the only place it is visible at
    // all (iteration 105, item 2d). The pipes around it stay muted — they *are* chrome.
    let tag = source.find("<br>").expect("the tag");
    let run = map.blocks[2]
        .runs
        .iter()
        .find(|run| matches!(run, VisualRun::Text { source, .. } if source.start.0 == tag))
        .expect("a run for the tag");
    match run {
        VisualRun::Text { text, style, .. } => {
            assert_eq!(text, "<br>");
            assert_eq!(*style, TextStyleId::Code);
        }
        other => panic!("expected the tag as text, got {other:?}"),
    }
}

#[test]
fn a_caret_inside_a_table_keeps_the_rendered_table() {
    // Iteration 102, item 4b: the whole-table reveal on a caret was the field defect. The source is
    // still one explicit switch away (`show_markdown_source`), but a click in a cell must not move
    // the row out from under the pointer.
    let source = "before\n| A | B |\n| --- | --- |\n| one | two |\nafter\n";
    let map = build_display_map(source, Revision(41), 3);

    for block in &map.blocks[1..=3] {
        assert!(!block.raw_reveal);
        assert!(block.table_row.is_some());
        assert!(!block.visible_text().contains('|'));
    }
    assert!(!map.blocks[0].raw_reveal);
    assert!(!map.blocks[4].raw_reveal);

    let source_map = build_display_map_with_source_mode(source, Revision(42), 3, None, true);
    for block in &source_map.blocks[1..=3] {
        assert!(
            block.raw_reveal,
            "the global source switch still reveals it"
        );
        assert!(block.visible_text().contains('|'));
    }
}

#[test]
fn every_gfm_delimiter_row_makes_a_table() {
    // GFM's delimiter cell is `:?-+:?`, so one hyphen is as valid as three (iteration 102, item 4a).
    for (cell, alignment) in [
        ("-", MarkdownTableAlignment::Default),
        (":-", MarkdownTableAlignment::Left),
        ("-:", MarkdownTableAlignment::Right),
        (":-:", MarkdownTableAlignment::Center),
        ("---", MarkdownTableAlignment::Default),
        (":---", MarkdownTableAlignment::Left),
        ("---:", MarkdownTableAlignment::Right),
        (":---:", MarkdownTableAlignment::Center),
    ] {
        let source = format!("| a |\n| {cell} |\n| b |\n");
        let map = build_display_map(&source, Revision(43), usize::MAX);
        let header = map.blocks[0]
            .table_row
            .as_ref()
            .unwrap_or_else(|| panic!("{cell:?} must make the first line a header"));
        assert_eq!(header.cells[0].alignment, alignment, "cell {cell:?}");
        assert_eq!(
            map.blocks[1].table_row.as_ref().map(|row| row.kind),
            Some(MarkdownTableRowKind::Separator),
            "cell {cell:?}"
        );
    }
}

#[test]
fn a_lone_formula_line_is_named_by_the_projection() {
    let source = "before\n$$x^2 + y^2$$\nafter\n";
    let map = build_display_map(source, Revision(44), usize::MAX);
    let formula = map.blocks[1].formula.as_ref().expect("block formula");
    assert_eq!(formula.latex, "x^2 + y^2");
    assert!(formula.display);

    let inline = "$a+b$\n";
    let inline_map = build_display_map(inline, Revision(45), usize::MAX);
    let formula = inline_map.blocks[0].formula.as_ref().expect("inline block");
    assert_eq!(formula.latex, "a+b");
    assert!(!formula.display);

    // Prose, prices and two formulas on one line are not one block formula.
    for not_a_formula in [
        "cost $5 and $6 total\n",
        "$a$ and $b$\n",
        "text $x$\n",
        "$$ not a formula $$\n",
    ] {
        let map = build_display_map(not_a_formula, Revision(46), usize::MAX);
        assert!(
            map.blocks.iter().all(|block| block.formula.is_none()),
            "{not_a_formula:?} must stay text"
        );
    }

    // A caret on the line reveals the source, so the projection stops naming a formula.
    let revealed = build_display_map("$$x$$\n", Revision(47), 0);
    assert!(revealed.blocks[0].formula.is_none());
    assert!(revealed.blocks[0].visible_text().contains("$$"));
}

#[test]
fn table_parser_ignores_escaped_and_inline_code_pipes() {
    let source = "| left\\|pipe | `code|pipe` |\n| --- | --- |\n| x | y |\n";
    let map = build_display_map(source, Revision(42), usize::MAX);
    let header = map.blocks[0].table_row.as_ref().expect("rendered header");
    assert_eq!(header.cells.len(), 2);
    assert_eq!(header.cells[0].text, "left|pipe");
    assert_eq!(header.cells[1].text, "code|pipe");
}

/// A rendered row draws its cells and nothing else, so its visible text has to *be* the cells --
/// no pipes, no padding, and no hidden Markdown left in either of them.
///
/// This is the property the renderer slices a prepared row by and the pointer maps a position
/// through, so it is asserted as one rule over every cell rather than cell by cell: the row's
/// visible text is the cells' texts concatenated, and each cell's recorded range names exactly its
/// own text. The `\|` case is in here on purpose -- the backslash is syntax the table hides, and a
/// row that kept it would be one byte wider than the cell it draws.
#[test]
fn a_rendered_table_row_visible_text_is_exactly_its_cells() {
    for source in [
        "| Name | Count |\n| :--- | ---: |\n| **Vault** | 2 |\n",
        "| left\\|pipe | `code|pipe` |\n| --- | --- |\n| x | y |\n",
        "| 日本語 | name |\n| --- | --- |\n| あ | verylongword |\n",
        "| a |  |\n| --- | --- |\n|  | b |\n",
    ] {
        let map = build_display_map(source, Revision(70), usize::MAX);
        for block in &map.blocks {
            let Some(row) = block.table_row.as_ref() else {
                continue;
            };
            let visible = block.visible_text();
            let mut expected = String::new();
            let mut cursor = 0usize;
            for cell in &row.cells {
                assert_eq!(
                    cell.visible.start, cursor,
                    "a cell's visible range must begin where the previous one ended"
                );
                assert_eq!(
                    &visible[cell.visible.clone()],
                    cell.text,
                    "the row's visible text must hold the cell's text at the cell's own range"
                );
                assert_eq!(
                    cell.visible.end - cell.visible.start,
                    cell.text.len(),
                    "a cell's visible range must be its text, byte for byte"
                );
                expected.push_str(&cell.text);
                cursor = cell.visible.end;
            }
            assert_eq!(
                visible, expected,
                "the row's visible text is its cells concatenated"
            );
            assert!(
                visible.len() < block.source.end.0 - block.source.start.0,
                "a rendered row hides its chrome, so it must be shorter than its source: {visible:?}"
            );
        }
    }
}

/// A click inside a rendered cell must name a byte **inside that cell**.
///
/// Iteration 103, item 1a. The row's visible text is the cells concatenated, so the pipes and the
/// padding between two cells occupy no visible width at all. A byte on a cell boundary — and every
/// byte of an empty cell — therefore resolved to the end of the run *before* the cell, which is the
/// hidden chrome ahead of it: clicking the empty column a `+` had just added put the caret before
/// the pipe, so the next keystroke landed in the previous cell.
#[test]
fn a_click_inside_a_table_cell_names_a_byte_inside_that_cell() {
    // The two shapes the `+` controls produce: an empty trailing column and an empty middle cell.
    for source in [
        "| a | b |  |\n| --- | --- | --- |\n| c | d |  |\n",
        "| a |  | c |\n| --- | --- | --- |\n| x |  | z |\n",
    ] {
        let map = build_display_map(source, Revision(72), usize::MAX);
        for block in &map.blocks {
            let Some(row) = block.table_row.as_ref() else {
                continue;
            };
            for (index, cell) in row.cells.iter().enumerate() {
                // Every byte the cell's own visible text can be asked about, plus the one past its
                // end, which is where a click past the text lands.
                for visible in cell.visible.start..=cell.visible.end {
                    let mapped = cell_visible_byte_to_source(block, cell, visible);
                    assert!(
                        mapped.0 >= cell.source.start.0 && mapped.0 <= cell.source.end.0,
                        "cell {index} of {source:?}: visible {visible} mapped to {} outside {:?}",
                        mapped.0,
                        cell.source
                    );
                }
            }
        }
    }

    // The empty trailing cell of `| a | b |  |`: its own insertion point, not the `a` it sits behind.
    let source = "| a | b |  |\n| --- | --- | --- |\n";
    let map = build_display_map(source, Revision(73), usize::MAX);
    let header = map.blocks[0].table_row.as_ref().expect("rendered header");
    let empty = &header.cells[2];
    assert_eq!(empty.text, "");
    assert_eq!(empty.visible, 2..2);
    assert_eq!(
        empty.source.start.0, 11,
        "the cell sits between the last two pipes"
    );
    // The plain mapping cannot answer this cell at all: it resolves the position to the end of the
    // run *before* it, which is the previous cell — the defect. Pinned as a relationship rather than
    // as a byte, because which byte it answers is an artifact of how the hidden chrome is split and
    // has no meaning of its own; what matters is that it never lands in the empty cell.
    let plain = visible_byte_to_source(&map.blocks[0], 2);
    assert!(
        plain.0 < empty.source.start.0,
        "the plain mapping answered {plain:?}, which is not the empty cell"
    );
    assert_eq!(
        cell_visible_byte_to_source(&map.blocks[0], empty, 2),
        empty.source.start,
        "the cell-aware mapping answers the empty cell itself"
    );
}

#[test]
fn rendered_table_carries_table_level_column_metrics_shared_by_every_row() {
    // The widest cell of column 0 is the body row and the widest min-content run is `2026-09-11`;
    // column 1 is dominated by its header. Metrics must come from the whole table, not one row.
    let source = "| Status | Note |\n| --- | --- |\n| ok | a short note |\n| archived 2026-09-11 | longer body text here |\n";
    let map = build_display_map(source, Revision(43), usize::MAX);

    let header = map.blocks[0].table_row.as_ref().expect("rendered header");
    let body = map.blocks[2].table_row.as_ref().expect("rendered body");
    let last = map.blocks[3].table_row.as_ref().expect("rendered body");

    assert_eq!(header.columns.columns.len(), 2);
    // Column 0: the longest cell is the archived row, and its longest unbreakable run is the date
    // (the space before it is a break opportunity, the dashes are not).
    assert_eq!(
        header.columns.columns[0].longest_cell,
        "archived 2026-09-11"
    );
    assert_eq!(header.columns.columns[0].longest_token, "2026-09-11");
    // Column 1: `longer body text here` is longer than the header `Note`.
    assert_eq!(
        header.columns.columns[1].longest_cell,
        "longer body text here"
    );
    assert_eq!(header.columns.columns[1].longest_token, "longer");

    // Every row of one table shares one allocation, so the renderer can key its measurement cache on
    // it and a partially materialized table still lays out identically.
    assert!(std::sync::Arc::ptr_eq(&header.columns, &body.columns));
    assert!(std::sync::Arc::ptr_eq(&header.columns, &last.columns));
}

#[test]
fn rendered_table_column_metrics_ignore_the_separator_row() {
    // The delimiter row is chrome. Its long `---` runs must not become the column's max-content
    // width, or every table would reserve room for syntax it never renders.
    let source = "| a | b |\n| :-------- | --------: |\n| 1 | 2 |\n";
    let map = build_display_map(source, Revision(44), usize::MAX);
    let header = map.blocks[0].table_row.as_ref().expect("rendered header");
    assert_eq!(header.columns.columns[0].longest_cell, "a");
    assert_eq!(header.columns.columns[1].longest_cell, "b");
    assert_eq!(header.columns.columns[0].longest_token, "a");
}

#[test]
fn rendered_table_column_metrics_treat_cjk_min_content_as_one_character() {
    // CJK breaks between characters, so a full-width cell must not reserve the width of the whole
    // run; the Latin column next to it still reports its longest word.
    let source = "| 日本語のテキスト | name |\n| --- | --- |\n| あ | verylongword |\n";
    let map = build_display_map(source, Revision(45), usize::MAX);
    let header = map.blocks[0].table_row.as_ref().expect("rendered header");
    assert_eq!(header.columns.columns[0].longest_token, "日");
    assert_eq!(header.columns.columns[0].longest_cell, "日本語のテキスト");
    assert_eq!(header.columns.columns[1].longest_token, "verylongword");
}

#[test]
fn separate_tables_do_not_share_column_metrics() {
    let source = "| a |\n| --- |\n\n| a much wider cell |\n| --- |\n";
    let map = build_display_map(source, Revision(46), usize::MAX);
    let first = map.blocks[0].table_row.as_ref().expect("first header");
    let second = map.blocks[3].table_row.as_ref().expect("second header");
    assert_ne!(first.group, second.group);
    assert_eq!(first.columns.columns[0].longest_cell, "a");
    assert_eq!(second.columns.columns[0].longest_cell, "a much wider cell");
    assert!(!std::sync::Arc::ptr_eq(&first.columns, &second.columns));
}

#[test]
fn reading_mode_tables_carry_the_same_column_metrics() {
    let source = "| Status | Note |\n| --- | --- |\n| ok | a much longer body note |\n";
    let map = build_reading_display_map(source, Revision(47));
    let header = map.blocks[0].table_row.as_ref().expect("rendered header");
    assert_eq!(header.columns.columns.len(), 2);
    assert_eq!(
        header.columns.columns[1].longest_cell,
        "a much longer body note"
    );
    let body = map.blocks[2].table_row.as_ref().expect("rendered body");
    assert!(std::sync::Arc::ptr_eq(&header.columns, &body.columns));
}

/// Iteration 126: a table cell's inline formula is kept as a Math metric part, so the renderer can
/// measure the rendered-width placeholder instead of reserving the LaTeX source width.
#[test]
fn table_column_metric_cells_keep_inline_formula_parts() {
    let source = "| Mass | Formula |\n| --- | --- |\n| 46 kg | $\\pi_k \\approx 5{,}5$ |\n";
    let map = build_display_map(source, Revision(48), usize::MAX);
    let header = map.blocks[0].table_row.as_ref().expect("rendered header");
    let parts = &header.columns.columns[1].metric_cells;
    assert_eq!(parts.len(), 2, "header and body cells are both recorded");
    let has_math = parts.iter().any(|cell| {
        cell.iter().any(|part| {
            matches!(
                part,
                inkvault_core::display_map::MarkdownTableMetricPart::Math(latex)
                    if latex == "\\pi_k \\approx 5{,}5"
            )
        })
    });
    assert!(has_math, "the formula cell lost its Math part: {parts:?}");
}

/// A collapsed list marker is either the literal `-`/`*`/`+` or the typographic bullet, and exactly
/// one compile-time constant decides which (iteration 86, item 2).
///
/// The test states the invariant both ways round, so it is not a second place that has to be edited
/// when the constant is flipped: with substitution on the marker is a `Replacement` labelled `• `,
/// with it off the marker is ordinary `Text` carrying `TextStyleId::ListMarker`. What must never
/// happen is neither — a marker that is body-coloured, or one that is both a replacement and text.
#[test]
fn a_collapsed_list_marker_follows_the_substitution_constant() {
    let map = build_display_map("- item\n", Revision(11), 99);
    let block = &map.blocks[0];
    let marker_runs = block
        .runs
        .iter()
        .filter(|run| match run {
            VisualRun::Replacement { label, .. } => {
                label.as_str() == inkvault_core::display_map::LIST_BULLET_LABEL
            }
            VisualRun::Text {
                style: TextStyleId::ListMarker,
                ..
            } => true,
            _ => false,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        marker_runs.len(),
        1,
        "exactly one run carries the marker: {:?}",
        block.runs
    );
    if inkvault_core::display_map::LIST_BULLET_SUBSTITUTION {
        assert!(matches!(marker_runs[0], VisualRun::Replacement { .. }));
        assert_eq!(block.visible_text(), "• item");
    } else {
        assert!(matches!(
            marker_runs[0],
            VisualRun::Text {
                style: TextStyleId::ListMarker,
                text,
                ..
            } if text == "- "
        ));
        assert_eq!(block.visible_text(), "- item");
    }
}

/// Iteration 91, item 10: a delimiter only means formatting when it **hugs** its text.
///
/// `a * b * c` is arithmetic. The projection used to make `b` italic, which is the "курсив даже
/// когда `*` стоит с пробелами по бокам" the reader reported; every editor they compared against
/// treats the spaced star as an ordinary character.
#[test]
fn a_delimiter_separated_by_spaces_is_not_emphasis() {
    let spaced = build_display_map("a * b * c", Revision(60), 99);
    assert_eq!(spaced.blocks[0].visible_text(), "a * b * c");
    assert!(
        !spaced.blocks[0].runs.iter().any(|run| matches!(
            run,
            VisualRun::Text {
                style: TextStyleId::Emphasis,
                ..
            }
        )),
        "a spaced star is arithmetic: {:?}",
        spaced.blocks[0].runs
    );

    let spaced_strong = build_display_map("a ** b ** c", Revision(61), 99);
    assert!(
        !spaced_strong.blocks[0].runs.iter().any(|run| matches!(
            run,
            VisualRun::Text {
                style: TextStyleId::Strong,
                ..
            }
        )),
        "a spaced double star is arithmetic too: {:?}",
        spaced_strong.blocks[0].runs
    );

    // The hugging form keeps working on both sides of the rule.
    let hugged = build_display_map("a *b* c", Revision(62), 99);
    assert!(hugged.blocks[0].runs.iter().any(|run| matches!(
        run,
        VisualRun::Text { style: TextStyleId::Emphasis, text, .. } if text == "b"
    )));
    // An opening delimiter hugging text and a closing one preceded by a space is not a pair.
    let half = build_display_map("a *b * c", Revision(63), 99);
    assert!(
        !half.blocks[0].runs.iter().any(|run| matches!(
            run,
            VisualRun::Text {
                style: TextStyleId::Emphasis,
                ..
            }
        )),
        "the closing star is preceded by a space, so it closes nothing: {:?}",
        half.blocks[0].runs
    );
}

/// Iteration 91, item 10: `\*` is a literal star, and the backslash is hidden until the caret
/// touches the character it protects.
#[test]
fn a_backslash_escapes_its_character_and_returns_on_reveal() {
    use inkvault_core::display_map::build_display_map_with_cursor;

    let source = r"a \*b\* c";
    let inactive = build_display_map(source, Revision(64), 99);
    assert_eq!(
        inactive.blocks[0].visible_text(),
        "a *b* c",
        "the backslashes are escapes, not text"
    );
    assert!(
        !inactive.blocks[0].runs.iter().any(|run| matches!(
            run,
            VisualRun::Text {
                style: TextStyleId::Emphasis,
                ..
            }
        )),
        "an escaped star is not a delimiter: {:?}",
        inactive.blocks[0].runs
    );

    // The caret on the escaped star brings *that* backslash back and leaves the other hidden.
    let star = source.find('*').expect("the source has a star");
    let touched = build_display_map_with_cursor(source, Revision(65), 0, Some(SourceOffset(star)));
    assert_eq!(
        touched.blocks[0].visible_text(),
        r"a \*b* c",
        "the touched escape is shown, the untouched one stays hidden"
    );
}

/// An escaped closing delimiter closes nothing, so the opening one has no partner.
#[test]
fn an_escaped_star_cannot_close_emphasis() {
    let map = build_display_map(r"*a \*", Revision(66), 99);
    assert_eq!(map.blocks[0].visible_text(), "*a *");
    assert!(
        !map.blocks[0].runs.iter().any(|run| matches!(
            run,
            VisualRun::Text {
                style: TextStyleId::Emphasis,
                ..
            }
        )),
        "the only closing candidate is escaped: {:?}",
        map.blocks[0].runs
    );
}

/// The note's annotation, not its prose (iteration 97, item 1).
///
/// Three things have to hold at once for the block to be an annotation rather than text that happens
/// to start with three hyphens: the delimiters are **not** a thematic rule, nothing inside is Markdown
/// (so `# comment` keeps its `#` and `**x**` keeps its asterisks), and the whole block carries the
/// frontmatter style so the app can set it in the code font.
#[test]
fn a_leading_frontmatter_block_is_an_annotation_and_not_markdown() {
    let source =
        "---\nname: iterative-development\n# not a heading\nnote: **not strong**\n---\nbody\n";
    let map = build_display_map(source, Revision(70), 99);

    for index in 0..5 {
        assert_eq!(
            map.blocks[index].block_style,
            TextStyleId::Frontmatter,
            "block {index} is part of the annotation: {:?}",
            map.blocks[index].runs
        );
        assert!(
            map.blocks[index].runs.iter().all(|run| matches!(
                run,
                VisualRun::Text {
                    style: TextStyleId::Frontmatter,
                    ..
                }
            )),
            "block {index} holds one raw run: {:?}",
            map.blocks[index].runs
        );
    }
    // The raw text survives byte for byte, which is what keeps the annotation editable.
    assert_eq!(map.blocks[2].visible_text(), "# not a heading");
    assert_eq!(map.blocks[3].visible_text(), "note: **not strong**");
    // The note's own text is untouched by the classification.
    assert_eq!(map.blocks[5].block_style, TextStyleId::Body);
    assert_eq!(map.blocks[5].visible_text(), "body");
}

/// A `---` that does not open the file is a CommonMark thematic break, and stays one.
#[test]
fn a_thematic_break_is_not_a_frontmatter_block() {
    let source = "text\n\n---\n\nname: x\n";
    let map = build_display_map(source, Revision(71), 99);
    let rule = map
        .blocks
        .iter()
        .find(|block| block.visible_text() == "---")
        .expect("the rule keeps its characters");
    assert_ne!(rule.block_style, TextStyleId::Frontmatter);
    let name = map
        .blocks
        .iter()
        .find(|block| block.visible_text() == "name: x")
        .expect("the line after the rule is ordinary text");
    assert_eq!(name.block_style, TextStyleId::Body);
}

/// The caret inside the annotation must not turn it back into Markdown, and must not hide it either.
#[test]
fn revealing_a_frontmatter_line_keeps_the_annotation_style() {
    let source = "---\nname: x\n---\nbody\n";
    let map = build_display_map(source, Revision(72), 1);
    assert_eq!(map.blocks[1].block_style, TextStyleId::Frontmatter);
    assert_eq!(map.blocks[1].visible_text(), "name: x");
    assert_eq!(map.blocks[0].visible_text(), "---");
    assert_eq!(map.blocks[2].visible_text(), "---");
}

/// Reading mode keeps one row per line and never folds the annotation into the paragraph below it.
#[test]
fn reading_mode_keeps_the_frontmatter_as_its_own_block() {
    let source = "---\nname: x\n---\nthe body continues\n";
    let map = build_reading_display_map(source, Revision(73));
    // Four source lines plus the editable empty last line the projection always keeps.
    assert_eq!(map.blocks.len(), 5);
    assert_eq!(map.blocks[0].visible_text(), "---");
    assert_eq!(map.blocks[1].block_style, TextStyleId::Frontmatter);
    assert_eq!(map.blocks[3].visible_text(), "the body continues");
}

/// The row renderer's question, asked of the projection: **is this line one picture?**
///
/// The projection answers with a `VisualRun::Image` carrying the target, the label and the content
/// key, and since ADR-0249 it answers that whatever the caret is doing. There used to be a second
/// rule here (`lone_embedded_image`) that re-projected the line because the run disappeared under
/// the caret; the run no longer disappears, so the second rule is gone and this is the only answer.
#[test]
fn a_line_that_is_one_embedded_image_is_named_with_its_target() {
    let line = "![portrait](media/portrait.png)";
    let map = build_display_map(line, Revision(73), 99);
    let (target, label) = map.blocks[0]
        .runs
        .iter()
        .find_map(|run| match run {
            VisualRun::Image { target, label, .. } => Some((target.clone(), label.clone())),
            _ => None,
        })
        .expect("a lone embed is a picture row");
    assert_eq!(&line[target.start.0..target.end.0], "media/portrait.png");
    assert_eq!(label, "IMAGE · portrait");
    // Surrounding whitespace is the projection's own allowance, not a second rule.
    let padded = "   ![a](b.png)  ";
    let map = build_display_map(padded, Revision(74), 99);
    let target = map.blocks[0]
        .runs
        .iter()
        .find_map(|run| match run {
            VisualRun::Image { target, .. } => Some(target.clone()),
            _ => None,
        })
        .expect("padding does not stop a line being one picture");
    assert_eq!(&padded[target.start.0..target.end.0], "b.png");
}

/// Everything that is *not* one picture, which is what keeps a sentence with an inline image from
/// becoming a picture block: prose beside the embed, a second embed, a plain link, plain text.
#[test]
fn a_picture_inside_a_sentence_is_not_a_picture_row() {
    for line in [
        "text ![](a.png) text",
        "![](a.png) ![](b.png)",
        "[a link](a.png)",
        "just text",
        "",
    ] {
        let map = build_display_map(line, Revision(75), 99);
        let images = map.blocks[0]
            .runs
            .iter()
            .filter(|run| matches!(run, VisualRun::Image { .. }))
            .count();
        // A sentence with an embed keeps the *inline* replacement — one image run beside text — and
        // is therefore not a picture row. The row rule is `editor_block::standalone_image`, which
        // accepts an image run only when nothing else in the block is text.
        let is_picture_row = images == 1
            && map.blocks[0].runs.iter().all(|run| match run {
                VisualRun::Image { .. } | VisualRun::Hidden { .. } => true,
                VisualRun::Text { text, .. } => text.trim().is_empty(),
                _ => false,
            });
        assert!(
            !is_picture_row,
            "{line:?} must not be a picture row ({} image runs)",
            images
        );
    }
}

/// A picture row whose caret is on it: since ADR-0249 the projection answers **exactly** the same
/// thing as when the caret is elsewhere. That is the whole point of the rule — the row cannot
/// flicker between a picture and a two-megabyte base64 string because the reader put a caret near
/// it, and the reveal key stops depending on an image at all.
#[test]
fn a_picture_row_is_identical_whether_or_not_the_caret_is_on_it() {
    let source = "![a](b.png)\n";
    let away = build_display_map(source, Revision(76), 99);
    let on_it = build_display_map(source, Revision(77), 0);
    assert_eq!(
        away.blocks[0].runs, on_it.blocks[0].runs,
        "a caret on a picture row changed its projection"
    );
    let target = on_it.blocks[0]
        .runs
        .iter()
        .find_map(|run| match run {
            VisualRun::Image { target, .. } => Some(target.clone()),
            _ => None,
        })
        .expect("the caret line still carries its image run");
    assert_eq!(&source[target.start.0..target.end.0], "b.png");
}
