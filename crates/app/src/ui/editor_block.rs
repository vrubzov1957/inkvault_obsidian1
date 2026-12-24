use crate::ui::{
    shell::{
        ACCENT, ACTIVE_SEARCH_MATCH_BG, BG_CODE, CORRECTION_UNDERLINE, EDITOR_SELECTION_BG,
        EDITOR_TEXT, ERROR, MARKDOWN_BLOCKQUOTE, MARKDOWN_EMPHASIS, MARKDOWN_HEADING,
        MARKDOWN_HIGHLIGHT_BG, MARKDOWN_LINK, MARKDOWN_STRONG, SEARCH_MATCH_BG,
    },
    syntax,
};
use gpui::{FontStyle, FontWeight, HighlightStyle, Hsla, Rgba, UnderlineStyle, px};
use inkvault_core::{
    SourceOffset,
    display_map::{CodeBlockPart, EmbeddedImageContentKey, TextStyleId, VisualBlock, VisualRun},
    markdown::is_thematic_break,
};
use std::{ops::Range, sync::Arc};

#[derive(Clone, Debug, Default)]
pub struct BlockDecorations {
    pub selection: Option<Range<SourceOffset>>,
    pub caret: Option<SourceOffset>,
    pub caret_visible: bool,
    pub search_matches: Arc<[Range<SourceOffset>]>,
    /// The find bar's own match set, drawn as an outline rather than a fill.
    ///
    /// Deliberately not folded into [`Self::search_matches`], even though both are "ranges that
    /// matched a query". They are drawn differently and belong to different surfaces: this one is the
    /// in-note find bar, whose matches are outlined with a transparent background so the text stays
    /// readable and only the current match is filled; `search_matches` is the sidebar/global search
    /// highlight and the Read Aloud spoken chunk, which are filled backgrounds. One field with a flag
    /// would have made the Read Aloud chunk lose its fill the moment the find bar was open, because
    /// the chunk's ranges are appended to `search_matches` for the duration of playback.
    pub find_matches: Arc<[Range<SourceOffset>]>,
    /// The one match the find bar is currently on, when it is one of `search_matches`.
    ///
    /// A separate field rather than a flag on `search_matches` because the two are drawn
    /// differently and only one of them is a set: every match gets the match background, and this
    /// one additionally gets the active background. It is also the only reason the counter and the
    /// highlight can be checked against each other -- `X/Y` names a match, and this is where that
    /// match is.
    pub active_search_match: Option<Range<SourceOffset>>,
    pub misspellings: Arc<[Range<SourceOffset>]>,
    /// The text an autocorrection just replaced, drawn with a straight accent underline (ADR-0090).
    ///
    /// Separate from [`Self::misspellings`] even though the two are both "a range with a mark under
    /// it", because they say opposite things: a misspelling is a word the engine could not accept, and
    /// this is a word the engine *did* change on the reader's behalf. They are drawn in different
    /// colours, with different line styles, and — the reason a flag would not do — they can never be
    /// on the same word, so a shared field would only ever hold one of them and would silently drop
    /// the other.
    pub corrections: Arc<[Range<SourceOffset>]>,
    /// The source offset Read Aloud most likely is speaking right now, derived from the elapsed
    /// fraction of the current chunk's audio. It is a hint, not an authority: the whole spoken chunk
    /// is already highlighted, and this names the one *visual row* inside it that the reader is on.
    ///
    /// Deliberately a point, not a range. A range would have to be a whole source line, and a source
    /// line that soft-wraps becomes several visual rows — banding all of them is the bug this field
    /// was reshaped to avoid. The row is resolved later, from the shaped layout, which is the only
    /// place the wrap points are known.
    pub read_aloud_offset: Option<SourceOffset>,
}

#[derive(Clone, Debug)]
pub struct PreparedFormula {
    pub latex: String,
    pub display: bool,
}

/// One inline `$…$` formula, as the row sees it (iteration 103, item 6).
///
/// A formula **inside** a sentence is not the same subject as a row that is one formula
/// ([`PreparedFormula`]): the block form replaces the whole row and may be any height, while this one
/// is drawn over a span of ordinary text and must never change the row's geometry. They are separate
/// types because they answer different questions — one names a row, this names a span.
#[derive(Clone, Debug)]
pub struct PreparedInlineMath {
    /// The LaTeX between the markers, exactly as the reader typed it. The typesetting worker parses
    /// this string and nothing else; the markers themselves are never sent, because `$` is not
    /// LaTeX and `latex-rust` would refuse it.
    pub latex: String,
    /// The span of [`PreparedBlock::text`] the picture is drawn over.
    pub visible: Range<usize>,
    /// The same span in the **source**, markers excluded. The reveal rule is a source-byte rule:
    /// it has to agree with the projection about which caret reveals the markers.
    pub source: Range<SourceOffset>,
    /// Whether [`Self::visible`] holds a width placeholder instead of the LaTeX source
    /// (iteration 126). The placeholder keeps the source's **UTF-8 byte length**, so every
    /// existing source/visible mapping (caret, selection, find, pointer, table cells,
    /// accessibility) stays exact; only the shaped advance changes.
    pub collapsed: bool,
}

/// ASCII word characters used as the visible-width fillers of an inline formula placeholder.
///
/// Every character must be a word character in GPUI's line wrapper, so a formula is never a
/// wrap opportunity inside itself. GPUI's `is_word_char` covers ASCII alphanumerics and the
/// punctuation listed there; these are all safe.
pub const INLINE_MATH_PLACEHOLDER_ASCII: [char; 8] = ['.', 'i', 't', 'x', 'o', 'n', 'm', 'W'];

/// Pixel advances of the glyphs an inline formula placeholder is built from, at the row's font.
#[derive(Clone, Copy, Debug)]
pub struct InlineMathPlaceholderWidths {
    /// U+00A0 NO-BREAK SPACE (2 UTF-8 bytes, unbreakable word character in GPUI).
    pub nbsp: f32,
    /// U+202F NARROW NO-BREAK SPACE (3 UTF-8 bytes, unbreakable word character in GPUI).
    pub narrow_nbsp: f32,
    /// U+034F COMBINING GRAPHEME JOINER (2 UTF-8 bytes); measured rather than assumed zero.
    pub combining: f32,
    /// Advances for [`INLINE_MATH_PLACEHOLDER_ASCII`].
    pub ascii: [f32; INLINE_MATH_PLACEHOLDER_ASCII.len()],
}

/// The presentation facts [`prepare_with_document_language_and_inline_math`] needs for inline math.
pub struct InlineMathPrepare<'a> {
    /// Whether a formula span should collapse into its rendered width. The caller owns the reveal
    /// rule, so the projection and the placeholder cannot disagree about an edited formula.
    pub collapse: &'a dyn Fn(&Range<SourceOffset>) -> bool,
    /// The drawn width of a formula's picture in pixels, or `None` while it is pending/failed.
    pub rendered_width: &'a dyn Fn(&str) -> Option<f32>,
    /// Placeholder glyph advances for the row font.
    pub widths: InlineMathPlaceholderWidths,
}

/// Whether a projected row carries a collapsed inline formula the renderer may reflow.
///
/// A row that is one block formula is excluded: its whole-row picture is a separate path. Table
/// rows are included since iteration 126; their column metrics measure the same placeholder
/// (see `table_metric_cell_text`).
#[must_use]
pub fn block_has_inline_math(block: &VisualBlock) -> bool {
    block.formula.is_none()
        && block.runs.iter().any(|run| {
            matches!(
                run,
                VisualRun::Text {
                    style: TextStyleId::Math,
                    text,
                    ..
                } if !text.is_empty()
            )
        })
}

/// The zero-width combining grapheme joiner (2 UTF-8 bytes).
const INLINE_MATH_PLACEHOLDER_ZERO: char = '\u{034F}';
const INLINE_MATH_PLACEHOLDER_NBSP: char = '\u{00A0}';
const INLINE_MATH_PLACEHOLDER_NARROW_NBSP: char = '\u{202F}';

/// Build an unbreakable placeholder of exactly `bytes` UTF-8 bytes whose shaped width is close to
/// `target_width`.
///
/// The placeholder stands in for collapsed `$…$` LaTeX in the shaped row, so the paragraph wraps
/// around the **rendered** formula width instead of the much wider source text (iteration 126).
/// Byte length is preserved deliberately: every byte-based mapping in the editor keeps pointing
/// at the same source byte, and the renderer paints the mask and the picture over the span.
///
/// The alphabet is restricted to characters GPUI's line wrapper treats as word characters, so the
/// whole placeholder is one unbreakable word: NBSP and narrow NBSP carry width, the combining
/// grapheme joiner pads bytes at zero width, and ASCII word characters fill coarse widths that
/// ordinary spaces cannot reach without becoming break opportunities.
#[must_use]
pub fn inline_math_placeholder(
    bytes: usize,
    target_width: f32,
    widths: &InlineMathPlaceholderWidths,
) -> Option<String> {
    if bytes == 0 || !target_width.is_finite() || target_width <= 0.0 {
        return None;
    }
    let mut tokens: Vec<(char, usize, f32)> =
        Vec::with_capacity(INLINE_MATH_PLACEHOLDER_ASCII.len() + 3);
    for (index, ch) in INLINE_MATH_PLACEHOLDER_ASCII.into_iter().enumerate() {
        let width = widths.ascii.get(index).copied().unwrap_or(0.0);
        if width.is_finite() && width > 0.0 {
            tokens.push((ch, 1, width));
        }
    }
    if widths.nbsp.is_finite() && widths.nbsp > 0.0 {
        tokens.push((INLINE_MATH_PLACEHOLDER_NBSP, 2, widths.nbsp));
    }
    if widths.narrow_nbsp.is_finite() && widths.narrow_nbsp > 0.0 {
        tokens.push((INLINE_MATH_PLACEHOLDER_NARROW_NBSP, 3, widths.narrow_nbsp));
    }
    let combining = if widths.combining.is_finite() && widths.combining > 0.0 {
        widths.combining
    } else {
        0.0
    };
    tokens.push((INLINE_MATH_PLACEHOLDER_ZERO, 2, combining));
    if tokens.len() == 1 {
        return None;
    }
    if bytes > 400 {
        return inline_math_placeholder_greedy(bytes, target_width, &tokens);
    }

    // Bounded beam search over exact byte lengths. The old greedy pass chose one density at a
    // time and could miss the target by several pixels; that error either shrank the picture in
    // `inline_formula_fit` (`\rightarrow`) or left a gap on the right (`170\text{ мН}`). Each
    // byte position keeps the few widths closest to the proportional target, and the final state
    // picks the width closest to the requested one.
    const BEAM: usize = 16;
    let mut states: Vec<Vec<(f32, usize)>> = vec![Vec::new(); bytes + 1];
    // Node 0 is the empty prefix; every other node stores (char, previous node).
    let mut nodes: Vec<(char, usize)> = vec![('\0', 0)];
    states[0].push((0.0, 0));
    for used in 0..=bytes {
        if states[used].is_empty() {
            continue;
        }
        let ideal = target_width * used as f32 / bytes as f32;
        let mut candidates = std::mem::take(&mut states[used]);
        candidates.sort_by(|left, right| {
            let left_error = (left.0 - ideal).abs();
            let right_error = (right.0 - ideal).abs();
            left_error
                .total_cmp(&right_error)
                .then_with(|| left.0.total_cmp(&right.0))
        });
        let mut kept: Vec<(f32, usize)> = Vec::with_capacity(BEAM);
        let mut last_key = i32::MIN;
        for (width, node) in candidates {
            let key = (width * 100.0).round() as i32;
            if key == last_key {
                continue;
            }
            last_key = key;
            kept.push((width, node));
            if kept.len() >= BEAM {
                break;
            }
        }
        if used == bytes {
            // Final widths: choose the closest to the requested target, preferring a width that
            // does not overshoot on ties so a collapsed picture never gets a needless right gap.
            let best = kept.into_iter().min_by(|left, right| {
                let left_error = (left.0 - target_width).abs();
                let right_error = (right.0 - target_width).abs();
                left_error
                    .total_cmp(&right_error)
                    .then_with(|| left.0.total_cmp(&right.0))
            });
            let (_, best_node) = best?;
            let mut chars = Vec::with_capacity(bytes);
            let mut node = best_node;
            while node != 0 {
                let (ch, previous) = *nodes.get(node)?;
                chars.push(ch);
                node = previous;
            }
            chars.reverse();
            let placeholder: String = chars.into_iter().collect();
            return (placeholder.len() == bytes).then_some(placeholder);
        }
        for &(width, node) in &kept {
            for &(ch, token_bytes, token_width) in &tokens {
                let next = used + token_bytes;
                if next > bytes {
                    continue;
                }
                if node == 0 && ch == INLINE_MATH_PLACEHOLDER_ZERO {
                    continue;
                }
                let node_index = nodes.len();
                nodes.push((ch, node));
                states[next].push((width + token_width, node_index));
            }
        }
    }
    None
}

/// Fallback for very long formulas: the historical density greedy pass, kept so a pathological
/// source cannot allocate a large search table on the prepaint path. The beam search above owns
/// every normal inline formula, where width accuracy is visible.
fn inline_math_placeholder_greedy(
    bytes: usize,
    target_width: f32,
    tokens: &[(char, usize, f32)],
) -> Option<String> {
    let mut out = String::with_capacity(bytes);
    let mut remaining_bytes = bytes;
    let mut remaining_width = target_width;
    while remaining_bytes > 0 {
        let ideal_density = remaining_width / remaining_bytes as f32;
        let mut best: Option<(char, usize, f32)> = None;
        let mut best_score = f32::INFINITY;
        for &(ch, token_bytes, token_width) in tokens {
            if token_bytes > remaining_bytes {
                continue;
            }
            if out.is_empty() && ch == INLINE_MATH_PLACEHOLDER_ZERO {
                continue;
            }
            let score = (token_width / token_bytes as f32 - ideal_density).abs();
            if score < best_score {
                best_score = score;
                best = Some((ch, token_bytes, token_width));
            }
        }
        let (ch, used_bytes, token_width) = best?;
        out.push(ch);
        remaining_bytes -= used_bytes;
        remaining_width -= token_width;
    }
    (out.len() == bytes).then_some(out)
}

fn push_math_placeholder(text: &mut String, value: &str, widths: &InlineMathPrepare<'_>) -> bool {
    let Some(width) = (widths.rendered_width)(value) else {
        return false;
    };
    let Some(placeholder) = inline_math_placeholder(value.len(), width, &widths.widths) else {
        return false;
    };
    if placeholder.len() != value.len() {
        return false;
    }
    text.push_str(&placeholder);
    true
}

#[derive(Clone, Debug)]
pub struct PreparedImage {
    /// The whole construct in the document (`![alt](target)`).
    ///
    /// The row needs it to place the caret: a collapsed image paints no text layout, so the caret
    /// is drawn at one of the construct's two edges, and only this span says which edge a source
    /// offset names (iteration 109, item 2b).
    pub source: Range<SourceOffset>,
    pub target: Range<SourceOffset>,
    pub label: String,
    pub content_key: Option<EmbeddedImageContentKey>,
}

/// What a painted decoration *says*. The colour is the theme's, so this names the statement and not
/// the paint: the same kind is the same meaning in every palette.
///
/// These are the decorations that come and go while the reader works — and the reason they are a
/// separate vocabulary from [`TextStyleId`] at all is that they must **not** be part of the shaped
/// run set (iteration 86, item 5; ADR-0126). A `HighlightStyle` range is a `TextRun`, a `TextRun`
/// boundary is a zero-width non-joiner in gpui's macOS shaper, and a ZWNJ changes the advance of the
/// space before it: expressed as runs, a selection or a spell-check wave moved the glyphs by a pixel
/// or two, which is exactly what the reader reported. Painted, they cannot, because the run set is
/// the same whether they are there or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecorationKind {
    /// The chip behind an inline code span.
    CodeSpan,
    /// `==highlight==`, which the projection marks with a `HiddenHighlight` toggle.
    MarkdownHighlight,
    /// One of the search / Read Aloud chunk backgrounds.
    SearchMatch,
    /// The one match the find bar is on.
    ActiveSearchMatch,
    /// The writer's own selection.
    Selection,
    /// The spell-check wave.
    Misspelling,
    /// The straight underline under a word an autocorrection replaced (ADR-0090).
    Correction,
}

impl DecorationKind {
    /// Whether this decoration is a filled rectangle **behind** the glyphs, rather than a line
    /// **under** them.
    ///
    /// The distinction decides paint order, not appearance: a background has to be painted before
    /// the text element (so the glyphs land on top of it) and an underline after it (so the wave is
    /// not buried under the descenders). A renderer that put them in one layer would either hide
    /// the selection under the text or draw the wave through it.
    #[must_use]
    pub fn is_background(self) -> bool {
        matches!(
            self,
            Self::CodeSpan
                | Self::MarkdownHighlight
                | Self::SearchMatch
                | Self::ActiveSearchMatch
                | Self::Selection
        )
    }
}

pub struct PreparedBlock {
    pub text: String,
    /// The **runs** of the row: what shapes a glyph or changes how it is drawn as text — colour,
    /// weight, italic, the link's own underline. Everything here is a property of the *content*,
    /// so it is the same set with a selection open as without one.
    ///
    /// What is deliberately absent is every decoration the reader causes: backgrounds and the
    /// misspelling/correction underlines live in [`Self::paint`] instead. See [`DecorationKind`].
    pub highlights: Vec<(Range<usize>, HighlightStyle)>,
    /// The decorations, as visible byte ranges of [`Self::text`], **in the order they must be
    /// painted**.
    ///
    /// Order is the layering rule and nothing else: a background paints over the one before it, so
    /// the writer's own selection outranks a search match, and the match the find bar is on
    /// outranks the rest of the match set. The static chips (inline code, `==highlight==`) come
    /// first because they are the text's own background — the relationship `::selection` has with an
    /// element background in CSS, and the reason a selection over inline code still reads as a
    /// selection rather than as a hole.
    pub paint: Vec<(Range<usize>, DecorationKind)>,
    pub caret_byte: Option<usize>,
    /// The caret's byte in the **source**, when it is in this row at all.
    ///
    /// A rendered table row needs it: its visible text is its cells concatenated, so one visible
    /// byte can name two different source bytes — the end of one cell and the start of the next —
    /// and the renderer has to know which cell to put the caret in. A visible index cannot answer
    /// that, and the answer decides both where the caret is painted and which cell owns it
    /// (iteration 103, item 1b).
    pub caret_source: Option<SourceOffset>,
    // `caret_here` lived here from iteration 97 until ADR-0249: "the caret is in this row at all,
    // regardless of the blink", read by the image row to keep the picture painted while the source
    // text was shown. Since ADR-0249 the picture is painted whether the caret is on the row or not,
    // so nothing reads the flag and it is gone rather than kept as a fact without a reader.
    pub hanging_prefix_byte: Option<usize>,
    pub primary_style: TextStyleId,
    pub is_rule: bool,
    pub is_blank: bool,
    pub is_hidden_only: bool,
    pub is_code: bool,
    /// Use the configured monospace code family without implying fenced-code chrome.
    pub use_code_font: bool,
    /// Present only when the projected row contains one collapsed image plus whitespace/hidden
    /// runs. Inline images embedded in prose remain a lightweight text replacement for now.
    pub image: Option<PreparedImage>,
    /// Present when this row is one collapsed block formula. The runs still describe it as text,
    /// so the normal text path is the fallback while the picture is decoding and on failure.
    pub formula: Option<PreparedFormula>,
    /// Every inline formula this row carries, in visible-byte order (iteration 103, item 6).
    ///
    /// Empty for almost every row, and that is the point: the renderer's only per-row cost when
    /// there is no formula is an `is_empty` test. A row with one is drawn by the *text* path with a
    /// picture painted over the span, because a formula inside a sentence must not move a glyph.
    pub inline_math: Vec<PreparedInlineMath>,
    /// Visible byte index of the Read Aloud estimate inside [`Self::text`], when the estimate lands
    /// in this row. The renderer resolves it to a wrapped-row rectangle; `prepare` is where the
    /// source→visible mapping lives, so it is the only place that can produce this index correctly.
    pub read_aloud_byte: Option<usize>,
    /// The find bar's matches as **visible byte ranges** of [`Self::text`], for the renderer's
    /// outline overlay.
    ///
    /// Not a `HighlightStyle`, because the outline is not a highlight: `HighlightStyle` has no
    /// border, so an outline has to be painted as a quad on top of the text. The ranges are already
    /// mapped through this row's runs here, which is the only place that mapping exists -- the
    /// renderer would otherwise have to redo it, and a second implementation of a source→visible map
    /// is a second place for it to be wrong.
    pub find_match_ranges: Vec<Range<usize>>,
    /// The one of [`Self::find_match_ranges`] the find bar is on, when this row holds it.
    ///
    /// The outline is the same geometry for every match; only the stroke colour differs, and the
    /// active match's stroke is the active-match colour so the current match is identifiable even
    /// where its yellow fill is washed out by a light theme or by syntax colour underneath.
    pub active_find_match: Option<Range<usize>>,
    /// Whether the writer's selection covers this row as a whole, including the rows that paint no
    /// glyph of it (iteration 93, item 8).
    ///
    /// A selection is painted from byte ranges over the row's *visible* text, so a row with no
    /// visible bytes contributes no range and nothing is painted — an empty line inside a dragged
    /// selection looked exactly like an empty line outside it, and a `---` rule (drawn as a border,
    /// which is not text either) had no selection at all. The marker is a fact about the row rather
    /// than about its text, which is why it lives here and not in [`Self::paint`]: `paint` is a list
    /// of byte ranges, and a row with no bytes has no range to put in it.
    ///
    /// True for a row whose glyphs the selection covers completely as well; the renderer reads it
    /// only for the branches that paint no text, which is where there is nothing else to paint.
    pub selection_covers_row: bool,
}

/// Whether `selection` covers the whole row whose source range is `source`.
///
/// A row's `source` is the bytes it projects, **including** the newline that ends it, so the
/// ordinary interval test does the work: a selection that reaches into that range from either side
/// covers the row. An empty row is the one case the interval alone gets wrong when the projection
/// gives it a zero-length range — it then owns no bytes at all, and it is covered when the
/// selection reaches its start and goes at least one byte past it (over the line break the row is).
///
/// A zero-length selection (a caret) covers nothing: `end > start` is required in both branches.
#[must_use]
pub fn selection_covers_block(
    selection: Option<&Range<SourceOffset>>,
    source: &Range<SourceOffset>,
) -> bool {
    let Some(selection) = selection else {
        return false;
    };
    if selection.end.0 <= selection.start.0 {
        return false;
    }
    let start = source.start.0;
    let end = source.end.0;
    if end > start {
        selection.start.0 < end && selection.end.0 > start
    } else {
        selection.start.0 <= start && selection.end.0 > start
    }
}

#[must_use]
pub fn color(style: TextStyleId) -> Rgba {
    match style {
        TextStyleId::Code | TextStyleId::Math => crate::ui::shell::CODE.into(),
        TextStyleId::Link => MARKDOWN_LINK.into(),
        TextStyleId::Heading1
        | TextStyleId::Heading2
        | TextStyleId::Heading3
        | TextStyleId::Heading => MARKDOWN_HEADING.into(),
        TextStyleId::Dim | TextStyleId::Quote => MARKDOWN_BLOCKQUOTE.into(),
        // The note's annotation, not its prose: the same secondary role a quote takes, because that
        // is what the reader has to be able to tell apart from the note itself. What makes it read as
        // metadata rather than as a quote is the code font (see `use_code_font`), not the colour.
        TextStyleId::Frontmatter => MARKDOWN_BLOCKQUOTE.into(),
        // The list bullet is a marker, not body text and not a quote: it takes the theme's accent so
        // `*`/`-` and the `•` the projection substitutes for them read as one accented glyph
        // (iteration 73).
        TextStyleId::ListMarker => ACCENT.into(),
        TextStyleId::Strong | TextStyleId::StrongEmphasis | TextStyleId::Strike => {
            MARKDOWN_STRONG.into()
        }
        TextStyleId::Emphasis => MARKDOWN_EMPHASIS.into(),
        TextStyleId::Body => EDITOR_TEXT.into(),
    }
}

/// The colour a painted decoration wears.
///
/// The palette decisions stay in this file, next to [`color`], so the *role* each decoration takes
/// is stated once — a renderer that picked the colour itself would be a second place for
/// "a corrected word must not wear the colour of a rejected one" to be decided.
#[must_use]
pub fn decoration_background(kind: DecorationKind) -> Rgba {
    match kind {
        DecorationKind::CodeSpan => BG_CODE.into(),
        DecorationKind::MarkdownHighlight => MARKDOWN_HIGHLIGHT_BG.into(),
        DecorationKind::SearchMatch => SEARCH_MATCH_BG.into(),
        DecorationKind::ActiveSearchMatch => ACTIVE_SEARCH_MATCH_BG.into(),
        DecorationKind::Selection => EDITOR_SELECTION_BG.into(),
        // Not a background: these two are lines under the glyphs, and a caller that asked for a
        // background of them has asked the wrong question. Answering the misspelling red is the
        // least surprising thing to paint, and it is visible in a debug frame rather than silently
        // invisible.
        DecorationKind::Misspelling => ERROR.into(),
        DecorationKind::Correction => CORRECTION_UNDERLINE.into(),
    }
}

/// The line a painted decoration is drawn with, or `None` when it is a background.
///
/// The correction's underline is **straight** and takes the theme's own correction role
/// (ADR-0090; the role became its own in iteration 81, item 11). Straight because the wave is
/// already spoken for: a wavy red line means "the engine rejects this word", and a word the engine
/// just fixed is the opposite statement.
///
/// It borrowed `LINK` until iteration 81 (ADR-0106). That was right in the default palette — a cool
/// blue that reads as "informational" — and wrong in every palette whose link is warm: Horizon's
/// link is `#E95378`, so a corrected word there wore the colour of a rejected one. The role is now
/// stated per theme as a neutral, which is the one cast that cannot be mistaken for a diagnosis in
/// any palette.
#[must_use]
pub fn decoration_underline(kind: DecorationKind) -> Option<UnderlineStyle> {
    match kind {
        DecorationKind::Misspelling => Some(UnderlineStyle {
            thickness: px(1.0),
            color: Some(Hsla::from(ERROR)),
            wavy: true,
        }),
        DecorationKind::Correction => Some(UnderlineStyle {
            thickness: px(1.0),
            color: Some(Hsla::from(CORRECTION_UNDERLINE)),
            wavy: false,
        }),
        _ => None,
    }
}

#[must_use]
pub fn font_px(style: TextStyleId) -> f32 {
    match style {
        TextStyleId::Heading1 => 28.0,
        TextStyleId::Heading2 => 22.0,
        TextStyleId::Heading3 | TextStyleId::Heading => 19.0,
        TextStyleId::Code | TextStyleId::Frontmatter => 15.5,
        _ => 17.0,
    }
}

#[must_use]
pub fn line_height_px(style: TextStyleId) -> f32 {
    match style {
        TextStyleId::Heading1 => 38.0,
        TextStyleId::Heading2 => 32.0,
        TextStyleId::Heading3 | TextStyleId::Heading => 29.0,
        TextStyleId::Code | TextStyleId::Frontmatter => 25.0,
        _ => 29.0,
    }
}

/// Editing is a source-oriented surface: every textual source row uses body metrics so Markdown
/// structure cannot make caret rows jump vertically. Reading mode keeps presentation typography.
#[must_use]
pub fn font_px_for_mode(style: TextStyleId, reading_mode: bool) -> f32 {
    if reading_mode {
        font_px(style)
    } else {
        font_px(TextStyleId::Body)
    }
}

#[must_use]
pub fn line_height_px_for_mode(style: TextStyleId, reading_mode: bool) -> f32 {
    if reading_mode {
        line_height_px(style)
    } else {
        line_height_px(TextStyleId::Body)
    }
}

#[cfg(test)]
#[must_use]
pub fn prepare(block: &VisualBlock, decorations: &BlockDecorations) -> PreparedBlock {
    prepare_with_document_language(block, decorations, None, false)
}

/// Prepare one projected row. Whole-document code mode supplies a syntax language and requests
/// the code font while keeping the row out of fenced-code chrome/local-number treatment.
#[must_use]
pub fn prepare_with_document_language(
    block: &VisualBlock,
    decorations: &BlockDecorations,
    document_syntax_language: Option<&str>,
    document_code_like: bool,
) -> PreparedBlock {
    prepare_with_document_language_and_inline_math(
        block,
        decorations,
        document_syntax_language,
        document_code_like,
        None,
    )
}

/// Prepare one projected row, optionally collapsing inline formulas into rendered-width
/// placeholders (iteration 126).
///
/// Without `inline_math`, the row keeps the LaTeX source text exactly as before; the renderer
/// passes the context whenever a formula picture is ready, so the paragraph reflows around the
/// rendered width and the overlay covers the placeholder rather than source glyphs.
#[must_use]
pub fn prepare_with_document_language_and_inline_math(
    block: &VisualBlock,
    decorations: &BlockDecorations,
    document_syntax_language: Option<&str>,
    document_code_like: bool,
    inline_math_layout: Option<&InlineMathPrepare<'_>>,
) -> PreparedBlock {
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
        VisualRun::Replacement { label, .. } | VisualRun::Image { label, .. } => !label.is_empty(),
        VisualRun::Hidden { .. } | VisualRun::HiddenHighlight { .. } => false,
    });
    let standalone_image = standalone_image(block);

    let mut text = String::new();
    let mut highlights = Vec::new();
    let mut inline_math: Vec<PreparedInlineMath> = Vec::new();
    let mut paint: Vec<(Range<usize>, DecorationKind)> = Vec::new();
    let mut caret_byte = None;
    let mut read_aloud_byte = None;
    let mut find_match_ranges: Vec<Range<usize>> = Vec::new();
    let mut active_find_match: Option<Range<usize>> = None;
    let mut markdown_highlight_active = false;
    for run in &block.runs {
        if matches!(run, VisualRun::HiddenHighlight { .. }) {
            markdown_highlight_active = !markdown_highlight_active;
            continue;
        }
        let (value, style, source_range, replacement) = match run {
            VisualRun::Text {
                source,
                text,
                style,
            } => (text.as_str(), *style, Some(source.clone()), false),
            VisualRun::Hidden { .. } | VisualRun::HiddenHighlight { .. } => continue,
            VisualRun::Replacement { source, label } => {
                // The collapsed list bullet takes the accent (iteration 73); every other
                // replacement — an image label, a hidden delimiter's stand-in — stays muted. The
                // label is the shared `LIST_BULLET_LABEL`, so the projection and this mapping
                // cannot drift apart.
                let style = if label.as_str() == inkvault_core::display_map::LIST_BULLET_LABEL {
                    TextStyleId::ListMarker
                } else {
                    TextStyleId::Dim
                };
                (label.as_str(), style, Some(source.clone()), true)
            }
            VisualRun::Image { source, label, .. } => {
                (label.as_str(), TextStyleId::Dim, Some(source.clone()), true)
            }
        };
        let start = text.len();
        let mut collapsed_math = false;
        if style == TextStyleId::Math
            && !replacement
            && block.formula.is_none()
            && let Some(source_range) = source_range.as_ref()
            && let Some(layout) = inline_math_layout
            && (layout.collapse)(source_range)
        {
            collapsed_math = push_math_placeholder(&mut text, value, layout);
        }
        if !collapsed_math {
            text.push_str(value);
        }
        let end = text.len();
        if start == end {
            continue;
        }

        let syntax_spans = if !replacement && document_code_like {
            syntax::highlights(document_syntax_language, value)
        } else if block.code_block == Some(CodeBlockPart::Body)
            && style == TextStyleId::Code
            && !replacement
        {
            syntax::highlights(block.code_language.as_deref(), value)
        } else {
            Vec::new()
        };

        let visible_selection = source_range.as_ref().and_then(|source_range| {
            decorations.selection.as_ref().and_then(|selection| {
                let selection_start = selection.start.0.max(source_range.start.0);
                let selection_end = selection.end.0.min(source_range.end.0);
                if selection_start >= selection_end {
                    return None;
                }
                if !replacement
                    && source_range.end.0.saturating_sub(source_range.start.0) == value.len()
                {
                    Some(
                        selection_start - source_range.start.0
                            ..selection_end - source_range.start.0,
                    )
                } else {
                    // Replacements deliberately collapse a source range to one visible token.
                    // Selecting any part of the source token highlights the whole replacement.
                    Some(0..value.len())
                }
            })
        });
        // The Read Aloud estimate arrives as a source offset and leaves as an index into the
        // *visible* text of this row, resolved through the same run that owns the offset. A
        // replacement run collapses its whole source range onto one label, so an offset anywhere
        // inside it names the start of that label.
        if read_aloud_byte.is_none()
            && let Some(offset) = decorations.read_aloud_offset
            && let Some(source_range) = source_range.as_ref()
            && offset.0 >= source_range.start.0
            && offset.0 <= source_range.end.0
        {
            read_aloud_byte = Some(
                if !replacement
                    && source_range.end.0.saturating_sub(source_range.start.0) == value.len()
                {
                    start + (offset.0 - source_range.start.0)
                } else {
                    start
                },
            );
        }
        // One source→visible mapper for every range set. A source→visible map written twice is a
        // source→visible map that disagrees with itself the first time a run is a replacement.
        let visible_ranges = |ranges: &[Range<SourceOffset>]| -> Vec<Range<usize>> {
            source_range.as_ref().map_or_else(Vec::new, |source_range| {
                ranges
                    .iter()
                    .filter_map(|range| {
                        let match_start = range.start.0.max(source_range.start.0);
                        let match_end = range.end.0.min(source_range.end.0);
                        if match_start >= match_end {
                            return None;
                        }
                        if !replacement
                            && source_range.end.0.saturating_sub(source_range.start.0)
                                == value.len()
                        {
                            return Some(
                                match_start - source_range.start.0
                                    ..match_end - source_range.start.0,
                            );
                        }
                        // A collapsed run draws *one* visible token for a whole source range -- the
                        // `• ` a list marker becomes, the `IMAGE · x` an embed becomes, the ` ` a
                        // soft line break becomes -- so there is no per-byte rendering of it to map
                        // a partial match onto. A match that covers the whole token *is* that token;
                        // a match that only touches it has no visible counterpart and must answer
                        // nothing. Answering the whole token for a touch is what outlined a Markdown
                        // marker the writer never matched -- the `*` or `#` at the start of a line
                        // lighting up while the text beside it stayed plain.
                        (match_start == source_range.start.0 && match_end == source_range.end.0)
                            .then_some(0..value.len())
                    })
                    .collect()
            })
        };
        let visible_search_matches = visible_ranges(&decorations.search_matches);
        // The find bar's set, mapped the same way. The renderer turns these into outline quads rather
        // than `HighlightStyle`s, so they are collected across the whole row instead of being handed
        // to `push_composed_highlights` -- and shifted by the run's own offset, because
        // `visible_ranges` answers in run-relative bytes and a quad needs row-relative ones.
        find_match_ranges.extend(
            visible_ranges(&decorations.find_matches)
                .into_iter()
                .map(|range| start + range.start..start + range.end),
        );
        if active_find_match.is_none() {
            active_find_match = decorations
                .active_search_match
                .as_slice()
                .first()
                .and_then(|range| visible_ranges(std::slice::from_ref(range)).first().cloned())
                .map(|range| start + range.start..start + range.end);
        }
        // The active match is narrowed to this block exactly as the match set is, so the two cannot
        // disagree about which bytes the block holds.
        let visible_active_match = source_range.as_ref().and_then(|source_range| {
            let active = decorations.active_search_match.as_ref()?;
            let match_start = active.start.0.max(source_range.start.0);
            let match_end = active.end.0.min(source_range.end.0);
            if match_start >= match_end {
                return None;
            }
            if !replacement
                && source_range.end.0.saturating_sub(source_range.start.0) == value.len()
            {
                Some(match_start - source_range.start.0..match_end - source_range.start.0)
            } else {
                Some(0..value.len())
            }
        });
        // A link carries its own underline as its identity. The misspelling overlay would replace
        // that underline with the red wave, so a flagged word inside a link label (or a flagged bare
        // URL) read as a *misspelling* and lost the only cue that says "this is a link". The platform
        // scan has no Markdown structure -- it flags the whole source -- so the exclusion has to
        // happen here, where the run's own style is known. `Code` runs are already out for the same
        // reason: a code span is not prose the reader asked to have spell-checked.
        let visible_misspellings = if replacement
            || style == TextStyleId::Code
            || style == TextStyleId::Link
            || document_code_like
        {
            Vec::new()
        } else {
            source_range.as_ref().map_or_else(Vec::new, |source_range| {
                decorations
                    .misspellings
                    .iter()
                    .filter_map(|misspelling| {
                        let match_start = misspelling.start.0.max(source_range.start.0);
                        let match_end = misspelling.end.0.min(source_range.end.0);
                        if match_start >= match_end
                            || source_range.end.0.saturating_sub(source_range.start.0)
                                != value.len()
                        {
                            return None;
                        }
                        Some(match_start - source_range.start.0..match_end - source_range.start.0)
                    })
                    .collect::<Vec<_>>()
            })
        };
        // The applied correction's own underline (ADR-0090), mapped exactly like the misspelling wave
        // and excluded under exactly the same conditions. The two are deliberately the same mapping
        // rather than two similar ones: a corrected word sits in the same prose the wave sits in, and
        // a second copy of "which bytes of this run are real" is a second place for it to be wrong.
        let visible_corrections = if replacement
            || style == TextStyleId::Code
            || style == TextStyleId::Link
            || document_code_like
        {
            Vec::new()
        } else {
            source_range.as_ref().map_or_else(Vec::new, |source_range| {
                decorations
                    .corrections
                    .iter()
                    .filter_map(|correction| {
                        let match_start = correction.start.0.max(source_range.start.0);
                        let match_end = correction.end.0.min(source_range.end.0);
                        if match_start >= match_end
                            || source_range.end.0.saturating_sub(source_range.start.0)
                                != value.len()
                        {
                            return None;
                        }
                        Some(match_start - source_range.start.0..match_end - source_range.start.0)
                    })
                    .collect::<Vec<_>>()
            })
        };

        let base = base_highlight(style);
        push_syntax_highlights(&mut highlights, start, value, base, &syntax_spans);

        // A `Math` run is the content between a formula's markers — the projection never styles the
        // `$` itself, and it never nests a run inside the content. So this is the whole subject: the
        // bytes `start..end` of the visible text, and the same bytes of the source, which is what
        // the reveal rule compares the caret against. A row that is *one* formula is excluded: its
        // whole-row picture is [`Self::formula`]'s job, and drawing the same LaTeX twice would paint
        // it over itself (iteration 103, item 6).
        if style == TextStyleId::Math
            && !replacement
            && block.formula.is_none()
            && let Some(source_range) = source_range.as_ref()
        {
            inline_math.push(PreparedInlineMath {
                latex: value.to_owned(),
                visible: start..end,
                source: source_range.clone(),
                collapsed: collapsed_math,
            });
        }

        // The decorations the reader causes, as paint layers. The order is the layering order —
        // see `PreparedBlock::paint` — and it is built per run because the source→visible mapping
        // above is per run; the runs are byte-disjoint, so grouping by run cannot reorder two
        // decorations that overlap each other.
        let mut layers: Vec<(Range<usize>, DecorationKind)> = Vec::with_capacity(7);
        if style == TextStyleId::Code && !all_visible_text_is_code {
            // The chip behind an inline code span. Painted rather than worn by the glyphs so that a
            // selection over it is *drawn over it*: the text element paints its own run
            // backgrounds after any sibling placed behind it, so a chip left in the run set is a
            // hole in every selection that crosses it.
            layers.push((0..value.len(), DecorationKind::CodeSpan));
        }
        if markdown_highlight_active {
            layers.push((0..value.len(), DecorationKind::MarkdownHighlight));
        }
        for range in &visible_search_matches {
            layers.push((range.clone(), DecorationKind::SearchMatch));
        }
        if let Some(range) = &visible_active_match {
            layers.push((range.clone(), DecorationKind::ActiveSearchMatch));
        }
        if let Some(range) = &visible_selection {
            layers.push((range.clone(), DecorationKind::Selection));
        }
        for range in &visible_misspellings {
            layers.push((range.clone(), DecorationKind::Misspelling));
        }
        for range in &visible_corrections {
            layers.push((range.clone(), DecorationKind::Correction));
        }
        paint.extend(layers.into_iter().filter_map(|(range, kind)| {
            // The same boundary snap the run ranges get, for a different reason: a painted range
            // becomes an argument to `x_for_index`, and half a Cyrillic letter has no x. A
            // decoration that lands mid-character is widened to the character it touched rather
            // than dropped — a word is either marked or not.
            let from = boundary_start(value, range.start);
            let to = boundary_end(value, range.end);
            (from < to).then_some((start + from..start + to, kind))
        }));

        if caret_byte.is_none()
            && let Some(source_range) = source_range.as_ref()
            && decorations.caret.is_some_and(|caret| {
                caret.0 >= source_range.start.0 && caret.0 <= source_range.end.0
            })
        {
            let caret = decorations.caret.expect("checked above");
            // A run whose visible text is the source verbatim maps the caret byte for byte. Any
            // other run — a replacement, an image label — draws **one** token for a whole source
            // span, so the only positions it can show are that token's two ends: an interior
            // source byte (a byte of a base64 payload, say) has no visible column to stand in.
            let per_byte = !replacement
                && source_range.end.0.saturating_sub(source_range.start.0) == value.len();
            caret_byte = Some(if per_byte {
                start + caret.0 - source_range.start.0
            } else if caret.0 >= source_range.end.0 {
                end
            } else {
                start
            });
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

    // Word-wrapped continuations keep the semantic indentation of their source row. Lists use
    // the projected content start (after marker/task checkbox); ordinary indented rows use their
    // visible leading spaces/tabs. This mirrors editor behavior such as Sublime's
    // `indent_subsequent_lines`: soft wrapping must not visually escape its paragraph scope.
    let hanging_prefix_byte = hanging_prefix_byte(block)
        .or_else(|| leading_indent_prefix_byte(&text))
        .filter(|prefix| *prefix > 0 && *prefix < text.len());

    let trimmed = text.trim();
    // A rendered table row hides the pipes and the padding between its cells, so a caret that sits
    // inside one of those hidden spans belongs to no verbatim run and the loop above never claims
    // it. The cell that owns the caret's **source** byte answers instead — and it is the only
    // answer that works for an empty cell, whose visible range has zero length and which therefore
    // has no byte of its own for a run-based search to find (iteration 103, item 1b).
    let caret_source = decorations
        .caret
        .filter(|caret| caret.0 >= block.source.start.0 && caret.0 <= block.source.end.0);
    if caret_byte.is_none()
        && let Some(row) = block.table_row.as_ref()
        && let Some(caret) = caret_source
        && let Some(cell) = row
            .cells
            .iter()
            .find(|cell| caret.0 >= cell.source.start.0 && caret.0 <= cell.source.end.0)
    {
        let local = caret
            .0
            .saturating_sub(cell.source.start.0)
            .min(cell.text.len());
        caret_byte = Some(cell.visible.start + local);
    }
    PreparedBlock {
        is_rule: !block.raw_reveal
            && block.block_style != TextStyleId::Frontmatter
            && is_thematic_break(trimmed),
        selection_covers_row: selection_covers_block(decorations.selection.as_ref(), &block.source),
        is_blank: text.is_empty() && (!has_source_content || !has_visible_run),
        is_hidden_only: has_source_content && text.is_empty() && !has_visible_run,
        is_code: block.code_block.is_some(),
        // Metadata is machine text, so it is set in the code font — that, and not the colour, is what
        // makes the block read as an annotation rather than as a quote (iteration 97, item 1). It is
        // deliberately *not* `is_code`: a frontmatter block gets no fence chrome, no copy button and
        // no line-number gutter, because it is part of the note and not an example inside it.
        use_code_font: block.code_block.is_some()
            || document_code_like
            || block.block_style == TextStyleId::Frontmatter,
        text,
        highlights,
        paint,
        caret_byte: decorations.caret_visible.then_some(caret_byte).flatten(),
        caret_source,
        hanging_prefix_byte,
        primary_style,
        image: standalone_image,
        formula: block.formula.as_ref().map(|formula| PreparedFormula {
            latex: formula.latex.clone(),
            display: formula.display,
        }),
        inline_math,
        read_aloud_byte,
        find_match_ranges,
        active_find_match,
    }
}

fn standalone_image(block: &VisualBlock) -> Option<PreparedImage> {
    let mut image = None;
    for run in &block.runs {
        match run {
            VisualRun::Image {
                source,
                target,
                label,
                content_key,
            } => {
                if image.is_some() {
                    return None;
                }
                image = Some(PreparedImage {
                    source: source.clone(),
                    target: target.clone(),
                    label: label.clone(),
                    content_key: *content_key,
                });
            }
            VisualRun::Text { text, .. } if text.chars().all(char::is_whitespace) => {}
            VisualRun::Hidden { .. } | VisualRun::HiddenHighlight { .. } => {}
            _ => return None,
        }
    }
    image
}

#[must_use]
pub fn indent_guide_step(space_advance: f32) -> f32 {
    // Markdown indentation is source-space geometry. The caller measures the actual space glyph
    // advance in the configured editor font; using GPUI's `ch` (the width of `0`) is wrong for
    // proportional fonts and can shift guides by roughly 2x.
    space_advance.max(1.0) * 4.0
}

#[must_use]
pub fn indent_guide_count(text: &str) -> usize {
    let mut columns = 0usize;
    for ch in text.chars() {
        match ch {
            ' ' => columns += 1,
            '\t' => columns += 4 - (columns % 4),
            _ => break,
        }
    }
    columns / 4
}

#[must_use]
pub fn hanging_prefix_byte(block: &VisualBlock) -> Option<usize> {
    block
        .list_content_start
        .and_then(|content_start| source_to_visible_byte(block, content_start))
}

#[must_use]
fn leading_indent_prefix_byte(text: &str) -> Option<usize> {
    let prefix = text
        .char_indices()
        .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
        .unwrap_or(text.len());
    (prefix > 0 && prefix < text.len()).then_some(prefix)
}

#[must_use]
pub fn source_to_visible_byte(block: &VisualBlock, target: SourceOffset) -> Option<usize> {
    if target.0 < block.source.start.0 || target.0 > block.source.end.0 {
        return None;
    }
    let mut visible = 0usize;
    for run in &block.runs {
        match run {
            VisualRun::Text { source, text, .. } => {
                if target.0 <= source.start.0 {
                    return Some(visible);
                }
                if target.0 <= source.end.0 {
                    let source_len = source.end.0.saturating_sub(source.start.0);
                    if source_len == text.len() {
                        return Some(visible + (target.0 - source.start.0).min(text.len()));
                    }
                    return Some(visible + text.len());
                }
                visible += text.len();
            }
            VisualRun::Hidden { source } | VisualRun::HiddenHighlight { source } => {
                if target.0 <= source.end.0 {
                    return Some(visible);
                }
            }
            VisualRun::Replacement { source, label } | VisualRun::Image { source, label, .. } => {
                if target.0 <= source.start.0 {
                    return Some(visible);
                }
                if target.0 <= source.end.0 {
                    return Some(visible + label.len());
                }
                visible += label.len();
            }
        }
    }
    Some(visible)
}

/// The run style a text style always carries, independent of any decoration.
///
/// Colour, weight, italic and the link's own underline — nothing that appears or disappears while
/// the reader works. The inline code chip is *not* here even though it looks like a property of the
/// text: it is a background, and a background has to be painted behind the glyphs so that a
/// selection can be painted over it ([`DecorationKind`]).
fn base_highlight(style: TextStyleId) -> HighlightStyle {
    let mut highlight = HighlightStyle {
        color: Some(Hsla::from(color(style))),
        ..Default::default()
    };
    if matches!(style, TextStyleId::Strong | TextStyleId::StrongEmphasis) {
        highlight.font_weight = Some(FontWeight::BOLD);
    }
    if matches!(style, TextStyleId::Emphasis | TextStyleId::StrongEmphasis) {
        highlight.font_style = Some(FontStyle::Italic);
    }
    // A link is marked by an underline as well as by colour. Colour alone is not a signal every
    // reader can see, and it is the only cue that survives a light-on-light theme; the underline
    // carries the link colour rather than the text colour so the two cues agree. The misspelling
    // overlay deliberately does *not* replace this underline (see the `visible_misspellings` filter in
    // `prepare_with_document_language`): the underline is what makes a link a link, so a flagged word
    // inside a link keeps it and is not waved.
    if matches!(style, TextStyleId::Link) {
        highlight.underline = Some(UnderlineStyle {
            thickness: px(1.0),
            color: Some(Hsla::from(color(style))),
            wavy: false,
        });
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
    highlight
}

/// A decoration's start, rounded down to a character boundary of `text`.
fn boundary_start(text: &str, offset: usize) -> usize {
    text.floor_char_boundary(offset.min(text.len()))
}

/// A decoration's end, rounded up to a character boundary of `text`.
fn boundary_end(text: &str, offset: usize) -> usize {
    text.ceil_char_boundary(offset.min(text.len()))
}

/// Compose one run's base style with its **syntax** spans, and nothing else.
///
/// This used to fold five overlay sets in — the selection, the search matches, the active match, the
/// misspelling wave and the correction underline — and each of them split the run. On macOS a run
/// boundary between two same-font runs inserts a zero-width non-joiner, which changes the advance of
/// the space before it: the reader saw the line widen by a pixel or two as a selection grew, and the
/// line shift when a wave landed on its first word. Those five are paint layers now
/// ([`DecorationKind`]); what is left is the one set that is a property of the content, so the run
/// set no longer depends on what the reader is doing.
///
/// `text` is the run's own text, not its length, because the boundary set is built from byte offsets
/// that arrive from elsewhere — a syntax span is computed over the run's text but an offset is only
/// meaningful if the text agrees it is a character boundary. Snapping here is the last place where a
/// range can be corrected without losing the highlight: downstream, the highlight ranges become GPUI
/// `TextRun` lengths, and a length that ends inside a character makes the platform text system abort
/// the process.
fn push_syntax_highlights(
    output: &mut Vec<(Range<usize>, HighlightStyle)>,
    global_start: usize,
    text: &str,
    base: HighlightStyle,
    syntax_spans: &[syntax::SyntaxHighlight],
) {
    let len = text.len();
    // Snap **once**, up front, and use the snapped ranges for both jobs: the boundary set and the
    // "is this slice inside that span" test. Doing one and not the other is how a snapped range
    // loses its own colour — the boundary lands at 4 while the containment test still asks whether
    // 0..4 fits inside 0..3, which it does not, so the span silently disappears.
    let syntax_spans = syntax_spans
        .iter()
        .map(|syntax| {
            (
                boundary_start(text, syntax.range.start)..boundary_end(text, syntax.range.end),
                syntax.color,
            )
        })
        .collect::<Vec<_>>();

    let mut boundaries = Vec::with_capacity(2 + syntax_spans.len() * 2);
    boundaries.push(0);
    boundaries.push(len);
    for (range, _) in &syntax_spans {
        boundaries.push(range.start);
        boundaries.push(range.end);
    }
    boundaries.sort_unstable();
    boundaries.dedup();

    for pair in boundaries.windows(2) {
        let start = pair[0];
        let end = pair[1];
        if start >= end {
            continue;
        }
        let mut highlight = base;
        if let Some((_, color)) = syntax_spans
            .iter()
            .find(|(range, _)| range.start <= start && end <= range.end)
        {
            highlight.color = Some(Hsla::from(*color));
        }
        output.push((global_start + start..global_start + end, highlight));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::display_map::{CodeBlockPart, VisualBlock};

    /// A row with no visible bytes still answers whether the selection covers it (iteration 93,
    /// item 8): that is what lets the editor paint a band on an empty line and on a rule.
    #[test]
    fn a_glyphless_row_knows_when_the_selection_covers_it() {
        let empty = SourceOffset(4)..SourceOffset(5);
        // A selection that crosses the empty line, from either side.
        assert!(selection_covers_block(
            Some(&(SourceOffset(0)..SourceOffset(5))),
            &empty
        ));
        assert!(selection_covers_block(
            Some(&(SourceOffset(4)..SourceOffset(9))),
            &empty
        ));
        assert!(selection_covers_block(
            Some(&(SourceOffset(0)..SourceOffset(9))),
            &empty
        ));
        // A selection that stops before the line, and a caret sitting on it, do not.
        assert!(!selection_covers_block(
            Some(&(SourceOffset(0)..SourceOffset(4))),
            &empty
        ));
        assert!(!selection_covers_block(
            Some(&(SourceOffset(0)..SourceOffset(2))),
            &empty
        ));
        assert!(!selection_covers_block(
            Some(&(SourceOffset(4)..SourceOffset(4))),
            &empty
        ));
        assert!(!selection_covers_block(None, &empty));
        // A zero-length projection (a row the map gives no bytes at all) is covered by a selection
        // that reaches its start and goes past it.
        let zero = SourceOffset(4)..SourceOffset(4);
        assert!(selection_covers_block(
            Some(&(SourceOffset(2)..SourceOffset(5))),
            &zero
        ));
        assert!(!selection_covers_block(
            Some(&(SourceOffset(0)..SourceOffset(4))),
            &zero
        ));
        // A text row answers the same question, which is why the renderer can read one field: any
        // overlap counts. It is a question about coverage, not about containment — a selection
        // inside a row covers part of it, and the renderer only asks about rows with no glyphs.
        let text = SourceOffset(4)..SourceOffset(9);
        assert!(selection_covers_block(
            Some(&(SourceOffset(4)..SourceOffset(9))),
            &text
        ));
        assert!(selection_covers_block(
            Some(&(SourceOffset(5)..SourceOffset(6))),
            &text
        ));
        assert!(!selection_covers_block(
            Some(&(SourceOffset(0)..SourceOffset(4))),
            &text
        ));
    }

    /// The hanging prefix of a list row is the marker **and** the task box, whatever the marker is
    /// drawn as.
    ///
    /// Since iteration 86 the marker is the literal `- ` unless
    /// [`inkvault_core::display_map::LIST_BULLET_SUBSTITUTION`] is on, so the expected prefix is
    /// derived from that constant rather than hard-coded: the invariant under test is "the wrap
    /// indent starts at the content", not "the marker is a bullet".
    #[test]
    fn list_projection_exposes_hanging_indent_after_task_marker() {
        let map = inkvault_core::display_map::build_display_map(
            "- [ ] a long task body",
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let prepared = prepare(&map.blocks[0], &BlockDecorations::default());
        let prefix = prepared.hanging_prefix_byte.expect("list prefix");
        let marker = if inkvault_core::display_map::LIST_BULLET_SUBSTITUTION {
            inkvault_core::display_map::LIST_BULLET_LABEL
        } else {
            "- "
        };
        assert_eq!(&prepared.text[..prefix], format!("{marker}[ ] "));
        assert_eq!(&prepared.text[prefix..], "a long task body");
        assert_eq!(
            map.blocks[0].task_marker,
            Some(SourceOffset(2)..SourceOffset(5))
        );
    }

    #[test]
    fn inline_code_does_not_turn_the_entire_paragraph_into_a_code_block() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(12),
            line_index: 0,
            raw_reveal: false,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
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
        // The chip is a *background*, so it is painted behind the glyphs rather than worn by the
        // run. That is what lets a selection be painted over it: the text element paints its own
        // run backgrounds after any sibling placed behind it, so a chip left in the run set would
        // be a hole in every selection that crosses it.
        assert_eq!(
            prepared.paint,
            vec![(4..10, DecorationKind::CodeSpan)],
            "the chip behind `export` is paint, not a run background"
        );
        assert!(
            prepared
                .highlights
                .iter()
                .all(|(_, style)| style.background_color.is_none()),
            "{:?}",
            prepared.highlights
        );
    }

    #[test]
    fn a_fenced_code_body_row_keeps_code_block_treatment_when_revealed() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(9),
            line_index: 1,
            raw_reveal: true,
            code_block: Some(CodeBlockPart::Body),
            code_line_number: Some(1),
            code_language: Some("yaml".into()),
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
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
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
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
    fn selection_and_caret_are_projected_without_mutating_visible_text() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(5),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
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
            search_matches: Arc::from([]),
            active_search_match: None,
            find_matches: Arc::from([]),
            misspellings: Arc::from([]),
            corrections: Arc::from([]),
            read_aloud_offset: None,
        };
        let prepared = prepare(&block, &decorations);
        assert_eq!(prepared.text, "hello");
        assert_eq!(prepared.caret_byte, Some(4));
        assert_eq!(
            prepared.paint,
            vec![(1..4, DecorationKind::Selection)],
            "the selection is a paint layer, not a run"
        );
    }

    /// A rendered table row hides the pipes and the padding between its cells, so the caret of a
    /// cell that holds no text belongs to no verbatim run. The cell that owns the caret's **source**
    /// byte has to answer, or the caret of an empty cell the `+` control just added is nowhere at
    /// all and nothing is painted (iteration 103, items 1a and 1b).
    #[test]
    fn a_caret_in_a_table_cell_lands_in_that_cell() {
        // The two shapes the `+` controls produce: an empty trailing column and an empty middle one.
        for (source, empty_cell) in [
            ("| a | b |  |\n| --- | --- | --- |\n", 2usize),
            ("| a |  | c |\n| --- | --- | --- |\n", 1usize),
        ] {
            let map = inkvault_core::display_map::build_display_map(
                source,
                inkvault_core::Revision(1),
                usize::MAX,
            );
            let row = map.blocks[0].table_row.as_ref().expect("rendered header");
            let cell = &row.cells[empty_cell];
            assert_eq!(cell.text, "", "the fixture is an empty cell");
            assert_eq!(
                cell.visible.end, cell.visible.start,
                "an empty cell has a zero-length visible range"
            );

            let decorations = BlockDecorations {
                caret: Some(cell.source.start),
                caret_visible: true,
                ..Default::default()
            };
            let prepared = prepare(&map.blocks[0], &decorations);
            assert_eq!(
                prepared.caret_byte,
                Some(cell.visible.start),
                "the caret of {source:?} must sit at the empty cell's own visible byte"
            );
            assert_eq!(prepared.caret_source, Some(cell.source.start));

            // And a caret in a cell that does have text still resolves inside that cell.
            let decorations = BlockDecorations {
                caret: Some(row.cells[0].source.start),
                caret_visible: true,
                ..Default::default()
            };
            let prepared = prepare(&map.blocks[0], &decorations);
            assert_eq!(prepared.caret_byte, Some(row.cells[0].visible.start));
        }
    }

    /// A formula inside a table cell is a span of **that cell**, in the row's own byte space.
    ///
    /// The table arm slices `prepared.text` per cell and hands each slice to its own layout, so the
    /// only thing the cell needs is a span whose visible range lies inside its own. Without this the
    /// cell has nothing to draw and keeps painting its LaTeX while the prose around it shows
    /// pictures — which is exactly what the reader reported.
    #[test]
    fn a_formula_inside_a_table_cell_is_a_span_of_that_cell() {
        let source = "| a | $F = \\frac{1}{2}\\rho C_d A v^2$ |\n| --- | --- |\n";
        let map = inkvault_core::display_map::build_display_map(
            source,
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let row = map.blocks[0].table_row.as_ref().expect("rendered header");
        let prepared = prepare(&map.blocks[0], &BlockDecorations::default());
        assert_eq!(
            prepared.inline_math.len(),
            1,
            "the cell formula is not collected: {:?}",
            prepared.inline_math
        );
        let span = &prepared.inline_math[0];
        let cell = row
            .cells
            .iter()
            .find(|cell| {
                span.visible.start >= cell.visible.start && span.visible.end <= cell.visible.end
            })
            .expect("the span must lie inside one cell");
        assert_eq!(cell.text.trim(), "F = \\frac{1}{2}\\rho C_d A v^2");
        assert_eq!(&prepared.text[span.visible.clone()], span.latex);
        // And the source range is the same bytes without the markers, which is what the reveal rule
        // and the worker request are built from.
        assert_eq!(&source[span.source.start.0..span.source.end.0], span.latex);
    }

    #[test]
    fn a_formula_inside_a_sentence_names_its_own_span() {
        // The reader's own sentence: two inline formulas and the prose between them. What matters is
        // that each one names the **content** bytes — never the `$` markers, which `latex-rust`
        // would refuse — and that the two spans do not overlap, because the renderer paints one
        // picture per span and a shared byte would be drawn twice.
        let source = "где $\\rho \\approx 1.2$ кг/м³, $C_d$ — коэффициент.\n";
        let map = inkvault_core::display_map::build_display_map(
            source,
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let prepared = prepare(&map.blocks[0], &BlockDecorations::default());
        let spans = &prepared.inline_math;
        assert_eq!(spans.len(), 2, "{spans:?}");
        assert_eq!(spans[0].latex, "\\rho \\approx 1.2");
        assert_eq!(spans[1].latex, "C_d");
        assert_eq!(
            &prepared.text[spans[0].visible.clone()],
            "\\rho \\approx 1.2"
        );
        assert_eq!(&prepared.text[spans[1].visible.clone()], "C_d");
        assert!(spans[0].visible.end <= spans[1].visible.start);
        // The source span is the same bytes without the markers: `$` sits just outside it on both
        // sides, which is what the reveal rule compares the caret against.
        assert_eq!(
            &source[spans[0].source.start.0..spans[0].source.end.0],
            "\\rho \\approx 1.2"
        );
        assert_eq!(
            &source[spans[0].source.start.0 - 1..spans[0].source.start.0],
            "$"
        );
        assert_eq!(
            &source[spans[0].source.end.0..spans[0].source.end.0 + 1],
            "$"
        );
    }

    #[test]
    fn a_row_that_is_one_formula_is_not_also_an_inline_span() {
        // The block-formula row already draws a whole-row picture. Naming the same LaTeX as an
        // inline span as well would paint it twice, once over the other, so `prepare` must leave the
        // list empty — the exclusion is the only thing that keeps the two paths from overlapping.
        for source in ["$$L(d) = L_0$$\n", "$x^2$\n"] {
            let map = inkvault_core::display_map::build_display_map(
                source,
                inkvault_core::Revision(1),
                usize::MAX,
            );
            let block = &map.blocks[0];
            assert!(block.formula.is_some(), "the fixture is a lone formula");
            let prepared = prepare(block, &BlockDecorations::default());
            assert!(
                prepared.inline_math.is_empty(),
                "{source:?} must not be both a block and an inline formula"
            );
        }
    }

    /// The invariant the reader's report is about: **a decoration must not change the run set.**
    ///
    /// A `HighlightStyle` range becomes a GPUI `TextRun`, a `TextRun` boundary between two same-font
    /// runs inserts a zero-width non-joiner, and a ZWNJ changes the advance of the space before it.
    /// Measured with CoreText on the reader's own sentence (PT Sans 17 px, `… Или как компромисс -
    /// но`): splitting before `но` moved the space from x=494.547 to x=495.907, and the same split
    /// without the ZWNJ was byte-identical to the whole string. That is the "couple of pixels" the
    /// reader saw as the selection grew, and the reason a wave landing on a line's first word moved
    /// the whole line.
    ///
    /// So this test pins the shape of the fix rather than a rendering: with a selection, a search
    /// match and a wave all over the row, the runs must be exactly what they are with nothing on it.
    #[test]
    fn decorations_do_not_change_the_shaped_run_set() {
        let map = inkvault_core::display_map::build_display_map(
            "Подсветка текста и ещё немного текста",
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let bare = prepare(&map.blocks[0], &BlockDecorations::default());
        let decorated = prepare(
            &map.blocks[0],
            &BlockDecorations {
                selection: Some(SourceOffset(0)..SourceOffset(16)),
                caret: Some(SourceOffset(16)),
                caret_visible: true,
                search_matches: Arc::from([SourceOffset(18)..SourceOffset(24)]),
                active_search_match: Some(SourceOffset(18)..SourceOffset(24)),
                find_matches: Arc::from([]),
                misspellings: Arc::from([SourceOffset(0)..SourceOffset(9)]),
                corrections: Arc::from([]),
                read_aloud_offset: None,
            },
        );
        assert_eq!(decorated.text, bare.text);
        assert_eq!(
            decorated.highlights, bare.highlights,
            "a decoration must not add, remove or move a shaped run"
        );
        assert!(
            !decorated.paint.is_empty(),
            "the decorations have to be somewhere, and that somewhere is the paint layer"
        );
        // Everything the reader caused is paint; nothing that is left in the runs is a background
        // or a wavy line, because both of those are decorations by definition.
        assert!(
            decorated
                .highlights
                .iter()
                .all(|(_, style)| style.background_color.is_none()
                    && style.underline.is_none_or(|underline| !underline.wavy)),
            "{:?}",
            decorated.highlights
        );
    }

    /// A decoration that does not land on a character boundary is still paint GPUI can measure.
    ///
    /// The misspelling set is rebased after every edit, and a rebase that is off by one byte
    /// produces exactly this: an end inside `р`. Before iteration 84 those offsets became
    /// `TextRun` lengths verbatim, and GPUI's macOS `layout_line` sliced the row with one and
    /// aborted the process. Since iteration 86 they are paint ranges instead, where the same offset
    /// reaches `x_for_index` — so they are widened to the character they touched, not dropped: a
    /// word is either marked or not, and half of a Cyrillic letter has no meaning.
    #[test]
    fn a_decoration_that_splits_a_character_is_snapped_to_it() {
        let text = "привет";
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(12),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(12),
                text: text.into(),
                style: TextStyleId::Body,
            }],
        };
        let decorations = BlockDecorations {
            // Byte 3 is inside 'р' (bytes 2..4): the shape a one-byte rebase error produces.
            misspellings: Arc::from([SourceOffset(0)..SourceOffset(3)]),
            ..BlockDecorations::default()
        };
        let prepared = prepare(&block, &decorations);
        assert_eq!(prepared.text, text);
        for range in prepared
            .highlights
            .iter()
            .map(|(range, _)| range)
            .chain(prepared.paint.iter().map(|(range, _)| range))
        {
            assert!(
                prepared.text.is_char_boundary(range.start)
                    && prepared.text.is_char_boundary(range.end),
                "{range:?} is not on a character boundary"
            );
        }
        assert_eq!(
            prepared.paint,
            vec![(0..4, DecorationKind::Misspelling)],
            "the wave must cover the whole character it touched"
        );
    }

    #[test]
    fn whole_document_code_uses_code_font_and_syntax_without_fenced_chrome() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(11),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(11),
                text: "let n = 42;".into(),
                style: TextStyleId::Body,
            }],
        };
        let prepared = prepare_with_document_language(
            &block,
            &BlockDecorations::default(),
            Some("rust"),
            true,
        );
        assert!(!prepared.is_code);
        assert!(prepared.use_code_font);
        assert!(prepared.highlights.len() > 1);
    }

    #[test]
    fn code_language_adds_syntax_color_spans() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(11),
            line_index: 1,
            raw_reveal: false,
            code_block: Some(CodeBlockPart::Body),
            code_line_number: Some(1),
            code_language: Some("rust".into()),
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Code,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(11),
                text: "let n = 42;".into(),
                style: TextStyleId::Code,
            }],
        };
        let prepared = prepare(&block, &BlockDecorations::default());
        assert!(prepared.highlights.len() > 1);
    }

    /// The runs must cover the row exactly, with no gap and no overlap — GPUI slices the line with
    /// them, and a gap would be a byte of text with no font run.
    ///
    /// A selection is present in this test on purpose: since iteration 86 it must not appear in the
    /// partition at all, which is what makes the partition the *same* partition with or without one.
    #[test]
    fn syntax_highlights_form_a_non_overlapping_partition() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(19),
            line_index: 1,
            raw_reveal: false,
            code_block: Some(CodeBlockPart::Body),
            code_line_number: Some(1),
            code_language: Some("rust".into()),
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Code,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(19),
                text: "let n = 42; // note".into(),
                style: TextStyleId::Code,
            }],
        };
        let prepared = prepare(
            &block,
            &BlockDecorations {
                selection: Some(SourceOffset(4)..SourceOffset(10)),
                caret: None,
                caret_visible: false,
                search_matches: Arc::from([]),
                active_search_match: None,
                find_matches: Arc::from([]),
                misspellings: Arc::from([]),
                corrections: Arc::from([]),
                read_aloud_offset: None,
            },
        );
        let mut cursor = 0;
        for (range, _) in &prepared.highlights {
            assert_eq!(range.start, cursor);
            assert!(range.start < range.end);
            cursor = range.end;
        }
        assert_eq!(cursor, prepared.text.len());
        assert_eq!(prepared.paint, vec![(4..10, DecorationKind::Selection)]);
    }
    /// The two backgrounds a row can carry at once are *layered*, in a stated order.
    ///
    /// They are painted, so the order is the list's order — later over earlier. A renderer that
    /// sorted or grouped them would put the match colour over the writer's own selection, and a
    /// selection the app repaints is a selection that is not the writer's.
    #[test]
    fn a_search_match_and_a_selection_are_both_painted_in_that_order() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(11),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(11),
                text: "hello world".into(),
                style: TextStyleId::Body,
            }],
        };
        let prepared = prepare(
            &block,
            &BlockDecorations {
                selection: Some(SourceOffset(6)..SourceOffset(11)),
                caret: None,
                caret_visible: false,
                search_matches: Arc::from([SourceOffset(0)..SourceOffset(5)]),
                active_search_match: None,
                find_matches: Arc::from([]),
                misspellings: Arc::from([]),
                corrections: Arc::from([]),
                read_aloud_offset: None,
            },
        );
        assert_eq!(
            prepared.paint,
            vec![
                (0..5, DecorationKind::SearchMatch),
                (6..11, DecorationKind::Selection),
            ]
        );
    }

    /// A collapsed run answers with its label only when the match covers the whole source token.
    ///
    /// A collapsed run draws *one* visible token for a whole source range -- the `• ` a list marker
    /// becomes, the `IMAGE · x` an embed becomes, the ` ` a soft line break becomes -- so there is no
    /// per-byte rendering of it to map a partial match onto. Answering the label for a match that
    /// merely *touches* the token is what outlined a Markdown marker the writer never matched: the
    /// `*` or `#` at the start of a line lighting up while the text beside it stayed plain.
    #[test]
    fn a_collapsed_run_answers_with_its_label_only_when_the_match_covers_it() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(8),
            line_index: 0,
            raw_reveal: false,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: Some(SourceOffset(2)),
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: vec![
                VisualRun::Replacement {
                    source: SourceOffset(0)..SourceOffset(2),
                    label: "• ".to_owned(),
                },
                VisualRun::Text {
                    source: SourceOffset(2)..SourceOffset(8),
                    text: "vaults".to_owned(),
                    style: TextStyleId::Body,
                },
            ],
        };
        let with_matches = |matches: Vec<Range<SourceOffset>>| {
            prepare(
                &block,
                &BlockDecorations {
                    selection: None,
                    caret: None,
                    caret_visible: false,
                    search_matches: Arc::from([]),
                    active_search_match: None,
                    find_matches: Arc::from(matches),
                    misspellings: Arc::from([]),
                    corrections: Arc::from([]),
                    read_aloud_offset: None,
                },
            )
        };
        // The row's visible text is the label plus the text, so a match inside the text is mapped
        // into the same space the renderer draws from -- and the label is four bytes, not two: the
        // bullet is U+2022.
        let inside = with_matches(vec![SourceOffset(2)..SourceOffset(7)]);
        assert_eq!(inside.text, "• vaults");
        assert_eq!(inside.find_match_ranges, vec![4..9]);
        // Touching the marker contributes nothing.
        assert!(
            with_matches(vec![SourceOffset(0)..SourceOffset(1)])
                .find_match_ranges
                .is_empty()
        );
        assert!(
            with_matches(vec![SourceOffset(1)..SourceOffset(2)])
                .find_match_ranges
                .is_empty()
        );
        // Covering the marker is the label, which is the one honest rectangle for it.
        assert_eq!(
            with_matches(vec![SourceOffset(0)..SourceOffset(2)]).find_match_ranges,
            vec![0..4]
        );
    }

    /// A wave and a selection are two layers, not one style: the wave is a line *under* the glyphs
    /// and the selection is a rectangle *behind* them, so they cannot replace each other.
    ///
    /// Before iteration 86 both were `HighlightStyle` fields on the same run, and the wave's
    /// `underline` coexisted with the selection's `background_color` only because the two fields
    /// happen to be different. Splitting them by *when* they are painted is what makes a wave
    /// landing on the first word of a line unable to move the line: neither of them is a run.
    #[test]
    fn a_wave_and_a_selection_are_separate_layers() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(11),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(11),
                text: "hello wrldx".into(),
                style: TextStyleId::Body,
            }],
        };
        let prepared = prepare(
            &block,
            &BlockDecorations {
                selection: Some(SourceOffset(6)..SourceOffset(11)),
                caret: None,
                caret_visible: false,
                search_matches: Arc::from([]),
                active_search_match: None,
                find_matches: Arc::from([]),
                misspellings: Arc::from([SourceOffset(6)..SourceOffset(11)]),
                corrections: Arc::from([]),
                read_aloud_offset: None,
            },
        );
        assert_eq!(
            prepared.paint,
            vec![
                (6..11, DecorationKind::Selection),
                (6..11, DecorationKind::Misspelling),
            ]
        );
        assert!(DecorationKind::Selection.is_background());
        assert!(!DecorationKind::Misspelling.is_background());
        let wave = decoration_underline(DecorationKind::Misspelling).expect("the wave is a line");
        assert!(wave.wavy);
        assert_eq!(wave.color, Some(Hsla::from(ERROR)));
    }

    /// ADR-0090: the applied correction's underline is **straight** and takes the correction role.
    ///
    /// The straightness is the point, not the colour. A wavy line already means "the engine rejects
    /// this word", and a word the engine just fixed is the opposite statement; drawing the two the
    /// same way would make an autocorrection look like a complaint. Since iteration 81 the colour is
    /// the role the themes state, and this pins it to *that* role rather than to the link it used to
    /// borrow — the mutation "put `LINK` back" is exactly what made Horizon's corrected words read
    /// as errors.
    #[test]
    fn an_applied_correction_is_underlined_straight_in_its_own_role() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(13),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(13),
                text: "hello through".into(),
                style: TextStyleId::Body,
            }],
        };
        let prepared = prepare(
            &block,
            &BlockDecorations {
                selection: None,
                caret: None,
                caret_visible: false,
                search_matches: Arc::from([]),
                active_search_match: None,
                find_matches: Arc::from([]),
                misspellings: Arc::from([]),
                corrections: Arc::from([SourceOffset(6)..SourceOffset(13)]),
                read_aloud_offset: None,
            },
        );
        assert_eq!(
            prepared.paint,
            vec![(6..13, DecorationKind::Correction)],
            "{:?}",
            prepared.paint
        );
        let underline =
            decoration_underline(DecorationKind::Correction).expect("the correction is a line");
        assert!(
            !underline.wavy,
            "a word the engine fixed must not wear the wave that means it was rejected"
        );
        assert_eq!(
            underline.color,
            Some(Hsla::from(CORRECTION_UNDERLINE)),
            "the correction takes the theme's correction role, not the link's"
        );
    }

    /// The correction is drawn over the word it changed and nothing else: a mark that spilled onto
    /// the neighbouring text would be a mark over text the reader never had changed.
    #[test]
    fn the_correction_underline_stops_at_the_word_it_changed() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(13),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(13),
                text: "hello through".into(),
                style: TextStyleId::Body,
            }],
        };
        let prepared = prepare(
            &block,
            &BlockDecorations {
                selection: None,
                caret: None,
                caret_visible: false,
                search_matches: Arc::from([]),
                active_search_match: None,
                find_matches: Arc::from([]),
                misspellings: Arc::from([]),
                corrections: Arc::from([SourceOffset(6)..SourceOffset(13)]),
                read_aloud_offset: None,
            },
        );
        assert!(
            prepared.paint.iter().all(|(range, _)| range.start >= 6),
            "{:?}",
            prepared.paint
        );
        assert_eq!(prepared.paint.len(), 1, "{:?}", prepared.paint);
    }

    /// A link is identified by its underline, so a flagged word inside it must not be waved: it
    /// would lose the only cue that says it is a link at all. The platform scan flags the whole
    /// source and knows no Markdown structure, so the exclusion has to happen where the run's own
    /// style is known.
    ///
    /// The link's underline is a **run**, not paint — it is what the text *is*, and it is the one
    /// underline that is still allowed to split a run. Only the wave and the correction moved.
    #[test]
    fn a_link_keeps_its_underline_and_is_never_waved_as_a_misspelling() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(21),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(21),
                text: "https://exmple.com/xy".into(),
                style: TextStyleId::Link,
            }],
        };
        let prepared = prepare(
            &block,
            &BlockDecorations {
                selection: None,
                caret: None,
                caret_visible: false,
                search_matches: Arc::from([]),
                active_search_match: None,
                find_matches: Arc::from([]),
                // `exmple` is flagged, exactly as the platform scan flags it inside the URL.
                misspellings: Arc::from([SourceOffset(8)..SourceOffset(14)]),
                corrections: Arc::from([]),
                read_aloud_offset: None,
            },
        );
        assert!(
            prepared.paint.is_empty(),
            "a link must never carry the red misspelling wave: {:?}",
            prepared.paint
        );
        assert!(
            prepared
                .highlights
                .iter()
                .any(|(_, style)| style.underline.is_some_and(|underline| !underline.wavy)),
            "the link keeps its own plain underline"
        );
    }

    /// The three match/selection backgrounds are layered, not alternatives: every match gets the
    /// match colour, the one the find bar is on gets the active colour instead, and the writer's own
    /// selection still outranks both.
    #[test]
    fn the_active_match_outranks_the_match_colour_and_the_selection_outranks_that() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(17),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(17),
                text: "hello world hello".into(),
                style: TextStyleId::Body,
            }],
        };
        let prepared = prepare(
            &block,
            &BlockDecorations {
                selection: None,
                caret: None,
                caret_visible: false,
                search_matches: Arc::from([
                    SourceOffset(0)..SourceOffset(5),
                    SourceOffset(12)..SourceOffset(17),
                ]),
                active_search_match: Some(SourceOffset(0)..SourceOffset(5)),
                find_matches: Arc::from([]),
                misspellings: Arc::from([]),
                corrections: Arc::from([]),
                read_aloud_offset: None,
            },
        );
        // Both matches are in the list; the active one is *after* the plain one, so it paints over
        // it wherever the two overlap. That is the whole layering rule, expressed as order.
        assert_eq!(
            prepared.paint,
            vec![
                (0..5, DecorationKind::SearchMatch),
                (12..17, DecorationKind::SearchMatch),
                (0..5, DecorationKind::ActiveSearchMatch),
            ]
        );
        assert_eq!(
            decoration_background(DecorationKind::ActiveSearchMatch),
            ACTIVE_SEARCH_MATCH_BG.into(),
            "the match the bar is on must wear the active colour"
        );
        assert_eq!(
            decoration_background(DecorationKind::SearchMatch),
            SEARCH_MATCH_BG.into(),
            "the other matches keep the plain match colour"
        );

        // A selection over the active match still wins: the writer's own selection is not a search
        // decoration and must not be repainted by one.
        let prepared = prepare(
            &block,
            &BlockDecorations {
                selection: Some(SourceOffset(12)..SourceOffset(17)),
                caret: None,
                caret_visible: false,
                search_matches: Arc::from([SourceOffset(12)..SourceOffset(17)]),
                active_search_match: Some(SourceOffset(12)..SourceOffset(17)),
                find_matches: Arc::from([]),
                misspellings: Arc::from([]),
                corrections: Arc::from([]),
                read_aloud_offset: None,
            },
        );
        assert_eq!(
            prepared.paint,
            vec![
                (12..17, DecorationKind::SearchMatch),
                (12..17, DecorationKind::ActiveSearchMatch),
                (12..17, DecorationKind::Selection),
            ]
        );
    }

    #[test]
    fn read_aloud_estimate_maps_the_source_offset_onto_the_visible_row() {
        // A body row maps 1:1 between source and visible text.
        let body = inkvault_core::display_map::build_display_map(
            "hello world",
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let prepared = prepare(
            &body.blocks[0],
            &BlockDecorations {
                read_aloud_offset: Some(SourceOffset(6)),
                ..Default::default()
            },
        );
        assert_eq!(prepared.text, "hello world");
        assert_eq!(prepared.read_aloud_byte, Some(6));

        // A heading hides its `# ` marker, so the same source byte sits two bytes earlier in the
        // visible row. This is the mapping that makes the band land on the right glyph.
        let heading = inkvault_core::display_map::build_display_map(
            "# Title",
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let prepared = prepare(
            &heading.blocks[0],
            &BlockDecorations {
                read_aloud_offset: Some(SourceOffset(6)),
                ..Default::default()
            },
        );
        assert_eq!(prepared.text, "Title");
        assert_eq!(prepared.read_aloud_byte, Some(4));

        // An estimate that belongs to another row is not this row's band.
        let prepared = prepare(
            &heading.blocks[0],
            &BlockDecorations {
                read_aloud_offset: Some(SourceOffset(99)),
                ..Default::default()
            },
        );
        assert_eq!(prepared.read_aloud_byte, None);
    }

    #[test]
    fn indent_guides_follow_four_column_stops() {
        assert_eq!(indent_guide_count("body"), 0);
        assert_eq!(indent_guide_count("    child"), 1);
        assert_eq!(indent_guide_count("        grandchild"), 2);
        assert_eq!(indent_guide_count("\t    mixed"), 2);
    }

    #[test]
    fn plain_leading_tabs_and_spaces_form_a_hanging_wrap_prefix() {
        for source in ["\tindented paragraph", "    indented paragraph"] {
            let map = inkvault_core::display_map::build_display_map(
                source,
                inkvault_core::Revision(2),
                usize::MAX,
            );
            let prepared = prepare(&map.blocks[0], &BlockDecorations::default());
            let prefix = prepared.hanging_prefix_byte.expect("leading indent prefix");
            assert!(
                prepared.text[..prefix]
                    .chars()
                    .all(|ch| matches!(ch, ' ' | '\t'))
            );
            assert_eq!(&prepared.text[prefix..], "indented paragraph");
        }
    }

    #[test]
    fn indent_guide_step_is_exactly_four_measured_space_cells() {
        assert!((indent_guide_step(8.25) - 33.0).abs() < f32::EPSILON);
        assert!((indent_guide_step(10.0) * 2.0 - 80.0).abs() < f32::EPSILON);
    }

    #[test]
    fn edit_mode_uses_one_text_metric_for_headings_code_and_body() {
        let body_font = font_px_for_mode(TextStyleId::Body, false);
        let body_line = line_height_px_for_mode(TextStyleId::Body, false);
        for style in [
            TextStyleId::Heading1,
            TextStyleId::Heading2,
            TextStyleId::Heading3,
            TextStyleId::Heading,
            TextStyleId::Code,
            TextStyleId::Body,
        ] {
            assert_eq!(font_px_for_mode(style, false), body_font);
            assert_eq!(line_height_px_for_mode(style, false), body_line);
        }
        assert_ne!(font_px_for_mode(TextStyleId::Heading1, true), body_font);
        assert_ne!(
            line_height_px_for_mode(TextStyleId::Heading1, true),
            body_line
        );
    }

    #[test]
    fn markdown_highlight_markers_paint_background_without_destroying_nested_bold() {
        let map = inkvault_core::display_map::build_display_map(
            "==**important** text==",
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let prepared = prepare(&map.blocks[0], &BlockDecorations::default());
        assert_eq!(prepared.text, "important text");
        assert!(
            prepared
                .paint
                .iter()
                .any(|(range, kind)| range.start < range.end
                    && *kind == DecorationKind::MarkdownHighlight),
            "{:?}",
            prepared.paint
        );
        // The nested bold is a run, and the highlight is paint, so the two no longer compete for the
        // same `HighlightStyle`: before iteration 86 the highlight's background was written onto the
        // base style and a later overlay could only replace it.
        assert!(
            prepared
                .highlights
                .iter()
                .any(|(_, style)| style.font_weight == Some(FontWeight::BOLD)),
            "{:?}",
            prepared.highlights
        );
    }

    #[test]
    fn standalone_collapsed_image_exposes_target_range() {
        let source = "    ![](data:image/png;base64,AAAA)";
        let map = inkvault_core::display_map::build_display_map(
            source,
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let prepared = prepare(&map.blocks[0], &BlockDecorations::default());
        let image = prepared.image.expect("standalone image");
        assert_eq!(
            &source[image.target.start.0..image.target.end.0],
            "data:image/png;base64,AAAA"
        );
    }

    #[test]
    fn image_inside_prose_stays_textual_replacement() {
        let source = "before ![alt](data:image/png;base64,AAAA) after";
        let map = inkvault_core::display_map::build_display_map(
            source,
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let prepared = prepare(&map.blocks[0], &BlockDecorations::default());
        assert!(prepared.image.is_none());
        assert!(prepared.text.contains("IMAGE"));
    }

    /// A selected rule is a row with no glyphs of its own that the selection must still mark, and the
    /// marking lives on a branch the renderer can only reach while the row does **not** claim to be a
    /// hidden-only line (iteration 94, item 1).
    ///
    /// The renderer asks `is_hidden_only` before `is_rule`, and the two are not interchangeable: a
    /// hidden-only row is an empty line with a thin height, while a rule is a full-height row carrying
    /// the border that *is* the rule. If a rule ever started reporting `is_hidden_only`, the border
    /// would disappear and the document would show a blank line where the author wrote `---`.
    #[test]
    fn a_selected_rule_reports_its_own_branch_and_is_marked() {
        let source = "alpha\n\n---\n\nbeta";
        let map = inkvault_core::display_map::build_display_map(
            source,
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let rule = map
            .blocks
            .iter()
            .find(|block| &source[block.source.start.0..block.source.end.0] == "---")
            .expect("the map projects the rule row");

        let unselected = prepare(rule, &BlockDecorations::default());
        assert!(unselected.is_rule, "the rule row knows it is a rule");
        assert!(
            !unselected.is_hidden_only && !unselected.is_blank,
            "a rule must not fall into the empty-line branch, which paints no border: \
             hidden_only={} blank={}",
            unselected.is_hidden_only,
            unselected.is_blank
        );
        // Nothing is marked while nothing is selected -- the row is a line, not a highlight.
        assert!(!unselected.selection_covers_row);

        let decorations = BlockDecorations {
            selection: Some(SourceOffset(0)..SourceOffset(source.len())),
            ..BlockDecorations::default()
        };
        let selected = prepare(rule, &decorations);
        assert!(
            selected.selection_covers_row,
            "a selection spanning the document covers the rule between its paragraphs"
        );
        // A rule owns real bytes, so it reaches the dynamic path through the ordinary overlap rule as
        // well -- the predicate below is the one the renderer paints from, and it must not depend on
        // the rule being reachable by the empty-row special case.
        assert!(selection_covers_block(
            decorations.selection.as_ref(),
            &rule.source
        ));
    }

    /// Item 4: the reader wrote `----`, which CommonMark reads as a rule. The display map already
    /// joined the paragraph around it; the row renderer used to match only the exact three-character
    /// spellings, so the line painted as text.
    #[test]
    fn a_rule_longer_than_three_markers_paints_as_a_rule() {
        for source in ["alpha\n\n----\n\nbeta", "alpha\n\n* * * *\n\nbeta"] {
            let map = inkvault_core::display_map::build_display_map(
                source,
                inkvault_core::Revision(1),
                usize::MAX,
            );
            let rule = map
                .blocks
                .iter()
                .find(|block| {
                    let text = &source[block.source.start.0..block.source.end.0];
                    text.starts_with("----") || text.starts_with("* * *")
                })
                .expect("the map projects the rule row");
            assert!(
                prepare(rule, &BlockDecorations::default()).is_rule,
                "{source:?} must paint the longer marker run as a rule"
            );
        }
    }

    /// A rule row inside a selection the rule is *not* part of stays unmarked: the band is the row's,
    /// not the document's.
    #[test]
    fn a_rule_outside_the_selection_stays_unmarked() {
        let source = "alpha\n\n---\n\nbeta";
        let map = inkvault_core::display_map::build_display_map(
            source,
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let rule = map
            .blocks
            .iter()
            .find(|block| &source[block.source.start.0..block.source.end.0] == "---")
            .expect("the map projects the rule row");
        // The word `alpha` alone, which ends well before the rule begins.
        let decorations = BlockDecorations {
            selection: Some(SourceOffset(0)..SourceOffset(5)),
            ..BlockDecorations::default()
        };
        let prepared = prepare(rule, &decorations);
        assert!(!prepared.selection_covers_row);
        // The caret on the rule is still painted: a selection is not what puts the cursor there.
        assert!(prepared.is_rule);
    }

    fn placeholder_widths() -> InlineMathPlaceholderWidths {
        InlineMathPlaceholderWidths {
            nbsp: 4.4,
            narrow_nbsp: 1.8,
            combining: 0.0,
            ascii: [4.2, 4.6, 5.6, 8.7, 9.6, 9.8, 14.2, 15.6],
        }
    }

    fn placeholder_visible_width(placeholder: &str, widths: &InlineMathPlaceholderWidths) -> f32 {
        placeholder
            .chars()
            .map(|ch| {
                if ch == '\u{00A0}' {
                    widths.nbsp
                } else if ch == '\u{202F}' {
                    widths.narrow_nbsp
                } else if ch == '\u{034F}' {
                    widths.combining
                } else {
                    INLINE_MATH_PLACEHOLDER_ASCII
                        .iter()
                        .position(|&candidate| candidate == ch)
                        .map_or(0.0, |index| widths.ascii[index])
                }
            })
            .sum()
    }

    /// The placeholder that fixes the reader's gap reports: it keeps the source's byte length
    /// (so mapping stays exact), uses no breakable space, and lands near the rendered width.
    #[test]
    fn inline_formula_placeholder_keeps_bytes_and_approaches_the_rendered_width() {
        let widths = placeholder_widths();
        for (latex, target) in [
            ("\\rightarrow", 17.0_f32),
            ("\\pi", 8.5),
            ("\\dot{m}_{fuel} \\ll \\dot{m}_{air}", 110.0),
            ("V_0 = 0", 50.0),
            ("\\sum", 18.0),
            ("\\frac{1}{2}\\rho C_d A v^2", 95.0),
            ("x", 8.5),
        ] {
            let placeholder = inline_math_placeholder(latex.len(), target, &widths)
                .expect("a placeholder is built");
            assert_eq!(placeholder.len(), latex.len(), "{latex}: {placeholder:?}");
            assert!(!placeholder.contains(' '), "{placeholder:?}");
            assert_ne!(placeholder.chars().next(), Some('\u{034F}'));
            let width = placeholder_visible_width(&placeholder, &widths);
            assert!(
                (width - target).abs() <= 3.0,
                "{latex}: placeholder {placeholder:?} is {width} px, target {target}"
            );
        }
    }

    fn inline_math_block(source: &str) -> (inkvault_core::display_map::DisplayMap, usize) {
        let map = inkvault_core::display_map::build_display_map(
            source,
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let index = map
            .blocks
            .iter()
            .position(|block| !block.runs.is_empty())
            .expect("a projected row");
        (map, index)
    }

    #[test]
    fn a_collapsed_formula_keeps_its_byte_span_and_is_marked() {
        let source = "a $\\rightarrow$ b\n";
        let (map, index) = inline_math_block(source);
        let block = &map.blocks[index];
        let collapse = |_: &Range<SourceOffset>| true;
        let rendered_width = |_: &str| Some(11.4_f32);
        let layout = InlineMathPrepare {
            collapse: &collapse,
            rendered_width: &rendered_width,
            widths: placeholder_widths(),
        };
        let prepared = prepare_with_document_language_and_inline_math(
            block,
            &BlockDecorations::default(),
            None,
            false,
            Some(&layout),
        );
        let span = &prepared.inline_math[0];
        assert!(span.collapsed);
        assert_eq!(span.visible.len(), span.latex.len());
        assert_ne!(&prepared.text[span.visible.clone()], span.latex);
        assert_eq!(prepared.text[span.visible.clone()].len(), 11);
        assert_eq!(
            prepared.text.len(),
            block.visible_text().len(),
            "the row keeps the source's byte offsets"
        );
        assert_eq!(
            source_to_visible_byte(block, span.source.start),
            Some(span.visible.start),
            "the caret mapping still points at the formula's first visible byte"
        );
    }

    #[test]
    fn a_revealed_or_pending_formula_keeps_its_latex_source() {
        let source = "a $\\pi$ b\n";
        let (map, index) = inline_math_block(source);
        let block = &map.blocks[index];
        let collapse = |_: &Range<SourceOffset>| false;
        let collapse_true = |_: &Range<SourceOffset>| true;
        let pending = |_: &str| None::<f32>;
        let ready = |_: &str| Some(8.5_f32);
        let revealed = InlineMathPrepare {
            collapse: &collapse,
            rendered_width: &ready,
            widths: placeholder_widths(),
        };
        let pending_layout = InlineMathPrepare {
            collapse: &collapse_true,
            rendered_width: &pending,
            widths: placeholder_widths(),
        };
        for layout in [&revealed, &pending_layout] {
            let prepared = prepare_with_document_language_and_inline_math(
                block,
                &BlockDecorations::default(),
                None,
                false,
                Some(layout),
            );
            let span = &prepared.inline_math[0];
            assert!(!span.collapsed);
            assert_eq!(&prepared.text[span.visible.clone()], span.latex);
        }
    }

    /// Display formulas keep their existing whole-row presentation, while a table-cell formula
    /// now collapses to a rendered-width placeholder like prose (iteration 126).
    #[test]
    fn a_display_formula_is_unchanged_and_a_table_formula_collapses() {
        let collapse = |_: &Range<SourceOffset>| true;
        let rendered = |_: &str| Some(30.0_f32);
        let layout = InlineMathPrepare {
            collapse: &collapse,
            rendered_width: &rendered,
            widths: placeholder_widths(),
        };
        let display_source = "$$x^2$$\n";
        let display_map = inkvault_core::display_map::build_display_map(
            display_source,
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let display = &display_map.blocks[0];
        assert!(display.formula.is_some());
        assert!(!block_has_inline_math(display));
        let baseline = prepare(display, &BlockDecorations::default());
        let prepared = prepare_with_document_language_and_inline_math(
            display,
            &BlockDecorations::default(),
            None,
            false,
            Some(&layout),
        );
        assert_eq!(prepared.text, baseline.text);
        assert!(prepared.inline_math.is_empty());

        let table_source = "| a | $F = \\frac{1}{2}\\rho C_d A v^2$ |\n| --- | --- |\n";
        let table_map = inkvault_core::display_map::build_display_map(
            table_source,
            inkvault_core::Revision(1),
            usize::MAX,
        );
        let table = &table_map.blocks[0];
        assert!(table.table_row.is_some());
        assert!(block_has_inline_math(table));
        let baseline = prepare(table, &BlockDecorations::default());
        let prepared = prepare_with_document_language_and_inline_math(
            table,
            &BlockDecorations::default(),
            None,
            false,
            Some(&layout),
        );
        assert!(prepared.text != baseline.text);
        assert_eq!(prepared.text.len(), baseline.text.len());
        assert_eq!(prepared.inline_math.len(), 1);
        let span = &prepared.inline_math[0];
        assert!(span.collapsed);
        assert_eq!(prepared.text[span.visible.clone()].len(), span.latex.len());
        assert_ne!(&prepared.text[span.visible.clone()], span.latex);
    }
}
