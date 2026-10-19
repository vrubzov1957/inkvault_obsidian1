//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use search_helpers::*;` in `mod.rs` keep every call site
//! unchanged.

use super::spelling::inserted_text_closes_a_word;
use super::*;

/// Which slot of `find_input_bounds` a find field's hit-test bounds live in.
pub(super) fn find_field_slot(field: FindField) -> usize {
    match field {
        FindField::Query => 0,
        FindField::Replace => 1,
    }
}

/// The tooltip key for the search result at `index`.
///
/// One definition, used both by the hover that opens the card and by the leave that closes it: a key
/// the two disagree about would leave a card stranded on screen.
pub(super) fn search_result_tooltip_key(index: usize) -> String {
    format!("search-result-{index}")
}

/// The file's own name out of a vault-relative path, for a message read in one glance.
///
/// A search jump announces itself in a notice that retires after ~2 s, at the top of the editor,
/// over a bar whose width belongs to the window. The relative path of a deeply nested note is a run
/// of directories nobody reads in that time, and it pushes the file's name — the one part that says
/// *where you are* — off the end. Both separators are handled because a vault path is written with
/// `/` on every platform but can arrive from a session file written on Windows.
#[must_use]
pub(super) fn file_name_from_relative_path(relative_path: &str) -> &str {
    relative_path
        .rsplit(['/', '\\'])
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(relative_path)
}

/// A palette row's title with the query's own terms picked out.
///
/// The same helper the content snippet uses, so a name match and a body match are marked the same
/// way. A candidate found by its file name is exactly as much a match as one found by its body, and
/// before this it was the only row kind in the palette with no mark at all.
pub(super) fn spotlight_title_text(title: &str, terms: &[String]) -> StyledText {
    let highlights = snippet_highlights(title, terms)
        .into_iter()
        .map(|range| {
            (
                range,
                HighlightStyle {
                    color: Some(Hsla::from(TEXT)),
                    background_color: Some(Hsla::from(SEARCH_MATCH_BG)),
                    ..Default::default()
                },
            )
        })
        .collect::<Vec<_>>();
    StyledText::new(title.to_owned()).with_highlights(highlights)
}

/// The terms a palette row should be highlighted against.
///
/// The keyboard-layout remap replaces what was typed with what the layout meant, and the rows come
/// from the remapped query — so the terms have to come from it too. Highlighting the typed text
/// would mark nothing on exactly the rows that were found by the remap.
#[must_use]
pub(super) fn spotlight_highlight_terms(
    query: &str,
    navigation_layout: Option<&str>,
) -> Vec<String> {
    inkvault_search_index::query::terms(navigation_layout.unwrap_or(query))
}

pub(super) fn rebase_source_ranges_after_edit(
    ranges: &[Range<SourceOffset>],
    outcome: &EditOutcome,
    inserted: &str,
) -> Arc<[Range<SourceOffset>]> {
    let old_start = outcome.old_range.start.0;
    let old_end = outcome.old_range.end.0;
    let new_start = outcome.new_range.start.0;
    let new_end = outcome.new_range.end.0;
    let removed = old_end.saturating_sub(old_start);
    let inserted_bytes = new_end.saturating_sub(new_start);
    let shift = inserted_bytes as i64 - removed as i64;
    let insertion = old_start == old_end;
    let mut rebased = Vec::with_capacity(ranges.len());

    for range in ranges {
        let start = range.start.0;
        let end = range.end.0;
        if insertion {
            if old_start < start {
                let shifted_start = (start as i64 + shift).max(0) as usize;
                let shifted_end = (end as i64 + shift).max(0) as usize;
                rebased.push(SourceOffset(shifted_start)..SourceOffset(shifted_end));
            } else if old_start > end {
                // Strictly behind the range: the word's bytes did not move.
                rebased.push(range.clone());
            } else if old_start == end && inserted_text_closes_a_word(inserted) {
                // The boundary keystroke that *closes* the word, which is the moment the
                // autocorrect apply (ADR-0090) reads this very range. `>` here made the correction
                // unreachable on the boundary: the plan is derived from the rebased ranges
                // synchronously, before the next pass can re-flag the word.
                //
                // A keystroke that *extends* the word is the opposite case, and iteration 84 is
                // what separated them: the old rule kept the range for any insertion at its end,
                // so typing one letter behind a flagged word left the wave under the first half of
                // a longer word until the next pass answered — the reported "half a word stays
                // underlined for a couple of seconds". The word changed, so the range goes.
                rebased.push(range.clone());
            }
            // An insertion strictly inside the range changes that lexical word, and an insertion
            // at its end that extends it does too: drop both until the bounded system worker
            // publishes the authoritative replacement.
            continue;
        }
        if end <= old_start {
            rebased.push(range.clone());
        } else if start >= old_end {
            let shifted_start = (start as i64 + shift).max(0) as usize;
            let shifted_end = (end as i64 + shift).max(0) as usize;
            rebased.push(SourceOffset(shifted_start)..SourceOffset(shifted_end));
        }
        // Any range intersecting replacement/deletion bytes is potentially stale and is removed.
    }
    Arc::from(rebased)
}

// GPUI 0.2.2 maps `text_ellipsis()` to its truncating text-overflow path. On macOS
// that path can leave a font run ending in the middle of a multi-byte UTF-8 codepoint
// while a container is being resized, which panics inside the platform text system.
// Dynamic labels therefore use `overflow_hidden()` + `whitespace_nowrap()` while this
// workspace is pinned to GPUI 0.2.2. This preserves one-line clipping without asking
// GPUI to rewrite the text/run lengths during live sidebar resizing.

pub(super) fn normalize_editor_paste_text(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_owned();
    }
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// The match highlight for a filtered row's label.
///
/// One function for the three filtered list surfaces — the sidebar's tree, the sidebar's flat view
/// and the right pane's outline — so they cannot disagree about what a match looks like. It is the
/// same look the search palette gives its matched terms (`spotlight_title_text`), because both answer
/// the same question: *this* is the text that put the row on screen.
///
/// `text` must be the string the row actually paints, not the name the filter matched against. The
/// two are not always the same — a Markdown file's label is its stem while the filter reads the whole
/// file name — and a range computed against one string is meaningless in the other.
///
/// Empty when the query is empty or does not occur in `text`: an empty filter matches everything, and
/// a row kept for a *different* reason (a folder kept because a file below it matched) has no
/// substring of its own to mark.
#[must_use]
pub(super) fn filter_match_highlights(
    filter: &FilterField,
    text: &str,
) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    filter
        .match_range(text)
        .map(|range| {
            vec![(
                range,
                HighlightStyle {
                    color: Some(Hsla::from(TEXT)),
                    background_color: Some(Hsla::from(SEARCH_MATCH_BG)),
                    ..Default::default()
                },
            )]
        })
        .unwrap_or_default()
}

pub(super) fn compact_single_line_preview(value: &str, max_chars: usize) -> String {
    let normalized = single_line_snippet(value);
    if normalized.chars().count() <= max_chars {
        return normalized;
    }
    let mut preview = normalized
        .chars()
        .take(max_chars.saturating_sub(1))
        .collect::<String>();
    preview.push('…');
    preview
}

pub(super) fn replacement_summary(source: &str, edits: &[SourceTextEdit]) -> String {
    let removed: usize = edits
        .iter()
        .map(|edit| {
            source
                .get(edit.range.start.0..edit.range.end.0)
                .map_or(0, |matched| matched.chars().count())
        })
        .sum();
    let inserted: usize = edits
        .iter()
        .map(|edit| edit.replacement.chars().count())
        .sum();
    let summary = format!(
        "Replaced {} with {}",
        character_count(removed),
        character_count(inserted)
    );
    if edits.len() == 1 {
        summary
    } else {
        format!("{summary} · {} matches", edits.len())
    }
}

/// `1 character` / `3 characters` -- a count a person would read out loud.
pub(super) fn character_count(count: usize) -> String {
    if count == 1 {
        "1 character".to_owned()
    } else {
        format!("{count} characters")
    }
}

pub(super) fn selected_character_count(
    source: &str,
    selection: Option<(SourceOffset, SourceOffset)>,
) -> Option<usize> {
    let (anchor, cursor) = selection?;
    let start = anchor.0.min(cursor.0);
    let end = anchor.0.max(cursor.0);
    if start == end {
        return None;
    }
    source
        .get(start..end)
        .map(|selected| selected.chars().count())
}
