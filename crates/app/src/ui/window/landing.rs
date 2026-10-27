//! The landing window — the first screen, the vault manager and its menu.
//!
//! Split out of `window.rs` in iteration 68. The code is moved verbatim; `use super::*` reaches the
//! helpers it already used when it lived in the parent module.

use super::*;
use crate::i18n::tr;
use inkvault_core::vault::{VaultOwner, vault_owner_if_busy};

#[derive(Clone, Debug)]
struct VaultManagerMenuState {
    path: std::path::PathBuf,
    position: Point<Pixels>,
}

/// A vault this process may not open because another process already has it (iteration 95, item 1).
///
/// `owner` is what the holder published: the pid, and the loopback endpoint that can raise its
/// window. A holder that published nothing still makes the vault *busy* — the lock is the authority —
/// so the banner says so and simply offers no switch.
#[derive(Clone, Debug)]
pub struct BusyVault {
    path: std::path::PathBuf,
    owner: VaultOwner,
}

/// Probe `path` and answer the busy state, if any.
///
/// Read-only: the probe takes a shared lock and releases it, and creates nothing. It is called when
/// the landing window is built and when the reader picks a vault, never per frame.
fn busy_vault_at(path: &std::path::Path) -> Option<BusyVault> {
    vault_owner_if_busy(path).map(|owner| BusyVault {
        path: path.to_path_buf(),
        owner,
    })
}

/// The recent vaults another process currently holds.
///
/// Probed once per landing window rather than per frame: each probe is an open plus a shared lock
/// attempt, and a row that asked every frame would spend more time in the filesystem than the window
/// spends painting. The answer is refreshed when the reader actually picks a vault, which is the
/// moment the answer has to be right.
fn probe_recent_vaults(settings: &AppSettings) -> std::collections::HashSet<std::path::PathBuf> {
    settings
        .recent_vaults
        .iter()
        .filter(|path| vault_owner_if_busy(path).is_some())
        .cloned()
        .collect()
}

pub struct LandingWindow {
    settings: AppSettings,
    diagnostics: bool,
    error: Option<String>,
    landing_notice: Option<String>,
    target_workspace: Option<AnyWindowHandle>,
    vault_manager_menu: Option<VaultManagerMenuState>,
    /// The vault the reader just tried to open and could not, because another process holds it.
    busy: Option<BusyVault>,
    /// The recent vaults another process holds, probed once when this window was built.
    busy_recent: std::collections::HashSet<std::path::PathBuf>,
    _theme_appearance_subscription: gpui::Subscription,
}

impl LandingWindow {
    #[must_use]
    pub fn new(settings: AppSettings, diagnostics: bool, window: &Window) -> Self {
        let theme_appearance_subscription = window.observe_window_appearance(|window, cx| {
            theme::on_system_appearance(window.appearance(), cx);
        });
        let busy_recent = probe_recent_vaults(&settings);
        Self {
            settings,
            diagnostics,
            error: None,
            landing_notice: None,
            target_workspace: None,
            vault_manager_menu: None,
            busy: None,
            busy_recent,
            _theme_appearance_subscription: theme_appearance_subscription,
        }
    }

    #[must_use]
    pub fn for_vault_manager(
        settings: AppSettings,
        diagnostics: bool,
        target_workspace: AnyWindowHandle,
        window: &Window,
    ) -> Self {
        let theme_appearance_subscription = window.observe_window_appearance(|window, cx| {
            theme::on_system_appearance(window.appearance(), cx);
        });
        let busy_recent = probe_recent_vaults(&settings);
        Self {
            settings,
            diagnostics,
            error: None,
            landing_notice: None,
            target_workspace: Some(target_workspace),
            vault_manager_menu: None,
            busy: None,
            busy_recent,
            _theme_appearance_subscription: theme_appearance_subscription,
        }
    }

    #[must_use]
    pub fn with_error(
        settings: AppSettings,
        diagnostics: bool,
        error: String,
        window: &Window,
    ) -> Self {
        let theme_appearance_subscription = window.observe_window_appearance(|window, cx| {
            theme::on_system_appearance(window.appearance(), cx);
        });
        let busy_recent = probe_recent_vaults(&settings);
        Self {
            settings,
            diagnostics,
            error: Some(error),
            landing_notice: None,
            target_workspace: None,
            vault_manager_menu: None,
            busy: None,
            busy_recent,
            _theme_appearance_subscription: theme_appearance_subscription,
        }
    }

    /// Mark the vault this window was opened *for* as busy, when that is why it was refused.
    ///
    /// The cold start asks for the last vault and lands here when it fails; the message it carries is
    /// a string by then, so the landing asks the same question itself rather than parsing it. A path
    /// that is free answers `None` and the ordinary error stays on screen.
    #[must_use]
    pub fn with_busy_vault(mut self, path: Option<std::path::PathBuf>) -> Self {
        self.busy = path.as_deref().and_then(busy_vault_at);
        self
    }

    /// Ask the holder of `busy`'s vault to come forward, and close this window when it agrees.
    ///
    /// The close is conditional on the acknowledgement on purpose: a request that timed out must
    /// leave the landing on screen, because closing it would leave the reader with no window at all.
    fn switch_to_holder(
        &mut self,
        busy: BusyVault,
        source_window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        if !busy.owner.can_activate() {
            self.landing_notice = Some(
                tr(
                    "That window was opened by an older InkVault build that cannot be asked to come forward. Close it there and open this vault again.",
                )
                .into(),
            );
            cx.notify();
            return;
        }
        cx.spawn(async move |this, cx| {
            let path = busy.path.clone();
            let owner = busy.owner.clone();
            let acknowledged =
                gpui::background_executor()
                    .spawn(async move { crate::activation::request_activation(&owner, &path) })
                    .await;
            if acknowledged {
                let _ = source_window.update(cx, |_, window, _| window.remove_window());
            } else {
                let _ = this.update(cx, |landing, cx| {
                    landing.landing_notice = Some(
                        tr(
                            "The other InkVault window did not answer. Close it there and open this vault again.",
                        )
                        .into(),
                    );
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// The banner that replaces an ordinary open when another process holds the vault.
    ///
    /// It is a *state*, not an error toast: the reader did nothing wrong, the vault is simply in use,
    /// and the useful action is a button rather than a message to dismiss. The switch button is drawn
    /// only when the holder published an endpoint — a button that cannot work is worse than a
    /// sentence that says why.
    fn render_busy_banner(
        &self,
        busy: &BusyVault,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let name = busy
            .path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("Vault")
            .to_owned();
        let source_window = window.window_handle();
        let switch_busy = busy.clone();
        let can_switch = busy.owner.can_activate();
        let mut banner = div()
            .mt_4()
            .w_full()
            .max_w(rems(680.0 / 16.0))
            .p_4()
            .rounded_md()
            .bg(BG_SELECTED)
            .border_1()
            .border_color(BORDER)
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_size(ui_text_px(&self.settings, 14.0))
                    .text_color(TEXT)
                    .child(tr("This vault is open in another InkVault window")),
            )
            .child(
                div()
                    .text_size(ui_text_px(&self.settings, 11.0))
                    .text_color(TEXT_MUTED)
                    .child(name),
            )
            .child(
                div()
                    .text_size(ui_text_px(&self.settings, 12.0))
                    .line_height(ui_text_px(&self.settings, 18.0))
                    .text_color(TEXT_MUTED)
                    .child(tr(
                        "Opening it here as well would let two windows write the same notes and settings. Switch to the window that already has it.",
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when(can_switch, |row| {
                        row.child(
                            div()
                                .id("landing-switch-to-holder")
                                .h(rems(34.0 / 16.0))
                                .px_4()
                                .rounded_md()
                                .bg(ACCENT)
                                .border_1()
                                .border_color(ACCENT)
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_size(ui_text_px(&self.settings, 12.0))
                                .text_color(TEXT)
                                .on_click(cx.listener(move |this, _, _window, cx| {
                                    this.switch_to_holder(switch_busy.clone(), source_window, cx);
                                }))
                                .child(tr("Switch to that window")),
                        )
                    })
                    .child(
                        div()
                            .id("landing-busy-choose-another")
                            .h(rems(34.0 / 16.0))
                            .px_4()
                            .rounded_md()
                            .bg(BG_TAB)
                            .border_1()
                            .border_color(BORDER)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .text_size(ui_text_px(&self.settings, 12.0))
                            .text_color(TEXT)
                            .hover(|style| style.bg(BG_HOVER))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.busy = None;
                                cx.notify();
                            }))
                            .child(tr("Dismiss")),
                    ),
            );
        if !can_switch {
            banner = banner.child(
                div()
                    .text_size(ui_text_px(&self.settings, 10.5))
                    .text_color(TEXT_MUTED)
                    .child(tr(
                        "That window cannot be asked to come forward; close it there and open this vault again.",
                    )),
            );
        }
        banner
    }

    fn open_path(
        &mut self,
        path: std::path::PathBuf,
        source_window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        // The one question that has to be asked before anything is opened (iteration 95, item 1).
        // Two windows over one vault is two writers over one database; the lock would refuse the
        // open a moment later, but by then the reader would have been shown an error instead of the
        // window that already has their notes.
        if let Some(busy) = busy_vault_at(&path) {
            self.error = None;
            self.landing_notice = None;
            self.busy = Some(busy);
            self.busy_recent.insert(path);
            cx.notify();
            return;
        }
        self.busy = None;
        if let Some(target) = self.target_workspace {
            let Some(target) = target.downcast::<WorkspaceWindow>() else {
                self.error = Some(
                    tr("The workspace that opened this manager is no longer available.").into(),
                );
                cx.notify();
                return;
            };
            cx.spawn(async move |this, cx| {
                let requested = target.update(cx, move |workspace, window, cx| {
                    workspace.request_vault_switch(path, window.window_handle(), cx);
                });
                if requested.is_ok() {
                    let _ = source_window.update(cx, |_, window, _| window.remove_window());
                } else {
                    let _ = this.update(cx, |landing, cx| {
                        landing.error = Some(
                            tr("The workspace that opened this manager is no longer available.")
                                .into(),
                        );
                        cx.notify();
                    });
                }
            })
            .detach();
            return;
        }

        let settings = self.settings.clone();
        let diagnostics = self.diagnostics;
        let task = gpui::background_executor()
            .spawn(async move { bootstrap::prepare_workspace(path, false) });
        cx.spawn(async move |this, cx| match task.await {
            Ok(init) => {
                let replaced = source_window.update(cx, move |_, window, app| {
                    window.replace_root(app, move |window, cx| {
                        WorkspaceWindow::new(init, AppModel::new(settings, diagnostics), window, cx)
                    });
                });
                if let Err(error) = replaced {
                    let _ = this.update(cx, |landing, cx| {
                        landing.error =
                            Some(format!("Could not replace the vault window: {error}"));
                        cx.notify();
                    });
                }
            }
            Err(message) => {
                let _ = this.update(cx, |landing, cx| {
                    landing.error = Some(message);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn open_vault(&mut self, _: &gpui::ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(vault_prompt_options());
        let source_window = window.window_handle();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |landing, cx| landing.open_path(path, source_window, cx));
            }
        })
        .detach();
    }

    fn open_system_external_vault(
        &mut self,
        _: &gpui::ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match external_workspace_root() {
            Ok(path) => self.open_path(path, window.window_handle(), cx),
            Err(error) => {
                self.error = Some(error.to_string());
                cx.notify();
            }
        }
    }

    fn open_path_in_new_window(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        self.vault_manager_menu = None;
        let settings = self.settings.clone();
        let diagnostics = self.diagnostics;
        cx.spawn(async move |_, cx| {
            let _ = cx.update(|app| {
                bootstrap::prepare_and_open_auxiliary(path, settings, diagnostics, false, app);
            });
        })
        .detach();
        cx.notify();
    }

    fn remove_recent_vault(&mut self, path: &std::path::Path, cx: &mut Context<Self>) {
        self.settings.forget_vault(path);
        if let Some(target) = self
            .target_workspace
            .and_then(|handle| handle.downcast::<WorkspaceWindow>())
        {
            let path = path.to_path_buf();
            let _ = target.update(cx, move |workspace, _, _| {
                workspace.app.settings.forget_vault(&path);
            });
        }
        if let Err(error) = save_settings(&self.settings) {
            self.error = Some(format!("Could not update recent vaults: {error}"));
        }
        self.vault_manager_menu = None;
        cx.notify();
    }

    fn render_vault_manager_context_menu(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(menu) = self.vault_manager_menu.clone() else {
            return div().id("vault-manager-context-menu-empty");
        };
        let zoom = self.settings.ui_zoom;
        let width = 220.0 * zoom;
        let height = 108.0 * zoom;
        let edge = 8.0 * zoom;
        let viewport = window.viewport_size();
        let max_left = (f32::from(viewport.width) - width - edge).max(edge);
        let max_top = (f32::from(viewport.height) - height - edge).max(edge);
        let left = (f32::from(menu.position.x) - width).clamp(edge, max_left);
        let top = f32::from(menu.position.y).clamp(edge, max_top);
        let item = |id: &'static str| {
            div()
                .id(id)
                .h(rems(34.0 / 16.0))
                .w_full()
                .px_3()
                .rounded_sm()
                .flex()
                .items_center()
                .cursor_pointer()
                .text_size(ui_text_px(&self.settings, 12.0))
                .text_color(TEXT_CHROME)
                .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
        };

        let open_path = menu.path.clone();
        let reveal_path = menu.path.clone();
        let remove_path = menu.path.clone();
        div()
            .id("vault-manager-context-menu")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(rems(220.0 / 16.0))
            .p_1()
            .rounded_md()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .shadow_lg()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                if this.vault_manager_menu.take().is_some() {
                    cx.notify();
                }
            }))
            .child(
                item("vault-context-open-window")
                    .child(tr("Open in New Window"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_path_in_new_window(open_path.clone(), cx);
                    })),
            )
            .child(
                item("vault-context-reveal")
                    .child(tr("Reveal in File Manager"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.vault_manager_menu = None;
                        cx.reveal_path(&reveal_path);
                        cx.notify();
                    })),
            )
            .child(
                item("vault-context-remove")
                    .text_color(ERROR)
                    .child(tr("Remove from list"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.remove_recent_vault(&remove_path, cx);
                    })),
            )
    }

    fn show_sync_mock(&mut self, cx: &mut Context<Self>) {
        self.landing_notice =
            Some(tr("InkVault Sync is planned; local vaults are available now.").into());
        cx.notify();
    }

    fn show_language_mock(&mut self, cx: &mut Context<Self>) {
        self.landing_notice = Some(
            tr("Language switching is not wired yet. UI remains in the current locale.").into(),
        );
        cx.notify();
    }

    fn render_recent_vaults(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut recent = div().flex().flex_col().gap_1();
        if self.settings.recent_vaults.is_empty() {
            recent = recent.child(
                div()
                    .px_3()
                    .py_3()
                    .text_size(ui_text_px(&self.settings, 12.0))
                    .text_color(TEXT_MUTED)
                    .child(tr("Previously opened vaults will appear here.")),
            );
        } else {
            for (index, path) in self.settings.recent_vaults.iter().cloned().enumerate() {
                let name = path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("Vault")
                    .to_owned();
                let display_path = path.to_string_lossy().to_string();
                let open_path = path.clone();
                let menu_path = path.clone();
                let open_elsewhere = self.busy_recent.contains(&path);
                recent = recent.child(
                    div()
                        .id(SharedString::from(format!("landing-recent-vault-{index}")))
                        .mx_2()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|style| style.bg(BG_HOVER))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_path(open_path.clone(), window.window_handle(), cx);
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .min_w(rems(0.0 / 16.0))
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w(rems(0.0 / 16.0))
                                                .overflow_hidden()
                                                .text_size(ui_text_px(&self.settings, 14.0))
                                                .text_color(TEXT)
                                                .whitespace_nowrap()
                                                .child(name),
                                        )
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w(rems(0.0 / 16.0))
                                                .overflow_hidden()
                                                .text_size(ui_text_px(&self.settings, 10.5))
                                                .text_color(TEXT_MUTED)
                                                .whitespace_nowrap()
                                                .child(display_path),
                                        )
                                        // A row the reader cannot open here, because another
                                        // window has it (iteration 95, item 1). The label is the
                                        // whole reason the row is still clickable: clicking it
                                        // offers the switch rather than a failure.
                                        .when(open_elsewhere, |column| {
                                            column.child(
                                                div()
                                                    .w_full()
                                                    .min_w(rems(0.0 / 16.0))
                                                    .overflow_hidden()
                                                    .text_size(ui_text_px(&self.settings, 10.0))
                                                    .text_color(ACCENT)
                                                    .whitespace_nowrap()
                                                    .child(tr("Open in another window")),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!(
                                            "landing-vault-menu-{index}"
                                        )))
                                        .ml_2()
                                        .size(rems(30.0 / 16.0))
                                        .flex_none()
                                        .rounded_sm()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(ui_text_px(&self.settings, 18.0))
                                        .text_color(TEXT_MUTED)
                                        .cursor_pointer()
                                        .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(
                                                move |this, event: &MouseDownEvent, _, cx| {
                                                    cx.stop_propagation();
                                                    this.vault_manager_menu =
                                                        Some(VaultManagerMenuState {
                                                            path: menu_path.clone(),
                                                            position: event.position,
                                                        });
                                                    cx.notify();
                                                },
                                            ),
                                        )
                                        .child("•••"),
                                ),
                        ),
                );
            }
        }
        recent
    }

    fn landing_action_row(
        settings: &AppSettings,
        title: &'static str,
        description: &'static str,
        button_label: &'static str,
        button_id: &'static str,
        primary: bool,
        listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> gpui::Div {
        let mut button = div()
            .id(button_id)
            .w(rems(148.0 / 16.0))
            .h(rems(42.0 / 16.0))
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(BORDER)
            .cursor_pointer()
            .text_size(ui_text_px(settings, 13.0))
            .text_color(TEXT)
            .hover(|style| style.bg(BG_HOVER))
            .on_click(listener)
            .child(button_label);
        if primary {
            button = button.bg(ACCENT).border_color(ACCENT);
        } else {
            button = button.bg(BG_SELECTED);
        }
        div()
            .min_h(rems(92.0 / 16.0))
            .px_5()
            .py_4()
            .flex()
            .items_center()
            .justify_between()
            .gap_5()
            .child(
                div()
                    .min_w(rems(0.0 / 16.0))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(ui_text_px(settings, 14.0))
                            .text_color(TEXT)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(settings, 12.0))
                            .line_height(ui_text_px(settings, 18.0))
                            .text_color(TEXT_MUTED)
                            .child(description),
                    ),
            )
            .child(button)
    }
}

impl Render for LandingWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        theme::sync_selection_color_tokens(cx, &self.settings.theme);
        window.set_rem_size(px(BASE_REM_SIZE * self.settings.ui_zoom));
        // The blank header each column leaves for the system's own window controls, which exist on
        // the app's pixels only in windowed macOS (iteration 93, item 6). See `landing_top_insets`.
        let top_insets = landing_top_insets(window_control_arrangement(), window.is_fullscreen());
        let recent = self.render_recent_vaults(cx);
        let vault_context_menu = self.render_vault_manager_context_menu(window, cx);
        let open = Self::landing_action_row(
            &self.settings,
            tr("Open folder as Vault"),
            tr("Choose a folder that contains Markdown files."),
            tr("Open"),
            "landing-open-vault",
            false,
            cx.listener(Self::open_vault),
        );
        let create = Self::landing_action_row(
            &self.settings,
            tr("Create a new Vault"),
            tr(
                "Choose or create a folder in the system file manager; InkVault will initialize it as a vault.",
            ),
            tr("Create"),
            "landing-create-vault",
            true,
            cx.listener(Self::open_vault),
        );
        let temporary = Self::landing_action_row(
            &self.settings,
            tr("Temporary files"),
            tr(
                "Open InkVault's managed system Vault for external files and durable unsaved mirrors.",
            ),
            tr("Open"),
            "landing-open-temporary-vault",
            false,
            cx.listener(Self::open_system_external_vault),
        );
        let sync = Self::landing_action_row(
            &self.settings,
            tr("Connect InkVault Sync"),
            tr("Cloud synchronization will be connected in a later product stage."),
            tr("Sign in"),
            "landing-sync",
            false,
            cx.listener(|this, _, _, cx| this.show_sync_mock(cx)),
        );

        div()
            .relative()
            .size_full()
            .bg(BG_ROOT)
            .font_family(self.settings.ui_font_family.clone())
            .text_size(px(self.settings.ui_font_size * self.settings.ui_zoom))
            .text_color(TEXT)
            .flex()
            .child(
                div()
                    .w(rems(350.0 / 16.0))
                    .h_full()
                    .flex_none()
                    .bg(BG_SIDEBAR)
                    .border_r_1()
                    .border_color(BORDER)
                    .pt(rems(top_insets.sidebar / 16.0))
                    .pb_4()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .px_5()
                            .pb_3()
                            .text_size(ui_text_px(&self.settings, 12.0))
                            .text_color(TEXT_MUTED)
                            .child(tr("Recent Vaults")),
                    )
                    .child(
                        div()
                            .id("landing-recent-scroll")
                            .flex_1()
                            .overflow_y_scroll()
                            .child(recent),
                    )
                    .child(
                        div()
                            .mx_4()
                            .pt_3()
                            .border_t_1()
                            .border_color(BORDER)
                            .text_size(ui_text_px(&self.settings, 10.5))
                            .text_color(TEXT_MUTED)
                            .child(tr("Local vaults stay on this device unless you connect a sync provider.")),
                    ),
            )
            .child(
                div()
                    .id("landing-main-scroll")
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .h_full()
                    .pt(rems(top_insets.main / 16.0))
                    .pb(rems(40.0 / 16.0))
                    .px(rems(54.0 / 16.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(img(SharedString::from("icons/InkVault.png")).size(rems(92.0 / 16.0)))
                            .child(
                                div()
                                    .mt_1()
                                    .text_size(ui_text_px(&self.settings, 34.0))
                                    .text_color(TEXT)
                                    .child("InkVault"),
                            )
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.settings, 13.0))
                                    .text_color(TEXT_MUTED)
                                    .child(format!("Version {}", env!("CARGO_PKG_VERSION"))),
                            ),
                    )
                    .child(
                        div()
                            .mt(rems(42.0 / 16.0))
                            .w_full()
                            .max_w(rems(680.0 / 16.0))
                            .rounded_xl()
                            .bg(BG_SELECTED)
                            .border_1()
                            .border_color(BORDER)
                            .overflow_hidden()
                            .child(create)
                            .child(div().mx_5().h(rems(1.0 / 16.0)).bg(BORDER))
                            .child(open)
                            .child(div().mx_5().h(rems(1.0 / 16.0)).bg(BORDER))
                            .child(temporary)
                            .child(div().mx_5().h(rems(1.0 / 16.0)).bg(BORDER))
                            .child(sync)
                            .child(div().mx_5().h(rems(1.0 / 16.0)).bg(BORDER))
                            .child(
                                div()
                                    .min_h(rems(74.0 / 16.0))
                                    .px_5()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_color(TEXT_MUTED)
                                            .child("?")
                                            .child(tr("Language")),
                                    )
                                    .child(
                                        div()
                                            .id("landing-language")
                                            .w(rems(190.0 / 16.0))
                                            .h(rems(38.0 / 16.0))
                                            .px_3()
                                            .rounded_md()
                                            .bg(BG_TAB)
                                            .border_1()
                                            .border_color(BORDER)
                                            .cursor_pointer()
                                            .hover(|style| style.bg(BG_HOVER))
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.show_language_mock(cx)
                                            }))
                                            .child(tr("System"))
                                            .child("⌄"),
                                    ),
                            ),
                    )
                    .when_some(self.busy.clone(), |this, busy| {
                        this.child(self.render_busy_banner(&busy, window, cx))
                    })
                    .when_some(self.error.clone(), |this, error| {
                        this.child(
                            div()
                                .mt_4()
                                .w_full()
                                .max_w(rems(680.0 / 16.0))
                                .p_3()
                                .rounded_md()
                                .bg(ERROR.with_alpha(0.26))
                                .text_color(ERROR)
                                .child(error),
                        )
                    })
                    .when_some(self.landing_notice.clone(), |this, notice| {
                        this.child(
                            div()
                                .mt_3()
                                .w_full()
                                .max_w(rems(680.0 / 16.0))
                                .p_3()
                                .rounded_md()
                                .bg(BG_TAB)
                                .border_1()
                                .border_color(BORDER)
                                .text_size(ui_text_px(&self.settings, 11.5))
                                .text_color(TEXT_MUTED)
                                .child(notice),
                        )
                    }),
            )
            .child(vault_context_menu)
            .when_some(floating_windows_caption(window), |root, caption| {
                root.child(caption)
            })
    }
}
