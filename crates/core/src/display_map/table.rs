//! Table column width resolution for rendered Markdown tables.
//!
//! A Markdown pipe table carries no width information beyond the alignment row, so the renderer has
//! to derive column widths the same way a browser does for `table-layout: auto`. This module owns
//! the two font-independent halves of that work:
//!
//! 1. **min-content / max-content selection.** [`longest_unbreakable_token`] picks the widest run a
//!    cell cannot break inside (the min-content proxy) and the projection keeps the widest cell
//!    (the max-content proxy). Both are then measured once with the real text system, so the
//!    numbers that reach [`distribute_table_column_widths`] are exact for the active font.
//! 2. **Width distribution.** [`distribute_table_column_widths`] implements the CSS 2.1 automatic
//!    table layout distribution over those two widths.
//!
//! Keeping both halves here — instead of inside the renderer — makes the layout rule testable
//! without a window, a font, or a GPU.

/// Resolve one column width per input column, given each column's min-content and max-content
/// width and the width available to the whole row.
///
/// This is the CSS 2.1 automatic table layout algorithm (17.5.2.2) restricted to columns that span
/// a single cell, which is the only shape a Markdown pipe table can produce. Three regimes:
///
/// * `available >= Σ max` — the content already fits. Every column takes its max-content width and
///   the surplus is spread proportionally to that width. A table row is rendered full width with
///   left/right chrome, so filling the row keeps the right edge flush with the rest of the text
///   column instead of leaving a ragged gap.
/// * `Σ min < available < Σ max` — the CSS rule: each column starts at its min-content width and
///   receives a share of the slack proportional to how much room it could still use
///   (`max - min`). A column holding a long sentence therefore absorbs the extra width while a
///   column holding a number stays tight.
/// * `available <= Σ min` — even min-content does not fit. The min-content widths are returned
///   as-is; the caller is expected to let text break inside words, and returning an honest minimum
///   is better than inventing a width that would only look correct for one particular font.
///
/// `max` values below their `min` counterpart are raised to it, so a caller that passes an
/// inconsistent pair still gets a usable layout. An empty column set yields an empty result.
#[must_use]
pub fn distribute_table_column_widths(min: &[f32], max: &[f32], available: f32) -> Vec<f32> {
    let count = min.len().min(max.len());
    if count == 0 {
        return Vec::new();
    }
    let available = if available.is_finite() {
        available.max(0.0)
    } else {
        0.0
    };
    let max = min
        .iter()
        .zip(max.iter())
        .map(|(min, max)| if max.is_finite() { max.max(*min) } else { *min })
        .collect::<Vec<_>>();
    let min = &min[..count];

    let total_min: f32 = min.iter().copied().sum();
    let total_max: f32 = max.iter().copied().sum();

    // Every column is empty (or every width collapsed to zero). There is no content to be
    // proportional to, so split the row evenly instead of dividing by zero.
    if total_max <= f32::EPSILON {
        return vec![available / count as f32; count];
    }
    if available >= total_max {
        let surplus = available - total_max;
        return max
            .iter()
            .map(|width| width + surplus * (width / total_max))
            .collect();
    }
    // `total_max <= total_min` means no column can use extra room, so the proportional share below
    // would divide by zero. Fall back to the minimums.
    if available <= total_min || total_max <= total_min {
        return min.to_vec();
    }
    let slack = available - total_min;
    let range = total_max - total_min;
    min.iter()
        .zip(max.iter())
        .map(|(min, max)| min + slack * (max - min) / range)
        .collect()
}

/// Return the longest run inside `text` that the renderer cannot break, i.e. the CSS *min-content*
/// width of the text expressed as a string rather than as pixels.
///
/// The break opportunities mirror `gpui::text_system::LineWrapper::is_word_char` exactly, because
/// min-content is only meaningful if it matches where the wrapper will actually break:
///
/// * whitespace always breaks;
/// * punctuation breaks, so `notes/2026-09-11.md` is three pieces, not one;
/// * scripts that break between any two characters (CJK) break per character, which is why a CJK
///   cell contributes a single character instead of the whole run — the same thing CSS min-content
///   and GPUI's wrapper do.
///
/// A cell with no break opportunity at all returns the whole (trimmed) text.
#[must_use]
pub fn longest_unbreakable_token(text: &str) -> &str {
    let mut best = "";
    let mut best_width = 0usize;
    let mut start: Option<usize> = None;
    let mut width = 0usize;

    for (index, character) in text.char_indices() {
        if is_word_char(character) {
            start.get_or_insert(index);
            width += 1;
            continue;
        }
        // A break opportunity: close the current run, then let the non-word character itself stand
        // as its own one-character run. GPUI records a candidate at such a character, so it can end
        // a line there — but it can also be the widest thing in a cell, e.g. a lone em dash.
        if let Some(run_start) = start.take() {
            let run = &text[run_start..index];
            if width > best_width {
                best = run;
                best_width = width;
            }
            width = 0;
        }
        if character.is_whitespace() {
            continue;
        }
        if best_width < 1 {
            best = &text[index..index + character.len_utf8()];
            best_width = 1;
        }
    }
    if let Some(run_start) = start {
        let run = &text[run_start..];
        if width > best_width {
            best = run;
        }
    }
    best
}

/// Whether `character` can be part of a run the line wrapper refuses to break inside.
///
/// This mirrors GPUI's `LineWrapper::is_word_char` so [`longest_unbreakable_token`] measures the
/// same runs the wrapper will keep together. Keep the two lists in step: a character GPUI breaks
/// after must not extend a min-content run here, or a column will be reserved wider than needed.
fn is_word_char(character: char) -> bool {
    // ASCII alphanumerics (English, numbers), Latin-1 Supplement, Latin Extended-A/B, Cyrillic, and
    // the punctuation GPUI keeps inside words (`a-b`, `var_name`, `3.1415`, `Self::new`, `100%`).
    character.is_ascii_alphanumeric()
        || matches!(character, '\u{00C0}'..='\u{00FF}')
        || matches!(character, '\u{0100}'..='\u{017F}')
        || matches!(character, '\u{0180}'..='\u{024F}')
        || matches!(character, '\u{0400}'..='\u{04FF}')
        || matches!(
            character,
            '-' | '_' | '.' | '\'' | '$' | '%' | '@' | '#' | '^' | '~' | ',' | '=' | ':'
        )
        || character == '⋯'
}

/// Approximate terminal-cell width of `text`, used only to pick *which* string is the widest
/// candidate in a column.
///
/// The chosen string is measured exactly afterwards, so this never reaches the layout: it only
/// decides whether `日本語` or `abcdefghij` represents a column. Comparing raw `char` counts would
/// pick the Latin string for a full-width CJK cell and reserve a column that is too narrow. Ranges
/// follow the classic East Asian Wide/Fullwidth set used by `wcwidth`.
#[must_use]
pub fn display_width_proxy(text: &str) -> usize {
    text.chars()
        .map(|character| if is_fullwidth(character) { 2 } else { 1 })
        .sum()
}

fn is_fullwidth(character: char) -> bool {
    matches!(
        character,
        '\u{1100}'..='\u{115F}'
            | '\u{2E80}'..='\u{303E}'
            | '\u{3041}'..='\u{33FF}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{A000}'..='\u{A4CF}'
            | '\u{AC00}'..='\u{D7A3}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{FE30}'..='\u{FE6F}'
            | '\u{FF00}'..='\u{FF60}'
            | '\u{FFE0}'..='\u{FFE6}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(left: f32, right: f32) -> bool {
        (left - right).abs() < 0.01
    }

    #[test]
    fn min_content_picks_the_longest_word() {
        assert_eq!(
            longest_unbreakable_token("the quick brownest fox"),
            "brownest"
        );
        assert_eq!(longest_unbreakable_token("  padded  "), "padded");
        assert_eq!(longest_unbreakable_token(""), "");
        assert_eq!(longest_unbreakable_token("   "), "");
    }

    #[test]
    fn min_content_breaks_at_punctuation_like_the_gpui_wrapper() {
        // GPUI keeps `-`, `_`, `.`, `:`, `%` and friends inside a word, so a version-looking run
        // stays whole...
        assert_eq!(
            longest_unbreakable_token("see notes/2026-09-11.md"),
            "2026-09-11.md"
        );
        assert_eq!(longest_unbreakable_token("a-b"), "a-b");
        assert_eq!(longest_unbreakable_token("Self::new"), "Self::new");
        // ...but a slash is not a word character, so a path splits at every segment boundary and
        // the longest segment wins.
        assert_eq!(
            longest_unbreakable_token("https://example.com/very/long/path"),
            "example.com"
        );
        assert_eq!(
            longest_unbreakable_token("https://example.com"),
            "example.com"
        );
        // `:` stays inside the run, so the scheme plus colon is one segment of three characters.
        assert_eq!(longest_unbreakable_token("https://"), "https:");
    }

    #[test]
    fn min_content_breaks_between_cjk_characters() {
        // No spaces and no punctuation: CJK may break anywhere, so the min-content run is one
        // character, not the whole cell.
        assert_eq!(longest_unbreakable_token("日本語のテキスト"), "日");
        assert_eq!(
            longest_unbreakable_token("日本語 verylongtoken 語"),
            "verylongtoken"
        );
    }

    #[test]
    fn min_content_keeps_a_lone_punctuation_character() {
        // A non-word character is its own break-delimited run, so an em dash in an otherwise empty
        // cell still reserves room for itself.
        assert_eq!(longest_unbreakable_token("—"), "—");
        assert_eq!(longest_unbreakable_token("ok — no"), "ok");
    }

    #[test]
    fn display_width_proxy_counts_fullwidth_characters_twice() {
        assert_eq!(display_width_proxy("abc"), 3);
        assert_eq!(display_width_proxy("日本語"), 6);
        assert_eq!(display_width_proxy(""), 0);
        // The proxy exists to pick the widest candidate: ten narrow Latin characters must not beat
        // eight full-width CJK ones.
        assert!(display_width_proxy("日本語のテキスト") > display_width_proxy("abcdefghij"));
    }

    #[test]
    fn distribution_fills_the_row_when_content_already_fits() {
        let widths = distribute_table_column_widths(&[40.0, 20.0], &[80.0, 20.0], 400.0);
        assert_eq!(widths.len(), 2);
        // Sum is exactly the available width, and the wider column keeps the larger share.
        assert!(close(widths.iter().sum::<f32>(), 400.0));
        assert!(widths[0] > widths[1]);
        // Proportional to max-content: 80/100 and 20/100 of the row.
        assert!(close(widths[0], 320.0));
        assert!(close(widths[1], 80.0));
    }

    #[test]
    fn distribution_between_min_and_max_follows_the_css_rule() {
        // min total 100, max total 400, available 250 -> 150 of slack spread by (max - min).
        let widths = distribute_table_column_widths(&[40.0, 60.0], &[300.0, 100.0], 250.0);
        assert!(close(widths[0], 40.0 + 150.0 * (260.0 / 300.0)));
        assert!(close(widths[1], 60.0 + 150.0 * (40.0 / 300.0)));
        assert!(close(widths.iter().sum::<f32>(), 250.0));
        // Each column stays inside its own [min, max] band.
        assert!(widths[0] >= 40.0 && widths[0] <= 300.0);
        assert!(widths[1] >= 60.0 && widths[1] <= 100.0);
    }

    #[test]
    fn distribution_falls_back_to_min_content_when_nothing_fits() {
        let widths = distribute_table_column_widths(&[120.0, 90.0], &[400.0, 300.0], 100.0);
        assert!(close(widths[0], 120.0));
        assert!(close(widths[1], 90.0));
        // Honest minimums: the row is allowed to overflow rather than fake a fit.
        assert!(widths.iter().sum::<f32>() > 100.0);
    }

    #[test]
    fn distribution_handles_degenerate_inputs() {
        assert!(distribute_table_column_widths(&[], &[], 500.0).is_empty());
        // Empty cells: no content to be proportional to, so the row splits evenly.
        let widths = distribute_table_column_widths(&[0.0, 0.0], &[0.0, 0.0], 300.0);
        assert!(close(widths[0], 150.0) && close(widths[1], 150.0));
        // A max below its min is raised, never inverted.
        let widths = distribute_table_column_widths(&[50.0], &[10.0], 50.0);
        assert!(close(widths[0], 50.0));
        // Non-finite inputs must not poison the layout.
        let widths =
            distribute_table_column_widths(&[10.0, 10.0], &[f32::NAN, 20.0], f32::INFINITY);
        assert!(widths.iter().all(|width| width.is_finite()));
        assert!(widths.iter().all(|width| *width >= 10.0));
    }

    #[test]
    fn distribution_keeps_every_column_inside_its_own_band_across_the_regimes() {
        // Sweep the available width across all three regimes and assert the invariants that make a
        // table usable: never below min-content, never above max-content, and exactly the row width
        // whenever the content fits.
        let min = [30.0, 80.0, 10.0];
        let max = [120.0, 240.0, 90.0];
        let total_min: f32 = min.iter().sum();
        let total_max: f32 = max.iter().sum();
        for step in 0..=400 {
            let available = step as f32 * 2.0;
            let widths = distribute_table_column_widths(&min, &max, available);
            for (index, width) in widths.iter().enumerate() {
                assert!(
                    *width >= min[index] - 0.01,
                    "available={available} column={index} width={width} below min-content"
                );
                if available >= total_max {
                    assert!(
                        *width <= max[index] + available,
                        "available={available} column={index} width={width} unbounded"
                    );
                } else if available > total_min {
                    assert!(
                        *width <= max[index] + 0.01,
                        "available={available} column={index} width={width} above max-content"
                    );
                }
            }
            if available >= total_max {
                assert!(
                    close(widths.iter().sum::<f32>(), available),
                    "available={available} did not fill the row"
                );
            }
            if available > total_min && available < total_max {
                assert!(
                    close(widths.iter().sum::<f32>(), available),
                    "available={available} did not use the available width"
                );
            }
        }
    }
}
