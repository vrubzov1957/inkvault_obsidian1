use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use std::{
    collections::HashMap,
    net::{Ipv4Addr, Ipv6Addr},
    ops::Range,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range<usize>,
    pub replacement: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanupWarning {
    pub code: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanupOutput {
    pub edits: Vec<TextEdit>,
    pub summary: String,
    pub warnings: Vec<CleanupWarning>,
}

/// Stable command-facing names are retained for the experimental v0.1 plugin ABI:
/// `Normalize` is the partial cleanup and `Simplify` is the full cleanup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupMode {
    Normalize,
    Simplify,
}

#[must_use]
pub fn transform(source: &str, mode: CleanupMode) -> CleanupOutput {
    cleanup(source, mode)
}

fn parser_options() -> Options {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_MATH);
    options.insert(Options::ENABLE_GFM);
    options.insert(Options::ENABLE_DEFINITION_LIST);
    options.insert(Options::ENABLE_SUPERSCRIPT);
    options.insert(Options::ENABLE_SUBSCRIPT);
    options.insert(Options::ENABLE_WIKILINKS);
    options.insert(Options::ENABLE_YAML_STYLE_METADATA_BLOCKS);
    options
}

/// How the Links appendix ends every line that another line follows.
///
/// A lone newline is a *soft* break: every Markdown renderer -- the in-app preview included --
/// folds it away, so an appendix written with plain newlines renders as one long glued line. A hard
/// break is the only way to keep one entry per rendered line without putting a blank line between
/// them, and a blank line between entries would both split the block and turn the appendix into a
/// column of separate paragraphs.
///
/// CommonMark spells a hard break two ways, and this is the **two trailing spaces** form rather than
/// the backslash one (iteration 116, item 3). The reader's request was explicit: keep the break, do
/// not add a blank line, and prefer the two spaces a Markdown author normally types. The cleanup's
/// own trailing-whitespace rule therefore keeps a run the parser reads as a hard break instead of
/// rewriting it, so cleaning an already-cleaned document remains a fixed point.
const APPENDIX_LINE_BREAK: &str = "  \n";

/// The thematic break that separates the Links appendix from the note's own prose.
///
/// The appendix is generated text, and without a rule it reads as the note's last paragraph — a
/// reader scrolling to the end cannot tell where their writing stopped. The rule is emitted by the
/// appendix writer below and is *not* run through the rest of the cleanup: a `---` written here is
/// the plugin's own output, not the author's.
const APPENDIX_RULE: &str = "---\n\n";

/// Whether an inline link is rewritten as a numbered annotation in a document-wide `Links:`
/// appendix.
///
/// **Off since iteration 101.** The reader asked for the conversion to be a branch of its own and
/// for links to stay where the author wrote them in the meantime, so the code is kept behind this
/// one switch rather than deleted: it still compiles, it still runs, and every test that covers the
/// branch drives it through `cleanup_with(source, mode, true)`. The rules that exist only to serve
/// the rewrite are inside the same branch — the inline rewrite, and the reference-definition
/// deletion that removes the `[ref]:` line a rewritten link no longer needs — so no position of the
/// switch can leave a document pointing at a definition that has been deleted.
///
/// A **local or non-routable** destination is a different rule and stays on (see
/// [`is_local_or_non_routable_url`]): that one keeps an operational address next to the sentence
/// that names it, and it is not an annotation.
pub const LINK_ANNOTATIONS_ENABLED: bool = false;

fn cleanup(source: &str, mode: CleanupMode) -> CleanupOutput {
    cleanup_with(source, mode, LINK_ANNOTATIONS_ENABLED)
}

/// The cleanup, with the annotation branch's position passed in.
///
/// The switch arrives as a parameter rather than being read where the rules live, so the branch it
/// turns off is still a branch the tests can reach: production passes [`LINK_ANNOTATIONS_ENABLED`]
/// and the tests pass `true`, and two runs on one source differ in nothing else.
/// `the_disabled_annotation_branch_still_rewrites_and_lists_links` is the test that holds the two
/// runs against each other; `a_reference_style_link_keeps_its_definition_while_the_branch_is_off`
/// is the rule that only the switch can break.
fn cleanup_with(source: &str, mode: CleanupMode, annotations_enabled: bool) -> CleanupOutput {
    let full = mode == CleanupMode::Simplify;
    let mut structural_edits = Vec::new();
    let mut prose_edits = Vec::new();
    let mut protected_ranges = Vec::new();
    let mut protected_depth = 0usize;
    let mut inline_html_depth = 0usize;
    let mut list_item_anchors = Vec::new();
    let mut list_item_ranges = Vec::new();
    let mut open_items: Vec<usize> = Vec::new();
    let mut heading_ranges = Vec::new();
    let mut open_heading: Option<usize> = None;
    let mut hard_break_ranges = Vec::new();
    // Line starts of lines a rule deletes whole. The trailing-run anchor has to know about them:
    // a line that is gone is not the last line with content, even though it still has content in the
    // source the edits are computed against.
    let mut dropped_line_starts = Vec::new();
    let mut image_stack: Vec<Option<(usize, bool)>> = Vec::new();
    let mut highlight_markers = Vec::new();
    let mut annotations = Vec::<String>::new();
    let mut annotation_numbers = HashMap::<String, usize>::new();

    for (event, range) in Parser::new_ext(source, parser_options()).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                let unprotected = protected_depth == 0 && inline_html_depth == 0;
                // Item ranges are tracked whether or not the item is protected: they describe where
                // leading indentation is structural, which is a line-level question independent of
                // which inline rewrites are allowed.
                if matches!(tag, Tag::Item) {
                    open_items.push(range.start);
                }
                if matches!(tag, Tag::Heading { .. }) {
                    open_heading = Some(range.start);
                }
                match &tag {
                    Tag::Item if unprotected => list_item_anchors.push(range.start),
                    Tag::Heading { .. } if full && unprotected => {
                        structural_edits.extend(heading_marker_edits(source, range.clone()));
                    }
                    Tag::Emphasis if full && unprotected => {
                        push_wrapping_delimiter_deletions(
                            source,
                            range.clone(),
                            b"*",
                            b"_",
                            &mut structural_edits,
                        );
                    }
                    Tag::Strong if full && unprotected => {
                        push_wrapping_delimiter_deletions(
                            source,
                            range.clone(),
                            b"**",
                            b"__",
                            &mut structural_edits,
                        );
                    }
                    Tag::Strikethrough if full && unprotected => {
                        push_wrapping_delimiter_deletions(
                            source,
                            range.clone(),
                            b"~~",
                            b"~~",
                            &mut structural_edits,
                        );
                    }
                    Tag::Link { dest_url, .. } if unprotected => {
                        let destination = dest_url.to_string();
                        if is_base64_data_uri(&destination) {
                            structural_edits.push(TextEdit {
                                range: range.clone(),
                                replacement: String::new(),
                            });
                        } else if !destination.is_empty()
                            && let Some(label) = link_label_source(source, range.clone())
                        {
                            if is_local_or_non_routable_url(&destination) {
                                structural_edits.push(TextEdit {
                                    range: range.clone(),
                                    replacement: local_link_replacement(&label, &destination, full),
                                });
                                continue;
                            }
                            // The annotation branch: disabled as a whole (iteration 101, item 4).
                            // The link is left exactly as the author wrote it — inline, in place —
                            // and nothing enters `annotations`, so the appendix below has nothing
                            // to write either.
                            if annotations_enabled
                                && !is_generated_annotation_line(source, range.start)
                            {
                                let replacement = rewrite_link_as_annotation(
                                    &label,
                                    &destination,
                                    full,
                                    &mut annotations,
                                    &mut annotation_numbers,
                                );
                                structural_edits.push(TextEdit {
                                    range: range.clone(),
                                    replacement,
                                });
                            }
                        }
                    }
                    Tag::Image { dest_url, .. } if unprotected => {
                        image_stack
                            .push(Some((range.start, is_base64_data_uri(dest_url.as_ref()))));
                    }
                    Tag::Image { .. } => image_stack.push(None),
                    _ => {}
                }
                if is_protected_start(&tag) {
                    protected_ranges.push(range.clone());
                    protected_depth = protected_depth.saturating_add(1);
                }
            }
            Event::End(tag) => {
                if is_protected_end(tag) {
                    protected_depth = protected_depth.saturating_sub(1);
                }
                if tag == TagEnd::Item
                    && let Some(start) = open_items.pop()
                {
                    list_item_ranges.push(start..range.end);
                }
                if matches!(tag, TagEnd::Heading(_))
                    && let Some(start) = open_heading.take()
                {
                    heading_ranges.push(start..range.end);
                }
                if tag == TagEnd::Image
                    && let Some(Some((start, is_data_uri))) = image_stack.pop()
                    && is_data_uri
                    && start <= range.end
                    && range.end <= source.len()
                {
                    push_removed_embed(
                        source,
                        start..range.end,
                        &mut structural_edits,
                        &mut dropped_line_starts,
                    );
                }
            }
            Event::InlineHtml(html) => {
                protected_ranges.push(range.clone());
                if looks_like_base64_img_html(html.as_ref()) {
                    push_removed_embed(
                        source,
                        range.clone(),
                        &mut structural_edits,
                        &mut dropped_line_starts,
                    );
                }
                inline_html_depth = update_inline_html_depth(inline_html_depth, html.as_ref());
            }
            Event::Html(html) => {
                if looks_like_base64_img_html(html.as_ref()) {
                    push_removed_embed(
                        source,
                        range.clone(),
                        &mut structural_edits,
                        &mut dropped_line_starts,
                    );
                }
            }
            Event::Text(_) if protected_depth == 0 && inline_html_depth == 0 => {
                collect_horizontal_space_edits(source, range.clone(), &mut prose_edits);
                collect_dot_run_edits(source, range.clone(), &mut prose_edits);
                if full {
                    collect_highlight_markers(source, range, &mut highlight_markers);
                }
            }
            Event::HardBreak if protected_depth == 0 && inline_html_depth == 0 => {
                // The trailing spaces themselves are the trailing-whitespace rule's business; this
                // only collapses any interior run the hard-break range happens to span.
                hard_break_ranges.push(range.clone());
                collect_horizontal_space_edits(source, range, &mut prose_edits);
            }
            Event::Rule if protected_depth == 0 && inline_html_depth == 0 => {
                if let Some(edit) = thematic_break_canonical_edit(source, range) {
                    structural_edits.push(edit);
                }
            }
            Event::Rule
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::TaskListMarker(_)
            | Event::Text(_) => {}
        }
    }

    // MD004 then MD030. The two edits never overlap -- one covers the marker byte, the other the
    // whitespace after it -- so the order they are collected in does not matter.
    let marker_lines = source_lines(source);
    let (block_of_line, blocks) = block_indentation(&marker_lines, source);
    for anchor in list_item_anchors {
        if let Some(edit) = canonical_list_marker_edit(source, anchor) {
            structural_edits.push(edit);
        }
        if let Some(block) =
            line_index_containing(&marker_lines, anchor).map(|index| block_of_line[index])
            && let Some(edit) = list_marker_padding_edit(source, anchor, block, &blocks)
        {
            structural_edits.push(edit);
        }
    }
    if full {
        push_paired_highlight_deletions(source, &highlight_markers, &mut structural_edits);
    }
    // A `[ref]:` definition is what a reference-style link points at, and the annotation rewrite is
    // the only rule that removes the link pointing at it: deleting the definition while the branch
    // is off would leave `[label][ref]` with nothing to resolve to. One rule, one branch
    // (iteration 101, item 4).
    if annotations_enabled {
        collect_reference_definition_deletions(
            source,
            &mut structural_edits,
            &mut dropped_line_starts,
        );
    }

    let protected_ranges = merge_ranges(protected_ranges);
    let mut edits = Vec::new();

    // Line-level whitespace rules, in the order the standard rule set requires.
    //
    // MD009 runs first so a line that held nothing but spaces is already blank when the blank-line
    // rule looks at it. The empty-item rule runs before the trailing-run anchor is computed because it
    // can delete the very line that anchor would otherwise treat as the end of the document, and
    // before the blank-line rule because a deleted line can make two blanks adjacent -- so the set of
    // deleted lines is sorted once up front and handed to both.
    // Indentation is handled last, and only for the lines the list rules did not claim.
    collect_trailing_whitespace_edits(source, &protected_ranges, &hard_break_ranges, &mut edits);
    // A bare `-` under a paragraph is a setext heading underline, not an empty list item, so headings
    // are added to the skip set for the structural line rules.
    let mut structural_skip = protected_ranges.clone();
    structural_skip.extend(heading_ranges);
    let structural_skip = merge_ranges(structural_skip);
    dropped_line_starts.sort_unstable();
    dropped_line_starts.dedup();
    let empty_item_drops =
        collect_empty_list_item_edits(source, &structural_skip, &dropped_line_starts, &mut edits);
    dropped_line_starts.extend(empty_item_drops);
    dropped_line_starts.sort_unstable();
    dropped_line_starts.dedup();
    let (content_end, terminated) = last_content_line_end(source, &dropped_line_starts);
    collect_blank_line_run_edits(
        source,
        &protected_ranges,
        &dropped_line_starts,
        content_end,
        &mut edits,
    );

    // Leading indentation is a line-level rule. Keep it out of fenced code, HTML, tables and metadata,
    // and apply it before prose whitespace edits so an identical 0..N run is deleted rather than
    // merely collapsed to one space.
    let list_spans = merge_ranges(list_item_line_spans(source, &list_item_ranges));
    collect_leading_horizontal_space_edits(source, &protected_ranges, &list_spans, &mut edits);

    edits.extend(structural_edits);
    edits.extend(prose_edits);

    // MD047 (single trailing newline). Everything after the last line that still has content is a
    // trailing run, and exactly one rule writes it: the Links appendix when the document has one,
    // this rule otherwise. Writing it from one place is what keeps a document with annotations from
    // growing a stray blank line in front of the appendix.
    let tail = if annotations.is_empty() {
        if content_end == 0 || terminated {
            String::new()
        } else {
            "\n".to_owned()
        }
    } else {
        links_appendix(&annotations, terminated)
    };
    if source[content_end..] != tail {
        edits.push(TextEdit {
            range: content_end..source.len(),
            replacement: tail,
        });
    }

    let edits = coalesce_edit_batches(source, canonicalize_edits(source, edits));
    let (name, no_changes, warning) = if full {
        (
            "Full cleanup",
            "Full cleanup found no supported changes",
            CleanupWarning {
                code: "lossy-full-cleanup".into(),
                // The warning names what this run actually does. With the annotation branch off
                // (iteration 101, item 4b) a public link keeps its destination, so the only
                // destination the cleanup still rewrites is a local one — and a warning that
                // promised more than that would be the host telling the reader to review a diff
                // for a change it did not make.
                message: if annotations_enabled {
                    "Full cleanup removes Markdown presentation syntax, embedded base64 images and inline link destinations; review the host diff before applying."
                } else {
                    "Full cleanup removes Markdown presentation syntax, embedded base64 images and the inline destination of a local link; review the host diff before applying."
                }
                .into(),
            },
        )
    } else {
        (
            "Partial cleanup",
            "Markdown already matches partial cleanup rules",
            CleanupWarning {
                code: "lossy-partial-cleanup".into(),
                message: if annotations_enabled {
                    "Partial cleanup removes embedded base64 images and rewrites links as numbered annotations; review the host diff before applying."
                } else {
                    "Partial cleanup removes embedded base64 images and the inline destination of a local link; review the host diff before applying."
                }
                .into(),
            },
        )
    };
    CleanupOutput {
        summary: if edits.is_empty() {
            no_changes.into()
        } else {
            format!("{name}: {} source edit(s)", edits.len())
        },
        warnings: (!edits.is_empty()).then_some(warning).into_iter().collect(),
        edits,
    }
}

/// Remove an embedded base64 image, taking its whole line when it is the only thing on that line.
///
/// Deleting just the image would leave the line's terminator behind as an orphan blank line, which a
/// second rule then has to clean up -- and when the image is the document's last content, no later
/// rule can: the blank line lands inside the trailing run that the single-trailing-newline rule and
/// the Links appendix both write. Taking the line with the removal keeps the block structure the same
/// instead of adding an empty paragraph.
fn push_removed_embed(
    source: &str,
    range: Range<usize>,
    edits: &mut Vec<TextEdit>,
    dropped_line_starts: &mut Vec<usize>,
) {
    let (range, whole_line) = deletion_covering_line(source, range);
    if whole_line {
        dropped_line_starts.push(range.start);
    }
    edits.push(TextEdit {
        range,
        replacement: String::new(),
    });
}

/// Widen a deletion to the whole line when the range is the only content on that line, and report
/// whether it did. A widened range starts at a line start, which is what makes its offset usable as a
/// dropped-line marker.
fn deletion_covering_line(source: &str, range: Range<usize>) -> (Range<usize>, bool) {
    if range.start > range.end || range.end > source.len() {
        return (range, false);
    }
    let line_start = source[..range.start]
        .rfind('\n')
        .map_or(0, |index| index + 1);
    let line_end = source[range.end..]
        .find('\n')
        .map_or(source.len(), |index| range.end + index + 1);
    let before = &source[line_start..range.start];
    let after = &source[range.end..line_end];
    if before.trim().is_empty() && after.trim().is_empty() {
        (line_start..line_end, true)
    } else {
        (range, false)
    }
}

fn is_base64_data_uri(value: &str) -> bool {
    let lower = value.trim().to_ascii_lowercase();
    lower.starts_with("data:") && lower.contains(";base64,")
}

/// Rewrite one inline link into its numbered annotation, and record the number.
///
/// Split out of the [`Tag::Link`] arm so the disabled branch of [`LINK_ANNOTATIONS_ENABLED`] stays
/// reachable (and tested): the arm decides *whether* the rewrite happens, this decides *what* it is.
/// The same destination always gets the same number, and the appendix lists the destinations in
/// first-seen order.
fn rewrite_link_as_annotation(
    label: &str,
    destination: &str,
    full: bool,
    annotations: &mut Vec<String>,
    annotation_numbers: &mut HashMap<String, usize>,
) -> String {
    let number = *annotation_numbers
        .entry(destination.to_owned())
        .or_insert_with(|| {
            annotations.push(destination.to_owned());
            annotations.len()
        });
    let label = if full {
        plain_inline_preserving_code(label)
    } else {
        label.to_owned()
    };
    let trimmed = label.trim();
    // A label that is already a numbered marker *is* the annotation: appending the generated one
    // produced `1 [1]`, which says the same number twice (the field report's `[1 [1], 2 [2], …]`).
    // The marker is kept exactly as the author wrote it rather than re-wrapped as `[n]`, because a
    // bare `1` following a literal `[` would re-form `[[1]…]]`, and an InkVault note parses `[[…]]`
    // as a wikilink -- so `[1](url)` in a bracketed citation list must collapse to `1`, not to
    // `[1]`, or the cleanup stops being idempotent and the second pass corrupts the document.
    if trimmed.is_empty() || trimmed == destination {
        format!("[{number}]")
    } else if is_numbered_reference_label(trimmed) {
        trimmed.to_owned()
    } else {
        format!("{trimmed} [{number}]")
    }
}

/// The generated Links appendix for `annotations`: a `---` rule, the heading, then one hard-broken
/// line per destination. `terminated` says whether the document already ends in a newline.
///
/// One writer for the appendix, so the rule and the numbering cannot be added on one path and
/// forgotten on the other.
fn links_appendix(annotations: &[String], terminated: bool) -> String {
    let mut appendix = String::new();
    if !terminated {
        appendix.push('\n');
    }
    appendix.push('\n');
    appendix.push_str(APPENDIX_RULE);
    appendix.push_str("Links:");
    for (index, destination) in annotations.iter().enumerate() {
        appendix.push_str(APPENDIX_LINE_BREAK);
        appendix.push_str(&format!("[{}] {}", index + 1, destination));
    }
    appendix.push('\n');
    appendix
}

fn local_link_replacement(label: &str, destination: &str, full: bool) -> String {
    let label = if full {
        plain_inline_preserving_code(label)
    } else {
        label.to_owned()
    };
    let label = label.trim();
    let destination_code = markdown_inline_code(destination);
    if label.is_empty() || label == destination || label.trim_matches(['<', '>']) == destination {
        destination_code
    } else {
        format!("{label} ({destination_code})")
    }
}

fn markdown_inline_code(value: &str) -> String {
    if value.contains('`') {
        format!("`` {value} ``")
    } else {
        format!("`{value}`")
    }
}

/// Local/private/special-purpose HTTP(S) destinations are intentionally kept near the prose.
/// Moving these targets into a document-wide Links appendix makes local operational notes harder
/// to read and can accidentally present a non-routable endpoint as a public citation.
fn is_local_or_non_routable_url(value: &str) -> bool {
    let value = value.trim().trim_matches(['<', '>']);
    let Some(scheme_end) = value.find("://") else {
        return false;
    };
    if !matches!(
        value[..scheme_end].to_ascii_lowercase().as_str(),
        "http" | "https"
    ) {
        return false;
    }
    let rest = &value[scheme_end + 3..];
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host = if let Some(bracketed) = host_port.strip_prefix('[') {
        let Some(end) = bracketed.find(']') else {
            return false;
        };
        &bracketed[..end]
    } else {
        host_port.split(':').next().unwrap_or(host_port)
    };
    let host = host.trim_end_matches('.');
    if host.eq_ignore_ascii_case("localhost")
        || host.to_ascii_lowercase().ends_with(".localhost")
        || host.to_ascii_lowercase().ends_with(".local")
    {
        return true;
    }
    if let Ok(ip) = host.parse::<Ipv4Addr>() {
        return ipv4_is_non_routable(ip);
    }
    host.parse::<Ipv6Addr>().is_ok_and(ipv6_is_non_routable)
}

fn ipv4_is_non_routable(ip: Ipv4Addr) -> bool {
    let [a, b, c, d] = ip.octets();
    a == 0
        || a == 10
        || a == 127
        || (a == 100 && (64..=127).contains(&b))
        || (a == 169 && b == 254)
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 168)
        || (a == 192 && b == 0 && c == 0 && !matches!(d, 9 | 10))
        || (a == 192 && b == 0 && c == 2)
        || (a == 192 && b == 88 && c == 99 && d == 2)
        || (a == 198 && (b == 18 || b == 19))
        || (a == 198 && b == 51 && c == 100)
        || (a == 203 && b == 0 && c == 113)
        || a >= 224
}

fn ipv6_is_non_routable(ip: Ipv6Addr) -> bool {
    if ip.is_unspecified() || ip.is_loopback() {
        return true;
    }
    let octets = ip.octets();
    let segments = ip.segments();
    let ipv4_mapped =
        octets[..10].iter().all(|byte| *byte == 0) && octets[10] == 0xff && octets[11] == 0xff;
    ipv4_mapped // ::ffff:0:0/96 IPv4-mapped
        || (segments[0] == 0x0064 && segments[1] == 0xff9b && segments[2] == 0x0001) // 64:ff9b:1::/48 local-use translation
        || (segments[0] == 0x0100 && segments[1] == 0 && segments[2] == 0 && segments[3] == 0) // 100::/64 discard-only
        || (segments[0] == 0x0100 && segments[1] == 0 && segments[2] == 0 && segments[3] == 1) // 100:0:0:1::/64 dummy
        || (segments[0] == 0x2001 && segments[1] == 0x0002 && segments[2] == 0) // 2001:2::/48 benchmarking
        || (segments[0] == 0x2001 && segments[1] == 0x0db8) // 2001:db8::/32 documentation
        || (segments[0] == 0x3fff && (segments[1] & 0xf000) == 0) // 3fff::/20 documentation
        || segments[0] == 0x5f00 // 5f00::/16 SRv6 SIDs, not globally reachable
        || (octets[0] & 0xfe) == 0xfc // fc00::/7 unique local
        || (octets[0] == 0xfe && (octets[1] & 0xc0) == 0x80) // fe80::/10 link-local
        || octets[0] == 0xff // multicast
}

fn looks_like_base64_img_html(fragment: &str) -> bool {
    let lower = fragment.trim().to_ascii_lowercase();
    lower.starts_with("<img") && lower.contains("data:") && lower.contains(";base64,")
}

fn update_inline_html_depth(current: usize, fragment: &str) -> usize {
    let trimmed = fragment.trim();
    if !trimmed.starts_with('<')
        || trimmed.starts_with("<!--")
        || trimmed.starts_with("<!")
        || trimmed.starts_with("<?")
    {
        return current;
    }
    if trimmed.starts_with("</") {
        return current.saturating_sub(1);
    }
    if trimmed.ends_with("/>") {
        return current;
    }
    let tag_name = trimmed
        .trim_start_matches('<')
        .split(|ch: char| ch.is_ascii_whitespace() || matches!(ch, '>' | '/'))
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(
        tag_name.as_str(),
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    ) {
        current
    } else if !tag_name.is_empty() {
        current.saturating_add(1)
    } else {
        current
    }
}

fn is_protected_start(tag: &Tag<'_>) -> bool {
    matches!(
        tag,
        Tag::CodeBlock(_) | Tag::HtmlBlock | Tag::Table(_) | Tag::MetadataBlock(_)
    )
}

fn is_protected_end(tag: TagEnd) -> bool {
    matches!(
        tag,
        TagEnd::CodeBlock | TagEnd::HtmlBlock | TagEnd::Table | TagEnd::MetadataBlock(_)
    )
}

/// MD064 (no-multiple-consecutive-spaces) for one inline run of source.
///
/// A run that reaches the end of its line is left alone: that is a trailing run, and the
/// trailing-whitespace rule is its single owner -- including the decision to keep a hard break spelled
/// as two trailing spaces. Collapsing it here would make two rules disagree about the same bytes.
fn collect_horizontal_space_edits(source: &str, range: Range<usize>, edits: &mut Vec<TextEdit>) {
    if range.start > range.end || range.end > source.len() {
        return;
    }
    let bytes = source.as_bytes();
    let mut at = range.start;
    while at < range.end {
        if !matches!(bytes[at], b' ' | b'\t') {
            at += 1;
            continue;
        }
        let start = at;
        while at < range.end && matches!(bytes[at], b' ' | b'\t') {
            at += 1;
        }
        if at - start == 1 && bytes[start] == b' ' {
            continue;
        }
        let line_end = source[at..]
            .find('\n')
            .map_or(source.len(), |index| at + index);
        if source[at..line_end]
            .bytes()
            .all(|byte| matches!(byte, b' ' | b'\t'))
        {
            continue;
        }
        edits.push(TextEdit {
            range: start..at,
            replacement: " ".into(),
        });
    }
}

/// A run of dots in prose becomes one ellipsis, or one full stop.
///
/// Three or more dots are an ellipsis written the typewriter way — `...`, `....`, `.....` all say
/// the same thing, and the character that says it is `…`. Two dots are a mistyped full stop.
///
/// **One deliberate exception**, and it is why this is not a blind substitution: a pair of dots with
/// an alphanumeric character on *both* sides is a **range**, not punctuation. `1..2`, `a..b` and
/// `0..=9` are ordinary things to find in a technical note, and rewriting them to `1.2` / `a.b`
/// silently changes what the note says. A three-dot run has no such reading — `a...b` is a spread in
/// JavaScript, which lives in a code span and is protected — so it collapses wherever it appears.
///
/// A single dot and an existing `…` are untouched, which is also what makes the rule idempotent:
/// neither replacement contains a dot run, so a second pass over cleaned text finds nothing. The
/// plugin's own contract is that cleaning a cleaned document is a no-op, and every rule here has to
/// hold it.
fn collect_dot_run_edits(source: &str, range: Range<usize>, edits: &mut Vec<TextEdit>) {
    if range.start > range.end || range.end > source.len() {
        return;
    }
    let bytes = source.as_bytes();
    let mut at = range.start;
    while at < range.end {
        if bytes[at] != b'.' {
            at += 1;
            continue;
        }
        let start = at;
        while at < range.end && bytes[at] == b'.' {
            at += 1;
        }
        let replacement = match at - start {
            0 | 1 => continue,
            2 => {
                let before = source[..start].chars().next_back();
                let after = source[at..].chars().next();
                let is_range = before.is_some_and(char::is_alphanumeric)
                    && after.is_some_and(char::is_alphanumeric);
                if is_range {
                    continue;
                }
                "."
            }
            _ => "…",
        };
        edits.push(TextEdit {
            range: start..at,
            replacement: replacement.into(),
        });
    }
}

fn merge_ranges(mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    ranges.retain(|range| range.start <= range.end);
    ranges.sort_by_key(|range| (range.start, range.end));
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        if let Some(previous) = merged.last_mut()
            && range.start <= previous.end
        {
            previous.end = previous.end.max(range.end);
            continue;
        }
        merged.push(range);
    }
    merged
}

/// One physical source line.
///
/// `end` excludes the line terminator and `next` includes it, so a rule that edits a line's text and a
/// rule that deletes the whole line agree on where the line stops. The structure is deliberately a
/// plain value rather than a `&str` slice: the whitespace rules need offsets back into the document,
/// and re-slicing the source per line would hide which rule owns which byte.
struct SourceLine {
    /// Byte offset of the line's first byte.
    start: usize,
    /// Byte offset just past the line's last content byte, excluding the terminator.
    end: usize,
    /// Byte offset just past the line's terminator, or `end` at end of file.
    next: usize,
}

impl SourceLine {
    fn content<'a>(&self, source: &'a str) -> &'a str {
        &source[self.start..self.end]
    }

    /// Whether the line has no byte other than a space or a tab.
    fn is_blank(&self, source: &str) -> bool {
        self.content(source)
            .bytes()
            .all(|byte| matches!(byte, b' ' | b'\t'))
    }

    /// Number of leading space or tab bytes.
    fn indentation(&self, source: &str) -> usize {
        self.content(source)
            .bytes()
            .take_while(|byte| matches!(*byte, b' ' | b'\t'))
            .count()
    }
}

fn source_lines(source: &str) -> Vec<SourceLine> {
    let mut lines = Vec::new();
    let mut start = 0usize;
    for raw in source.split_inclusive('\n') {
        let next = start + raw.len();
        let terminated = raw.ends_with('\n');
        let mut end = next - usize::from(terminated);
        if terminated && source.as_bytes().get(end.wrapping_sub(1)) == Some(&b'\r') {
            end -= 1;
        }
        lines.push(SourceLine { start, end, next });
        start = next;
    }
    lines
}

/// Monotonic cursor over a sorted, merged range list.
///
/// The whitespace rules visit lines in order, so the skip set is walked once instead of being searched
/// per line: a 20 000-line document with a thousand protected ranges stays linear rather than
/// quadratic.
struct RangeCursor<'a> {
    ranges: &'a [Range<usize>],
    index: usize,
}

impl<'a> RangeCursor<'a> {
    fn new(ranges: &'a [Range<usize>]) -> Self {
        Self { ranges, index: 0 }
    }

    /// Whether `start..end` overlaps a skipped range.
    fn intersects(&mut self, start: usize, end: usize) -> bool {
        while self.index < self.ranges.len() && self.ranges[self.index].end <= start {
            self.index += 1;
        }
        self.ranges
            .get(self.index)
            .is_some_and(|range| range.start < end)
    }
}

/// Byte offset just past the terminator of the last line that still has content, and whether that
/// line was terminated at all.
///
/// The offset is zero when the document is empty, is nothing but blank lines, or had every content
/// line dropped by another rule. The flag is what separates "already ends with a newline" from "needs
/// one": `content_end` includes the terminator when there is one, so the single-trailing-newline rule
/// only has to append a newline for a final line that has none.
///
/// `dropped` must be ascending, which the empty-item rule guarantees by pushing in line order, so the
/// membership test can be a binary search instead of a hash lookup.
fn last_content_line_end(source: &str, dropped: &[usize]) -> (usize, bool) {
    source_lines(source)
        .into_iter()
        .rfind(|line| !line.is_blank(source) && dropped.binary_search(&line.start).is_err())
        .map_or((0, false), |line| (line.next, line.next > line.end))
}

/// MD009 (no-trailing-spaces): strip the whitespace a line does not need.
///
/// The rule is configured with `br_spaces = 0`, so a pasted document whose every line ends in the
/// two spaces an HTML import produces is cleaned completely. The one run that survives is the one
/// the parser reads as a line break: CommonMark's hard break is written as **two trailing spaces**,
/// and the reader's request for iteration 116 is to keep that ordinary spelling rather than rewrite
/// it to the backslash form. The parser tells us which runs those are, so a break the author wrote
/// on purpose is neither deleted nor silently joined.
///
/// Fenced code, raw HTML blocks, tables and frontmatter keep their trailing whitespace untouched: a
/// formatter must not rewrite the inside of code, and the rule's own `code_blocks` option defaults to
/// exempting them.
fn collect_trailing_whitespace_edits(
    source: &str,
    protected: &[Range<usize>],
    hard_breaks: &[Range<usize>],
    edits: &mut Vec<TextEdit>,
) {
    let mut protected = RangeCursor::new(protected);
    let mut hard_breaks = RangeCursor::new(hard_breaks);
    for line in source_lines(source) {
        if protected.intersects(line.start, line.next) {
            continue;
        }
        let content = line.content(source);
        let body = content.trim_end_matches([' ', '\t']);
        let trailing = content.len() - body.len();
        if trailing == 0 {
            continue;
        }
        let run = line.end - trailing..line.end;
        let replacement = if hard_breaks.intersects(run.start, run.end) {
            // Exactly two spaces: the CommonMark hard-break spelling the reader asked to keep. Any
            // extra spaces around it are noise and collapse into the same two.
            "  "
        } else {
            ""
        };
        edits.push(TextEdit {
            range: run,
            replacement: replacement.into(),
        });
    }
}

/// MD012 (no-multiple-blanks): keep at most one consecutive blank line.
///
/// A blank line carries no content outside a code block, so a run of them collapses to the first one.
/// Lines at or past `content_end` are the trailing run, which the single-trailing-newline rule owns
/// instead -- letting both rules write it would make their edits overlap.
///
/// `dropped` holds the lines other rules delete whole. They are skipped rather than walked: two
/// blank lines that a deleted line used to separate are adjacent once it is gone, and a rule that
/// only notices adjacency in the *source* would leave the document with two blanks in a row. That is
/// both a rule violation and a second-pass fix, which the plugin's convergence guarantee forbids.
fn collect_blank_line_run_edits(
    source: &str,
    protected: &[Range<usize>],
    dropped: &[usize],
    content_end: usize,
    edits: &mut Vec<TextEdit>,
) {
    let mut protected = RangeCursor::new(protected);
    let mut previous_blank = false;
    for line in source_lines(source) {
        if line.start >= content_end {
            break;
        }
        if dropped.binary_search(&line.start).is_ok() {
            continue;
        }
        if protected.intersects(line.start, line.next) {
            previous_blank = false;
            continue;
        }
        let blank = line.is_blank(source);
        if blank && previous_blank {
            edits.push(TextEdit {
                range: line.start..line.next,
                replacement: String::new(),
            });
            continue;
        }
        previous_blank = blank;
    }
}

/// Remove list items that are nothing but a marker, and report the lines they occupied.
///
/// `- ` with no content is valid CommonMark, but it renders as a stray empty bullet and is almost
/// always a paste artifact rather than an intentional blank item, so the whole line goes. Deleting the
/// line rather than blanking it keeps the surrounding list's tight/loose shape: a blank line between
/// two items would turn a tight list loose and change how it renders.
///
/// An item that owns nested content is left alone. `- ` followed by an indented block is that block's
/// *parent*, and removing the marker would re-parent the block -- a structural rewrite, not a
/// whitespace cleanup. The rule recognises a parent the way CommonMark does: the next line with
/// content is indented at least as far as the marker's own content column.
///
/// The exception to "delete the whole line" is a removal that would fuse two blocks; see
/// `removing_line_needs_blank`. `already_dropped` must be ascending, and lists the lines other rules
/// have already deleted so the neighbour test looks past them.
fn collect_empty_list_item_edits(
    source: &str,
    skip: &[Range<usize>],
    already_dropped: &[usize],
    edits: &mut Vec<TextEdit>,
) -> Vec<usize> {
    let lines = source_lines(source);
    let mut skip = RangeCursor::new(skip);
    let mut dropped = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if skip.intersects(line.start, line.next) {
            continue;
        }
        let content = line.content(source);
        let indentation = line.indentation(source);
        let Some(marker_len) = bare_list_marker_len(&content[indentation..]) else {
            continue;
        };
        let content_column = indentation.saturating_add(marker_len).saturating_add(1);
        let has_nested_content = lines[index + 1..]
            .iter()
            .find(|candidate| !candidate.is_blank(source))
            .is_some_and(|candidate| candidate.indentation(source) >= content_column);
        if has_nested_content {
            continue;
        }
        let replacement =
            if removing_line_needs_blank(&lines, index, indentation, already_dropped, source) {
                "\n"
            } else {
                ""
            };
        dropped.push(line.start);
        edits.push(TextEdit {
            range: line.start..line.next,
            replacement: replacement.into(),
        });
    }
    dropped
}

/// Whether deleting a whole line would fuse two blocks that need the blank line it leaves behind.
///
/// Removing `- ` outright is what keeps a tight list tight, so the line normally goes without a
/// trace. That is only safe while what follows is another item of the same list, because the newline
/// between two items is already a block boundary. When what follows is a different block, the newline
/// is a *soft* break instead: `- a` over `Some paragraph` would swallow the paragraph as a lazy
/// continuation of the item, and a paragraph over an item would glue the two into one paragraph --
/// the "single newline where a break belongs" failure, invisible in the source and in the preview
/// alike. The test is therefore whether the next surviving content line opens a list item at the
/// dropped item's own indentation, which is how CommonMark tells a sibling from a new block.
///
/// A blank line already touching the dropped one is left to do the separating, and the line is simply
/// removed: writing a second blank there would break the no-multiple-blanks rule the same cleanup
/// enforces.
fn removing_line_needs_blank(
    lines: &[SourceLine],
    index: usize,
    indentation: usize,
    already_dropped: &[usize],
    source: &str,
) -> bool {
    let touches_a_blank = index == 0
        || lines[index - 1].is_blank(source)
        || index + 1 >= lines.len()
        || lines[index + 1].is_blank(source);
    if touches_a_blank {
        return false;
    }
    let next = lines[index + 1..].iter().find(|candidate| {
        !candidate.is_blank(source) && already_dropped.binary_search(&candidate.start).is_err()
    });
    next.is_some_and(|candidate| list_item_indent(candidate.content(source)) != Some(indentation))
}

/// Indentation of a line that opens a list item, or `None` when the line opens something else.
///
/// The "marker with content" counterpart of `bare_list_marker_len`. A marker is only a marker when
/// whitespace or the end of the line follows it, which is what keeps `---` (a thematic break), `# head`
/// (a heading) and plain prose out of the answer.
fn list_item_indent(content: &str) -> Option<usize> {
    let indentation = content.len() - content.trim_start_matches([' ', '\t']).len();
    let rest = &content[indentation..];
    let after_marker = if let Some(stripped) = rest.strip_prefix(['-', '*', '+']) {
        stripped
    } else {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 || digits > 9 || !matches!(rest.as_bytes().get(digits), Some(b'.' | b')')) {
            return None;
        }
        &rest[digits + 1..]
    };
    matches!(after_marker.as_bytes().first(), None | Some(b' ' | b'\t')).then_some(indentation)
}

/// Byte width of a bare list marker, or `None` when the line is not one.
///
/// A bare marker is a bullet or an ordered marker with nothing after it but optional whitespace.
/// `-` alone is an empty list item while `---` is a thematic break, so the marker has to account for
/// the whole line; the caller separately excludes setext heading underlines, which are also a bare
/// `-` on their own line.
fn bare_list_marker_len(marker: &str) -> Option<usize> {
    let marker = marker.trim_end_matches([' ', '\t']);
    if marker.len() == 1 && matches!(marker.as_bytes()[0], b'-' | b'*' | b'+') {
        return Some(1);
    }
    let digits = marker.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0
        || digits > 9
        || marker.len() != digits + 1
        || !matches!(marker.as_bytes().get(digits), Some(b'.' | b')'))
    {
        return None;
    }
    Some(digits + 1)
}

/// Whole-line spans covered by list items.
///
/// Leading indentation is structural inside a list: it is what makes a sublist a sublist and a
/// continuation line a continuation line. The indentation rule therefore skips these lines entirely,
/// which is also what the standard rule set asks for -- MD023 requires *headings* to start at the
/// line's beginning, not every line. Re-indenting a list to a canonical style is a structural rewrite
/// (it has to move an item's whole body) and is deliberately out of scope here.
fn list_item_line_spans(source: &str, item_ranges: &[Range<usize>]) -> Vec<Range<usize>> {
    let lines = source_lines(source);
    let mut spans = Vec::with_capacity(item_ranges.len());
    for range in item_ranges {
        if range.start >= range.end || range.end > source.len() {
            continue;
        }
        let start = line_containing(&lines, range.start).map_or(range.start, |line| line.start);
        let end = line_containing(&lines, range.end.saturating_sub(1))
            .map_or(range.end, |line| line.next);
        if start < end {
            spans.push(start..end);
        }
    }
    spans
}

/// The line an offset falls on, by binary search over the ascending line starts.
fn line_containing(lines: &[SourceLine], offset: usize) -> Option<&SourceLine> {
    let index = lines.partition_point(|line| line.start <= offset);
    lines.get(index.checked_sub(1)?)
}

/// Common leading indentation shared by every line the indentation rule may touch.
///
/// Pasted HTML arrives uniformly indented, so the artifact is the *common* indentation rather than
/// each line's own. Removing one common amount from every touchable line is a uniform shift, and a
/// uniform shift can never change the relative indentation that decides nesting -- which is what lets
/// a list keep its shape. Lines inside a protected block are excluded from the measurement because
/// they are never shifted, and letting a flush-left code fence drag the common value to zero would
/// disable the dedent for the whole document.
fn common_line_indentation(source: &str, protected: &[Range<usize>]) -> usize {
    let mut protected = RangeCursor::new(protected);
    source_lines(source)
        .into_iter()
        .filter(|line| !line.is_blank(source) && !protected.intersects(line.start, line.next))
        .map(|line| line.indentation(source))
        .min()
        .unwrap_or(0)
}

/// Remove indentation that carries no meaning.
///
/// Two steps:
///   1. every touchable line loses the document's common indentation, which is the paste artifact;
///   2. a line that is not part of a list then loses whatever indentation is left, because indentation
///      there means nothing at all.
///
/// Lines covered by a list item are skipped by step 2: inside a list, indentation is what makes a
/// sublist a sublist, so it is structure rather than whitespace. That is also what the standard rule
/// set asks for -- MD023 requires *headings* to begin at the start of the line, not every line.
/// Re-indenting a list to a canonical style is a structural rewrite (it has to move each item's whole
/// body) and is deliberately out of scope here.
fn collect_leading_horizontal_space_edits(
    source: &str,
    protected: &[Range<usize>],
    list_spans: &[Range<usize>],
    edits: &mut Vec<TextEdit>,
) {
    let common = common_line_indentation(source, protected);
    let mut protected = RangeCursor::new(protected);
    let mut list_spans = RangeCursor::new(list_spans);
    for line in source_lines(source) {
        if protected.intersects(line.start, line.next) {
            continue;
        }
        let leading = line.indentation(source);
        let remove = if list_spans.intersects(line.start, line.next) {
            leading.min(common)
        } else {
            leading
        };
        if remove > 0 {
            edits.push(TextEdit {
                range: line.start..line.start + remove,
                replacement: String::new(),
            });
        }
    }
}

/// Indentation values present in each contiguous run of non-blank lines.
///
/// MD030 may only tighten a marker's padding when doing so cannot change what the item contains.
/// Reducing `-  item` to `- item` lowers the item's content column, and a following line indented
/// into the column that opens up would move from outside the item to inside it -- a re-parenting,
/// not a whitespace fix. The gap is one column wide for a two-space marker, so the question is
/// "does any other line in this block sit exactly there", and the block is the contiguous run of
/// non-blank lines the item lives in. Precomputing each block's indentation once keeps the whole
/// marker pass linear instead of re-scanning the block per item.
fn block_indentation(lines: &[SourceLine], source: &str) -> (Vec<usize>, Vec<Vec<usize>>) {
    let mut block_of_line = vec![usize::MAX; lines.len()];
    let mut blocks: Vec<Vec<usize>> = Vec::new();
    let mut index = 0usize;
    while index < lines.len() {
        if lines[index].is_blank(source) {
            index += 1;
            continue;
        }
        let id = blocks.len();
        let mut values = Vec::new();
        while index < lines.len() && !lines[index].is_blank(source) {
            block_of_line[index] = id;
            values.push(lines[index].indentation(source));
            index += 1;
        }
        values.sort_unstable();
        values.dedup();
        blocks.push(values);
    }
    (block_of_line, blocks)
}

/// Whether any line in `block` is indented inside `lower..upper`.
fn block_occupies(blocks: &[Vec<usize>], block: usize, lower: usize, upper: usize) -> bool {
    if upper <= lower {
        return false;
    }
    let Some(values) = blocks.get(block) else {
        return false;
    };
    let at = values.partition_point(|value| *value < lower);
    values.get(at).is_some_and(|value| *value < upper)
}

/// The index of the line an offset falls on, by binary search over the ascending line starts.
fn line_index_containing(lines: &[SourceLine], offset: usize) -> Option<usize> {
    lines
        .partition_point(|line| line.start <= offset)
        .checked_sub(1)
}

/// MD030 (list-marker-space): exactly one space between a list marker and its content.
///
/// Two to four spaces after the marker are consumed by CommonMark as marker padding, so `-  item`
/// and `- item` render the same item and the extra spaces are noise. A run of five or more is *not*
/// padding: CommonMark reads it as one space plus an indented code block, so rewriting it would turn
/// code into prose and is left alone. Nesting gets the same caution, which is why the caller passes
/// the block's indentation values -- tightening the padding lowers the item's content column, and a
/// line already sitting in the column that opens up would silently change which item owns it.
fn list_marker_padding_edit(
    source: &str,
    anchor: usize,
    block: usize,
    blocks: &[Vec<usize>],
) -> Option<TextEdit> {
    let anchor = anchor.min(source.len());
    let line_start = source[..anchor].rfind('\n').map_or(0, |index| index + 1);
    let line_end = source[anchor..]
        .find('\n')
        .map_or(source.len(), |index| anchor + index);
    let line = &source[line_start..line_end];
    let bytes = line.as_bytes();
    let marker_offset = bytes
        .iter()
        .take_while(|byte| matches!(**byte, b' ' | b'\t'))
        .count();
    let marker_len = match *bytes.get(marker_offset)? {
        b'-' | b'*' | b'+' => 1,
        byte if byte.is_ascii_digit() => {
            let digits = bytes[marker_offset..]
                .iter()
                .take_while(|byte| byte.is_ascii_digit())
                .count();
            match bytes.get(marker_offset + digits) {
                Some(b'.' | b')') => digits + 1,
                _ => return None,
            }
        }
        _ => return None,
    };
    let padding_start = marker_offset + marker_len;
    let padding = bytes[padding_start..]
        .iter()
        .take_while(|byte| matches!(**byte, b' ' | b'\t'))
        .count();
    // One space is already canonical, zero means the marker carries no content, and five or more is
    // an indented code block rather than padding.
    if !(2..=4).contains(&padding) {
        return None;
    }
    if bytes.len() <= padding_start + padding {
        return None;
    }
    let old_column = padding_start + padding;
    let new_column = padding_start + 1;
    if block_occupies(blocks, block, new_column, old_column) {
        return None;
    }
    Some(TextEdit {
        range: line_start + padding_start..line_start + old_column,
        replacement: " ".into(),
    })
}

fn canonical_list_marker_edit(source: &str, anchor: usize) -> Option<TextEdit> {
    let anchor = anchor.min(source.len());
    let line_start = source[..anchor].rfind('\n').map_or(0, |index| index + 1);
    let line_end = source[anchor..]
        .find('\n')
        .map_or(source.len(), |index| anchor + index);
    let line = &source[line_start..line_end];
    let marker_offset = line
        .bytes()
        .take_while(|byte| matches!(*byte, b' ' | b'\t'))
        .count();
    let marker = *line.as_bytes().get(marker_offset)?;
    if !matches!(marker, b'*' | b'+')
        || !line
            .as_bytes()
            .get(marker_offset + 1)
            .is_some_and(|byte| byte.is_ascii_whitespace())
    {
        return None;
    }
    Some(TextEdit {
        range: line_start + marker_offset..line_start + marker_offset + 1,
        replacement: "-".into(),
    })
}

fn heading_marker_edits(source: &str, range: Range<usize>) -> Vec<TextEdit> {
    if let Some(opening) = atx_heading_marker_edit(source, range.start) {
        let Some(closing) = atx_heading_closing_marker_edit(source, range.start) else {
            return vec![opening];
        };
        if closing.range.start < opening.range.end {
            return vec![TextEdit {
                range: opening.range.start..closing.range.end,
                replacement: String::new(),
            }];
        }
        return vec![opening, closing];
    }
    setext_heading_marker_edit(source, range)
        .into_iter()
        .collect()
}

fn atx_heading_marker_edit(source: &str, anchor: usize) -> Option<TextEdit> {
    let anchor = anchor.min(source.len());
    let line_start = source[..anchor].rfind('\n').map_or(0, |index| index + 1);
    let bytes = source.as_bytes();
    let mut at = line_start;
    while bytes.get(at) == Some(&b' ') && at - line_start < 3 {
        at += 1;
    }
    let hashes = bytes[at..].iter().take_while(|byte| **byte == b'#').count();
    if !(1..=6).contains(&hashes) || bytes.get(at + hashes) != Some(&b' ') {
        return None;
    }
    Some(TextEdit {
        range: at..at + hashes + 1,
        replacement: String::new(),
    })
}

fn atx_heading_closing_marker_edit(source: &str, anchor: usize) -> Option<TextEdit> {
    let anchor = anchor.min(source.len());
    let line_start = source[..anchor].rfind('\n').map_or(0, |index| index + 1);
    let line_end = source[anchor..]
        .find('\n')
        .map_or(source.len(), |index| anchor + index);
    let bytes = source.as_bytes();

    let mut opening = line_start;
    while bytes.get(opening) == Some(&b' ') && opening - line_start < 3 {
        opening += 1;
    }
    let opening_hashes = bytes[opening..]
        .iter()
        .take_while(|byte| **byte == b'#')
        .count();
    if !(1..=6).contains(&opening_hashes)
        || !bytes
            .get(opening + opening_hashes)
            .is_some_and(|byte| byte.is_ascii_whitespace())
    {
        return None;
    }

    let mut content_end = line_end;
    if content_end > line_start && bytes[content_end - 1] == b'\r' {
        content_end -= 1;
    }
    let mut trimmed_end = content_end;
    while trimmed_end > line_start && matches!(bytes[trimmed_end - 1], b' ' | b'\t') {
        trimmed_end -= 1;
    }
    let mut hash_start = trimmed_end;
    while hash_start > line_start && bytes[hash_start - 1] == b'#' {
        hash_start -= 1;
    }
    if hash_start == trimmed_end
        || hash_start == line_start
        || !matches!(bytes[hash_start - 1], b' ' | b'\t')
    {
        return None;
    }
    let mut marker_start = hash_start;
    while marker_start > line_start && matches!(bytes[marker_start - 1], b' ' | b'\t') {
        marker_start -= 1;
    }
    Some(TextEdit {
        range: marker_start..content_end,
        replacement: String::new(),
    })
}

fn setext_heading_marker_edit(source: &str, range: Range<usize>) -> Option<TextEdit> {
    if range.start >= range.end || range.end > source.len() {
        return None;
    }
    let slice = &source[range.clone()];
    let marker_start_rel = slice.rfind('\n')?.saturating_add(1);
    let marker = slice[marker_start_rel..]
        .trim_end_matches(['\r', '\n'])
        .trim();
    if marker.len() < 3
        || !marker.bytes().all(|byte| byte == b'=' || byte == b'-')
        || (marker.contains('=') && marker.contains('-'))
    {
        return None;
    }
    let leading = slice[marker_start_rel..]
        .bytes()
        .take_while(|byte| matches!(*byte, b' ' | b'\t'))
        .count();
    Some(TextEdit {
        range: range.start + marker_start_rel + leading
            ..range.start + marker_start_rel + leading + marker.len(),
        replacement: String::new(),
    })
}

fn push_wrapping_delimiter_deletions(
    source: &str,
    range: Range<usize>,
    primary: &[u8],
    alternate: &[u8],
    edits: &mut Vec<TextEdit>,
) {
    if range.start >= range.end || range.end > source.len() {
        return;
    }
    let slice = &source.as_bytes()[range.clone()];
    let delimiter = if slice.starts_with(primary) && slice.ends_with(primary) {
        primary
    } else if slice.starts_with(alternate) && slice.ends_with(alternate) {
        alternate
    } else {
        return;
    };
    if slice.len() <= delimiter.len().saturating_mul(2) {
        return;
    }
    edits.push(TextEdit {
        range: range.start..range.start + delimiter.len(),
        replacement: String::new(),
    });
    edits.push(TextEdit {
        range: range.end - delimiter.len()..range.end,
        replacement: String::new(),
    });
}

fn link_label_source(source: &str, range: Range<usize>) -> Option<String> {
    if range.start >= range.end || range.end > source.len() || range.end - range.start > 64 * 1024 {
        return None;
    }
    let slice = &source[range];
    if let Some(inner) = slice
        .strip_prefix("[[")
        .and_then(|value| value.strip_suffix("]]"))
    {
        let label = inner.rsplit_once('|').map_or(inner, |(_, alias)| alias);
        return Some(label.to_owned());
    }
    if slice.starts_with('[') {
        let close = slice.find(']')?;
        return Some(slice[1..close].to_owned());
    }
    if let Some(inner) = slice
        .strip_prefix('<')
        .and_then(|value| value.strip_suffix('>'))
    {
        return Some(inner.to_owned());
    }
    Some(slice.to_owned())
}

/// Whether a link label is already a numbered citation marker rather than prose.
///
/// A link whose text is a bare integer (`[1](url)`) or a bracketed one (`[[1]](url)`) is a *citation
/// marker*: the number is the reference, and the destination belongs in the document-wide Links
/// appendix. Markdown's own convention for that is a reference-style link, where the inline part is a
/// bare marker and the target is defined once elsewhere -- so a marker label must become the single
/// `[n]` the appendix defines, never `n [n]`.
fn is_numbered_reference_label(label: &str) -> bool {
    let digits = label
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(label);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}

fn plain_inline_preserving_code(source: &str) -> String {
    let mut out = String::new();
    for event in Parser::new_ext(source, parser_options()) {
        match event {
            Event::Text(text) => out.push_str(text.as_ref()),
            Event::Code(code) => {
                out.push('`');
                out.push_str(code.as_ref());
                out.push('`');
            }
            Event::SoftBreak | Event::HardBreak => out.push(' '),
            Event::InlineMath(math) => {
                out.push('$');
                out.push_str(math.as_ref());
                out.push('$');
            }
            Event::DisplayMath(math) => {
                out.push_str("$$");
                out.push_str(math.as_ref());
                out.push_str("$$");
            }
            _ => {}
        }
    }
    if out.is_empty() {
        source.to_owned()
    } else {
        out
    }
}

fn is_generated_annotation_line(source: &str, anchor: usize) -> bool {
    let anchor = anchor.min(source.len());
    let line_start = source[..anchor].rfind('\n').map_or(0, |index| index + 1);
    let line_end = source[anchor..]
        .find('\n')
        .map_or(source.len(), |index| anchor + index);
    let line = source[line_start..line_end].trim_start();
    let Some(rest) = line.strip_prefix('[') else {
        return false;
    };
    let digits = rest
        .bytes()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    digits > 0
        && rest
            .get(digits..)
            .is_some_and(|tail| tail.starts_with("] "))
}

fn collect_reference_definition_deletions(
    source: &str,
    edits: &mut Vec<TextEdit>,
    dropped_line_starts: &mut Vec<usize>,
) {
    let mut byte = 0usize;
    for raw in source.split_inclusive('\n') {
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        let line_start = byte;
        byte += raw.len();
        let trimmed = line.trim_start_matches([' ', '\t']);
        let indent = line.len() - trimmed.len();
        if indent > 3 || !trimmed.starts_with('[') || trimmed.starts_with("[^") {
            continue;
        }
        let Some(close) = trimmed.find("]: ").or_else(|| trimmed.find("]:")) else {
            continue;
        };
        if close > 1 {
            edits.push(TextEdit {
                range: line_start..byte,
                replacement: String::new(),
            });
            dropped_line_starts.push(line_start);
        }
    }
}

fn collect_highlight_markers(source: &str, range: Range<usize>, markers: &mut Vec<usize>) {
    if range.start >= range.end || range.end > source.len() {
        return;
    }
    let slice = &source[range.clone()];
    let mut search_from = 0usize;
    while let Some(found) = slice[search_from..].find("==") {
        let at = search_from + found;
        markers.push(range.start + at);
        search_from = at + 2;
    }
}

fn push_paired_highlight_deletions(source: &str, markers: &[usize], edits: &mut Vec<TextEdit>) {
    let mut open = None;
    for &marker in markers {
        let Some(open_marker) = open.take() else {
            open = Some(marker);
            continue;
        };
        if marker <= open_marker + 2
            || marker + 2 > source.len()
            || source.as_bytes()[open_marker + 2..marker]
                .iter()
                .any(|byte| matches!(byte, b'\r' | b'\n'))
            || source[open_marker + 2..marker].trim().is_empty()
        {
            open = Some(marker);
            continue;
        }
        edits.push(TextEdit {
            range: open_marker..open_marker + 2,
            replacement: String::new(),
        });
        edits.push(TextEdit {
            range: marker..marker + 2,
            replacement: String::new(),
        });
    }
}

fn canonicalize_edits(source: &str, mut edits: Vec<TextEdit>) -> Vec<TextEdit> {
    edits.retain(|edit| edit.range.start <= edit.range.end);
    edits.sort_by(|left, right| {
        left.range
            .start
            .cmp(&right.range.start)
            .then_with(|| right.range.end.cmp(&left.range.end))
    });
    let mut result: Vec<TextEdit> = Vec::with_capacity(edits.len());
    for edit in edits {
        if result
            .last()
            .is_some_and(|previous| edit.range.start < previous.range.end)
        {
            continue;
        }
        if result.last().is_some_and(|previous| {
            previous.range == edit.range && previous.replacement == edit.replacement
        }) {
            continue;
        }
        // A rule that rewrites a run into the bytes it already has is not an edit. Keeping it would
        // make the preview highlight unchanged text and make Apply answer "no source change" — the
        // exact report when a document already ended its lines with the hard-break spelling.
        if source
            .get(edit.range.clone())
            .is_some_and(|current| current == edit.replacement.as_str())
        {
            continue;
        }
        result.push(edit);
    }
    result
}

/// Unify every CommonMark thematic break to the canonical three-dash spelling.
///
/// `pulldown-cmark` already reports a line of four or more markers, spaces between them, or the
/// `*`/`_` spellings as [`Event::Rule`]. The app's renderer now draws all of them as a rule, and the
/// cleanup makes the source say the same thing in one spelling. The edit covers only the marker run,
/// so leading indentation, a blockquote prefix and trailing whitespace stay where the author put
/// them; a break already spelled `---` produces no edit at all.
fn thematic_break_canonical_edit(source: &str, range: Range<usize>) -> Option<TextEdit> {
    if range.start > range.end || range.end > source.len() {
        return None;
    }
    let line_start = source[..range.start]
        .rfind('\n')
        .map_or(0, |index| index + 1);
    let line_end = source[range.start..]
        .find('\n')
        .map_or(source.len(), |index| range.start + index);
    let line = &source[line_start..line_end];
    let marker_start = line
        .char_indices()
        .find(|(_, ch)| matches!(ch, '-' | '*' | '_'))?
        .0;
    let marker_end = line
        .char_indices()
        .rev()
        .find(|(_, ch)| matches!(ch, '-' | '*' | '_'))?
        .0
        + 1;
    if &line[marker_start..marker_end] == "---" {
        return None;
    }
    Some(TextEdit {
        range: line_start + marker_start..line_start + marker_end,
        replacement: "---".into(),
    })
}

const CLEANUP_BATCH_MAX_REPLACEMENT_BYTES: usize = 256 * 1024;
const CLEANUP_BATCH_MAX_GAP_BYTES: usize = 128;

/// Collapse nearby micro-edits into transport-sized source batches. The guest is already invoked
/// once for the whole document; this step also keeps the WIT result compact, avoiding tens of
/// thousands of tiny strings/ranges when every prose line needs the same cleanup. Unchanged bytes
/// between nearby edits are copied verbatim into the batch replacement, so applying the batch is
/// byte-for-byte equivalent to applying the original non-overlapping edit sequence.
fn coalesce_edit_batches(source: &str, edits: Vec<TextEdit>) -> Vec<TextEdit> {
    let mut output = Vec::with_capacity(edits.len().min(256));
    let mut iter = edits.into_iter();
    let Some(first) = iter.next() else {
        return output;
    };

    let mut group_start = first.range.start;
    let mut group_end = first.range.end;
    let mut replacement = first.replacement;

    for edit in iter {
        let gap = edit.range.start.saturating_sub(group_end);
        let projected_len = replacement
            .len()
            .saturating_add(gap)
            .saturating_add(edit.replacement.len());
        let can_merge = edit.range.start >= group_end
            && edit.range.end <= source.len()
            && gap <= CLEANUP_BATCH_MAX_GAP_BYTES
            && projected_len <= CLEANUP_BATCH_MAX_REPLACEMENT_BYTES;

        if can_merge {
            replacement.push_str(&source[group_end..edit.range.start]);
            replacement.push_str(&edit.replacement);
            group_end = edit.range.end;
            continue;
        }

        output.push(TextEdit {
            range: group_start..group_end,
            replacement,
        });
        group_start = edit.range.start;
        group_end = edit.range.end;
        replacement = edit.replacement;
    }

    output.push(TextEdit {
        range: group_start..group_end,
        replacement,
    });
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(source: &str, edits: &[TextEdit]) -> String {
        let mut out = source.to_owned();
        for edit in edits.iter().rev() {
            out.replace_range(edit.range.clone(), &edit.replacement);
        }
        out
    }

    /// Apply a cleanup and then clean the result again. Every rule here is a normalization, so the
    /// second pass must be a no-op: a rule that only converges after two runs would leave the file
    /// visibly different depending on how many times the plugin ran.
    fn apply_twice(source: &str) -> (String, String) {
        let once = apply(source, &transform(source, CleanupMode::Normalize).edits);
        let twice = apply(&once, &transform(&once, CleanupMode::Normalize).edits);
        (once, twice)
    }

    /// A cleanup run with the link-to-annotation branch **on**.
    ///
    /// The branch is off in production (iteration 101, item 4), so its tests cannot reach it through
    /// [`transform`]; they ask for that one branch by name instead. Everything else about the run is
    /// the production path, which is what keeps these tests a description of the branch rather than
    /// of a second implementation of the cleanup.
    fn annotated(source: &str, mode: CleanupMode) -> String {
        apply(source, &cleanup_with(source, mode, true).edits)
    }

    #[test]
    fn runs_of_blank_lines_collapse_to_one() {
        let source = "para\n\n\n\nsecond\n";
        let (cleaned, again) = apply_twice(source);
        assert_eq!(cleaned, "para\n\nsecond\n");
        assert_eq!(again, cleaned);
    }

    #[test]
    fn trailing_whitespace_goes_but_an_explicit_hard_break_survives() {
        // MD009. A line that ends in three spaces is noise; a line that ends in exactly two is
        // CommonMark's explicit hard break, and deleting those two would silently join two lines the
        // author separated on purpose. The break is kept as the two spaces the author typed
        // (iteration 116, item 3), not rewritten to the backslash form.
        let source = "trail   \n\nkept  \njoined\n";
        let (cleaned, again) = apply_twice(source);
        assert_eq!(cleaned, "trail\n\nkept  \njoined\n");
        // The regression this pins: collapsing the run to a single space instead of preserving the
        // break, which renders as a soft break and joins the two lines.
        assert!(!cleaned.contains("kept \n"));
        assert_eq!(again, cleaned);
    }

    #[test]
    fn a_line_holding_only_a_marker_is_dropped_unless_it_owns_nested_content() {
        // MD030 plus the empty-item decision. `- ` renders as a stray empty bullet and is almost
        // always a paste artifact, so the whole line goes. An item whose next content line is
        // indented to its own content column is a *parent*: removing the marker would re-parent the
        // body, which is a structural rewrite rather than a whitespace cleanup, so it is kept.
        let source = "- a\n- \n- b\n\n- parent\n- \n  child body\n";
        let (cleaned, again) = apply_twice(source);
        assert_eq!(cleaned, "- a\n- b\n\n- parent\n-\n  child body\n");
        assert_eq!(again, cleaned);
    }

    #[test]
    fn repeated_spaces_inside_prose_collapse_to_one() {
        // MD064. Only the spaces *inside* a line: leading indentation belongs to the indentation
        // rule, which knows which lines are lists and which are paste artifacts.
        let source = "alpha   beta  gamma\n";
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert_eq!(cleaned, "alpha beta gamma\n");
    }

    #[test]
    fn list_marker_padding_is_tightened_to_one_space() {
        // MD030. Two to four spaces after a marker are marker padding -- CommonMark renders the same
        // item -- so they are noise. Both marker styles are covered.
        let source = "-  wide bullet\n1.  wide ordered\n*   asterisk bullet\n";
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert_eq!(
            cleaned,
            "- wide bullet\n1. wide ordered\n- asterisk bullet\n"
        );
    }

    #[test]
    fn a_run_of_five_spaces_after_a_marker_is_an_indented_code_block() {
        // Five or more spaces stop being padding: CommonMark reads one space plus an indented code
        // block, so tightening the run would turn code into prose. The rule must leave it alone.
        let source = "-     not padding\n";
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert_eq!(cleaned, "-     not padding\n");
    }

    #[test]
    fn tightening_marker_padding_never_reparents_a_neighbouring_line() {
        // Lowering `-  parent` to `- parent` moves the item's content column from 3 to 2, and a line
        // already sitting at column 2 would move from outside the item to inside it. The padding is
        // left alone when any line in the same block occupies the column that opens up...
        let source = "-  parent\n  - sibling\n";
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert_eq!(cleaned, source);
        // ...but a line that was already deeper than the new column keeps its meaning, so there the
        // tightening is safe and does happen.
        let source = "-  parent\n   - child\n";
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert_eq!(cleaned, "- parent\n   - child\n");
    }

    #[test]
    fn a_document_ends_with_exactly_one_newline() {
        // MD047, in both directions: a file that already ends with one must not grow another, and a
        // file that ends without one must gain exactly one.
        let (cleaned, again) = apply_twice("text\n\n\n");
        assert_eq!(cleaned, "text\n");
        assert_eq!(again, cleaned);
        let cleaned = apply(
            "no-newline-at-end",
            &transform("no-newline-at-end", CleanupMode::Normalize).edits,
        );
        assert_eq!(cleaned, "no-newline-at-end\n");
    }

    #[test]
    fn an_already_clean_document_is_left_byte_identical() {
        // The whole rule set on input that already satisfies every rule. Any edit at all here is a
        // false positive. The fixture deliberately has no link: a public destination is never "clean"
        // under this rule set, because partial cleanup's documented job is to move it into a numbered
        // Links appendix, so a link here would be testing that rule rather than absence of noise.
        let source = "# Title\n\nA paragraph with `code  inside` and no destination.\n\n- one\n- two\n\n```txt\n  raw   code\n```\n";
        let output = transform(source, CleanupMode::Normalize);
        assert_eq!(apply(source, &output.edits), source);
    }

    /// The Links appendix as the plugin writes it: a `---` rule, then the heading, then a hard break
    /// after the `Links:` label and after every entry another entry follows, so the block stays one
    /// paragraph without gluing and cannot be read as the tail of the note's own prose.
    fn appendix(entries: &[&str]) -> String {
        let mut out = String::from(APPENDIX_RULE);
        out.push_str("Links:");
        for (index, destination) in entries.iter().enumerate() {
            out.push_str(APPENDIX_LINE_BREAK);
            out.push_str(&format!("[{}] {destination}", index + 1));
        }
        out.push('\n');
        out
    }

    /// The Links appendix must not render as one glued line.
    ///
    /// A lone newline is a *soft* break, so `Links:` followed by one entry per line renders as a
    /// single run of text in every renderer, the in-app preview included. Every appendix line that
    /// another line follows therefore ends in a hard break. The assertion spells the bytes out rather
    /// than going through `appendix`, so a change to the break form cannot make the test agree with
    /// itself.
    ///
    /// The `---` rule above the heading is part of the same sentence (iteration 101, item 4a): the
    /// block is generated text, so the note's own last paragraph has to end before it does.
    #[test]
    fn the_links_appendix_breaks_every_line_so_the_entries_do_not_glue() {
        let source = "see [one](https://a.example) and [two](https://b.example)\n";
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let cleaned = annotated(source, mode);
            assert_eq!(
                cleaned,
                "see one [1] and two [2]\n\n---\n\nLinks:  \n[1] https://a.example  \n[2] https://b.example\n",
                "{mode:?}"
            );
            // One entry per line, and no blank line splitting the block into separate paragraphs.
            assert!(!cleaned.contains("example\n\n["), "{mode:?} {cleaned:?}");
            assert_eq!(cleaned.matches("  \n").count(), 2, "{mode:?}");
        }
        // A single-entry appendix breaks after the label for the same reason.
        let source = "see [one](https://a.example)\n";
        let cleaned = annotated(source, CleanupMode::Normalize);
        assert_eq!(
            cleaned,
            format!("see one [1]\n\n{}", appendix(&["https://a.example"]))
        );
        assert_eq!(
            cleaned,
            "see one [1]\n\n---\n\nLinks:  \n[1] https://a.example\n"
        );
    }

    /// The reader's request (iteration 101, item 4b), from the two sides of the switch.
    ///
    /// Public links used to be pulled out of the sentence and listed at the bottom of the page. The
    /// reader asked for that to stop while the code stays, so this is the test that says what "off"
    /// means: the same source, run through the production path and through the branch the switch
    /// keeps, and the only difference between the two runs is the switch. If a later iteration turns
    /// the branch back on, the `off` assertions below are what it has to delete on purpose.
    #[test]
    fn the_disabled_annotation_branch_still_rewrites_and_lists_links() {
        let source = "see [one](https://a.example) and [two](https://b.example)\n";
        let off = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert_eq!(off, source, "the link stays where the author wrote it");
        assert!(!off.contains("Links:"), "{off:?}");
        let on = annotated(source, CleanupMode::Normalize);
        assert_eq!(
            on,
            "see one [1] and two [2]\n\n---\n\nLinks:  \n[1] https://a.example  \n[2] https://b.example\n"
        );
    }

    /// A definition is deleted only on the pass that can rewrite the link pointing at it.
    ///
    /// `[label][ref]` resolves through the `[ref]:` line, and the cleanup's only reason to delete
    /// that line is that the link has become `label [1]` and no longer needs it. With the branch off
    /// the link keeps its reference form, so the definition has to stay: deleting it would leave a
    /// dangling reference that renders as literal text -- a document broken by a disabled feature.
    #[test]
    fn a_reference_style_link_keeps_its_definition_while_the_branch_is_off() {
        let source = "see [label][ref]\n\n[ref]: https://example.com/path\n";
        let off = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert_eq!(off, source, "{off:?}");
        let on = annotated(source, CleanupMode::Normalize);
        assert!(on.contains("see label [1]\n"), "{on:?}");
        assert!(!on.contains("[ref]:"), "{on:?}");
    }

    /// Removing a whole line must not fuse the two lines it used to separate.
    ///
    /// Deleting `- ` outright is what keeps a tight list tight, but the newline it leaves behind is
    /// only a block boundary between two items of one list. Anywhere else it is a soft break, so the
    /// removal has to leave a blank line where the deleted line stood -- otherwise the paragraph
    /// above swallows the list, or a paragraph becomes a lazy continuation of the item before it.
    #[test]
    fn removing_an_empty_item_never_glues_the_lines_it_separated() {
        for (source, expected) in [
            // Two blocks: the blank line has to come back.
            ("alpha\n* \nbeta\n", "alpha\n\nbeta\n"),
            ("alpha\n+ \nbeta\n", "alpha\n\nbeta\n"),
            ("alpha\n1. \nbeta\n", "alpha\n\nbeta\n"),
            // A paragraph must not be absorbed into the item above it as a lazy continuation.
            ("- a\n- \nSome paragraph\n", "- a\n\nSome paragraph\n"),
            ("- a\n- \nSome paragraph", "- a\n\nSome paragraph\n"),
            // Sibling items are already separated by the line break: a blank here would make a tight
            // list loose and change how it renders.
            ("- a\n- \n- b\n", "- a\n- b\n"),
            ("1. a\n1. \n1. b\n", "1. a\n1. b\n"),
            ("- a\n  continued\n- \n- c\n", "- a\n  continued\n- c\n"),
            // A blank line already touching the removed one does the separating; adding a second
            // would break the no-multiple-blanks rule this same cleanup enforces.
            ("alpha\n\n* \n\nbeta\n", "alpha\n\nbeta\n"),
            ("- a\n- \n\nSome paragraph\n", "- a\n\nSome paragraph\n"),
        ] {
            let (cleaned, again) = apply_twice(source);
            assert_eq!(cleaned, expected, "{source:?}");
            assert_eq!(again, cleaned, "not settled after one pass: {source:?}");
        }
    }

    /// A line another rule deletes must not leave two blank lines where it stood.
    ///
    /// The blank lines on either side of a deleted line are adjacent once it is gone, and a rule that
    /// only compares neighbours in the *source* would miss them: the document would keep two blanks in
    /// a row and need a second pass to settle, which the plugin's convergence guarantee forbids.
    #[test]
    fn deleting_a_line_never_leaves_two_blank_lines() {
        for source in [
            "a\n\n- \n\nb\n",
            "a\n\n* \n\nb\n",
            "a\n\n![p](data:image/png;base64,AAAA)\n\nb\n",
        ] {
            let (cleaned, again) = apply_twice(source);
            assert_eq!(cleaned, "a\n\nb\n", "{source:?}");
            assert_eq!(again, cleaned, "{source:?}");
        }
        // The reference definition is the fourth line-deleting rule, and it belongs to the annotation
        // branch (a `[ref]:` line exists for a reference-style link, and the branch is what replaces
        // that link), so this fixture is driven through the branch the switch keeps (iteration 101,
        // item 4). The property under test is the same one.
        let source = "a\n\n[c]: https://f.example\n\nb\n";
        let cleaned = annotated(source, CleanupMode::Normalize);
        assert_eq!(cleaned, "a\n\nb\n", "{source:?}");
        assert_eq!(
            annotated(&cleaned, CleanupMode::Normalize),
            cleaned,
            "{source:?}"
        );
    }

    #[test]
    fn partial_cleanup_normalizes_whitespace_bullets_links_and_base64_but_keeps_markdown_style() {
        let source = "---\ntitle:  keep  metadata\n---\n\n   * **alpha**   [site](https://example.com)  \n+ `x   y`\n\n![pixel](data:image/png;base64,AAAA)\n";
        let cleaned = annotated(source, CleanupMode::Normalize);
        assert!(cleaned.contains("title:  keep  metadata"));
        // The two trailing spaces are noise at the end of a list item's paragraph, not a hard break,
        // so MD009 removes them.
        assert!(cleaned.contains("- **alpha** site [1]\n"));
        assert!(cleaned.contains("- `x   y`"));
        assert!(!cleaned.contains("AAAA"));
        assert!(
            cleaned.contains(&appendix(&["https://example.com"])),
            "{cleaned:?}"
        );
    }

    #[test]
    fn full_cleanup_removes_headings_emphasis_and_strike_but_keeps_code_quotes() {
        let source = "# ==**Title**== #\n\nA *small* __strong__ ~~old~~ [site](https://example.com) and `**code**`.\n";
        let output = transform(source, CleanupMode::Simplify);
        let cleaned = apply(source, &output.edits);
        assert!(cleaned.starts_with("Title\n"));
        // Markers go, `**code**` stays, and the link stays inline: the annotation branch is off
        // (iteration 101, item 4), so nothing is moved to the bottom of the page.
        assert!(
            cleaned.contains("A small strong old [site](https://example.com) and `**code**`."),
            "{cleaned:?}"
        );
        assert!(!cleaned.contains("Links:"), "{cleaned:?}");
        assert!(!output.warnings.is_empty());
    }

    /// Iteration 87, item 7: a run of dots in prose is one ellipsis or one full stop.
    ///
    /// Both modes, because this is typography rather than simplification: a reader who asked for
    /// normalisation asked for it. Code, inline code and raw HTML are untouched — the rule runs on
    /// prose `Text` events only — and the range exception is asserted explicitly, because `1..2`
    /// rewritten to `1.2` is a corrupted note and not a cleaned one.
    #[test]
    fn dot_runs_become_one_ellipsis_or_one_full_stop() {
        let source = concat!(
            "Wait... what.... no..... yes\n",
            "Hm.. ok\n",
            "Already… fine.\n",
            "Range 1..2 and a..b stay.\n",
            "Code `a..b` and ``x...y`` stay.\n",
        );
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let cleaned = apply(source, &transform(source, mode).edits);
            assert!(cleaned.contains("Wait… what… no… yes"), "{cleaned:?}");
            assert!(cleaned.contains("Hm. ok"), "{cleaned:?}");
            assert!(cleaned.contains("Already… fine."), "{cleaned:?}");
            assert!(
                cleaned.contains("Range 1..2 and a..b stay."),
                "a dot pair between two alphanumerics is a range: {cleaned:?}"
            );
            assert!(
                cleaned.contains("Code `a..b` and ``x...y`` stay."),
                "code spans are not prose: {cleaned:?}"
            );
            // Idempotent: neither replacement contains a dot run.
            let again = apply(&cleaned, &transform(&cleaned, mode).edits);
            assert_eq!(again, cleaned, "{mode:?} is not a fixed point");
        }
    }

    #[test]
    fn both_modes_preserve_fenced_code_and_physical_line_breaks() {
        let source = "  text   here\n\n```txt\n  * keep   code\n```\nnext\n";
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let cleaned = apply(source, &transform(source, mode).edits);
            assert!(cleaned.starts_with("text here\n\n"));
            assert!(cleaned.contains("```txt\n  * keep   code\n```"));
            assert!(cleaned.ends_with("next\n"));
        }
    }

    #[test]
    fn raw_html_base64_image_is_removed_but_other_raw_html_is_preserved() {
        let source = "before <img src=\"data:image/png;base64,AAAA\" alt=\"x\"> <span>raw   text</span> after\n";
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert!(!cleaned.contains("AAAA"));
        assert!(cleaned.contains("<span>raw   text</span>"));
    }

    /// Reference-style and wikilinks become numbered annotations — on the branch that is switched
    /// off (see [`LINK_ANNOTATIONS_ENABLED`] and `cleanup_with`), not on the production path.
    #[test]
    fn reference_and_wikilinks_become_numbered_annotations() {
        let source = "[label][ref] and [[target|alias]]\n\n[ref]: https://example.com/path\n";
        let cleaned = annotated(source, CleanupMode::Normalize);
        assert!(cleaned.contains("label [1]"));
        assert!(cleaned.contains("alias [2]"));
        assert!(!cleaned.contains("[ref]:"));
        assert!(cleaned.contains("[1] https://example.com/path"));
    }

    /// A label that is already a numbered marker is the annotation, not prose in front of it.
    ///
    /// The field report's input was a citation list, `[[1](url1), [2](url2), …]`, and the cleanup wrote
    /// `[1 [1], 2 [2], …]` -- each number said twice. A bare-number (or bracketed-number) label must
    /// collapse to the single `[n]` the Links appendix defines, so the inline text and the appendix are
    /// one sequence.
    #[test]
    fn a_numeric_marker_label_is_not_duplicated_in_the_annotation() {
        let source = "[[1](https://a.example), [2](https://b.example)]\n";
        let cleaned = annotated(source, CleanupMode::Normalize);
        assert!(cleaned.starts_with("[1, 2]\n"), "{cleaned:?}");
        assert!(!cleaned.contains("1 [1]"), "{cleaned:?}");
        assert!(
            cleaned.contains(&appendix(&["https://a.example", "https://b.example"])),
            "{cleaned:?}"
        );
        // The rewritten document is a fixed point: the markers are no longer links, so a second pass
        // must not re-annotate them. The second pass runs the same branch, so this pins
        // `is_generated_annotation_line` rather than the production switch.
        let again = annotated(&cleaned, CleanupMode::Normalize);
        assert_eq!(again, cleaned);
    }

    #[test]
    fn localhost_and_private_links_stay_inline_as_code_instead_of_annotations() {
        let source = concat!(
            "[dev](http://localhost:3000/a)\n",
            "[router](http://192.168.1.1)\n",
            "[service](https://10.2.3.4:8443/x)\n",
            "[ula](http://[fd12::5]/status)\n",
        );
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert!(cleaned.contains("dev (`http://localhost:3000/a`)"));
        assert!(cleaned.contains("router (`http://192.168.1.1`)"));
        assert!(cleaned.contains("service (`https://10.2.3.4:8443/x`)"));
        assert!(cleaned.contains("ula (`http://[fd12::5]/status`)"));
        assert!(!cleaned.contains("Links:"));
    }

    #[test]
    fn special_non_routable_ranges_are_not_moved_to_links_appendix() {
        for destination in [
            "http://127.0.0.1/x",
            "http://100.64.1.2/x",
            "http://169.254.1.2/x",
            "http://172.31.255.1/x",
            "http://198.18.0.1/x",
            "http://203.0.113.1/x",
            "http://[::1]/x",
            "http://[fe80::1]/x",
            "http://host.local/x",
        ] {
            // The fixture is newline-terminated so this test stays about link classification; the
            // single-trailing-newline rule has its own coverage below.
            let source = format!("[endpoint]({destination})\n");
            let cleaned = apply(&source, &transform(&source, CleanupMode::Normalize).edits);
            assert_eq!(cleaned, format!("endpoint (`{destination}`)\n"));
        }
    }

    #[test]
    fn public_links_keep_existing_numbered_annotation_behavior() {
        let source = "[docs](https://example.com/guide)";
        let cleaned = annotated(source, CleanupMode::Normalize);
        assert!(cleaned.contains("docs [1]"));
        assert!(
            cleaned.contains(&appendix(&["https://example.com/guide"])),
            "{cleaned:?}"
        );
    }

    #[test]
    fn globally_reachable_iana_anycast_exception_stays_a_public_link() {
        let source = "[pcp](https://192.0.0.9/status)";
        let cleaned = annotated(source, CleanupMode::Normalize);
        assert!(cleaned.contains("pcp [1]"));
        assert!(
            cleaned.contains(&appendix(&["https://192.0.0.9/status"])),
            "{cleaned:?}"
        );
    }

    /// The reader asked the cleanup to unify thematic breaks. `pulldown-cmark` already reports every
    /// CommonMark spelling as a rule, so the cleanup rewrites the marker run to `---` while leaving
    /// the paragraph structure, indentation and surrounding blank lines alone. The writer's own
    /// three-dash break stays byte-identical, and a second pass finds nothing.
    #[test]
    fn thematic_breaks_are_unified_to_three_dashes() {
        let source = "alpha\n\n***\n\n___\n\n---\n\n----\n\n- - -\n\nomega\n";
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let cleaned = apply(source, &transform(source, mode).edits);
            assert_eq!(cleaned.matches("\n---\n").count(), 5, "{cleaned:?}");
            assert!(!cleaned.contains("***"), "{cleaned:?}");
            assert!(!cleaned.contains("___"), "{cleaned:?}");
            assert!(!cleaned.contains("----"), "{cleaned:?}");
            assert!(!cleaned.contains("- - -"), "{cleaned:?}");
            assert_eq!(cleaned, apply(&cleaned, &transform(&cleaned, mode).edits));
        }
    }

    /// A document whose only candidate was already the canonical spelling must produce **no edits**.
    /// The reported defect was the preview showing two unchanged trailing-space runs as changes and
    /// Apply then answering "no source change"; a no-op edit is never a change.
    #[test]
    fn an_already_clean_hard_break_produces_no_edits() {
        let source = "first line  \nsecond line  \nthird line\n";
        let output = transform(source, CleanupMode::Normalize);
        assert!(output.edits.is_empty(), "{:?}", output.edits);
        assert_eq!(
            output.summary,
            "Markdown already matches partial cleanup rules"
        );
        assert!(output.warnings.is_empty());
    }

    #[test]
    fn generated_link_appendix_does_not_reannotate_on_second_pass() {
        let source = "[site](https://example.com)\n";
        let first = annotated(source, CleanupMode::Normalize);
        let second = annotated(&first, CleanupMode::Normalize);
        assert_eq!(second.matches("Links:").count(), 1);
        assert_eq!(second.matches("https://example.com").count(), 1);
    }

    /// MD009 (`no-trailing-spaces`) is configured with `br_spaces = 0`, so no trailing space survives.
    /// A run the parser reads as a real line break is rewritten to the backslash form rather than
    /// deleted, so the break is kept without the whitespace; a code fence keeps everything.
    #[test]
    fn consecutive_blank_lines_collapse_to_one_outside_code() {
        let source = "alpha\n\n\n\nbeta\n   \n   \n\ngamma\n\n```txt\nalpha\n\n\nbeta\n```\n";
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let cleaned = apply(source, &transform(source, mode).edits);
            assert!(
                cleaned.starts_with("alpha\n\nbeta\n\ngamma\n"),
                "{cleaned:?}"
            );
            assert!(
                cleaned.contains("```txt\nalpha\n\n\nbeta\n```"),
                "code keeps its blank lines: {cleaned:?}"
            );
        }
    }

    /// MD047 (`single-trailing-newline`). The document ends with exactly one newline, whether it had
    /// none, one, or a whole run of them.
    #[test]
    fn the_links_appendix_owns_the_trailing_newline() {
        let expected = format!("site [1]\n\n{}", appendix(&["https://example.com"]));
        for source in [
            "[site](https://example.com)",
            "[site](https://example.com)\n",
        ] {
            for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
                let cleaned = annotated(source, mode);
                assert_eq!(cleaned, expected, "{mode:?} {source:?}");
            }
        }
        // A document with a trailing blank-line run must not carry that run into the appendix.
        let source = "[site](https://example.com)\n\n\n";
        let cleaned = annotated(source, CleanupMode::Normalize);
        assert_eq!(cleaned, expected);
    }

    /// MD064 (`no-multiple-consecutive-spaces`). Runs of spaces inside content collapse to one, and a
    /// single space is left byte-identical.
    #[test]
    fn empty_list_items_are_removed_without_loosening_the_list() {
        for (source, expected) in [
            ("- a\n- \n- b\n", "- a\n- b\n"),
            ("- a\n*\n- b\n", "- a\n- b\n"),
            ("- a\n1.\n- b\n", "- a\n- b\n"),
            ("- a\n-\n", "- a\n"),
            ("- \n", ""),
            ("- a\n- \n\n- b\n", "- a\n\n- b\n"),
        ] {
            for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
                let cleaned = apply(source, &transform(source, mode).edits);
                assert_eq!(cleaned, expected, "{mode:?} {source:?}");
            }
        }
    }

    /// An empty marker that owns an indented block is that block's parent, not an artifact. Removing
    /// it would re-parent the block, so the rule leaves it alone.
    #[test]
    fn a_setext_heading_underline_is_not_an_empty_list_item() {
        let source = "Title\n-\n\nbody\n";
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let cleaned = apply(source, &transform(source, mode).edits);
            assert!(cleaned.contains("Title\n-\n"), "{mode:?} {cleaned:?}");
        }
        // Thematic breaks are three or more markers and are never empty items either. Since
        // iteration 118 the cleanup also unifies their spelling to `---`.
        let source = "alpha\n\n***\n\nomega\n";
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let cleaned = apply(source, &transform(source, mode).edits);
            assert!(cleaned.contains("\n---\n"), "{mode:?} {cleaned:?}");
            assert!(!cleaned.contains("***"), "{mode:?} {cleaned:?}");
        }
    }

    /// Indentation is removed uniformly, so a document pasted with a common indent is dedented while a
    /// list keeps the relative indentation that makes its sublist a sublist.
    #[test]
    fn indentation_is_dedented_uniformly_and_list_nesting_survives() {
        let source = "  prose line\n\n  - parent\n    - child\n    continued\n";
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let cleaned = apply(source, &transform(source, mode).edits);
            assert_eq!(
                cleaned, "prose line\n\n- parent\n  - child\n  continued\n",
                "{mode:?}"
            );
        }
    }

    /// A list nested under an indented parent keeps its depth, which is the regression the
    /// indentation rule used to introduce by stripping every line's leading whitespace.
    #[test]
    fn stripping_indentation_never_flattens_a_nested_list() {
        let source = "- a\n  - nested\n  continued\n";
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let cleaned = apply(source, &transform(source, mode).edits);
            assert_eq!(cleaned, source, "{mode:?}");
        }
    }

    /// Every rule above is idempotent: running the cleanup over its own output produces no further
    /// edits, which is what lets the host treat a second pass as a no-op.
    #[test]
    fn the_whitespace_rules_settle_after_one_pass() {
        let source = concat!(
            "  # Heading  \n",
            "\n\n\n",
            "  prose   with   gaps  \n",
            "  - one\n",
            "  - \n",
            "    - nested\n",
            "\n\n",
            "  ```txt\n",
            "  kept   as-is  \n",
            "\n\n",
            "  ```\n",
        );
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let first = apply(source, &transform(source, mode).edits);
            let second = apply(&first, &transform(&first, mode).edits);
            assert_eq!(first, second, "{mode:?} is not idempotent");
        }
    }

    #[test]
    fn large_cleanup_batches_many_tiny_edits_for_component_transport() {
        let source = (0..20_000)
            .map(|index| format!("  * item {index}   value\n"))
            .collect::<String>();
        let output = transform(&source, CleanupMode::Normalize);
        assert!(output.edits.len() < 100, "{} edits", output.edits.len());
        let cleaned = apply(&source, &output.edits);
        assert!(cleaned.starts_with("- item 0 value\n"));
        assert!(cleaned.contains("- item 19999 value\n"));
    }
}
