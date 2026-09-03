use inkvault_core::{document::Document, save::SaveState};

#[must_use]
pub fn tab_label(document: &Document) -> String {
    // Match Obsidian's note chrome: Markdown tabs show the note stem, not the storage extension.
    let name = document
        .relative_path
        .0
        .file_stem()
        .unwrap_or_else(|| document.relative_path.file_name());
    let mark = match document.disk.save_state {
        SaveState::Dirty { .. } | SaveState::Saving { .. } => " •",
        SaveState::Conflict { .. } | SaveState::Error { .. } => " !",
        _ => "",
    };
    format!("{name}{mark}")
}
