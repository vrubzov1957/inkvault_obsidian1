use crate::i18n::{tr, tr_args};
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

/// The save/indexing readout at the right of the bottom bar.
///
/// Indexing is live state while the background worker is running: showing
/// `Indexing files {indexed}/{total}` in the same slot that normally reads `Saved` tells the reader
/// the vault is being indexed without stealing attention from an urgent save state. An unsaved,
/// saving, conflicted, failed or missing document still wins so the reader never loses save
/// feedback during a long initial index.
#[must_use]
pub fn status_bar_readout_label(
    save_state: Option<&SaveState>,
    indexing: Option<(usize, usize)>,
) -> String {
    if let Some((indexed, total)) = indexing
        && save_state.is_none_or(|state| matches!(state, SaveState::Clean))
    {
        let indexed = indexed.to_string();
        let total = total.to_string();
        return tr_args(
            "Indexing files {indexed}/{total}",
            &[("indexed", &indexed), ("total", &total)],
        );
    }
    save_state.map_or_else(
        || tr("Ready").to_owned(),
        |state| save_label(state).to_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexing_shows_in_the_saved_slot_until_an_urgent_save_state_exists() {
        assert_eq!(
            status_bar_readout_label(None, Some((12, 54_301))),
            "Indexing files 12/54301"
        );
        assert_eq!(
            status_bar_readout_label(Some(&SaveState::Clean), Some((12, 54_301))),
            "Indexing files 12/54301"
        );
        // Urgent save states are never hidden by indexing progress.
        let dirty = SaveState::Dirty {
            revision: inkvault_core::Revision(1),
        };
        assert_eq!(
            status_bar_readout_label(Some(&dirty), Some((12, 54_301))),
            "Unsaved"
        );
        assert_eq!(
            status_bar_readout_label(Some(&SaveState::Clean), None),
            "Saved"
        );
        assert_eq!(status_bar_readout_label(None, None), "Ready");
    }
}
