use super::frecency;
use inkvault_core::session::FrecencyEntry;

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

#[must_use]
pub fn ranked(
    query: &str,
    history: &[FrecencyEntry],
    now_ms: i64,
    limit: usize,
) -> Vec<SpotlightCommandMatch> {
    let query = query.trim();
    if query.is_empty() {
        return Vec::new();
    }
    let mut matches = COMMANDS
        .iter()
        .filter_map(|spec| {
            let lexical = fuzzy_score(query, spec)?;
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

fn fuzzy_score(query: &str, spec: &SpotlightCommandSpec) -> Option<u32> {
    let query = query.to_lowercase();
    let title = spec.title.to_lowercase();
    let haystack = format!("{} {} {}", title, spec.id, spec.keywords).to_lowercase();
    if title == query {
        return Some(20_000);
    }
    let mut score = if title.starts_with(&query) {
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
}
