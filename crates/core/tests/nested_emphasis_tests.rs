//! Nested emphasis and delimiter-run closing (iteration 112, item 5).
//!
//! The brief's example is `**читаемый современный low-poly в духе *The Colonists***`: bold over
//! the whole phrase, the game title italic inside it, and no asterisk left visible. Before this
//! test the outer `**` closed on the first two stars of the final run, so the third star was painted
//! as literal text and the inner `*` pair stayed inside one flat strong run.

use inkvault_core::{
    Revision,
    display_map::{TextStyleId, VisualRun, build_display_map},
};

fn styled_runs(source: &str) -> Vec<(TextStyleId, String)> {
    let map = build_display_map(source, Revision(1), 99);
    map.blocks[0]
        .runs
        .iter()
        .filter_map(|run| match run {
            VisualRun::Text { style, text, .. } => Some((*style, text.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn italic_inside_bold_is_both_and_hides_every_asterisk() {
    let source = "**читаемый современный low-poly в духе *The Colonists***,";
    let map = build_display_map(source, Revision(1), 99);
    assert_eq!(
        map.blocks[0].visible_text(),
        "читаемый современный low-poly в духе The Colonists,"
    );

    let runs = styled_runs(source);
    // The body of the strong run is bold...
    assert!(
        runs.iter()
            .any(|(style, text)| *style == TextStyleId::Strong && text.contains("читаемый")),
        "the outer phrase is bold: {runs:?}"
    );
    // ...and the title keeps both weights rather than losing the outer one.
    assert!(
        runs.iter()
            .any(|(style, text)| *style == TextStyleId::StrongEmphasis && text == "The Colonists"),
        "the inner title is bold and italic: {runs:?}"
    );
}

#[test]
fn a_triple_star_run_opens_bold_and_italic_together() {
    let source = "***both***";
    let map = build_display_map(source, Revision(1), 99);
    assert_eq!(map.blocks[0].visible_text(), "both");
    assert_eq!(
        styled_runs(source),
        vec![(TextStyleId::StrongEmphasis, "both".to_owned())]
    );
}

/// CommonMark reads `**a***` as strong `a` followed by a literal star, not as strong `a*`. The
/// outer strong must not steal a star the content does not claim.
#[test]
fn a_trailing_star_without_an_inner_pair_stays_literal() {
    let source = "**a***";
    let map = build_display_map(source, Revision(1), 99);
    assert_eq!(map.blocks[0].visible_text(), "a*");
    assert!(
        styled_runs(source)
            .iter()
            .any(|(style, text)| *style == TextStyleId::Strong && text == "a")
    );
}
