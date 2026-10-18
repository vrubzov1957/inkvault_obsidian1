//! Quote pairs that wrap a selection instead of replacing it (iteration 81, item 9; ADR-0105).
//!
//! `Cmd+B` toggles a markdown wrap over the selection; typing an opening quote over a
//! selection should behave the same way rather than destroy the text the reader had just
//! selected. The decision is a pure function of the typed text so it can be tested without a
//! window, a document, or a platform input handler.

/// The closing partner for a quote typed over a selection.
///
/// Only *opening* characters appear here. A character with no distinct partner — or one that is
/// not a quote at all — returns `None`, and the platform's ordinary "replace the selection"
/// behaviour stands. Keeping the table this short is the point: every entry is a promise that
/// typing it over a selection cannot surprise the writer.
#[must_use]
pub(super) fn wrap_pair_for_typed_text(typed: &str) -> Option<(&'static str, &'static str)> {
    Some(match typed {
        // Straight quotes are their own partner.
        "\"" => ("\"", "\""),
        "'" => ("'", "'"),
        // Backtick is a markdown code span, the same gesture as Cmd+B for emphasis.
        "`" => ("`", "`"),
        // Typographic pairs: the opening character decides the closing one.
        "\u{201c}" => ("\u{201c}", "\u{201d}"),
        "\u{2018}" => ("\u{2018}", "\u{2019}"),
        "\u{00ab}" => ("\u{00ab}", "\u{00bb}"),
        "\u{2039}" => ("\u{2039}", "\u{203a}"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quote_table_opens_with_the_character_that_was_typed() {
        for typed in [
            "\"", "'", "`", "\u{201c}", "\u{2018}", "\u{00ab}", "\u{2039}",
        ] {
            let (open, close) = wrap_pair_for_typed_text(typed).expect("a quote must have a pair");
            assert_eq!(open, typed, "{typed:?} must open its own pair");
            assert!(!close.is_empty(), "{typed:?} must have a closing partner");
        }
    }

    #[test]
    fn a_closing_quote_and_ordinary_text_do_not_wrap() {
        for typed in [
            "\u{201d}", "\u{2019}", "\u{00bb}", "\u{203a}", "a", "", "\"\"", "*",
        ] {
            assert_eq!(
                wrap_pair_for_typed_text(typed),
                None,
                "{typed:?} must not wrap"
            );
        }
    }

    #[test]
    fn the_typographic_pairs_are_distinct_characters() {
        assert_eq!(
            wrap_pair_for_typed_text("\u{201c}"),
            Some(("\u{201c}", "\u{201d}"))
        );
        assert_eq!(
            wrap_pair_for_typed_text("\u{00ab}"),
            Some(("\u{00ab}", "\u{00bb}"))
        );
    }
}
