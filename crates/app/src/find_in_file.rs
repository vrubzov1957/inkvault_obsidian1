use crate::models::FindOptions;
use async_channel::{Receiver, Sender};
use inkvault_core::{DocumentId, Revision, SourceOffset, document::SourceTextEdit};
use regex::{Regex, RegexBuilder};
use std::{ops::Range, sync::Arc, thread};

const MAX_FIND_MATCHES: usize = 20_000;

#[derive(Clone, Debug)]
pub struct FindRequest {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub query: String,
    pub options: FindOptions,
    pub source: Arc<str>,
}

#[derive(Clone, Debug)]
pub struct FindResult {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub query: String,
    pub options: FindOptions,
    pub ranges: Arc<[Range<SourceOffset>]>,
    pub error: Option<String>,
}

pub struct FindWorker {
    pub requests: Sender<FindRequest>,
    pub results: Receiver<FindResult>,
}

impl FindWorker {
    #[must_use]
    pub fn spawn(capacity: usize) -> Self {
        let (requests_tx, requests_rx) = async_channel::bounded(capacity.max(2));
        let (results_tx, results_rx) = async_channel::bounded(capacity.max(2));
        thread::Builder::new()
            .name("inkvault-find-in-file".into())
            .spawn(move || worker_loop(requests_rx, results_tx))
            .expect("failed to start find-in-file worker");
        Self {
            requests: requests_tx,
            results: results_rx,
        }
    }
}

fn worker_loop(rx: Receiver<FindRequest>, tx: Sender<FindResult>) {
    while let Ok(mut request) = rx.recv_blocking() {
        while let Ok(newer) = rx.try_recv() {
            request = newer;
        }
        let (ranges, error) = match find_matches(&request.source, &request.query, request.options) {
            Ok(ranges) => (ranges.into(), None),
            Err(error) => (Arc::from([]), Some(error)),
        };
        let result = FindResult {
            generation: request.generation,
            document_id: request.document_id,
            revision: request.revision,
            query: request.query,
            options: request.options,
            ranges,
            error,
        };
        let _ = tx.send_blocking(result);
    }
}

/// The one place a find query becomes a regex.
///
/// Matching and replacement must agree about what a query *means*: if the matcher escaped `(` and
/// the replacer did not, the two would disagree about whether it opens a group, and a `$1` in the
/// template would either resolve against a group that was never there or against a different one.
/// Both paths therefore build their regex here rather than each carrying a copy of the rule.
///
/// `multi_line` is on, and it is the difference between a find bar that understands `^` and one that
/// only pretends to. By default the `regex` crate anchors `^` and `$` to the ends of the *haystack*,
/// so `^word` matched only if `word` was the first thing in the whole note — a pattern a writer types
/// after a newline returned nothing at all. With it on, `^` matches after any `\n` and `$` before
/// any `\n`, in addition to the ends of the note, which is what "beginning of the line" means in an
/// editor. `.` still stops at a line ending: `dot_matches_new_line` is deliberately left off, because
/// `.*` meaning "the rest of this line" is what every editor's find bar does and turning it on would
/// silently make `.*` swallow the whole note.
///
/// `crlf` is deliberately left off too. It only changes where `^`/`$` land relative to a `\r`, and
/// the document source is normalised to `\n` on load (`core::document::encoding`), so there is no
/// `\r` for it to disagree about. `unicode` keeps its default (on), which is what makes `\w` and
/// case-insensitive matching work on the non-Latin text this app is used for.
pub fn build_find_regex(query: &str, options: FindOptions) -> Result<Regex, String> {
    let pattern = if options.regex {
        query.to_owned()
    } else {
        regex::escape(query)
    };
    RegexBuilder::new(&pattern)
        .case_insensitive(!options.case_sensitive)
        .multi_line(true)
        .build()
        .map_err(|error| error.to_string())
}

pub fn find_matches(
    source: &str,
    query: &str,
    options: FindOptions,
) -> Result<Vec<Range<SourceOffset>>, String> {
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let regex = build_find_regex(query, options)?;

    let mut ranges = Vec::new();
    for found in regex.find_iter(source) {
        // Zero-length regex matches cannot be highlighted or navigated meaningfully.
        if found.start() == found.end() {
            continue;
        }
        if options.whole_word && !has_word_boundaries(source, found.start(), found.end()) {
            continue;
        }
        ranges.push(SourceOffset(found.start())..SourceOffset(found.end()));
        if ranges.len() >= MAX_FIND_MATCHES {
            break;
        }
    }
    Ok(ranges)
}

/// The replacement text for one match.
///
/// In literal mode the template is inserted as typed. In regex mode it is expanded against *that*
/// match, so `$1`, `${name}`, `$0` and `$$` mean what the `regex` crate's own substitution grammar
/// says they mean — one pass over the template, so a capture whose own text looks like `$2` is
/// copied verbatim rather than expanded again.
///
/// The match is re-taken at `range.start` and the expansion only happens when the re-taken match
/// spans exactly `range`. That equality is what keeps the expansion honest: `range` can come from a
/// *filtered* match set (whole-word) or from a superseded revision, and expanding a template against
/// a match the writer never saw would insert captures of the wrong text. Anything else falls back to
/// the literal template, which is the safe direction — it inserts what was typed.
#[must_use]
pub fn expand_replacement(
    regex: &Regex,
    source: &str,
    range: &Range<SourceOffset>,
    template: &str,
) -> String {
    let Some(captures) = regex.captures_at(source, range.start.0) else {
        return template.to_owned();
    };
    let Some(found) = captures.get(0) else {
        return template.to_owned();
    };
    if found.start() != range.start.0 || found.end() != range.end.0 {
        return template.to_owned();
    }
    let mut expanded = String::new();
    captures.expand(template, &mut expanded);
    expanded
}

/// The edits that applying `template` to `ranges` would produce, in the order `ranges` was given.
///
/// A literal query never touches the template: `$1` is two characters a writer typed, not a capture
/// reference, and there is no group for it to name. A regex query expands per match.
pub fn replacement_edits(
    source: &str,
    query: &str,
    options: FindOptions,
    template: &str,
    ranges: &[Range<SourceOffset>],
) -> Result<Vec<SourceTextEdit>, String> {
    if !options.regex {
        return Ok(ranges
            .iter()
            .cloned()
            .map(|range| SourceTextEdit {
                range,
                replacement: template.to_owned(),
            })
            .collect());
    }
    let regex = build_find_regex(query, options)?;
    Ok(ranges
        .iter()
        .map(|range| SourceTextEdit {
            range: range.clone(),
            replacement: expand_replacement(&regex, source, range, template),
        })
        .collect())
}

fn has_word_boundaries(source: &str, start: usize, end: usize) -> bool {
    let before = source[..start].chars().next_back();
    let after = source[end..].chars().next();
    !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char)
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_find_honors_case_and_whole_word() {
        let source = "Vault vault vaults хранилище_1 хранилище";
        let options = FindOptions {
            case_sensitive: true,
            whole_word: true,
            regex: false,
        };
        assert_eq!(find_matches(source, "vault", options).unwrap().len(), 1);
        assert_eq!(find_matches(source, "хранилище", options).unwrap().len(), 1);
    }

    #[test]
    fn regex_find_reports_invalid_patterns_and_skips_zero_length_matches() {
        assert!(
            find_matches(
                "abc",
                "(",
                FindOptions {
                    regex: true,
                    ..Default::default()
                }
            )
            .is_err()
        );
        let ranges = find_matches(
            "abc",
            "^|$",
            FindOptions {
                regex: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(ranges.is_empty());
    }

    fn regex_options() -> FindOptions {
        FindOptions {
            regex: true,
            case_sensitive: true,
            whole_word: false,
        }
    }

    /// `^` and `$` are *line* anchors, not document anchors.
    ///
    /// This is the whole of `multi_line`: without it the two anchors only matched at the ends of the
    /// note, so `^word` typed after a newline returned nothing and the toggle looked broken rather
    /// than strict.
    #[test]
    fn regex_anchors_match_the_start_and_end_of_every_line() {
        let source = "alpha\nbeta word\ngamma word";
        let options = regex_options();
        assert!(
            find_matches(source, "^word", options).unwrap().is_empty(),
            "no line starts with `word`"
        );
        let at_line_start = find_matches(source, "^beta", options).unwrap();
        assert_eq!(at_line_start.len(), 1);
        assert_eq!(at_line_start[0], SourceOffset(6)..SourceOffset(10));
        let at_line_end = find_matches(source, r"word$", options).unwrap();
        assert_eq!(at_line_end.len(), 2);
        assert_eq!(at_line_end[0], SourceOffset(11)..SourceOffset(15));
        assert_eq!(at_line_end[1], SourceOffset(22)..SourceOffset(26));
        // The anchors still hold at the ends of the note itself.
        assert_eq!(
            find_matches(source, "^alpha", options).unwrap()[0],
            SourceOffset(0)..SourceOffset(5)
        );
    }

    /// `.` stops at a line ending, so `.*` is a line pattern and never the whole note.
    ///
    /// `dot_matches_new_line` is the option that would change this, and it is deliberately off: a
    /// find bar where `.*` swallowed every line at once would match text the writer cannot see.
    #[test]
    fn a_dot_does_not_match_the_line_ending() {
        let source = "one\ntwo";
        let ranges = find_matches(source, ".*", regex_options()).unwrap();
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0], SourceOffset(0)..SourceOffset(3));
        assert_eq!(ranges[1], SourceOffset(4)..SourceOffset(7));
    }

    /// The line anchors work the same way in the replacement path, because both build the regex here.
    #[test]
    fn a_line_anchor_expands_a_replacement_on_every_line() {
        let source = "a: 1\nb: 2";
        let query = r"^(\w):";
        let ranges = find_matches(source, query, regex_options()).unwrap();
        assert_eq!(ranges.len(), 2);
        let edits = replacement_edits(source, query, regex_options(), "<$1>", &ranges).unwrap();
        assert_eq!(edits[0].replacement, "<a>");
        assert_eq!(edits[1].replacement, "<b>");
    }

    /// The captured text is what lands in the document, at the right byte offsets.
    #[test]
    fn regex_replacement_substitutes_capture_groups() {
        let source = "name: Ada, role: author";
        let ranges = find_matches(source, r"(\w+): (\w+)", regex_options()).unwrap();
        assert_eq!(ranges.len(), 2);
        let edits = replacement_edits(source, r"(\w+): (\w+)", regex_options(), "$2 ($1)", &ranges)
            .unwrap();
        assert_eq!(edits.len(), 2);
        assert_eq!(edits[0].range, SourceOffset(0)..SourceOffset(9));
        assert_eq!(edits[0].replacement, "Ada (name)");
        assert_eq!(edits[1].range, SourceOffset(11)..SourceOffset(23));
        assert_eq!(edits[1].replacement, "author (role)");
    }

    /// A capture is copied verbatim; a `$` *inside* it is not expanded a second time.
    #[test]
    fn regex_replacement_expands_the_template_in_one_pass() {
        let source = "x $2 y";
        let ranges = find_matches(source, r"\$2", regex_options()).unwrap();
        let edits = replacement_edits(source, r"\$2", regex_options(), "[$0]", &ranges).unwrap();
        assert_eq!(edits[0].replacement, "[$2]");
    }

    /// Nesting is the regex engine's business, not ours: an inner group referenced by an outer one
    /// still resolves, and named groups work beside numbered ones.
    #[test]
    fn regex_replacement_handles_nested_and_named_groups() {
        let source = "abc123";
        let query = r"(?<letters>[a-z]+(?<digits>\d+))";
        let ranges = find_matches(source, query, regex_options()).unwrap();
        assert_eq!(ranges.len(), 1);
        let edits =
            replacement_edits(source, query, regex_options(), "${letters}|$2|$1", &ranges).unwrap();
        assert_eq!(edits[0].replacement, "abc123|123|abc123");
    }

    /// `$$` is one literal dollar, and a group that did not participate expands to nothing.
    #[test]
    fn regex_replacement_honours_escaped_dollar_and_optional_groups() {
        let source = "ab";
        let query = r"(a)(b)?";
        let ranges = find_matches(source, query, regex_options()).unwrap();
        let edits = replacement_edits(source, query, regex_options(), "$$$1$2$3", &ranges).unwrap();
        // `$$` -> `$`, `$1` -> `a`, `$2` -> `b`, `$3` -> an empty string.
        assert_eq!(edits[0].replacement, "$ab");
    }

    /// A literal query is not a regex, so its template is not expanded either.
    #[test]
    fn literal_replacement_keeps_the_dollar_signs_the_writer_typed() {
        let source = "cost $1 and $1";
        let ranges = find_matches(source, "$1", FindOptions::default()).unwrap();
        assert_eq!(ranges.len(), 2);
        let edits = replacement_edits(source, "$1", FindOptions::default(), "$2", &ranges).unwrap();
        assert!(edits.iter().all(|edit| edit.replacement == "$2"));
    }

    /// A range that the rebuilt regex does not reproduce at that exact span is inserted literally,
    /// which is the only safe direction: the template is what the writer typed.
    #[test]
    fn a_range_the_regex_does_not_reproduce_falls_back_to_the_literal_template() {
        let regex = build_find_regex(r"\d+", regex_options()).unwrap();
        let range = SourceOffset(0)..SourceOffset(2);
        assert_eq!(
            expand_replacement(&regex, "abcd", &range, "$1"),
            "$1",
            "a range that is not the match at that offset must not expand"
        );
        assert_eq!(
            expand_replacement(&regex, "12ab", &range, "$0"),
            "12",
            "the same range is expanded when it *is* the match"
        );
    }

    /// Whole-word filtering drops matches from the set; the ones that remain must still expand
    /// against their own captures rather than against the first match in the file.
    #[test]
    fn whole_word_filtering_does_not_shift_the_expansion() {
        let source = "cat scatter cat";
        let options = FindOptions {
            regex: true,
            case_sensitive: true,
            whole_word: true,
        };
        let ranges = find_matches(source, r"(c)(at)", options).unwrap();
        assert_eq!(ranges.len(), 2);
        let edits = replacement_edits(source, r"(c)(at)", options, "$2-$1", &ranges).unwrap();
        assert_eq!(edits[0].replacement, "at-c");
        assert_eq!(edits[1].replacement, "at-c");
        assert_eq!(edits[0].range, SourceOffset(0)..SourceOffset(3));
        assert_eq!(edits[1].range, SourceOffset(12)..SourceOffset(15));
    }
}
