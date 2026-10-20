//! The evaluation harness: loads `fixtures/spelling-eval/` and measures the engine against it
//! (handbook §16.1–16.3).
//!
//! This file is **not** part of the library. It is pulled into `tests/spelling_eval_gate.rs` and
//! `examples/spelling_eval.rs` with `#[path]`, so the gate and the report run the same code and the
//! shipped binary contains none of it. That is why it is not declared in `spelling/mod.rs`: an
//! undeclared file is exactly what it is meant to be.
//!
//! Everything here is deterministic. Frequencies come from the frozen `freq-*.tsv` beside the
//! windows, never from a live index, so the gate is green on a machine that has never opened a vault
//! (handbook §16.4, risk R-b).

// The harness is one file compiled into two crates, and each of them uses a different part of it:
// the gate never prints a sweep, the example never asserts a gate. Dead-code analysis is per crate,
// so without this every shared item would warn in whichever crate happens not to call it.
#![allow(dead_code)]

use inkvault_core::{
    SourceOffset,
    spelling::{
        Abbreviations, DictionaryStatus, Script, SpellingInput, TokenCache, UserDictionary,
        VaultFrequency, dictionaries, propose_with_threshold, scan_tokens,
    },
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// One labelled window (handbook §16.1).
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Window {
    pub id: String,
    pub lang: String,
    pub class: String,
    pub split: String,
    pub context: String,
    pub expected: String,
}

/// The whole fixture: the windows and the frozen frequencies.
#[derive(Debug)]
pub struct Fixture {
    pub windows: Vec<Window>,
    /// `lang -> word -> document frequency`, as the vault stand-in.
    pub frequencies: HashMap<String, HashMap<String, u32>>,
}

impl Fixture {
    /// Load the fixture from a directory.
    pub fn load(directory: &Path) -> Result<Self, String> {
        let windows = std::fs::read_to_string(directory.join("windows.jsonl"))
            .map_err(|error| format!("{}: {error}", directory.display()))?;
        let mut parsed = Vec::new();
        for (index, line) in windows.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            parsed
                .push(parse_window(line).map_err(|error| format!("line {}: {error}", index + 1))?);
        }
        let mut frequencies = HashMap::new();
        for lang in ["ru", "en"] {
            let text = std::fs::read_to_string(directory.join(format!("freq-{lang}.tsv")))
                .map_err(|error| format!("{lang} frequencies: {error}"))?;
            let mut table = HashMap::new();
            for line in text.lines() {
                let Some((word, count)) = line.split_once('\t') else {
                    continue;
                };
                if let Ok(count) = count.trim().parse::<u32>() {
                    table.insert(word.to_owned(), count);
                }
            }
            frequencies.insert(lang.to_owned(), table);
        }
        Ok(Self {
            windows: parsed,
            frequencies,
        })
    }

    /// The fixture as the repository ships it.
    #[must_use]
    pub fn repository_path() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/spelling-eval")
    }

    /// The windows of one `(lang, class, split)` slice.
    pub fn slice<'a>(
        &'a self,
        lang: &'a str,
        class: &'a str,
        split: &'a str,
    ) -> impl Iterator<Item = &'a Window> {
        self.windows.iter().filter(move |window| {
            window.lang == lang && window.class == class && window.split == split
        })
    }
}

/// A frequency source over one language's frozen table.
struct FixtureFrequencies<'a>(&'a HashMap<String, u32>);

impl VaultFrequency for FixtureFrequencies<'_> {
    fn document_frequency(&self, vocab_key: &str) -> u32 {
        self.0.get(vocab_key).copied().unwrap_or(0)
    }
}

/// What one slice of the fixture measured.
#[derive(Clone, Copy, Debug, Default)]
pub struct Metrics {
    /// Windows in the slice.
    pub windows: usize,
    /// Windows where at least one change was offered.
    pub shown: usize,
    /// Windows whose corrected text is exactly `expected`.
    pub recalled: usize,
    /// Changes offered across the slice.
    pub changes: usize,
    /// Changes whose replacement is the word `expected` has at that position.
    pub correct_changes: usize,
}

impl Metrics {
    /// The share of `clean` windows that were offered anything at all (gate G1).
    #[must_use]
    pub fn false_positive_rate(&self) -> f64 {
        ratio(self.shown, self.windows)
    }

    /// Correct changes over offered changes (gate G2).
    #[must_use]
    pub fn precision(&self) -> f64 {
        ratio(self.correct_changes, self.changes)
    }

    /// Windows whose whole text came out right (gates G3, G4).
    #[must_use]
    pub fn recall(&self) -> f64 {
        ratio(self.recalled, self.windows)
    }
}

fn ratio(part: usize, whole: usize) -> f64 {
    if whole == 0 {
        0.0
    } else {
        part as f64 / whole as f64
    }
}

/// Run one slice of the fixture at `threshold`.
pub fn evaluate(
    fixture: &Fixture,
    lang: &str,
    class: &str,
    split: &str,
    threshold: u16,
) -> Metrics {
    let dicts = dictionaries().expect("the fixture needs the bundled dictionaries");
    let empty = HashMap::new();
    let frequencies = FixtureFrequencies(fixture.frequencies.get(lang).unwrap_or(&empty));
    let user = UserDictionary::new();
    let mut metrics = Metrics::default();
    // One cache for the whole slice: the cache stores dictionary facts, which cannot change between
    // windows, so sharing it measures the engine rather than the cache's warmth.
    let mut cache = TokenCache::new();

    for window in fixture.slice(lang, class, split) {
        metrics.windows += 1;
        let input = SpellingInput {
            context: &window.context,
            context_base: SourceOffset(0),
            excluded: &[],
        };
        let Some(proposal) = propose_with_threshold(
            &input,
            dicts,
            &mut cache,
            &user,
            &frequencies,
            // The sweep measures the *engine*. The reader's abbreviation table is data
            // that scores 980 by fiat, so it is deliberately absent here.
            &Abbreviations::new(),
            threshold,
        ) else {
            continue;
        };
        metrics.shown += 1;
        metrics.changes += proposal.changes.len();
        metrics.correct_changes += proposal
            .changes
            .iter()
            .filter(|change| is_correct(&window.context, &window.expected, change))
            .count();
        if corrected_text(&window.context, &proposal.changes) == window.expected {
            metrics.recalled += 1;
        }
    }
    metrics
}

/// Whether one change replaces the word `expected` has at the same position.
///
/// Positional rather than textual: a mutation preserves the token count, so the n-th token of the
/// context is the n-th token of `expected`, and a change is right exactly when it turns the first
/// into the second. The tokenizer is the engine's own, so the eval cannot disagree with the engine
/// about what a word is.
fn is_correct(
    context: &str,
    expected: &str,
    change: &inkvault_core::spelling::TokenChange,
) -> bool {
    let context_tokens = scan_tokens(context);
    let expected_tokens = scan_tokens(expected);
    let Some(index) = context_tokens.iter().position(|token| {
        token.range.start <= change.range.start.0 && change.range.start.0 < token.range.end
    }) else {
        return false;
    };
    expected_tokens
        .get(index)
        .is_some_and(|token| expected[token.range.clone()] == change.to)
}

/// The context with a proposal's changes applied.
fn corrected_text(context: &str, changes: &[inkvault_core::spelling::TokenChange]) -> String {
    let mut out = String::with_capacity(context.len());
    let mut at = 0usize;
    for change in changes {
        let start = change.range.start.0.min(context.len());
        let end = change.range.end.0.min(context.len());
        if start < at || start > end {
            // A malformed change set: return something that cannot equal `expected`, so the window
            // counts as a miss rather than being silently repaired.
            return String::new();
        }
        out.push_str(&context[at..start]);
        out.push_str(&change.to);
        at = end;
    }
    out.push_str(&context[at..]);
    out
}

/// The slice's title for the report.
#[must_use]
pub fn label(lang: &str, class: &str, split: &str) -> String {
    format!("{lang}/{class}/{split}")
}

/// Every `(lang, class, split)` the fixture contains, in a stable order.
#[must_use]
pub fn slices() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut out = Vec::new();
    for lang in ["ru", "en"] {
        for class in ["typo1", "typo2", "layout", "clean"] {
            for split in ["dev", "holdout"] {
                out.push((lang, class, split));
            }
        }
    }
    out
}

/// A one-line summary of the loaded dictionaries, for the calibration report.
#[must_use]
pub fn dictionary_summary() -> String {
    match inkvault_core::spelling::status() {
        DictionaryStatus::Ready { fingerprint } => format!("ready, fingerprint {fingerprint}"),
        DictionaryStatus::Loading => "loading".to_owned(),
        DictionaryStatus::Failed(error) => format!("failed: {error}"),
    }
}

/// Which scripts the fixture actually exercises, so a build with a language feature off can say so
/// instead of reporting a silent zero.
#[must_use]
pub fn scripts_in(fixture: &Fixture) -> Vec<Script> {
    let mut scripts = Vec::new();
    for window in &fixture.windows {
        let script = if window.lang == "ru" {
            Script::Cyrillic
        } else {
            Script::Latin
        };
        if !scripts.contains(&script) {
            scripts.push(script);
        }
    }
    scripts
}

fn parse_window(line: &str) -> Result<Window, String> {
    serde_json::from_str(line).map_err(|error| error.to_string())
}
