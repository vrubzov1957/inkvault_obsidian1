use inkvault_core::session::AppSettings;
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct TransientNotice {
    pub message: String,
    pub expires_at: Instant,
}

pub struct AppModel {
    pub settings: AppSettings,
    pub sidebar_visible: bool,
    pub status_message: Option<String>,
    pub notice: Option<TransientNotice>,
    pub diagnostics: bool,
}

impl AppModel {
    pub fn new(settings: AppSettings, diagnostics: bool) -> Self {
        let sidebar_visible = settings.sidebar_visible;
        Self {
            settings,
            sidebar_visible,
            status_message: None,
            notice: None,
            diagnostics,
        }
    }
}
