//! The About surface (iteration 104, item 2).
//!
//! The reader's rule: the version belongs **inside** the program, not in the status bar. One renderer
//! answers for both entries — the Settings → About section and the small standalone window the
//! application menu's `About InkVault` opens — so the two cannot disagree about which build is
//! running. The macOS menu item is the platform-native way to ask; Windows and Linux reach the same
//! content through Settings.
//!
//! Everything on this panel is a compile-time fact from [`crate::version`]: the joined version, the
//! release, the iteration, Cargo's profile, the target triple, the commit the release workflow
//! stamped, and the Cargo features that were compiled in. No vault, setting, or clock is read, so two
//! runs of one binary cannot print two different answers.

use super::*;

/// One labelled line of build information.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AboutFact {
    /// The row's name, already translated.
    pub label: &'static str,
    /// The value, already formatted for display.
    pub value: String,
}

/// The About panel's rows, in reading order.
///
/// A function rather than a constant because the labels are message ids and the values are formatted,
/// and a test reads the same function the panel paints.
pub(super) fn about_facts() -> Vec<AboutFact> {
    let info = crate::version::build_info();
    let features = crate::version::build_features();
    let features = if features.is_empty() {
        tr("none").to_owned()
    } else {
        features.join(", ")
    };
    let modules = crate::version::build_modules();
    let modules = if modules.is_empty() {
        tr("none").to_owned()
    } else {
        modules.join(", ")
    };
    vec![
        AboutFact {
            label: tr("Version"),
            value: info.version.to_owned(),
        },
        AboutFact {
            label: tr("Release"),
            value: info.release.to_owned(),
        },
        AboutFact {
            label: tr("Build date"),
            value: info.build_date.to_owned(),
        },
        AboutFact {
            label: tr("Build"),
            value: format!("{} · {}", info.profile, info.target),
        },
        AboutFact {
            label: tr("Platform"),
            value: format!("{} · {}", std::env::consts::OS, std::env::consts::ARCH),
        },
        AboutFact {
            label: tr("Commit"),
            value: info.commit.to_owned(),
        },
        AboutFact {
            label: tr("Modules"),
            value: modules,
        },
        AboutFact {
            label: tr("Build features"),
            value: features,
        },
    ]
}

/// The facts card, shared by the Settings section and the standalone window.
pub(super) fn about_card(settings: &AppSettings) -> gpui::Div {
    let mut card = div()
        .w_full()
        .rounded_lg()
        .bg(BG_TAB)
        .border_1()
        .border_color(BORDER)
        .px_5();
    for (index, fact) in about_facts().into_iter().enumerate() {
        if index > 0 {
            card = card.child(div().h(rems(1.0 / 16.0)).bg(BORDER));
        }
        card = card.child(
            div()
                .min_h(rems(44.0 / 16.0))
                .py_2()
                .flex()
                .items_center()
                .justify_between()
                .gap_5()
                .child(
                    div()
                        .flex_none()
                        .text_size(ui_text_px(settings, 12.0))
                        .text_color(TEXT)
                        .child(fact.label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(rems(0.0 / 16.0))
                        .text_size(ui_text_px(settings, 11.5))
                        .text_color(TEXT_MUTED)
                        .text_right()
                        .child(fact.value),
                ),
        );
    }
    card
}

/// The product line above the facts: what this program is, in one sentence.
pub(super) fn about_heading(settings: &AppSettings) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_size(ui_text_px(settings, 20.0))
                .text_color(TEXT)
                .child(tr("InkVault")),
        )
        .child(
            div()
                .text_size(ui_text_px(settings, 12.5))
                .text_color(TEXT)
                .child(crate::version::version()),
        )
        .child(
            div()
                .text_size(ui_text_px(settings, 11.5))
                .text_color(TEXT_MUTED)
                .child(tr("Local-first Markdown vault editor with Git history, plugins and encrypted vaults.")),
        )
}

/// The whole About body: heading plus facts. Used by the standalone window.
pub(super) fn about_body(settings: &AppSettings) -> gpui::Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_5()
        .child(about_heading(settings))
        .child(about_card(settings))
}

/// The application menu's About window.
///
/// Deliberately a separate OS window rather than a modal over the editor: it is what macOS's
/// application menu means by About, it survives the editor being busy, and it is the one surface that
/// can be screenshotted for a bug report without the vault in the picture. One window at a time — a
/// second request brings the existing one forward instead of stacking copies (the same rule the
/// activation endpoint applies to the main window).
pub(crate) struct AboutWindow {
    settings: AppSettings,
}

impl AboutWindow {
    pub(super) fn new(settings: AppSettings, _cx: &mut Context<Self>) -> Self {
        Self { settings }
    }
}

/// The one About window this process has, if it has one.
fn window_cell() -> &'static std::sync::Mutex<Option<gpui::AnyWindowHandle>> {
    static WINDOW: std::sync::OnceLock<std::sync::Mutex<Option<gpui::AnyWindowHandle>>> =
        std::sync::OnceLock::new();
    WINDOW.get_or_init(|| std::sync::Mutex::new(None))
}

/// Bring the existing About window forward. `false` when there is none to bring.
fn focus_existing(cx: &mut App) -> bool {
    let mut guard = window_cell()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(handle) = *guard else {
        return false;
    };
    match handle.update(cx, |_, window, _| window.activate_window()) {
        Ok(()) => {
            cx.activate(true);
            true
        }
        // The window was closed while the handle was remembered. Dropping it here is the whole
        // cleanup: the next request opens a fresh one instead of failing forever.
        Err(_) => {
            *guard = None;
            false
        }
    }
}

/// Open the About window, or bring the one already open forward.
///
/// A `pub(crate)` entry point next to the renderer it shows, so `bootstrap` and the two settings
/// surfaces ask for "the About window" rather than assembling one each in their own way.
pub(crate) fn open(settings: AppSettings, cx: &mut App) {
    if focus_existing(cx) {
        return;
    }
    let bounds = Bounds::centered(None, size(px(460.0), px(540.0)), cx);
    let mut options = crate::bootstrap::about_window_options(bounds, cx);
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(tr("About InkVault").into());
    }
    let zoom = settings.ui_zoom;
    cx.open_window(options, move |window, cx| {
        window.set_rem_size(px(BASE_REM_SIZE * zoom));
        *window_cell()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(window.window_handle());
        cx.new(|cx| AboutWindow::new(settings.clone(), cx))
    })
    .detach_and_log_err(cx);
}

impl Render for AboutWindow {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(px(BASE_REM_SIZE * self.settings.ui_zoom));
        window.set_window_title(tr("About InkVault"));
        div()
            .size_full()
            .bg(BG_ROOT)
            .font_family(self.settings.ui_font_family.clone())
            .p_5()
            .flex()
            .flex_col()
            .child(about_body(&self.settings))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The panel names the running build, not a remembered one. Every value is re-derived here from
    /// the same compile-time facts `version.rs` exposes, which is what catches a row that was wired to
    /// the wrong field.
    #[test]
    fn the_about_panel_names_the_running_build() {
        let info = crate::version::build_info();
        let facts = about_facts();
        let value = |label: &str| {
            facts
                .iter()
                .find(|fact| fact.label == label)
                .map(|fact| fact.value.clone())
                .unwrap_or_else(|| panic!("the About panel has no {label} row"))
        };
        assert_eq!(value(tr("Version")), crate::version::version());
        assert_eq!(value(tr("Commit")), info.commit);
        assert!(
            value(tr("Build")).contains(info.profile) && value(tr("Build")).contains(info.target),
            "the Build row must name the profile and the target"
        );
        assert_eq!(
            value(tr("Platform")),
            format!("{} · {}", std::env::consts::OS, std::env::consts::ARCH)
        );
        assert_eq!(value(tr("Build date")), info.build_date);
        assert!(
            value(tr("Modules")).contains("git-history")
                && value(tr("Modules")).contains("full-text-search"),
            "the Modules row must name the compiled-in subsystems"
        );
        assert!(
            value(tr("Release")).contains(info.release),
            "the Release row must carry the release number"
        );
        assert_eq!(
            value(tr("Build features")),
            crate::version::build_features().join(", ")
        );
        // A missing row is not a blank line: every fact has a label and a value, and the version is
        // the first thing a reader looks for.
        assert!(facts.iter().all(|fact| !fact.label.is_empty()));
        assert_eq!(facts.first().map(|fact| fact.label), Some(tr("Version")));
    }

    /// The version *is* the release under the patch-is-iteration scheme, so the two rows agree and
    /// neither repeats "iteration N" after the number (iteration 119, ADR-0278).
    #[test]
    fn the_release_row_is_the_version_without_a_repeated_iteration() {
        let info = crate::version::build_info();
        let facts = about_facts();
        let release = facts
            .iter()
            .find(|fact| fact.label == tr("Release"))
            .expect("a Release row")
            .value
            .clone();
        assert_eq!(release, info.release);
        assert_eq!(release, info.version);
        assert!(
            !release.contains("iteration"),
            "the version already ends in the iteration: {release}"
        );
    }
}
