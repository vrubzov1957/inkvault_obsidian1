use inkvault_core::{Revision, display_map::{TextStyleId, VisualRun, build_display_map}};

#[test]
fn hides_heading_and_strong_delimiters_off_active_line() {
    let map = build_display_map("# Title\nThis is **bold**.\n", Revision(1), 99);
    assert_eq!(map.blocks[0].visible_text(), "Title");
    assert_eq!(map.blocks[1].visible_text(), "This is bold.");
    assert!(map.blocks[1].runs.iter().any(|run| matches!(run, VisualRun::Text { style: TextStyleId::Strong, .. })));
}

#[test]
fn active_line_is_raw_source() {
    let map = build_display_map("**bold**\n", Revision(1), 0);
    assert_eq!(map.blocks[0].visible_text(), "**bold**");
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
