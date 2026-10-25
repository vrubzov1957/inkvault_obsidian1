use super::frecency;
use crate::i18n::{language, tr_in};
use inkvault_core::session::{FrecencyEntry, Language};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpotlightCommandAction {
    NewNote,
    NewFolder,
    SearchAll,
    SearchCurrentFile,
    SaveNote,
    ToggleSidebar,
    ToggleEditorFocus,
    OpenSettings,
    OpenVaultManager,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpotlightCommandSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub keywords: &'static str,
    pub shortcut: &'static str,
    pub action: SpotlightCommandAction,
}

impl SpotlightCommandSpec {
    /// The row's name in the reader's language (iteration 96, item 4).
    ///
    /// The table above is a `const`, and a `const` cannot hold a message id: `tr` hands back an entry
    /// of a table loaded at runtime, so the translation can only happen where the row is built. Each
    /// arm is its own `tr` call rather than one `tr(match …)`, because `scripts/i18n_catalog.py` only
    /// sees literals — the same rule `SettingsSection::title` follows, and the reason nine ids are not
    /// invisible to a translator.
    ///
    /// [`Self::title`] keeps the English text: it is the message id, the tie-breaker in [`ranked`], and
    /// the half of the search surface that does not move when the language does.
    ///
    /// The language is a parameter, not the process-wide setting, for the same reason [`tr_in`] exists:
    /// a ranking test that read the setting would race every other test in the binary, and the one
    /// property worth testing here — that a Russian query reaches a command — needs Russian without
    /// switching the interface for everyone.
    #[must_use]
    pub fn localized_title(self, language: Language) -> &'static str {
        match self.action {
            SpotlightCommandAction::NewNote => tr_in(language, "New note"),
            SpotlightCommandAction::NewFolder => tr_in(language, "New folder"),
            SpotlightCommandAction::SearchAll => tr_in(language, "Search all notes"),
            SpotlightCommandAction::SearchCurrentFile => tr_in(language, "Search current file"),
            SpotlightCommandAction::SaveNote => tr_in(language, "Save note now"),
            SpotlightCommandAction::ToggleSidebar => tr_in(language, "Toggle sidebar"),
            SpotlightCommandAction::ToggleEditorFocus => {
                tr_in(language, "Toggle editor focus mode")
            }
            SpotlightCommandAction::OpenSettings => tr_in(language, "Open settings"),
            SpotlightCommandAction::OpenVaultManager => tr_in(language, "Open vault manager"),
        }
    }

    /// The row's second line — the words the command is *findable* by, not a description.
    ///
    /// Translated for the same reason as the title: a Russian reader typing «создать» must reach
    /// "New note", and the English keywords alone answer only an English query. [`fuzzy_score`] keeps
    /// both sets in the haystack, so neither language loses a command.
    #[must_use]
    pub fn localized_keywords(self, language: Language) -> &'static str {
        match self.action {
            SpotlightCommandAction::NewNote => tr_in(language, "create file markdown note"),
            SpotlightCommandAction::NewFolder => tr_in(language, "create directory folder"),
            SpotlightCommandAction::SearchAll => tr_in(language, "global full text content search"),
            SpotlightCommandAction::SearchCurrentFile => tr_in(
                language,
                "find highlight current file note without navigation",
            ),
            SpotlightCommandAction::SaveNote => tr_in(language, "write save current file"),
            SpotlightCommandAction::ToggleSidebar => {
                tr_in(language, "hide show file tree navigation")
            }
            SpotlightCommandAction::ToggleEditorFocus => {
                tr_in(language, "editor focus zen fullscreen maximize zoom block")
            }
            SpotlightCommandAction::OpenSettings => {
                tr_in(language, "preferences configuration fonts minimap")
            }
            SpotlightCommandAction::OpenVaultManager => {
                tr_in(language, "switch open vault workspace")
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpotlightCommandMatch {
    pub spec: SpotlightCommandSpec,
    pub score: u32,
}

const COMMANDS: &[SpotlightCommandSpec] = &[
    SpotlightCommandSpec {
        id: "note.new",
        title: "New note",
        keywords: "create file markdown note",
        shortcut: "Cmd/Ctrl+N",
        action: SpotlightCommandAction::NewNote,
    },
    SpotlightCommandSpec {
        id: "folder.new",
        title: "New folder",
        keywords: "create directory folder",
        shortcut: "Cmd/Ctrl+Shift+N",
        action: SpotlightCommandAction::NewFolder,
    },
    SpotlightCommandSpec {
        id: "nav.search_all",
        title: "Search all notes",
        keywords: "global full text content search",
        shortcut: "Cmd/Ctrl+Shift+F",
        action: SpotlightCommandAction::SearchAll,
    },
    SpotlightCommandSpec {
        id: "nav.search_current_file",
        title: "Search current file",
        keywords: "find highlight current file note without navigation",
        shortcut: "",
        action: SpotlightCommandAction::SearchCurrentFile,
    },
    SpotlightCommandSpec {
        id: "note.save",
        title: "Save note now",
        keywords: "write save current file",
        shortcut: "Cmd/Ctrl+S",
        action: SpotlightCommandAction::SaveNote,
    },
    SpotlightCommandSpec {
        id: "app.toggle_sidebar",
        title: "Toggle sidebar",
        keywords: "hide show file tree navigation",
        shortcut: "Cmd/Ctrl+\\",
        action: SpotlightCommandAction::ToggleSidebar,
    },
    SpotlightCommandSpec {
        id: "editor.toggle_focus",
        title: "Toggle editor focus mode",
        keywords: "editor focus zen fullscreen maximize zoom block",
        shortcut: "Cmd/Ctrl+Shift+Enter",
        action: SpotlightCommandAction::ToggleEditorFocus,
    },
    SpotlightCommandSpec {
        id: "app.settings",
        title: "Open settings",
        keywords: "preferences configuration fonts minimap",
        shortcut: "Cmd/Ctrl+,",
        action: SpotlightCommandAction::OpenSettings,
    },
    SpotlightCommandSpec {
        id: "app.open_vault_manager",
        title: "Open vault manager",
        keywords: "switch open vault workspace",
        shortcut: "",
        action: SpotlightCommandAction::OpenVaultManager,
    },
];

#[must_use]
pub fn current_file_search() -> SpotlightCommandMatch {
    let spec = COMMANDS
        .iter()
        .find(|spec| spec.action == SpotlightCommandAction::SearchCurrentFile)
        .copied()
        .expect("current-file search command is part of the static command table");
    SpotlightCommandMatch { spec, score: 0 }
}

/// The commands a query reaches, in the interface's current language.
#[must_use]
pub fn ranked(
    query: &str,
    history: &[FrecencyEntry],
    now_ms: i64,
    limit: usize,
) -> Vec<SpotlightCommandMatch> {
    ranked_in(query, history, now_ms, limit, language())
}

/// The same ranking against a named language.
///
/// Split out for the same reason as [`tr_in`]: the property that matters — a Russian query reaches a
/// command that is only named in English — needs Russian, and a test that set the process-wide
/// language would race every other test in this binary.
#[must_use]
pub fn ranked_in(
    query: &str,
    history: &[FrecencyEntry],
    now_ms: i64,
    limit: usize,
    language: Language,
) -> Vec<SpotlightCommandMatch> {
    let query = query.trim();
    if query.is_empty() {
        return Vec::new();
    }
    let mut matches = COMMANDS
        .iter()
        .filter_map(|spec| {
            let lexical = fuzzy_score(query, spec, language)?;
            let recent = frecency::score_for_key(history, spec.id, now_ms)
                .min(100.0)
                .round() as u32;
            Some(SpotlightCommandMatch {
                spec: *spec,
                // Frecency is deliberately a small bonus; it may reorder close lexical matches
                // but cannot make an unrelated command beat an exact/prefix match.
                score: lexical.saturating_add(recent.saturating_mul(8)),
            })
        })
        .collect::<Vec<_>>();
    matches.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| left.spec.title.cmp(right.spec.title))
    });
    matches.truncate(limit);
    matches
}

fn fuzzy_score(query: &str, spec: &SpotlightCommandSpec, language: Language) -> Option<u32> {
    let query = query.to_lowercase();
    let title = spec.title.to_lowercase();
    // Both languages are in the haystack on purpose (iteration 96, item 4): the English text is the
    // message id and stays searchable in a Russian interface, and the translated text is what makes
    // «создать папку» reach "New folder". An exact or prefix hit on *either* title scores as one, so
    // a translated name is not a second-class match.
    let localized_title = spec.localized_title(language).to_lowercase();
    let keywords = spec.keywords.to_lowercase();
    let localized_keywords = spec.localized_keywords(language).to_lowercase();
    // A part is added only when it says something the earlier parts did not. In English every
    // translation *is* the message id, so without this the haystack held each word twice — and a
    // subsequence search over a doubled haystack is twice as permissive: `zzzzzz` reached the focus
    // command through `zen … maximize … zoom` counted twice, which is how the ranking test found it.
    // The invariant this keeps is worth stating: **in the source language the haystack is exactly what
    // it was before translations existed**, so adding a language cannot change English ranking.
    let mut parts: Vec<&str> = vec![&title, spec.id, &keywords];
    for part in [&localized_title, &localized_keywords] {
        if !parts.iter().any(|seen| seen == part) {
            parts.push(part);
        }
    }
    let haystack = parts.join(" ");
    if title == query || localized_title == query {
        return Some(20_000);
    }
    let mut score = if title.starts_with(&query) || localized_title.starts_with(&query) {
        12_000
    } else {
        4_000
    };
    if haystack.contains(&query) {
        score += 2_000;
    }

    let mut cursor = 0usize;
    let mut last_match = None;
    for needle in query.chars().filter(|ch| !ch.is_whitespace()) {
        let mut found = None;
        for (offset, candidate) in haystack[cursor..].char_indices() {
            if candidate == needle {
                found = Some(cursor + offset);
                break;
            }
        }
        let index = found?;
        if last_match.is_some_and(|last| index == last + 1) {
            score += 120;
        } else {
            score += 20;
        }
        cursor = index + needle.len_utf8();
        last_match = Some(index);
    }
    Some(score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_command_name_beats_keyword_only_match() {
        let matches = ranked("new note", &[], 0, 5);
        assert_eq!(matches.first().map(|item| item.spec.id), Some("note.new"));
    }

    #[test]
    fn editor_focus_mode_is_discoverable() {
        let matches = ranked("focus editor", &[], 0, 5);
        assert_eq!(
            matches.first().map(|item| item.spec.id),
            Some("editor.toggle_focus")
        );
    }

    #[test]
    fn current_file_search_is_available_as_a_pinned_spotlight_command() {
        let command = current_file_search();
        assert_eq!(command.spec.id, "nav.search_current_file");
        assert_eq!(command.spec.title, "Search current file");
        assert_eq!(
            command.spec.action,
            SpotlightCommandAction::SearchCurrentFile
        );
    }

    #[test]
    fn unrelated_commands_are_filtered() {
        let matches = ranked("zzzzzz", &[], 0, 5);
        assert!(matches.is_empty());
    }

    /// In the source language every translation *is* the message id, so the search haystack must be
    /// exactly what it was before translations existed. This is the invariant the doubled haystack
    /// broke: `zzzzzz` is not a word, it is a subsequence, and a haystack that counts `zen … maximize …
    /// zoom` twice answers it. Pinned over the whole table rather than one command, because the
    /// duplication was in the *builder*, not in a keyword.
    #[test]
    fn the_source_language_haystack_is_not_counted_twice() {
        for spec in COMMANDS {
            assert_eq!(
                spec.localized_title(Language::En),
                spec.title,
                "{}",
                spec.id
            );
            assert_eq!(
                spec.localized_keywords(Language::En),
                spec.keywords,
                "{}",
                spec.id
            );
        }
        // The tell: a subsequence that only exists in a doubled haystack.
        assert!(ranked_in("zzzzzz", &[], 0, 5, Language::En).is_empty());
        // And three `z`s were always reachable — `zen`, `maximize`, `zoom` — so the guard above is
        // about the doubling, not about fuzzy matching being strict.
        assert!(!ranked_in("zzz", &[], 0, 5, Language::En).is_empty());
    }

    /// A Russian query must reach a command whose only English name is the message id.
    #[test]
    fn a_russian_query_reaches_a_command_named_in_english() {
        let folder = ranked_in("создать папку", &[], 0, 5, Language::Ru);
        assert_eq!(folder.first().map(|item| item.spec.id), Some("folder.new"));
        // The translated title is not a second-class match: the Russian name alone ranks the row.
        let focus = ranked_in("режим фокуса", &[], 0, 5, Language::Ru);
        assert_eq!(
            focus.first().map(|item| item.spec.id),
            Some("editor.toggle_focus")
        );
        // The English text stays searchable in a Russian interface — the reason both are in the
        // haystack rather than the translation replacing it.
        let english = ranked_in("vault manager", &[], 0, 5, Language::Ru);
        assert_eq!(
            english.first().map(|item| item.spec.id),
            Some("app.open_vault_manager")
        );
    }
}
