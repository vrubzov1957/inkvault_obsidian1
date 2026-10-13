use super::*;
use inkvault_core::vault::model::FileObservation;

#[test]
fn long_tree_rename_scroll_keeps_caret_inside_viewport() {
    assert_eq!(rename_scroll_offset(20.0, 200.0, 100.0), 0.0);
    assert_eq!(rename_scroll_offset(180.0, 200.0, 100.0), 88.0);
    let scroll = rename_scroll_offset(130.0, 260.0, 100.0);
    assert!(130.0 - scroll <= 100.0);
    assert!(130.0 - scroll >= 0.0);
}

/// The inline title reuses the tree's rename geometry, but unlike the tree it has no persisted
/// width: the offset is only defined once the row has been measured. These are the three states
/// that matter — a name shorter than the row must not scroll at all, a caret past the right edge
/// must scroll exactly far enough to clear the 8 px guard, and the offset may never exceed
/// `text_width - viewport_width` or the start of the name would be pushed off the left edge.
#[test]
fn inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row() {
    // Cursor at the very start of a long name: the start of the name stays visible.
    assert_eq!(rename_scroll_offset(0.0, 900.0, 400.0), 0.0);
    // Cursor at the tail: scroll so the caret sits `right_guard` inside the right edge.
    let scroll = rename_scroll_offset(880.0, 900.0, 400.0);
    assert_eq!(scroll, 880.0 - (400.0 - 8.0));
    // The offset is capped at the overflow, so the leftmost characters are never clipped away.
    let capped = rename_scroll_offset(900.0, 900.0, 400.0);
    assert_eq!(capped, 500.0);
}

/// The "line being spoken" heuristic, end to end on the pure parts: a fraction of the audio
/// becomes a fraction of the chunk's characters, and that offset becomes a source line. The
/// worked example is the one the requirement is written against — 4.1 s of a 10 s chunk with
/// 1000 characters is roughly the 410th character.
#[test]
fn spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters() {
    let spoken = (0..1_000).map(SourceOffset).collect::<Vec<_>>();
    let byte = read_aloud_offset_in_chunk(&spoken, 4.1 / 10.0).expect("non-empty projection");
    assert_eq!(byte, 410);
    assert_eq!(read_aloud_offset_in_chunk(&spoken, 0.0), Some(0));
    // The last spoken character, never one past it: a byte beyond the last character is a byte
    // outside the text being read, which is where the band was landing.
    assert_eq!(read_aloud_offset_in_chunk(&spoken, 1.0), Some(999));
    // Out-of-range fractions clamp instead of running off the chunk.
    assert_eq!(read_aloud_offset_in_chunk(&spoken, -3.0), Some(0));
    assert_eq!(read_aloud_offset_in_chunk(&spoken, 7.5), Some(999));
    // An empty projection has nothing to point at.
    assert_eq!(read_aloud_offset_in_chunk(&[], 0.5), None);
}

/// Pausing must freeze the in-chunk position rather than let it keep growing with wall time.
/// The freeze is expressed as `running = None`, so this is the whole of the guarantee.
#[test]
fn paused_read_aloud_position_is_frozen_at_the_pause() {
    let frozen = Duration::from_millis(4_100);
    // While running, the anchor keeps adding to the frozen part.
    assert_eq!(
        read_aloud_position(frozen, Some(Duration::from_millis(900))),
        Duration::from_millis(5_000)
    );
    // While paused there is no running part, so the value stays exactly where the pause left it
    // no matter how long the user waits.
    assert_eq!(read_aloud_position(frozen, None), frozen);
    // Resuming re-anchors from the frozen value, so the position continues instead of restarting.
    assert_eq!(
        read_aloud_position(frozen, Some(Duration::from_millis(1))),
        Duration::from_millis(4_101)
    );
}

/// The band's row is the row the character is *painted* on, and a wrap boundary byte is painted
/// at the start of the row **below** it.
///
/// Both of the band's defects came from this byte belonging to two different rows in two
/// different computations: the row index has to agree with `WrappedLine::paint`, which resets
/// the glyph origin to `origin.x` and advances y *at* the boundary, rather than with
/// `TextLayout::position_for_index`, which resolves that byte to the row above.
#[test]
fn a_wrap_boundary_byte_opens_the_row_below_it() {
    let boundaries = [10usize, 24, 40];
    assert_eq!(wrapped_row_index(boundaries.into_iter(), 0), 0);
    assert_eq!(wrapped_row_index(boundaries.into_iter(), 9), 0);
    // The boundary byte itself is the first byte of the next row, not the last of this one.
    assert_eq!(wrapped_row_index(boundaries.into_iter(), 10), 1);
    assert_eq!(wrapped_row_index(boundaries.into_iter(), 23), 1);
    assert_eq!(wrapped_row_index(boundaries.into_iter(), 24), 2);
    assert_eq!(wrapped_row_index(boundaries.into_iter(), 40), 3);
    // Past the last boundary the row index is the row count, which is what the caller clamps
    // the end byte with.
    assert_eq!(wrapped_row_index(boundaries.into_iter(), 4_096), 3);
    // A line that never wrapped is one row, whatever byte it is asked about.
    assert_eq!(wrapped_row_index(std::iter::empty(), 12), 0);
}

/// The estimate is a *point* now, and it is a point in the **spoken** text. A chunk whose source
/// carries markup the synthesizer never sees must not have that markup counted, or the band
/// runs ahead of the voice by exactly the amount of markup in front of the current word.
#[test]
fn spoken_estimate_ignores_the_markup_the_synthesizer_never_sees() {
    // `## Heading.` in the source: the `##` and the space are stripped before synthesis, so the
    // projection is six characters long and starts at the byte the `H` sits on.
    let spoken = [7usize, 8, 9, 10, 11, 12].map(SourceOffset).to_vec();
    assert_eq!(read_aloud_offset_in_chunk(&spoken, 0.0), Some(7));
    assert_eq!(read_aloud_offset_in_chunk(&spoken, 0.5), Some(10));
    assert_eq!(read_aloud_offset_in_chunk(&spoken, 1.0), Some(12));
}

/// A length that has to hold a line of text must carry the same factor that text carries.
///
/// The chooser's width decides where its description wraps. As a `rems(..)` length it carried
/// `ui_zoom` alone, while the text beside it carried `ui_zoom` and `ui_font_size / 13`. At the reader's
/// 15 that made the description 1.1538x wider inside a box that had not grown, so it wrapped — and the
/// wrapped line was paid for by the command list, which scrolled and cut the last card.
#[test]
fn a_scaled_length_carries_the_same_factor_as_the_text_it_holds() {
    for ui_font_size in [10.0_f32, 13.0, 15.0, 22.0] {
        for ui_zoom in [1.0_f32, 1.5] {
            let settings = AppSettings {
                ui_font_size,
                ui_zoom,
                ..AppSettings::default()
            };
            assert_eq!(
                ui_px(&settings, 560.0),
                ui_text_px(&settings, 560.0),
                "a box and the text inside it must scale together at {ui_font_size}px / {ui_zoom}x"
            );
        }
    }
}

/// The reference interface font size is the setting the dialog's constants were tuned at, so a scaled
/// length is its nominal value there. That is what keeps the change invisible at the default.
#[test]
fn a_scaled_length_is_its_nominal_value_at_the_reference_font_size() {
    let settings = AppSettings {
        ui_font_size: DEFAULT_UI_FONT_SIZE,
        ui_zoom: 1.0,
        ..AppSettings::default()
    };
    assert_eq!(ui_px(&settings, 560.0), px(560.0));
    assert_eq!(ui_px(&settings, 16.0), px(16.0));
}

/// It tracks both controls: the font size through its own clamped scale, the zoom multiplicatively.
#[test]
fn a_scaled_length_grows_with_the_font_size_and_the_zoom() {
    let at = |ui_font_size: f32, ui_zoom: f32| {
        ui_px(
            &AppSettings {
                ui_font_size,
                ui_zoom,
                ..AppSettings::default()
            },
            100.0,
        )
    };
    // The reader's setting, and the one the reported defect was measured at.
    assert!((f32::from(at(15.0, 1.0)) - 115.384_62).abs() < 0.01);
    // The zoom is multiplicative on top of the font scale, exactly as it is for text.
    assert_eq!(at(13.0, 1.5), px(150.0));
    // The scale is clamped, so a font size past the range cannot run away with the layout.
    assert!((f32::from(at(30.0, 1.0)) - 170.0).abs() < 0.01);
}

#[test]
fn short_inline_title_name_never_scrolls() {
    assert_eq!(rename_scroll_offset(120.0, 130.0, 400.0), 0.0);
}

/// A rename lane uses the width it actually painted, and only falls back while no frame has
/// measured it. The defect this pins is an over-estimated viewport: `rename_scroll_offset` clamps
/// its travel to `text_width − viewport_width`, so too large a viewport means too little scroll
/// and the caret settles past the right edge.
#[test]
fn a_rename_lane_prefers_its_measured_width_over_its_estimate() {
    let measured = Bounds::new(
        Point {
            x: px(0.0),
            y: px(0.0),
        },
        size(px(150.0), px(22.0)),
    );
    assert_eq!(rename_lane_width(Some(measured), 400.0), 150.0);
    // No frame has measured it yet: the estimate is what keeps the first frame sane.
    assert_eq!(rename_lane_width(None, 400.0), 400.0);
    // A degenerate capture is not a measurement; the estimate is still the better answer.
    let empty = Bounds::new(
        Point {
            x: px(0.0),
            y: px(0.0),
        },
        size(px(0.0), px(22.0)),
    );
    assert_eq!(rename_lane_width(Some(empty), 400.0), 400.0);
    // A degenerate *estimate* still cannot produce a zero-width lane.
    assert_eq!(rename_lane_width(None, 0.0), 1.0);
    assert_eq!(rename_lane_width(Some(empty), 0.0), 1.0);
}

/// The measured lane and the estimate disagree in exactly the direction the report described:
/// the estimate lets the caret travel less, so it lands past the right edge.
#[test]
fn an_over_estimated_lane_is_what_left_the_caret_off_the_edge() {
    let caret_x = 600.0_f32;
    let text_width = 640.0_f32;
    let measured = 150.0_f32;
    let estimate = 400.0_f32;
    let with_measured = rename_scroll_offset(caret_x, text_width, measured);
    let with_estimate = rename_scroll_offset(caret_x, text_width, estimate);
    assert!(
        with_estimate < with_measured,
        "an over-estimated viewport must scroll less, not more"
    );
    // With the measured lane the caret sits inside it, less the 8 px right guard.
    assert!(caret_x - with_measured <= measured - 8.0 + 0.001);
}

/// A single-line field's selection highlight falls in exactly one half of the caret split, and
/// the half it falls in is decided by the direction of the selection.
#[test]
fn a_selection_highlight_falls_in_one_half_of_the_caret_split() {
    // Forward: the selection ends on the caret, so it is wholly in the text before it.
    assert_eq!(
        selection_highlight_halves(4, 1, 4, false),
        (Some(1..4), None)
    );
    // Reversed: it begins on the caret, so it is wholly in the text after it, and the range is
    // relative to that half's own first byte.
    assert_eq!(
        selection_highlight_halves(1, 1, 4, true),
        (None, Some(0..3))
    );
    // An empty selection marks nothing, in either direction.
    assert_eq!(selection_highlight_halves(2, 2, 2, false), (None, None));
    assert_eq!(selection_highlight_halves(2, 2, 2, true), (None, None));
    // A selection over the whole query, caret at its end — the forward shape, and the only shape
    // a forward selection can have: the caret *is* its end.
    assert_eq!(
        selection_highlight_halves(7, 0, 7, false),
        (Some(0..7), None)
    );
    // The same span selected backwards: the caret is its start, so the range is relative to the
    // half that begins there.
    assert_eq!(
        selection_highlight_halves(0, 0, 7, true),
        (None, Some(0..7))
    );
}

/// An unlabelled tab is the theme's own surface, byte for byte; a labelled one is a *gentle*
/// tint of it, which is what the report asked for and what keeps the strip cheap.
#[test]
fn a_tab_ground_is_the_theme_surface_until_a_label_tints_it() {
    let inactive = BG_TAB_INACTIVE.rgba();
    let active = BG_TAB_ACTIVE.rgba();
    // No label: unchanged, so an unlabelled strip is what it was before labels existed.
    assert_eq!(tab_ground(false, None), inactive);
    assert_eq!(tab_ground(true, None), active);
    // A label tints the ground but never replaces it: still opaque, and no longer the surface.
    let labelled = tab_ground(false, Some(TreeLabelColor::Purple));
    assert_eq!(
        labelled.a, 1.0,
        "a tint is a blend, not a translucent paint"
    );
    assert_ne!(labelled, inactive);
    // The tint is *gentle*: the result is nearer the theme's own surface than the raw swatch, in
    // every channel, which is what "не такие яркие" asked for.
    let raw = tree_label_color(TreeLabelColor::Purple);
    let distance = |a: f32, b: f32| (a - b).abs();
    let to_base = distance(labelled.r, inactive.r) + distance(labelled.g, inactive.g);
    let to_raw = distance(labelled.r, raw.r) + distance(labelled.g, raw.g);
    assert!(
        to_base < to_raw,
        "the tint must stay nearer the theme's surface than the swatch"
    );
    // An active tab takes more of the label than an inactive one, the same way the two surfaces
    // already differ.
    let labelled_active = tab_ground(true, Some(TreeLabelColor::Purple));
    assert!(
        (labelled_active.r - active.r).abs() > (labelled.r - inactive.r).abs(),
        "the active tab must take more of the label"
    );
}

/// Editor fullscreen must hide the Read Aloud palette and bring it back only when it was on
/// screen before, so that a palette the user closed is not resurrected by a fullscreen round
/// trip. It also has to be idempotent: focus mode can be re-entered without an intervening exit
/// (the toggle, the empty-workspace tick and the last-tab close all call it).
#[test]
fn editor_fullscreen_remembers_whether_read_aloud_was_visible() {
    // Open palette, enter, leave: it comes back.
    let (open, remembered) = focus_mode_panel_transition(true, false, true);
    assert!(!open && remembered);
    let (open, remembered) = focus_mode_panel_transition(open, remembered, false);
    assert!(open && !remembered);
    // Closed palette, enter, leave: it stays closed.
    let (open, remembered) = focus_mode_panel_transition(false, false, true);
    assert!(!open && !remembered);
    let (open, remembered) = focus_mode_panel_transition(open, remembered, false);
    assert!(!open && !remembered);
    // Re-entering while already in focus mode cannot overwrite the memory with `false`.
    let (open, remembered) = focus_mode_panel_transition(true, false, true);
    let (open, remembered) = focus_mode_panel_transition(open, remembered, true);
    assert!(!open && remembered);
    let (open, _) = focus_mode_panel_transition(open, remembered, false);
    assert!(open);
}

#[test]
fn rename_target_preserves_file_extension_but_not_folder_suffixes() {
    assert_eq!(
        rename_target_relative_path(&VaultRelativePath("docs/old.md".into()), "new", true,),
        VaultRelativePath("docs/new.md".into())
    );
    assert_eq!(
        rename_target_relative_path(&VaultRelativePath("docs/old.folder".into()), "new", false,),
        VaultRelativePath("docs/new".into())
    );
}

#[test]
fn watcher_echo_is_only_recognized_for_matching_delete_create_pair() {
    let from = VaultRelativePath("old.md".into());
    let to = VaultRelativePath("new.md".into());
    let deltas = vec![
        VaultDelta::Deleted {
            file_id: Some(FileId(7)),
            path: from.clone(),
        },
        VaultDelta::Created(FileObservation {
            path: to.clone(),
            created: None,
            modified: None,
            size: 1,
        }),
    ];
    assert!(watcher_echo_matches_known_rename(&deltas, &from, &to));
    assert!(!watcher_echo_matches_known_rename(
        &deltas,
        &from,
        &VaultRelativePath("other.md".into())
    ));
}

#[test]
fn same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot() {
    let old_nodes = Arc::from([inkvault_core::vault::VaultNode {
        id: FileId(7),
        parent: None,
        name: "old.md".into(),
        relative_path: VaultRelativePath("old.md".into()),
        kind: VaultNodeKind::Markdown,
        flags: inkvault_core::vault::VaultNodeFlags::None,
        created: None,
        modified: None,
        size: 1,
    }]);
    let new_nodes = Arc::from([inkvault_core::vault::VaultNode {
        id: FileId(8),
        parent: None,
        name: "new.md".into(),
        relative_path: VaultRelativePath("new.md".into()),
        kind: VaultNodeKind::Markdown,
        flags: inkvault_core::vault::VaultNodeFlags::None,
        created: None,
        modified: None,
        size: 1,
    }]);
    let cache = TreeProjectionCache {
        tree_version: 42,
        tree_nodes: old_nodes,
        sort_mode: TreeSortMode::NameAscending,
        expanded_epoch: 0,
        manual_epoch: 0,
        rows: Arc::from([]),
    };
    let tree = VaultTreeSnapshot {
        version: 42,
        nodes: new_nodes,
        root_children: Arc::from([FileId(8)]),
        unsupported: Arc::from([]),
    };
    assert!(!tree_projection_cache_matches(
        &cache,
        &tree,
        TreeSortMode::NameAscending,
        0,
        0
    ));
}

/// The two-line flat row's preview is one line: line breaks become single spaces, and a run of
/// blank lines is one space rather than one per break.
#[test]
fn a_flat_preview_collapses_line_breaks_to_single_spaces() {
    assert_eq!(flat_row_preview("first\nsecond"), "first second");
    assert_eq!(flat_row_preview("first\r\nsecond"), "first second");
    assert_eq!(flat_row_preview("first\n\n\nsecond"), "first second");
    assert_eq!(flat_row_preview("  spaced   out  "), "spaced out");
    // A tab is whitespace too, and it must not survive as a literal tab in a single-line field.
    assert_eq!(flat_row_preview("a\tb"), "a b");
    assert!(!flat_row_preview("a\nb").contains('\n'));
}

/// The preview is capped by *characters*, and a cut always shows as a trailing ellipsis.
#[test]
fn a_flat_preview_is_capped_at_128_characters_and_marks_the_cut() {
    let short = "x".repeat(FLAT_ROW_PREVIEW_MAX_CHARS);
    assert_eq!(flat_row_preview(&short), short);
    assert!(
        !flat_row_preview(&short).ends_with('…'),
        "a preview of exactly the cap is not a cut"
    );

    let long = "y".repeat(FLAT_ROW_PREVIEW_MAX_CHARS + 40);
    let preview = flat_row_preview(&long);
    assert_eq!(preview.chars().count(), FLAT_ROW_PREVIEW_MAX_CHARS + 1);
    assert!(preview.ends_with('…'));

    // The cap counts characters, not bytes: a multi-byte body must not be sliced mid-sequence,
    // and 128 Cyrillic characters are 256 bytes.
    let cyrillic = "ж".repeat(FLAT_ROW_PREVIEW_MAX_CHARS + 1);
    let preview = flat_row_preview(&cyrillic);
    assert_eq!(preview.chars().count(), FLAT_ROW_PREVIEW_MAX_CHARS + 1);
    assert!(preview.ends_with('…'));
    assert_eq!(
        preview.chars().filter(|ch| *ch == 'ж').count(),
        FLAT_ROW_PREVIEW_MAX_CHARS
    );
}

/// The warm preview window is anchored on the scroll top and clamped to the row count at both
/// ends, so a caller can index the rows with it unconditionally.
#[test]
fn a_flat_preview_window_is_clamped_to_the_rows_it_has() {
    // Mid-list: the back reach and the forward reach are both honoured.
    assert_eq!(
        flat_preview_window(100, 500),
        100 - FLAT_PREVIEW_WINDOW_BACK..100 + FLAT_PREVIEW_WINDOW_AHEAD
    );
    // At the top there is nothing behind it.
    assert_eq!(flat_preview_window(0, 500), 0..FLAT_PREVIEW_WINDOW_AHEAD);
    // Near the end the window stops at the last row instead of running past it.
    assert_eq!(flat_preview_window(498, 500), 494..500);
    // A scroll top the list has not clamped yet cannot produce an inverted range.
    let window = flat_preview_window(900, 500);
    assert_eq!(window, 500..500);
    assert!(window.start <= window.end);
    // An empty list yields an empty window rather than a panic.
    assert_eq!(flat_preview_window(0, 0), 0..0);
}
