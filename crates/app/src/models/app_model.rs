use inkvault_core::session::AppSettings;
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct TransientNotice {
    pub message: String,
    pub expires_at: Instant,
}

/// A workspace block that can temporarily own the central application surface.
///
/// The enum intentionally starts with the editor only. Future file-tree and plugin-host surfaces
/// can opt into the same workspace policy without teaching the shell about their implementation
/// details or persisting the mode as a sidebar preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspaceBlockTarget {
    Editor,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkspaceBlockFocus {
    active: Option<WorkspaceBlockTarget>,
}

impl WorkspaceBlockFocus {
    #[cfg(test)]
    #[must_use]
    pub fn active(self) -> Option<WorkspaceBlockTarget> {
        self.active
    }

    #[must_use]
    pub fn is_active(self, target: WorkspaceBlockTarget) -> bool {
        self.active == Some(target)
    }

    /// Toggle one workspace block. Repeating the same target restores the normal shell; switching
    /// to another registered target (when more targets exist) transfers focus atomically.
    pub fn toggle(&mut self, target: WorkspaceBlockTarget) -> bool {
        let next = if self.active == Some(target) {
            None
        } else {
            Some(target)
        };
        if self.active == next {
            return false;
        }
        self.active = next;
        true
    }

    /// Drop focus mode if a target's backing surface no longer exists. Each block adapter owns
    /// its own validity check; the workspace policy only owns the one-active-target invariant.
    pub fn clear_if_active(&mut self, target: WorkspaceBlockTarget) -> bool {
        if self.active != Some(target) {
            return false;
        }
        self.active = None;
        true
    }
}

pub struct AppModel {
    pub settings: AppSettings,
    pub sidebar_visible: bool,
    /// The one transient message slot (ADR-0125).
    ///
    /// It replaced `status_message`, which was a second, unbounded slot the bottom bar rendered and
    /// nothing reliably cleared: a trash move or a save announcement stayed there for the rest of
    /// the session. A notice carries `expires_at`, so "does it go away" is a property of the type
    /// rather than of every writer remembering to clear it.
    pub notice: Option<TransientNotice>,
    pub diagnostics: bool,
    pub workspace_block_focus: WorkspaceBlockFocus,
}

impl AppModel {
    pub fn new(settings: AppSettings, diagnostics: bool) -> Self {
        let sidebar_visible = settings.sidebar_visible;
        Self {
            settings,
            sidebar_visible,
            notice: None,
            diagnostics,
            workspace_block_focus: WorkspaceBlockFocus::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_block_focus_toggles_without_mutating_persistent_shell_preferences() {
        let mut focus = WorkspaceBlockFocus::default();
        assert_eq!(focus.active(), None);
        assert!(focus.toggle(WorkspaceBlockTarget::Editor));
        assert!(focus.is_active(WorkspaceBlockTarget::Editor));
        assert!(focus.toggle(WorkspaceBlockTarget::Editor));
        assert_eq!(focus.active(), None);
    }

    #[test]
    fn workspace_block_focus_clears_when_editor_disappears() {
        let mut focus = WorkspaceBlockFocus::default();
        assert!(!focus.clear_if_active(WorkspaceBlockTarget::Editor));
        focus.toggle(WorkspaceBlockTarget::Editor);
        assert!(focus.clear_if_active(WorkspaceBlockTarget::Editor));
        assert_eq!(focus.active(), None);
        assert!(!focus.clear_if_active(WorkspaceBlockTarget::Editor));
    }
}
