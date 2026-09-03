use inkvault_core::save::SaveState;

#[must_use]
pub fn save_label(state: &SaveState) -> &'static str {
    match state {
        SaveState::Clean => "Saved",
        SaveState::Dirty { .. } => "Unsaved",
        SaveState::Saving { .. } => "Saving…",
        SaveState::Conflict { .. } => "Conflict",
        SaveState::Error { .. } => "Save failed",
        SaveState::Missing { .. } => "Missing on disk",
    }
}
