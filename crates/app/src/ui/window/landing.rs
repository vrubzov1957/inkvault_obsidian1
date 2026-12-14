//! The landing window — the first screen, the vault manager and its menu.
//!
//! Split out of `window.rs` in iteration 68. The code is moved verbatim; `use super::*` reaches the
//! helpers it already used when it lived in the parent module.

use super::encrypted_ui::{SecretLine, dialog_button, modal_backdrop, modal_panel};
use super::*;
use crate::i18n::{tr, tr_args};
use inkvault_core::vault::{VaultOwner, vault_owner_if_busy};

#[derive(Clone, Debug)]
struct VaultManagerMenuState {
    path: std::path::PathBuf,
    position: Point<Pixels>,
}

/// Which line of the create-protected-vault form owns the caret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CreateField {
    Name,
    Passphrase,
    Confirmation,
}

/// The glyph a password line paints once per character of its value.
///
/// It is three UTF-8 bytes wide, so any offset measured in it is a byte offset that has to be
/// multiplied by this string's length — not the character count the mask is built from. Both the
/// mask and the caret read this constant, so the two cannot drift apart (ADR-0213).
const MASKED_GLYPH: &str = "•";

/// The "Create protected vault" wizard (handbook §11.1 and §11.2).
///
/// One form rather than a stepper: everything the handbook asks the reader to commit to — parent
/// folder, name, password, confirmation and the irreversible-password acknowledgement — is on
/// screen at once, so the whole choice is visible before anything is written to disk. Nothing is
/// created until the reader presses Create, which means cancelling writes nothing at all and needs
/// no cleanup of its own.
struct CreateEncryptedState {
    /// The folder the `Name.inkvault` container is created in. Picked from the system dialog, so it
    /// is a path the platform chose rather than a string the app has to reinterpret.
    parent: Option<std::path::PathBuf>,
    /// The container's name without the suffix; bootstrap appends `.inkvault`.
    name: SecretLine,
    passphrase: SecretLine,
    confirmation: SecretLine,
    /// The line the caret is in. The form opens with the name line selected.
    field: CreateField,
    /// Whether the lost-password warning has been acknowledged. Create stays disabled until it is.
    acknowledged: bool,
    /// The bounds of the line that owns the caret, captured when it paints. The platform asks for
    /// them to place the caret a click asked for and to position the IME candidate window.
    bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    busy: bool,
    error: Option<String>,
}

impl CreateEncryptedState {
    fn new() -> Self {
        Self {
            parent: None,
            name: SecretLine::new(),
            passphrase: SecretLine::new(),
            confirmation: SecretLine::new(),
            field: CreateField::Name,
            acknowledged: false,
            bounds: Rc::new(RefCell::new(None)),
            busy: false,
            error: None,
        }
    }

    fn active(&self) -> &SecretLine {
        match self.field {
            CreateField::Name => &self.name,
            CreateField::Passphrase => &self.passphrase,
            CreateField::Confirmation => &self.confirmation,
        }
    }

    fn active_mut(&mut self) -> &mut SecretLine {
        match self.field {
            CreateField::Name => &mut self.name,
            CreateField::Passphrase => &mut self.passphrase,
            CreateField::Confirmation => &mut self.confirmation,
        }
    }

    fn line(&self, field: CreateField) -> &SecretLine {
        match field {
            CreateField::Name => &self.name,
            CreateField::Passphrase => &self.passphrase,
            CreateField::Confirmation => &self.confirmation,
        }
    }

    /// Where `field`'s caret falls in the run that line **paints**.
    ///
    /// Two lines paint their value as typed and two paint one `•` per character, so the caret has to
    /// be mapped through characters rather than bytes: an astral character is two UTF-16 code units
    /// and four UTF-8 bytes in the text, and one `•` (and one caret position) in the mask. `masked`
    /// says which of the two spaces the answer is measured in, and the answer is a byte offset into
    /// the string the renderer actually draws — for a masked line that means the character count
    /// times [`MASKED_GLYPH`]'s width, because a `•` is three bytes and not one.
    fn caret_byte_in_run(&self, field: CreateField, masked: bool) -> usize {
        let line = self.line(field);
        let caret_utf16 = {
            let selection = line.selection();
            if line.selection_reversed() {
                selection.start
            } else {
                selection.end
            }
        };
        let caret_byte = utf8_offset_for_utf16_in_str(line.as_str(), caret_utf16, false);
        if masked {
            line.as_str()[..caret_byte].chars().count() * MASKED_GLYPH.len()
        } else {
            caret_byte
        }
    }

    /// Why the form cannot be submitted, or `None` when it can.
    ///
    /// The 20-code-point minimum and the generic messages are the ones the provider itself enforces
    /// (`bootstrap::create_encrypted_workspace`), checked here so the reader is told *before* a
    /// scrypt derivation runs rather than after it fails.
    fn validation_error(&self) -> Option<String> {
        if self.parent.is_none() {
            return Some(tr("Choose a folder for the new vault.").into());
        }
        if self.name.as_str().trim().is_empty() {
            return Some(tr("Enter a name for the new vault.").into());
        }
        if self.passphrase.as_str().chars().count() < 20 {
            return Some(tr("Use at least 20 characters for a new vault password.").into());
        }
        if self.passphrase.as_str() != self.confirmation.as_str() {
            return Some(tr("The password and confirmation do not match.").into());
        }
        if !self.acknowledged {
            return Some(tr("Confirm that a lost password cannot be recovered.").into());
        }
        None
    }

    /// Whether Create may be pressed at all: the form is filled in, validated and not working.
    fn ready_to_create(&self) -> bool {
        self.parent.is_some()
            && !self.name.as_str().trim().is_empty()
            && self.passphrase.as_str().chars().count() >= 20
            && self.passphrase.as_str() == self.confirmation.as_str()
            && self.acknowledged
            && !self.busy
    }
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
    /// The create-protected-vault wizard, while it is open.
    create_encrypted: Option<CreateEncryptedState>,
    /// Whether the wizard's caret is in the visible half of its blink, and whether a blink loop is
    /// already running.
    ///
    /// Two flags because the loop owns the phase: a second loop would toggle against the first and
    /// the caret would flicker at twice the rate. The same pair the Settings font filter keeps.
    create_caret_visible: bool,
    create_caret_blink_running: bool,
    /// The wizard's focus handle. Text input only exists while a surface tracks a handle *and* the
    /// window holds focus on it, and the landing screen has no editor to borrow one from — this is
    /// also why the handle is created lazily: the constructors take no `Context`.
    focus_handle: Option<FocusHandle>,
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
            create_encrypted: None,
            create_caret_visible: true,
            create_caret_blink_running: false,
            focus_handle: None,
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
            create_encrypted: None,
            create_caret_visible: true,
            create_caret_blink_running: false,
            focus_handle: None,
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
            create_encrypted: None,
            create_caret_visible: true,
            create_caret_blink_running: false,
            focus_handle: None,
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
                cx.background_executor()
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
                // A choice made in the manager adds a window (iteration 112, item 8). The manager
                // is the "open a vault" surface, not a switcher for the workspace it was opened
                // from, and the reader expects the notes they left to still be there.
                let requested = target.update(cx, move |workspace, _window, cx| {
                    workspace.request_vault_in_new_window(path, cx);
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
        let task = cx
            .background_executor()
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
                        landing.error = Some(tr_args(
                            "Could not replace the vault window: {error}",
                            &[("error", &error.to_string())],
                        ));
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

    /// The landing screen's focus handle, created on first use (see the field's own doc).
    fn ensure_focus_handle(&mut self, cx: &Context<Self>) -> FocusHandle {
        if let Some(handle) = self.focus_handle.clone() {
            return handle;
        }
        let handle = cx.focus_handle();
        self.focus_handle = Some(handle.clone());
        handle
    }

    /// Open the create-protected-vault wizard and give it the keyboard.
    fn open_create_encrypted(
        &mut self,
        _: &gpui::ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.error = None;
        self.landing_notice = None;
        self.create_encrypted = Some(CreateEncryptedState::new());
        self.restart_create_caret_blink(cx);
        let focus = self.ensure_focus_handle(cx);
        window.focus(&focus, cx);
        cx.notify();
    }

    /// Put the wizard's caret back in the visible half of its blink and make sure a blink is running.
    ///
    /// Every edit, every caret move and every line change calls this, so the caret is solid while the
    /// reader is typing rather than disappearing mid-keystroke. One loop per landing window, guarded
    /// by a flag, retired by the loop itself when the wizard closes — this window has no event pump of
    /// its own, so the field owns its own timer (the shape the Settings font filter uses).
    fn restart_create_caret_blink(&mut self, cx: &mut Context<Self>) {
        self.create_caret_visible = true;
        cx.notify();
        // Nothing to blink for: the wizard is closed. The running loop retires on its own next tick
        // (it asks the same question), and clearing the flag here would let a wizard reopened inside
        // one blink period start a second loop beside the first.
        if self.create_encrypted.is_none() || self.create_caret_blink_running {
            return;
        }
        self.create_caret_blink_running = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(CARET_BLINK).await;
                let keep_going = this
                    .update(cx, |landing, cx| {
                        if landing.create_encrypted.is_none() {
                            landing.create_caret_visible = true;
                            landing.create_caret_blink_running = false;
                            cx.notify();
                            return false;
                        }
                        landing.create_caret_visible = !landing.create_caret_visible;
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    /// Close the wizard. Nothing has been written at this point, so there is nothing of ours to
    /// clean up — and the typed passwords go with the state, zeroized.
    fn cancel_create_encrypted(&mut self, cx: &mut Context<Self>) {
        self.create_encrypted = None;
        cx.notify();
    }

    /// Pick the folder the new container will live in.
    fn choose_vault_parent(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(encrypted_vault_parent_prompt_options());
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |landing, cx| {
                    if let Some(state) = landing.create_encrypted.as_mut() {
                        state.parent = Some(path);
                        state.error = None;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    fn toggle_create_acknowledged(&mut self, cx: &mut Context<Self>) {
        if let Some(state) = self.create_encrypted.as_mut() {
            state.acknowledged = !state.acknowledged;
            if state.acknowledged {
                state.error = None;
            }
            cx.notify();
        }
    }

    fn select_create_field(
        &mut self,
        field: CreateField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(state) = self.create_encrypted.as_mut() {
            state.field = field;
            // A new line owns the caret, so the old line's captured bounds are stale: the platform
            // would otherwise place a click's caret in the *previous* line's coordinates.
            *state.bounds.borrow_mut() = None;
            state.active_mut().set_selection(usize::MAX, usize::MAX);
        }
        let focus = self.ensure_focus_handle(cx);
        window.focus(&focus, cx);
        self.restart_create_caret_blink(cx);
    }

    /// Validate and create. The whole operation — staging directory, self-check, rename, reopen —
    /// runs on a blocking worker so the window keeps painting during scrypt (handbook §11.2).
    fn submit_create_encrypted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = self.create_encrypted.as_mut() else {
            return;
        };
        if state.busy {
            return;
        }
        if let Some(error) = state.validation_error() {
            state.error = Some(error);
            cx.notify();
            return;
        }
        let Some(parent) = state.parent.clone() else {
            return;
        };
        let name = state.name.as_str().trim().to_owned();
        let passphrase = state.passphrase.take();
        let confirmation = state.confirmation.take();
        state.busy = true;
        state.error = None;
        let settings = self.settings.clone();
        let diagnostics = self.diagnostics;
        let source_window = window.window_handle();
        let task = cx.background_executor().spawn(async move {
            bootstrap::create_encrypted_workspace(parent, name, passphrase, confirmation)
        });
        cx.spawn(async move |this, cx| match task.await {
            Ok(init) => {
                // The window is replaced only after creation, self-check and the reopen have all
                // succeeded: the reader's current screen stays exactly as it was until then
                // (handbook §7.2).
                let replaced = source_window.update(cx, move |_, window, app| {
                    window.replace_root(app, move |window, cx| {
                        WorkspaceWindow::new(init, AppModel::new(settings, diagnostics), window, cx)
                    });
                });
                if let Err(error) = replaced {
                    let _ = this.update(cx, |landing, cx| {
                        landing.error = Some(tr_args(
                            "Could not replace the vault window: {error}",
                            &[("error", &error.to_string())],
                        ));
                        cx.notify();
                    });
                }
            }
            Err(message) => {
                let _ = this.update(cx, |landing, cx| {
                    if let Some(state) = landing.create_encrypted.as_mut() {
                        state.busy = false;
                        state.error = Some(message);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Keyboard half of the wizard: Escape closes, Enter creates, Tab moves to the next line, and
    /// everything else is answered the way the workspace's own fields answer it.
    fn handle_create_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.create_encrypted.is_none() {
            return false;
        }
        let key = event.keystroke.key.as_str();
        let selection = self
            .create_encrypted
            .as_ref()
            .map(|state| state.active().selection())
            .unwrap_or_default();
        match key {
            "escape" => {
                self.cancel_create_encrypted(cx);
                cx.stop_propagation();
            }
            "tab" | "backtab" => {
                let order = [
                    CreateField::Name,
                    CreateField::Passphrase,
                    CreateField::Confirmation,
                ];
                if let Some(state) = self.create_encrypted.as_mut() {
                    let index = order
                        .iter()
                        .position(|field| *field == state.field)
                        .unwrap_or(0);
                    let step = if key == "backtab" || event.keystroke.modifiers.shift {
                        order.len() - 1
                    } else {
                        1
                    };
                    let next = order[(index + step) % order.len()];
                    state.field = next;
                    *state.bounds.borrow_mut() = None;
                    state.active_mut().set_selection(usize::MAX, usize::MAX);
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "enter" => {
                // Enter always means "create": the form validates first and says what is missing,
                // so a reader who tabbed through it cannot create a vault they have not filled in.
                if let Some(state) = self.create_encrypted.as_ref()
                    && state.ready_to_create()
                {
                    self.submit_create_encrypted(window, cx);
                } else if let Some(state) = self.create_encrypted.as_mut()
                    && let Some(error) = state.validation_error()
                {
                    state.error = Some(error);
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "backspace" | "delete" => {
                let backward = key == "backspace";
                if let Some(state) = self.create_encrypted.as_mut()
                    && state.active_mut().delete(backward)
                {
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "left" | "right" | "home" | "end" => {
                let forward = key == "right" || key == "end";
                let extend = event.keystroke.modifiers.shift;
                if let Some(state) = self.create_encrypted.as_mut() {
                    match key {
                        "home" | "end" => {
                            state.active_mut().move_caret_to_edge(key == "end", extend)
                        }
                        _ if !selection.is_empty() && !extend => {
                            let edge = if forward {
                                selection.end
                            } else {
                                selection.start
                            };
                            state.active_mut().set_selection(edge, edge);
                        }
                        _ => state.active_mut().move_caret(forward, extend),
                    }
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "a" | "c" | "v" | "x"
                if (event.keystroke.modifiers.platform || event.keystroke.modifiers.control)
                    && !event.keystroke.modifiers.alt =>
            {
                return false;
            }
            _ if !event.keystroke.modifiers.platform
                && !event.keystroke.modifiers.control
                && !event.keystroke.modifiers.alt =>
            {
                // Ordinary text: the platform delivers it to the input handler painted by the field
                // that owns the caret, which routes it back to this form.
                return false;
            }
            _ => {
                cx.stop_propagation();
            }
        }
        true
    }

    /// `Cmd+V` in the wizard: the clipboard is how a password manager fills a field, so it lands in
    /// the line that owns the caret. With the wizard closed the landing screen has no text field at
    /// all, and the action is a no-op rather than a paste into nothing.
    fn on_paste(&mut self, _: &Paste, _: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        if text.is_empty() {
            return;
        }
        if let Some(state) = self.create_encrypted.as_mut()
            && state.active_mut().replace(None, &text, None)
        {
            cx.notify();
        }
        self.restart_create_caret_blink(cx);
    }

    fn on_select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(state) = self.create_encrypted.as_mut() {
            state.active_mut().select_all();
            cx.notify();
        }
        self.restart_create_caret_blink(cx);
    }

    /// Copy is offered for the vault name and refused for either password line.
    ///
    /// The name is ordinary text the reader typed; a password is not, and the clipboard is outside
    /// everything the vault protects — InkVault cannot clear it afterwards. That is the same rule
    /// the workspace's unlock prompt keeps, so the two surfaces answer `Cmd+C` alike.
    fn on_copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = self.create_encrypted.as_ref() else {
            return;
        };
        if state.field != CreateField::Name {
            return;
        }
        if let Some(text) = state.active().selected_text() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn on_cut(&mut self, _: &Cut, _: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = self.create_encrypted.as_ref() else {
            return;
        };
        if state.field != CreateField::Name {
            return;
        }
        let Some(text) = state.active().selected_text() else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        if let Some(state) = self.create_encrypted.as_mut()
            && state.active_mut().delete(false)
        {
            cx.notify();
        }
        self.restart_create_caret_blink(cx);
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
            cx.update(|app| {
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
            self.error = Some(tr_args(
                "Could not update recent vaults: {error}",
                &[("error", &error.to_string())],
            ));
        }
        self.busy_recent.remove(path);
        // Removing a vault from the list is a privacy/space decision as much as a history edit: its
        // derived SQLite index (which holds the full text), session and owner record should not stay
        // on disk. The cleanup runs off the UI thread and refuses to touch a cache whose instance
        // lock is still held by an open window; the source vault is never touched.
        let cleanup_path = path.to_path_buf();
        let cleanup_label = path.to_string_lossy().to_string();
        if let Err(error) = std::thread::Builder::new()
            .name("inkvault-vault-cache-cleanup".into())
            .spawn(move || {
                use inkvault_core::vault::VaultCacheCleanup;
                match inkvault_core::vault::remove_vault_cache(&cleanup_path) {
                    Ok(VaultCacheCleanup::Removed { path, bytes }) => tracing::info!(
                        path = %path.display(),
                        bytes,
                        vault = %cleanup_label,
                        "removed derived cache for forgotten vault"
                    ),
                    Ok(VaultCacheCleanup::Missing { .. }) => tracing::debug!(
                        vault = %cleanup_label,
                        "forgotten vault had no derived cache"
                    ),
                    Ok(VaultCacheCleanup::Busy { owner, .. }) => tracing::info!(
                        vault = %cleanup_label,
                        owner = ?owner,
                        "kept derived cache for forgotten vault because it is still open"
                    ),
                    Err(error) => tracing::warn!(
                        vault = %cleanup_label,
                        %error,
                        "could not remove derived cache for forgotten vault"
                    ),
                }
            })
        {
            tracing::warn!(%error, "could not start derived vault cache cleanup thread");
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

    /// The create-protected-vault wizard: a modal form over the landing screen (handbook §11.2).
    ///
    /// An empty stand-in div is returned when the wizard is closed, the same shape the vault menu
    /// uses, so the landing's child list does not grow a conditional.
    fn render_create_encrypted(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let Some(state) = self.create_encrypted.as_ref() else {
            return div().id("create-encrypted-empty");
        };
        // The handle before the state: cloning it ends the borrow of `self.focus_handle`, so the
        // wizard's own state can be read immutably below without a second mutable borrow.
        let Some(focus) = self.focus_handle.clone() else {
            return div().id("create-encrypted-empty");
        };
        let settings = self.settings.clone();
        let entity = cx.entity();
        let paint_focus = focus.clone();
        let input_bounds = state.bounds.clone();
        let field = state.field;
        let busy = state.busy;
        let ready = state.ready_to_create();
        let acknowledged = state.acknowledged;
        let error = state.error.clone();
        let parent = state.parent.clone();
        let name = state.name.as_str().to_owned();
        let password_len = state.passphrase.as_str().chars().count();
        let confirmation_len = state.confirmation.as_str().chars().count();

        // The one input surface of this frame, painted inside the line that owns the caret. Two
        // things ride on it: the platform's text input for the form, and the line's own bounds,
        // which is how a click and the IME candidate window find their coordinates.
        let input_surface = canvas(
            move |bounds, _, _| {
                *input_bounds.borrow_mut() = Some(bounds);
            },
            move |bounds, _, window, app| {
                window.handle_input(
                    &paint_focus,
                    ElementInputHandler::new(bounds, entity.clone()),
                    app,
                );
            },
        )
        .absolute()
        .top(px(0.0))
        .right(px(0.0))
        .bottom(px(0.0))
        .left(px(0.0));

        // The caret's blink is the *window's*, not one line's, so it is read once and each line is
        // told whether it is the line it belongs to.
        let caret_visible = self.create_caret_visible;
        let masked_passphrase = MASKED_GLYPH.repeat(password_len);
        let masked_confirmation = MASKED_GLYPH.repeat(confirmation_len);
        // One value, one caret, one placeholder: the split every single-line field in the window
        // builds (ADR-0177). An empty line has nothing before the caret and the placeholder after it,
        // so the caret stands at the left edge of the field rather than at the end of the label.
        let (name_before, name_after, name_placeholder) = split_run(
            &name,
            state.caret_byte_in_run(CreateField::Name, false),
            tr("Vault name"),
        );
        let (password_before, password_after, password_placeholder) = split_run(
            &masked_passphrase,
            state.caret_byte_in_run(CreateField::Passphrase, true),
            tr("Password"),
        );
        let (confirmation_before, confirmation_after, confirmation_placeholder) = split_run(
            &masked_confirmation,
            state.caret_byte_in_run(CreateField::Confirmation, true),
            tr("Confirm password"),
        );
        let name_line = create_field_line(
            &settings,
            "create-vault-name",
            name_before,
            name_after,
            name_placeholder,
            field == CreateField::Name,
            caret_visible && field == CreateField::Name,
            cx.listener(|this, _, window, cx| {
                this.select_create_field(CreateField::Name, window, cx);
            }),
        );
        let password_line = create_field_line(
            &settings,
            "create-vault-password",
            password_before,
            password_after,
            password_placeholder,
            field == CreateField::Passphrase,
            caret_visible && field == CreateField::Passphrase,
            cx.listener(|this, _, window, cx| {
                this.select_create_field(CreateField::Passphrase, window, cx);
            }),
        );
        let confirmation_line = create_field_line(
            &settings,
            "create-vault-confirmation",
            confirmation_before,
            confirmation_after,
            confirmation_placeholder,
            field == CreateField::Confirmation,
            caret_visible && field == CreateField::Confirmation,
            cx.listener(|this, _, window, cx| {
                this.select_create_field(CreateField::Confirmation, window, cx);
            }),
        );
        // Only the active line carries the surface: a second one would register a second handler
        // for the same focus handle and answer with the wrong line's coordinates.
        let (name_line, password_line, confirmation_line) = match field {
            CreateField::Name => (
                name_line.child(input_surface),
                password_line,
                confirmation_line,
            ),
            CreateField::Passphrase => (
                name_line,
                password_line.child(input_surface),
                confirmation_line,
            ),
            CreateField::Confirmation => (
                name_line,
                password_line,
                confirmation_line.child(input_surface),
            ),
        };

        let parent_path = parent
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        let choose_enabled = !busy;
        let acknowledged_row = acknowledged;

        // --- The form, as four items on the panel --------------------------------------------
        //
        // The panel holds the title it was born with, the description below, the **body**, and the
        // **footer** — and nothing else. That shape is the answer to three of this iteration's
        // reports at once: the body is the only item that may give up height, the footer is the last
        // thing in the panel and cannot leave it, and the panel's own height is bounded by the
        // window rather than by its content (iteration 101, item 1).
        let folder_row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .min_w(rems(0.0 / 16.0))
                    .flex_1()
                    .min_h(rems(34.0 / 16.0))
                    .px_3()
                    .rounded_md()
                    .bg(BG_ROOT)
                    .border_1()
                    .border_color(BORDER)
                    .flex()
                    .flex_col()
                    .justify_center()
                    .text_size(ui_text_px(&settings, 12.0))
                    .text_color(if parent.is_some() { TEXT } else { TEXT_MUTED })
                    .child(if parent.is_some() {
                        SharedString::from(parent_path.clone())
                    } else {
                        SharedString::from(tr("No folder chosen yet"))
                    }),
            )
            .child(dialog_button(
                "create-vault-choose-folder",
                tr("Choose…"),
                false,
                choose_enabled,
                cx.listener(|this, _, _window, cx| this.choose_vault_parent(cx)),
            ));

        // Everything between the description and the buttons: the part that scrolls when the window
        // is shorter than the form.
        //
        // `min_h(px(0.0))` is what lets it shrink below its own content — without it a flex item's
        // automatic minimum size is its content's, the panel grows past `max_h`, and Cancel and
        // Create are what leave the window. That was the report, and this is the shape that cannot
        // repeat it: the panel never exceeds 92 % of the window, and the footer is always the last
        // thing in it.
        //
        // `flex_auto`, **not** `flex_1`. `flex_1` is `flex-basis: 0`, and the panel's own height is
        // auto (it is bounded by `max_h`, not given a height) — so a zero basis makes the body's
        // hypothetical height zero, the panel shrinks to its title, the description and the footer,
        // and the whole form collapses. `flex-basis: auto` asks for the body's content height first
        // and then lets the `max_h` above take the excess away from *it* alone, which is the scroll
        // this row is for.
        let body = div()
            .id("create-protected-vault-body")
            .flex_auto()
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .gap_2()
            .overflow_y_scroll()
            .child(folder_row)
            .child(form_label(&settings, tr("Vault name")))
            .child(div().relative().w_full().child(name_line))
            .child(form_label(&settings, tr("Password")))
            .child(div().relative().w_full().child(password_line))
            .child(form_label(&settings, tr("Confirm password")))
            .child(div().relative().w_full().child(confirmation_line))
            .child(
                div()
                    .text_size(ui_text_px(&settings, 11.0))
                    .text_color(TEXT_MUTED)
                    .child(tr(
                        "At least 20 characters. The password is never saved and no composition rule applies; a password manager may fill it.",
                    )),
            )
            .child(
                div()
                    .p_2()
                    .rounded_md()
                    .bg(ERROR.with_alpha(0.18))
                    .border_1()
                    .border_color(ERROR)
                    .text_size(ui_text_px(&settings, 11.0))
                    .line_height(ui_text_px(&settings, 16.0))
                    .text_color(ERROR)
                    .child(tr(
                        "There is no password recovery: no server reset and no recovery key in this version. A lost password means the notes cannot be opened again.",
                    )),
            )
            .child(
                div()
                    .id("create-vault-acknowledge")
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .text_size(ui_text_px(&settings, 11.5))
                    .text_color(TEXT)
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_create_acknowledged(cx)
                    }))
                    .child(
                        div()
                            .w(rems(1.0))
                            .h(rems(1.0))
                            .rounded_sm()
                            .border_1()
                            .border_color(if acknowledged_row { ACCENT } else { BORDER })
                            .bg(if acknowledged_row { ACCENT } else { BG_ROOT })
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(TEXT)
                            .text_size(ui_text_px(&settings, 11.0))
                            .child(if acknowledged_row { "✓" } else { "" }),
                    )
                    .child(tr("I understand that a lost password cannot be recovered")),
            );

        // The footer: last in the panel, and `flex_none()` so the one item that must stay legible is
        // also the one item the shrinking body can never take height from.
        let footer = div()
            .flex()
            .flex_none()
            .justify_end()
            .gap_2()
            .child(dialog_button(
                "create-vault-cancel",
                tr("Cancel"),
                false,
                !busy,
                cx.listener(|this, _, _, cx| this.cancel_create_encrypted(cx)),
            ))
            // Always pressable while the form is idle: a disabled Create with no explanation is the
            // state the reader reported as "there is no Create button", and it leaves them guessing
            // which line is the problem. The button is `primary` — the accent — only once the form
            // validates, and a press on a half-filled form answers with `validation_error()` instead
            // of doing nothing (`submit_create_encrypted`).
            .child(dialog_button(
                "create-vault-create",
                if busy {
                    tr("Creating…")
                } else {
                    tr("Create")
                },
                ready,
                !busy,
                cx.listener(|this, _, window, cx| this.submit_create_encrypted(window, cx)),
            ));

        let panel = modal_panel("create-protected-vault", tr("Create protected vault"))
            // Tighter than the dialog chrome it borrows, and bounded by the window (iteration 101,
            // item 1). The wizard is the tallest dialog in the app and the reader asked for it to be
            // more compact, so it sets its own padding and gap and caps its height.
            .p_4()
            .gap_2()
            .max_h(DefiniteLength::Fraction(0.92))
            .track_focus(&focus)
            // The keyboard half: Escape closes, Enter creates, Tab moves between the lines.
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if this.handle_create_key(event, window, cx) {
                    // Every key the form answers has just moved the caret — Tab to another line,
                    // Backspace or an arrow inside this one — so the caret is left solid. Ordinary
                    // text does not come through here; the input handler resets the same blink.
                    this.restart_create_caret_blink(cx);
                }
            }))
            .child(
                div()
                    .text_size(ui_text_px(&settings, 11.5))
                    .line_height(ui_text_px(&settings, 16.0))
                    .text_color(TEXT_MUTED)
                    .child(tr(
                        "Parent folder — the protected .inkvault vault is created inside it.",
                    )),
            )
            .child(body)
            .when_some(error, |panel, error| {
                panel.child(
                    div()
                        .text_size(ui_text_px(&settings, 11.5))
                        .text_color(ERROR)
                        .child(SharedString::from(error)),
                )
            })
            .child(footer);

        // Wrapped in a root of its own so the closed and open answers are the same element type: the
        // landing's child list takes one element either way.
        //
        // The root is the **window**, not a slot in the landing row (iteration 101, item 1).
        //
        // It used to be a plain `div()`, which made it a zero-width flex item at the right end of the
        // landing row — and `modal_backdrop` is `absolute + size_full`, so the backdrop and the panel
        // were laid out inside *that* box rather than inside the window. One cause, four reports: the
        // panel was centred in a box with no width (half of it past the right edge), the Cancel/Create
        // row fell below the window's bottom edge, the `Choose…` button sat off-screen and could not
        // be pressed, and `.occlude()` covered no pixels — which is why the ordinary-vault rows under
        // the backdrop were still live.
        div()
            .id("create-protected-vault-root")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(modal_backdrop().child(panel))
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
        let create_protected = Self::landing_action_row(
            &self.settings,
            tr("Create protected vault"),
            tr(
                "A vault whose notes and folder names are encrypted on disk, opened with a password.",
            ),
            // Not «Protect» and not «Set up» (iteration 101, item 1g). The row's title already says
            // *create*, so the button names the step that distinguishes this row from the one above
            // it — the password, which is the only thing the reader has to decide here that the
            // plain vault never asks for. «Protect» read as a state change on an existing vault and
            // «Set up» as a settings screen; both were reported as odd, and both are true of neither.
            tr("Set password"),
            "landing-create-protected-vault",
            false,
            cx.listener(Self::open_create_encrypted),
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
            // The wizard's clipboard chords. gpui matches the keymap before it dispatches a
            // `KeyDown`, so `Cmd+A/C/V/X` never reach an element handler here; they arrive as
            // actions, and the landing screen — which has no editor — is where they must be
            // answered, or a pasted password would go nowhere.
            .on_action(cx.listener(Self::on_paste))
            .on_action(cx.listener(Self::on_select_all))
            .on_action(cx.listener(Self::on_copy))
            .on_action(cx.listener(Self::on_cut))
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
                                    .child(tr_args(
                                        "Version {version}",
                                        &[("version", env!("CARGO_PKG_VERSION"))],
                                    )),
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
                            .child(create_protected)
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
            // Last: the wizard is modal over the whole landing screen, so it paints above the
            // vault menu as well as above the action rows.
            .child(self.render_create_encrypted(cx))
            .when_some(floating_windows_caption(window), |root, caption| {
                root.child(caption)
            })
    }
}

/// The label above a wizard line. It sits outside the box on purpose: a label inside would be
/// text the reader could appear to have typed.
fn form_label(settings: &AppSettings, text: &'static str) -> gpui::Div {
    div()
        .text_size(ui_text_px(settings, 11.0))
        .text_color(TEXT_MUTED)
        .child(text)
}

/// Split the run a single-line field paints at `caret_byte`.
///
/// The caret is a byte offset into `value` — the string the line actually draws — so the two halves
/// must meet on a character boundary. The offset is clamped to the end and then back to the nearest
/// boundary: a stale or mis-scaled caret moves the caret, it never aborts the frame. That clamp is
/// the second half of the iteration-101 correction: the masked lines measure their caret in `•`s, and
/// slicing one of those three-byte glyphs at byte 1 panicked every frame the password line owned the
/// caret (ADR-0213).
fn split_run(
    value: &str,
    caret_byte: usize,
    placeholder: &'static str,
) -> (SharedString, SharedString, bool) {
    if value.is_empty() {
        return (
            SharedString::from(""),
            SharedString::from(placeholder),
            true,
        );
    }
    let mut caret = caret_byte.min(value.len());
    while !value.is_char_boundary(caret) {
        caret -= 1;
    }
    (
        SharedString::from(value[..caret].to_owned()),
        SharedString::from(value[caret..].to_owned()),
        false,
    )
}

/// One line of the create-protected-vault form: a bordered box holding the text (or its masked
/// form) with a painted caret at the insertion point, and the line that owns the caret outlined in
/// the accent colour. A click on any line moves the caret's line to it — the text itself is only
/// reachable through the platform's own text input, which the active line paints for itself.
///
/// The run is split around the caret rather than drawn as one child, because the caret has to stand
/// *between* the glyphs on either side of it: a caret appended after the whole run would sit at the
/// end of the line no matter where the reader was typing. That split is the shape every other
/// single-line field in this window uses ([`caret_slot`], ADR-0177); the wizard was the last field
/// without a caret at all (iteration 101, item 1).
#[allow(clippy::too_many_arguments)]
fn create_field_line(
    settings: &AppSettings,
    id: &'static str,
    before: SharedString,
    after: SharedString,
    after_is_placeholder: bool,
    active: bool,
    caret_visible: bool,
    listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .w_full()
        .h(rems(34.0 / 16.0))
        .px_3()
        .rounded_md()
        .bg(BG_ROOT)
        .border_1()
        .border_color(if active { ACCENT } else { BORDER })
        .flex()
        .items_center()
        .cursor_pointer()
        .text_size(ui_text_px(settings, 13.0))
        .text_color(if after_is_placeholder {
            TEXT_MUTED
        } else {
            TEXT
        })
        .on_click(listener)
        .child(before)
        .child(caret_slot(caret_visible, rems(CARET_SLOT_HEIGHT / 16.0)))
        .child(after)
}

/// Text input for the wizard.
///
/// The landing window has no editor and no search field, so this is its *only* input surface: the
/// active line paints an `ElementInputHandler` for the wizard's focus handle and gpui delivers the
/// platform's text to this impl, which routes it to whichever line owns the caret.
impl EntityInputHandler for LandingWindow {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let state = self.create_encrypted.as_ref()?;
        let field = state.active();
        let range = field.normalized(&range_utf16)?;
        adjusted_range.replace(range.clone());
        let start = utf8_offset_for_utf16_in_str(field.as_str(), range.start, false);
        let end = utf8_offset_for_utf16_in_str(field.as_str(), range.end, true);
        field.as_str().get(start..end).map(str::to_owned)
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let state = self.create_encrypted.as_ref()?;
        let field = state.active();
        Some(UTF16Selection {
            range: field.selection(),
            reversed: field.selection_reversed(),
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.create_encrypted.as_ref()?.active().marked_range()
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if let Some(state) = self.create_encrypted.as_mut() {
            state.active_mut().unmark();
            cx.notify();
        }
        self.restart_create_caret_blink(cx);
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(state) = self.create_encrypted.as_mut()
            && state.active_mut().replace(range_utf16, new_text, None)
        {
            cx.notify();
        }
        // Typing and IME composition are edits: the caret stands solid while the reader works and
        // starts blinking again when they stop.
        self.restart_create_caret_blink(cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(state) = self.create_encrypted.as_mut() {
            let marked_selection = new_selected_range_utf16.or_else(|| {
                let end = new_text.encode_utf16().count();
                Some(end..end)
            });
            if state
                .active_mut()
                .replace(range_utf16, new_text, marked_selection)
            {
                cx.notify();
            }
        }
        self.restart_create_caret_blink(cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let state = self.create_encrypted.as_ref()?;
        let field = state.active();
        let range = field.normalized(&range_utf16)?;
        let byte = utf8_offset_for_utf16_in_str(field.as_str(), range.start, false);
        let prefix = &field.as_str()[..byte];
        let ui_font = font(self.settings.ui_font_family.clone());
        let font_id = window.text_system().resolve_font(&ui_font);
        let font_size = ui_text_px(&self.settings, 13.0);
        let prefix_width = prefix.chars().fold(0.0_f32, |width, ch| {
            width
                + window
                    .text_system()
                    .advance(font_id, font_size, ch)
                    .map(|advance| f32::from(advance.width))
                    .unwrap_or(f32::from(font_size) * 0.5)
        });
        Some(Bounds::new(
            Point::new(
                px(f32::from(element_bounds.origin.x) + prefix_width),
                element_bounds.origin.y,
            ),
            size(px(1.0), element_bounds.size.height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let state = self.create_encrypted.as_ref()?;
        let field = state.active();
        let bounds = (*state.bounds.borrow())?;
        let x = (f32::from(point.x) - f32::from(bounds.origin.x)).max(0.0);
        let ui_font = font(self.settings.ui_font_family.clone());
        let font_id = window.text_system().resolve_font(&ui_font);
        let font_size = ui_text_px(&self.settings, 13.0);
        let mut width = 0.0_f32;
        let mut utf16 = 0usize;
        for ch in field.as_str().chars() {
            let advance = window
                .text_system()
                .advance(font_id, font_size, ch)
                .map(|advance| f32::from(advance.width))
                .unwrap_or(f32::from(font_size) * 0.5);
            if x < width + advance * 0.5 {
                return Some(utf16);
            }
            width += advance;
            utf16 = utf16.saturating_add(ch.len_utf16());
        }
        Some(utf16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The masked caret is a byte offset into the run the line paints — `•` per character — and not
    /// the character count it is measured in. Returning the count is the iteration-101 panic: on a
    /// non-empty password line the caret sat at byte 1, inside the first three-byte glyph (ADR-0213).
    #[test]
    fn the_caret_in_a_masked_line_lands_after_the_glyphs_it_counts() {
        let mut state = CreateEncryptedState::new();
        state.passphrase.replace(None, "ключ🔑", None);
        let mask = MASKED_GLYPH.repeat(5);

        // After "ключ" the value is four characters and eight bytes, but the mask is twelve bytes:
        // four three-byte bullets.
        state.passphrase.set_selection(0, 4);
        let caret = state.caret_byte_in_run(CreateField::Passphrase, true);
        assert_eq!(caret, 4 * MASKED_GLYPH.len());
        let (before, after, placeholder) = split_run(&mask, caret, "Password");
        assert!(!placeholder);
        assert_eq!(before.as_ref(), "••••");
        assert_eq!(after.as_ref(), "•");

        // After the astral character the caret is the end of both runs: five characters, fifteen
        // bytes, and the whole mask on the before side.
        state.passphrase.set_selection(0, 6);
        let caret = state.caret_byte_in_run(CreateField::Passphrase, true);
        assert_eq!(caret, mask.len());
        let (before, after, _) = split_run(&mask, caret, "Password");
        assert_eq!(before.as_ref(), mask.as_str());
        assert_eq!(after.as_ref(), "");
    }

    /// The unmasked lines keep the UTF-8 byte offset the text input already uses: four Cyrillic
    /// characters are eight bytes, and an astral one is four more.
    #[test]
    fn the_caret_in_a_typed_line_is_a_byte_offset_into_the_text() {
        let mut state = CreateEncryptedState::new();
        state.name.replace(None, "ключ🔑", None);

        state.name.set_selection(0, 4);
        assert_eq!(state.caret_byte_in_run(CreateField::Name, false), 8);

        state.name.set_selection(0, 6);
        assert_eq!(
            state.caret_byte_in_run(CreateField::Name, false),
            "ключ🔑".len()
        );
    }

    /// An offset that is not on a character boundary moves to the glyph's edge instead of slicing
    /// through it. Byte 1 of a `•` is exactly the offset the panic report named.
    #[test]
    fn a_caret_inside_a_multibyte_glyph_moves_to_its_edge() {
        let (before, after, placeholder) = split_run("•", 1, "Password");
        assert!(!placeholder);
        assert_eq!(before.as_ref(), "");
        assert_eq!(after.as_ref(), "•");

        let (before, after, _) = split_run("•••", 4, "Password");
        assert_eq!(before.as_ref(), "•");
        assert_eq!(after.as_ref(), "••");

        // A stale offset past the end is the end of the run, not a second way to fail.
        let (before, after, _) = split_run("•••", 99, "Password");
        assert_eq!(before.as_ref(), "•••");
        assert_eq!(after.as_ref(), "");
    }

    /// An empty line has nothing before the caret and the placeholder after it, so the caret stands
    /// at the left edge of the field rather than at the end of the label.
    #[test]
    fn an_empty_line_paints_its_placeholder_after_the_caret() {
        let (before, after, placeholder) = split_run("", 99, "Password");
        assert!(placeholder);
        assert_eq!(before.as_ref(), "");
        assert_eq!(after.as_ref(), "Password");
    }
}
