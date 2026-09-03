use inkvault_core::{document::Document, save::SaveState};

#[must_use]
pub fn tab_label(document: &Document) -> String {
    let name = document.relative_path.file_name();
    let mark = match document.disk.save_state {
        SaveState::Dirty { .. } | SaveState::Saving { .. } => " •",
        SaveState::Conflict { .. } | SaveState::Error { .. } => " !",
        _ => "",
    };
    format!("{name}{mark}")
}
