use inkvault_core::session::AppSettings;

pub struct AppModel {
    pub settings: AppSettings,
    pub sidebar_visible: bool,
    pub status_message: Option<String>,
    pub diagnostics: bool,
}

impl AppModel {
    pub fn new(settings: AppSettings, diagnostics: bool) -> Self {
        Self { settings, sidebar_visible: true, status_message: None, diagnostics }
    }
}
