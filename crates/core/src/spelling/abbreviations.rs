//! Reader-owned abbreviations: `тп` → `т.п.` (iteration 87, item 11b).
//!
//! The engine knows no abbreviations at all, and that is deliberate: a table of them baked into the
//! binary is a table the reader cannot correct (`case.rs` states the same rule for proper nouns).
//! The reader who reported this had been seeing macOS's own text replacement expand `тп` in
//! Simplenote — platform data InkVault never had — while InkVault offered `топ` and `типа` from the
//! edit-distance neighbourhood, or nothing at all. So the table is a **file**, and this module is
//! only its shape.
//!
//! Two things make this table different from the user dictionary, and both are why it is its own
//! type rather than a second list in that one:
//!
//! * a key is *not* a word — `тп` is two letters, and [`super::oov::is_token_shape_eligible`]
//!   rejects every run shorter than [`super::policy::TOKEN_MIN_CHARS`] before the typo path ever
//!   sees it. The abbreviation rule therefore runs **before** the shape gate, which is the whole
//!   reason `тп` was invisible: it was not "ignored by the engine", it never became a token.
//! * a key maps to a *string*, not to "this is spelled correctly". The expansion is inserted
//!   verbatim, because the reader wrote it — `.т.п.` has dots in it and no dictionary would ever
//!   propose it.
//!
//! ## The file
//!
//! One entry per line, `key<TAB>expansion`. `#` starts a comment line, blank lines are ignored, and a
//! malformed line is skipped rather than making the whole file unreadable — a hand-edited file must
//! not be able to switch the feature off by accident. Tabs rather than JSON because this is a table
//! of pairs, and a tab is what a paste out of a spreadsheet already carries.
//!
//! [`SEED`] is written to disk on first use and read from then on. It is a *seed*, not the source of
//! truth: the moment the file exists the reader owns it, which is what the rule about data in Rust
//! source is protecting.

use super::policy::{
    ABBREVIATION_MAX_ENTRIES, ABBREVIATION_MAX_EXPANSION_CHARS, ABBREVIATION_MAX_KEY_CHARS,
    ABBREVIATION_MIN_KEY_CHARS,
};
use super::token::Script;
use std::collections::BTreeMap;

/// The file written on first use, so the feature works on a fresh install and is editable after.
///
/// Deliberately short, and deliberately only entries whose expansion is not a judgement call: `тп`
/// is «тому подобное» and `т.п.` is how it is written, the same way `т.д.` follows `тп`. Anything
/// ambiguous (`пр` is «прочее», «пример» and «право») is left out rather than guessed — a wrong
/// expansion is worse than a missing one, because it is inserted without the reader's consent.
pub const SEED: &str = "\
# InkVault spelling abbreviations — key<TAB>expansion, one per line.
# The key is matched as a whole word and case-insensitively; the expansion is inserted verbatim.
# Lines starting with # and blank lines are ignored. This file is yours: edit it, and the next
# spelling pass uses the new table. `spelling-abbreviations.tsv` lives beside
# `spelling-user-dictionary.json` in InkVault's configuration directory.
тп\tт.п.
тд\tт.д.
тк\tт.к.
др\tдр.
ул\tул.
рис\tрис.
стр\tстр.
см\tсм.
напр\tнапр.
";

/// A table of `key` → `expansion`, keyed by the lowercased form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Abbreviations {
    entries: BTreeMap<String, String>,
}

impl Abbreviations {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The shipped table, parsed.
    #[must_use]
    pub fn seeded() -> Self {
        Self::from_text(SEED)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entries, in key order.
    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .map(|(key, expansion)| (key.as_str(), expansion.as_str()))
    }

    /// The expansion for `token`, if the reader has one for it.
    ///
    /// Case-insensitive, and the *token's* case is not applied to the expansion: `Тп` and `тп` both
    /// expand to `т.п.`, because the dots are the point and a capitalised `Т.п.` is not a thing
    /// anybody writes. A reader who wants a different shape for a capitalised form adds a second
    /// entry rather than having one invented for them.
    #[must_use]
    pub fn expand(&self, token: &str) -> Option<&str> {
        self.entries.get(&token.to_lowercase()).map(String::as_str)
    }

    /// [`Self::expand`] for a token the caller has **already** lowercased.
    ///
    /// The proposal loop lowercases each token once for the user-dictionary check, and handing that
    /// string here is what keeps the abbreviation lookup from allocating a second lowercase copy of
    /// every token of every window. The key is stored lowercased by [`Self::from_text`], so the
    /// lookup is a plain map hit.
    #[must_use]
    pub fn expand_lower(&self, lower: &str) -> Option<&str> {
        self.entries.get(lower).map(String::as_str)
    }

    /// Parse the file format described in the module doc.
    ///
    /// A line is skipped when it has no tab, when the key is not a short run of one script's letters,
    /// or when the expansion is empty or longer than the policy allows. Skipping rather than failing
    /// is the same choice the user dictionary's *line* parser makes: the file is hand-edited, and one
    /// bad line must cost one entry.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let mut entries = BTreeMap::new();
        for line in text.lines() {
            let line = line.trim_end_matches('\r');
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            let Some((key, expansion)) = line.split_once('\t') else {
                continue;
            };
            let Some(key) = normalize_key(key) else {
                continue;
            };
            let expansion = expansion.trim();
            if expansion.is_empty()
                || expansion.chars().count() > ABBREVIATION_MAX_EXPANSION_CHARS
                || expansion.contains('\t')
            {
                continue;
            }
            if entries.len() >= ABBREVIATION_MAX_ENTRIES && !entries.contains_key(&key) {
                break;
            }
            entries.insert(key, expansion.to_owned());
        }
        Self { entries }
    }

    /// Serialize back to the file format, sorted, with the same header the seed carries.
    ///
    /// Round-trips through [`Self::from_text`], which is what lets the app write the seed and read it
    /// back without a second parser.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out =
            String::from("# InkVault spelling abbreviations — key<TAB>expansion, one per line.\n");
        for (key, expansion) in &self.entries {
            out.push_str(key);
            out.push('\t');
            out.push_str(expansion);
            out.push('\n');
        }
        out
    }
}

/// The key in its stored form, or `None` when it is not a key this table holds.
///
/// The bounds are the ones a *key* needs, not the ones a word needs: a key is short by nature
/// (`тп`), and the minimum exists only to keep a single letter — which is a word in Russian, not an
/// abbreviation — out of the table.
fn normalize_key(raw: &str) -> Option<String> {
    let key = raw.trim().to_lowercase();
    let count = key.chars().count();
    if !(ABBREVIATION_MIN_KEY_CHARS..=ABBREVIATION_MAX_KEY_CHARS).contains(&count) {
        return None;
    }
    let mut script: Option<Script> = None;
    for ch in key.chars() {
        let this = if ch.is_ascii_alphabetic() {
            Script::Latin
        } else if matches!(ch as u32, 0x0410..=0x044F | 0x0401 | 0x0451) {
            Script::Cyrillic
        } else {
            // A key with a dot, a digit or a space in it would never match a token, because a token
            // is a run of letters of one script and nothing else.
            return None;
        };
        match script {
            None => script = Some(this),
            Some(known) if known == this => {}
            Some(_) => return None,
        }
    }
    Some(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seed_parses_and_expands_the_entry_the_reader_reported() {
        let table = Abbreviations::seeded();
        assert_eq!(table.expand("тп"), Some("т.п."));
        assert_eq!(table.expand("Тп"), Some("т.п."), "case-insensitive key");
        assert_eq!(table.expand("тд"), Some("т.д."));
        assert_eq!(table.expand("топ"), None, "an ordinary word is not a key");
        assert!(
            table.len() >= 2,
            "the seed is the reason the feature does anything on a fresh install"
        );
    }

    #[test]
    fn a_bad_line_costs_one_entry_and_not_the_file() {
        let table = Abbreviations::from_text(
            "# a comment\n\
             \n\
             тп\tт.п.\n\
             no tab on this line\n\
             я\tя.\n\
             т1\tт.1.\n\
             тп\tт. п. второй раз\n\
             \t\n\
             ул\tул.\n",
        );
        // `тп` keeps its first expansion: a second line for the same key replaces it, and the last
        // one wins because that is what a hand-edited file means.
        assert_eq!(table.expand("тп"), Some("т. п. второй раз"));
        assert_eq!(table.expand("ул"), Some("ул."));
        // A single letter is a word, not an abbreviation; a digit is not a letter run.
        assert_eq!(table.expand("я"), None);
        assert_eq!(table.expand("т1"), None);
        assert_eq!(table.len(), 2);
    }

    #[test]
    fn the_table_round_trips_through_its_own_file_format() {
        let table = Abbreviations::seeded();
        let text = table.to_text();
        assert_eq!(Abbreviations::from_text(&text), table);
        assert!(text.starts_with('#'), "the header explains the format");
        assert!(
            text.contains("тп\tт.п."),
            "the entry is written as key<TAB>value"
        );
    }

    #[test]
    fn a_key_must_be_a_letter_run_of_one_script() {
        assert_eq!(normalize_key("тп"), Some("тп".into()));
        assert_eq!(
            normalize_key(" ТП "),
            Some("тп".into()),
            "trimmed and folded"
        );
        assert_eq!(normalize_key("tp"), Some("tp".into()));
        assert_eq!(normalize_key("я"), None, "one letter is a word");
        assert_eq!(normalize_key("т.п."), None, "dots never match a token");
        assert_eq!(normalize_key("tп"), None, "one script only");
        assert_eq!(
            normalize_key("abcdefghi"),
            None,
            "longer than a key can be, so it is a word the dictionary owns"
        );
    }

    #[test]
    fn an_empty_table_expands_nothing() {
        let table = Abbreviations::new();
        assert!(table.is_empty());
        assert_eq!(table.expand("тп"), None);
    }
}
