use crate::i18n::tr;
use inkvault_core::save::SaveState;

#[must_use]
pub fn save_label(state: &SaveState) -> &'static str {
    match state {
        SaveState::Clean => tr("Saved"),
        SaveState::Dirty { .. } => tr("Unsaved"),
        SaveState::Saving { .. } => "Saving…",
        SaveState::Conflict { .. } => tr("Conflict"),
        SaveState::Error { .. } => tr("Save failed"),
        SaveState::Missing { .. } => tr("Missing on disk"),
    }
}
