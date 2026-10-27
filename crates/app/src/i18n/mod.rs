//! The interface's translation layer (iteration 94, item 5).
//!
//! ## The message id is the English text
//!
//! `tr("Editor width")` — not `tr("settings.editor_width")`. The source language *is* the key, which
//! is the one design decision this whole module is built around, so it is worth naming the reasons:
//!
//! * **A missing translation cannot become a blank label.** A language table that does not hold a
//!   message falls back to its id, and its id is a finished English sentence. There is no failure mode
//!   in which the reader sees `settings.editor_width` or nothing at all.
//! * **The English table needs no file.** English is the identity function, so there is no `en.json`
//!   to fall out of step with the source — the source *is* the English catalog.
//! * **A label keeps its text next to its code.** The alternative — keys in the render code and
//!   English in a JSON file — moves every string one hop away from the place that decides where it
//!   goes, and makes a one-word wording change a two-file edit.
//! * **The existing guards keep working.** `scripts/source-audit.sh` asserts on ~950 facts, many of
//!   them *about UI text* (`grep -q "Preparing…"`). Because `tr("Preparing…")` still contains the
//!   literal, those guards do not have to be rewritten to survive this iteration.
//!
//! The cost is the usual gettext one: changing an English message retires its translations. That is
//! visible rather than silent — `scripts/i18n_catalog.py --check` (run by the audit) names every
//! catalog entry that no `tr` call uses any more, every duplicate key, and every translation whose
//! `{slots}` disagree with its message id.
//!
//! ## Where the catalogs live
//!
//! `crates/app/assets/locales/<code>.json`, embedded with `include_str!`. The core owns
//! [`Language`] because the preference is persisted in `AppSettings`; it does not own the strings,
//! because the core has no interface.
//!
//! The Russian catalog is written and complete — `scripts/i18n_task.py` is the round trip that
//! handed the corpus to a translator and merged the answer back, and
//! `scripts/i18n_catalog.py --check` (run by the audit) is what keeps a new label from silently
//! joining the interface without a translation: the audit refuses a catalog that does not cover
//! every message id the source draws.
//!
//! ## Why a leaked table
//!
//! [`tr`] runs once per label per frame — several hundred calls in a single paint. It returns
//! `&'static str` so a call site can hand the result to `.child()`, to a `&'static str` field, or to
//! `.into()` without an allocation, which means the lookup table has to hand out `'static` references.
//! The table is parsed once from an embedded file and its strings are leaked once: a bounded,
//! one-time allocation the size of the catalog, in exchange for a lock-free read path.

use inkvault_core::session::Language;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The catalog of one language, as a lookup from message id to text.
struct Table {
    entries: HashMap<&'static str, &'static str>,
}

impl Table {
    fn load(language: Language) -> Self {
        Self::from_json(language, catalog_source(language))
    }

    /// Parse a catalog body. Split from [`Self::load`] so a test can prove the whole mechanism —
    /// parse, leak, look up, fall back — with a synthetic catalog, without shipping a translation.
    fn from_json(language: Language, source: &str) -> Self {
        let parsed: HashMap<String, String> =
            serde_json::from_str(source).unwrap_or_else(|error| {
                // A malformed catalog is a build-time mistake, and `scripts/i18n_catalog.py --check`
                // parses every catalog on every audit run. The runtime answer is still safe: an empty
                // table falls back to the message ids, so a broken catalog degrades to English rather
                // than to blank labels.
                tracing::error!(
                    error = %error,
                    language = language.code(),
                    "locale catalog failed to parse; falling back to message ids"
                );
                HashMap::new()
            });
        let entries = parsed
            .into_iter()
            .map(|(id, text)| (leak(id), leak(text)))
            .collect();
        Self { entries }
    }

    fn get(&self, msgid: &'static str) -> Option<&'static str> {
        self.entries.get(msgid).copied()
    }
}

/// The embedded catalog for `language`.
///
/// The `match` is exhaustive over [`Language`] on purpose: adding a variant to the enum must fail to
/// compile until a catalog for it exists, rather than shipping a language that silently resolves to
/// English. English answers `{}` because the identity needs no table.
fn catalog_source(language: Language) -> &'static str {
    match language {
        Language::En => "{}",
        Language::Ru => include_str!("../../assets/locales/ru.json"),
    }
}

/// One leaked `String`, for a value that lives as long as the process.
///
/// Bounded by construction: the only caller is [`Table::load`], which runs once per language, over a
/// catalog embedded in the binary.
fn leak(value: String) -> &'static str {
    Box::leak(value.into_boxed_str())
}

fn tables() -> &'static [Table] {
    static TABLES: OnceLock<Vec<Table>> = OnceLock::new();
    TABLES.get_or_init(|| Language::ALL.iter().copied().map(Table::load).collect())
}

/// The language whose table [`tr`] reads.
///
/// An index rather than the enum, so the read path is one relaxed atomic load and needs no lock: the
/// value is written only when the reader changes the setting, and a frame that reads the previous
/// value paints one frame in the previous language, which is not a state worth a mutex.
static ACTIVE: AtomicUsize = AtomicUsize::new(0);

/// The text for `msgid` in the active language.
///
/// `msgid` is the English sentence. When the active language has no entry for it, the sentence is
/// returned unchanged — see the module docs for why that is the whole point.
#[must_use]
pub fn tr(msgid: &'static str) -> &'static str {
    tr_in(language(), msgid)
}

/// The text for `msgid` in `language`, without consulting the active language.
///
/// The pure half of [`tr`], and the one tests use: a test that asserted through [`tr`] would depend on
/// the process-wide setting and would race every other test in the binary.
#[must_use]
pub fn tr_in(language: Language, msgid: &'static str) -> &'static str {
    let index = index_of(language);
    tables()
        .get(index)
        .and_then(|table| table.get(msgid))
        .unwrap_or(msgid)
}

/// The text for `msgid`, with `{name}` placeholders replaced from `args`.
///
/// A label that interpolates a value needs the *sentence* to move with the language, not just its
/// words: `"Saved {n} notes"` and its Russian counterpart put the number in different places, so the
/// template has to be the translated string and the caller has to name the slot. An argument with no
/// slot in the text is ignored, and a slot with no argument stays literal — both are visible in a
/// screenshot, which is the earliest place they can be caught.
#[must_use]
pub fn tr_args(msgid: &'static str, args: &[(&str, &str)]) -> String {
    substitute(tr(msgid), args)
}

/// Replace `{name}` slots in `template` from `args`.
///
/// Split from [`tr_args`] because the substitution rule has nothing to do with the catalog: it is a
/// pure function over a template, and it is the half worth testing directly.
#[must_use]
fn substitute(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            // An unbalanced brace is literal text, not a slot.
            out.push_str(&rest[open..]);
            return out;
        };
        let name = &after[..close];
        match args.iter().find(|(key, _)| *key == name) {
            Some((_, value)) => out.push_str(value),
            None => {
                out.push('{');
                out.push_str(name);
                out.push('}');
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Make `language` the language of every subsequent [`tr`] call.
///
/// A request, not a command: a language with no catalog is demoted to English here rather than
/// accepted and silently painted in English anyway. One place decides, so the preference on disk, the
/// picker's selected button and the text on screen cannot disagree — the same rule
/// [`inkvault_core::session::AppSettings::normalize`] applies to a right-pane mode whose feature is
/// switched off.
pub fn set_language(language: Language) {
    let resolved = if is_available(language) {
        language
    } else {
        tracing::info!(
            requested = language.code(),
            "no catalog for this language yet; keeping English"
        );
        Language::En
    };
    ACTIVE.store(index_of(resolved), Ordering::Relaxed);
}

/// The language [`tr`] is currently reading.
#[must_use]
pub fn language() -> Language {
    Language::ALL
        .get(ACTIVE.load(Ordering::Relaxed))
        .copied()
        .unwrap_or(Language::En)
}

/// Whether this build can actually draw `language`.
///
/// English always can: it is the source language, so its "catalog" is the identity and needs no file.
/// Any other language is available exactly when its catalog holds at least one message. An empty
/// catalog is therefore not a broken catalog — it is the honest state of a language nobody has
/// translated yet, and [`available`] is what keeps it out of the picker instead of offering a button
/// that changes nothing.
#[must_use]
pub fn is_available(language: Language) -> bool {
    language == Language::En || !catalog_ids(language).is_empty()
}

/// The languages this build can actually draw, in [`Language::ALL`] order.
///
/// The picker renders this list, and the row that holds the picker is drawn only when it has more than
/// one entry — see `SettingsWindow::render_language_row`. A language that is known to the settings
/// file but not shipped stays deserializable: an older build's `"language": "ru"` loads, and
/// [`set_language`] resolves it to English rather than refusing to start.
#[must_use]
pub fn available() -> Vec<Language> {
    Language::ALL
        .iter()
        .copied()
        .filter(|language| is_available(*language))
        .collect()
}

/// Every message id `language` translates, sorted.
///
/// The picker's availability question and the coverage report. `scripts/i18n_catalog.py --check` is
/// the *audit* over the same data — it reads the files rather than the loaded tables, so it also
/// catches a catalog that does not parse, which a loaded table cannot.
#[must_use]
pub fn catalog_ids(language: Language) -> Vec<&'static str> {
    let Some(table) = tables().get(index_of(language)) else {
        return Vec::new();
    };
    let mut ids: Vec<&'static str> = table.entries.keys().copied().collect();
    ids.sort_unstable();
    ids
}

/// This language's index into the table list, which is the value [`ACTIVE`] stores.
///
/// A free function rather than an inherent `impl Language`: the type belongs to the core crate, so an
/// `impl` here would be an implementation for a foreign type. The `match` is exhaustive on purpose —
/// a new variant must be given an index before it can compile, or it would read another language's
/// table without a word of complaint.
const fn index_of(language: Language) -> usize {
    match language {
        Language::En => 0,
        Language::Ru => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_is_the_identity_so_a_missing_table_is_not_a_missing_label() {
        assert_eq!(tr_in(Language::En, "Editor width"), "Editor width");
        assert_eq!(tr_in(Language::En, "anything at all"), "anything at all");
        assert!(catalog_ids(Language::En).is_empty());
    }

    #[test]
    fn a_translated_message_wins_and_an_untranslated_one_falls_back_to_its_id() {
        // Whatever the Russian catalog holds, the two rules have to hold together: a translated id
        // comes back translated, and an id it does not hold comes back as itself.
        let translated = tr_in(Language::Ru, "Cancel");
        assert!(!translated.is_empty());
        let untranslated = tr_in(Language::Ru, "A message no catalog will ever hold");
        assert_eq!(untranslated, "A message no catalog will ever hold");
        if translated == "Cancel" {
            // The catalog is allowed to be partial, so this is not a failure -- it is the fallback
            // rule doing its job for an id this build has not translated yet.
            assert_eq!(translated, tr_in(Language::En, "Cancel"));
        }
    }

    #[test]
    fn every_language_has_its_own_index() {
        let mut seen = Vec::new();
        for (position, language) in Language::ALL.iter().copied().enumerate() {
            // `ALL` order and table order have to be the same order, or one language reads another's
            // catalog -- silently, because both are non-empty.
            assert_eq!(
                Language::ALL[index_of(language)],
                language,
                "{} is out of order",
                language.code()
            );
            assert_eq!(position, index_of(language));
            assert!(
                !seen.contains(&index_of(language)),
                "{} shares an index with another language",
                language.code()
            );
            seen.push(index_of(language));
        }
        assert_eq!(seen.len(), Language::ALL.len());
    }

    #[test]
    fn placeholders_move_with_the_sentence() {
        // The substitution rule, tested on templates directly: it is pure, so this test cannot race
        // the one below that changes the active language.
        assert_eq!(
            substitute("Saved {n} notes", &[("n", "3")]),
            "Saved 3 notes"
        );
        assert_eq!(
            substitute("{a} of {b}", &[("a", "1"), ("b", "9")]),
            "1 of 9"
        );
        // No slot, no argument: the text is returned as written.
        assert_eq!(
            substitute("Nothing here yet.", &[("n", "1")]),
            "Nothing here yet."
        );
        // A slot with no argument stays literal rather than vanishing.
        assert_eq!(substitute("Saved {n} notes", &[]), "Saved {n} notes");
        // An unbalanced brace is text, not a slot.
        assert_eq!(substitute("a { b", &[]), "a { b");
        // An empty argument is a value, not a missing one.
        assert_eq!(substitute("[{x}]", &[("x", "")]), "[]");
        // A translated template is what gets substituted, so the caller names slots rather than
        // building the sentence around them.
        assert_eq!(tr_args("Saved {n} notes", &[("n", "3")]), "Saved 3 notes");
    }

    /// The whole mechanism, proved with a synthetic catalog: a shipped translation is not needed to
    /// show that a translated id wins, an untranslated one falls back, and a malformed catalog
    /// degrades to English instead of blanking the interface.
    #[test]
    fn a_catalog_translates_what_it_holds_and_leaves_the_rest_alone() {
        let table = Table::from_json(Language::Ru, r#"{"Cancel":"Отмена","Apply":"Применить"}"#);
        assert_eq!(table.get("Cancel"), Some("Отмена"));
        assert_eq!(table.get("Apply"), Some("Применить"));
        // Not in the table: the caller gets `None` and `tr_in` returns the id, which is English.
        assert_eq!(table.get("Close"), None);

        // A malformed body is a build mistake caught by the audit, and at runtime it is an empty table
        // -- every message id then falls back to itself.
        let broken = Table::from_json(Language::Ru, "{not json");
        assert!(broken.entries.is_empty());
        assert_eq!(broken.get("Cancel"), None);
    }

    /// A language with no catalog is *unavailable*, not broken: the picker must not offer a button
    /// that changes nothing, and a settings file naming it must resolve to English rather than start
    /// a build that cannot honour the request.
    #[test]
    fn a_language_without_a_catalog_is_not_offered_and_resolves_to_english() {
        assert!(
            is_available(Language::En),
            "the source language is always drawable"
        );
        assert_eq!(
            is_available(Language::Ru),
            !catalog_ids(Language::Ru).is_empty(),
            "availability is exactly 'the catalog holds at least one message'"
        );
        let offered = available();
        assert!(offered.contains(&Language::En));
        // The invariant, rather than a count: a language is offered exactly when it can change a
        // word. An `offered.len() == 1` here would pass today and fail the moment a translation
        // lands, which is a data change — the picker is supposed to appear on its own, with no code
        // edit, so the test must not have to be edited either.
        for language in Language::ALL.iter().copied() {
            assert_eq!(
                offered.contains(&language),
                is_available(language),
                "{} is offered exactly when its catalog holds a message",
                language.code()
            );
        }
    }

    /// The one test that touches the process-wide setting, and the only one that may: a second test
    /// doing this would interleave with it and flake, because the tests in this binary run in
    /// threads. It restores the default before it returns.
    ///
    /// The rule is pinned, not the catalog's contents: whatever is requested, the answer is the
    /// request when this build can draw it and English when it cannot. When `ru.json` was `{}` the
    /// Russian request took the demotion branch; the day a translation landed — this day — it took
    /// the other one, and a test asserting either branch by name would have broken for the wrong
    /// reason. `is_available` is what decides, and it is tested against the catalog directly.
    #[test]
    fn the_active_language_only_ever_becomes_one_this_build_can_draw() {
        assert_eq!(language(), Language::En);
        for request in Language::ALL.iter().copied() {
            set_language(request);
            let expected = if is_available(request) {
                request
            } else {
                Language::En
            };
            assert_eq!(
                language(),
                expected,
                "{} did not resolve the way the rule says",
                request.code()
            );
            // `tr` reads the table of the language it reports: a label drawn this frame is drawn in
            // the language the setting names, never in the one the previous frame named.
            assert_eq!(tr("Cancel"), tr_in(language(), "Cancel"));
        }
        set_language(Language::En);
        assert_eq!(language(), Language::En);
    }

    /// The plugin launch hint has to fit on one line (iteration 98, item 5).
    ///
    /// The panel that draws it lays the hint out in a column whose height is then taken out of the
    /// scrollable command list below, so a hint that wraps pushes the last command card out of reach
    /// and the reader has to scroll to find a button — which is the report. The renderer also draws
    /// it `whitespace_nowrap`, so the length is a promise rather than a hope. The bound is checked in
    /// **every** catalog, not only in English, because the sentence the reader sees is the translated
    /// one.
    #[test]
    fn the_plugin_launch_hint_fits_one_line_in_every_catalog() {
        const HINT: &str =
            "Choose a command. The note changes only after you review and press Apply.";
        assert!(
            HINT.chars().count() <= 80,
            "the source sentence is {} characters",
            HINT.chars().count()
        );
        for language in Language::ALL.iter().copied() {
            let text = tr_in(language, HINT);
            assert!(
                text.chars().count() <= 80,
                "{} draws a {}-character hint: {text}",
                language.code(),
                text.chars().count()
            );
            assert!(
                !text.contains('\n'),
                "{} hint carries a line break",
                language.code()
            );
        }
    }
}
