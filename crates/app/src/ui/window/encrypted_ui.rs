//! Encrypted-vault UI that belongs to the workspace window.
//!
//! Three surfaces live here, and all three exist because an encrypted vault must never be treated
//! as a plaintext directory:
//!
//! * the passphrase prompt used when switching into a Cryptomator vault,
//! * the logical folder picker used by Move, because the system picker can only name ciphertext
//!   directories, and
//! * the Lock command: the one path that must flush encrypted state before the window (and with it
//!   the storage handle and the container lock) is dropped.
//!
//! Nothing here knows how the vault is encrypted. `VaultStorage` is the only storage contract this
//! module touches, and the password only ever travels in a `Zeroizing` buffer — from the field, into
//! `bootstrap::prepare_workspace_with_passphrase`, and nowhere else (handbook §11.3, §13).

use super::*;
use inkvault_core::vault::storage::{DetectedVaultFormat, VaultStorageKind, detect_vault_format};
use zeroize::Zeroizing;

/// One masked character. Shared by the mask and its caret, so the byte length cannot drift from
/// the glyph that is painted (the same rule ADR-0213 fixed in the landing wizard).
const MASKED_GLYPH: &str = "•";

/// One line of text the reader types into a vault dialog, held in a zeroizing buffer.
///
/// The contract is the one every other single-line field in the shell keeps — a selection in UTF-16
/// code units, a marked (composing) range with the same precedence, and edits applied in bytes — so
/// `EntityInputHandler` routes to it with the same calls it gives the vault switcher, and the
/// keyboard half behaves the way the reader already expects a field to behave.
///
/// It is deliberately *not* [`FilterField`]: that type derives `Debug`, and a password must never be
/// printable. The one intentional difference from it is newline folding — a search box turns a
/// pasted line break into a space, while a password must not silently gain a character, so line
/// breaks are dropped instead.
pub(super) struct SecretLine {
    text: Zeroizing<String>,
    /// Selection in UTF-16 code units, always normalized (start <= end).
    selection_utf16: Range<usize>,
    /// Which end of `selection_utf16` the caret is on.
    selection_reversed: bool,
    /// The IME's marked range while a composition is in flight.
    marked_range_utf16: Option<Range<usize>>,
}

impl SecretLine {
    pub(super) fn new() -> Self {
        Self {
            text: Zeroizing::new(String::new()),
            selection_utf16: 0..0,
            selection_reversed: false,
            marked_range_utf16: None,
        }
    }

    pub(super) fn as_str(&self) -> &str {
        self.text.as_str()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// The length of the text in UTF-16 code units — the coordinate space of every range here.
    pub(super) fn len_utf16(&self) -> usize {
        self.text.encode_utf16().count()
    }

    /// Clamp a range the platform handed over to the text, or `None` if it is out of bounds.
    pub(super) fn normalized(&self, range: &Range<usize>) -> Option<Range<usize>> {
        let total = self.len_utf16();
        if range.start > total || range.end > total {
            return None;
        }
        Some(range.start.min(range.end)..range.start.max(range.end))
    }

    /// The selection, clamped to the text, or a caret at the end when the stored range is stale.
    pub(super) fn selection(&self) -> Range<usize> {
        self.normalized(&self.selection_utf16).unwrap_or_else(|| {
            let end = self.len_utf16();
            end..end
        })
    }

    pub(super) fn selection_reversed(&self) -> bool {
        self.selection_reversed
    }

    pub(super) fn marked_range(&self) -> Option<Range<usize>> {
        self.marked_range_utf16
            .clone()
            .and_then(|range| self.normalized(&range))
    }

    pub(super) fn unmark(&mut self) {
        self.marked_range_utf16 = None;
    }

    pub(super) fn set_selection(&mut self, anchor: usize, caret: usize) {
        let total = self.len_utf16();
        let anchor = anchor.min(total);
        let caret = caret.min(total);
        self.selection_utf16 = anchor.min(caret)..anchor.max(caret);
        self.selection_reversed = caret < anchor;
        self.marked_range_utf16 = None;
    }

    /// The caret, in UTF-16 code units.
    fn caret_utf16(&self) -> usize {
        let range = self.selection();
        if self.selection_reversed {
            range.start
        } else {
            range.end
        }
    }

    /// Step by one character, so an astral character is one step and not two.
    fn adjacent_caret_utf16(&self, caret: usize, forward: bool) -> usize {
        let total = self.len_utf16();
        let caret = caret.min(total);
        let byte = utf8_offset_for_utf16_in_str(&self.text, caret, false);
        if forward {
            self.text[byte..]
                .chars()
                .next()
                .map(|ch| caret.saturating_add(ch.len_utf16()).min(total))
                .unwrap_or(total)
        } else {
            self.text[..byte]
                .chars()
                .next_back()
                .map(|ch| caret.saturating_sub(ch.len_utf16()))
                .unwrap_or(0)
        }
    }

    /// Move the caret one character, optionally extending the selection.
    ///
    /// A collapsed motion on a non-empty selection goes to the near edge instead of stepping, which
    /// is what every text field does and the only way to leave a selection with one arrow press.
    pub(super) fn move_caret(&mut self, forward: bool, extend: bool) {
        let range = self.selection();
        let caret = self.caret_utf16();
        if !extend && !range.is_empty() {
            let collapsed = if forward { range.end } else { range.start };
            self.set_selection(collapsed, collapsed);
            return;
        }
        let anchor = if self.selection_reversed {
            range.end
        } else {
            range.start
        };
        let next = self.adjacent_caret_utf16(caret, forward);
        self.set_selection(if extend { anchor } else { next }, next);
    }

    /// Move the caret to the start or the end of the text, optionally extending the selection.
    pub(super) fn move_caret_to_edge(&mut self, end: bool, extend: bool) {
        let range = self.selection();
        let anchor = if self.selection_reversed {
            range.end
        } else {
            range.start
        };
        let caret = if end { self.len_utf16() } else { 0 };
        self.set_selection(if extend { anchor } else { caret }, caret);
    }

    /// Select the whole line: a one-line field has no lines, so `Cmd+A` means "all of it".
    pub(super) fn select_all(&mut self) {
        let end = self.len_utf16();
        self.selection_utf16 = 0..end;
        self.selection_reversed = false;
        self.marked_range_utf16 = None;
    }

    /// The selected text, or `None` when nothing is selected.
    ///
    /// Only the name line of the create wizard asks for this: a password line is never copied, so
    /// a secret has no read-back path that ends on the clipboard.
    pub(super) fn selected_text(&self) -> Option<String> {
        let range = self.selection();
        if range.is_empty() {
            return None;
        }
        let start = utf8_offset_for_utf16_in_str(&self.text, range.start, false);
        let end = utf8_offset_for_utf16_in_str(&self.text, range.end, true);
        self.text.get(start..end).map(str::to_owned)
    }

    /// Replace the marked, selected or requested range with `new_text`.
    ///
    /// The precedence is IME first, then the live selection, then the range the platform asked for:
    /// a composition in flight owns the caret until it commits. Line breaks are dropped rather than
    /// folded to a space — see the type's own docs.
    ///
    /// Returns whether the text changed, so a caller can notify exactly once.
    pub(super) fn replace(
        &mut self,
        requested: Option<Range<usize>>,
        new_text: &str,
        marked_selection: Option<Range<usize>>,
    ) -> bool {
        let mut replacement = self.selection();
        if let Some(marked) = self.marked_range() {
            replacement = marked;
        } else if replacement.is_empty()
            && let Some(requested) = requested
            && let Some(normalized) = self.normalized(&requested)
        {
            replacement = normalized;
        }
        let start = utf8_offset_for_utf16_in_str(&self.text, replacement.start, false);
        let end = utf8_offset_for_utf16_in_str(&self.text, replacement.end, true);
        let inserted: String = new_text
            .chars()
            .filter(|ch| !matches!(ch, '\r' | '\n'))
            .collect();
        if self.text.get(start..end) == Some(inserted.as_str()) {
            return false;
        }
        self.text.replace_range(start..end, &inserted);
        let units = inserted.encode_utf16().count();
        let inserted_range = replacement.start..replacement.start.saturating_add(units);
        if let Some(relative) = marked_selection {
            self.marked_range_utf16 = Some(inserted_range.clone());
            let anchor = inserted_range
                .start
                .saturating_add(relative.start.min(units));
            let caret = inserted_range.start.saturating_add(relative.end.min(units));
            self.selection_utf16 = anchor.min(caret)..anchor.max(caret);
            self.selection_reversed = caret < anchor;
        } else {
            self.marked_range_utf16 = None;
            let caret = inserted_range.end;
            self.selection_utf16 = caret..caret;
            self.selection_reversed = false;
        }
        true
    }

    /// Delete the selection, or one character either side of the caret.
    ///
    /// Returns whether anything was removed, so backspace at the start of the field is a no-op
    /// rather than a notification.
    pub(super) fn delete(&mut self, backward: bool) -> bool {
        let range = self.selection();
        let target = if !range.is_empty() {
            range
        } else {
            let caret = self.caret_utf16();
            let adjacent = self.adjacent_caret_utf16(caret, !backward);
            if adjacent == caret {
                return false;
            }
            adjacent.min(caret)..adjacent.max(caret)
        };
        self.replace(Some(target), "", None)
    }

    /// Empty the line and collapse the caret. Returns whether anything was cleared.
    pub(super) fn clear(&mut self) -> bool {
        if self.text.is_empty() {
            return false;
        }
        self.text.clear();
        self.selection_utf16 = 0..0;
        self.selection_reversed = false;
        self.marked_range_utf16 = None;
        true
    }

    /// Hand the buffer over and leave an empty one behind, so the caller owns the only copy that
    /// survives the trip to the unlock task.
    pub(super) fn take(&mut self) -> Zeroizing<String> {
        let taken = std::mem::replace(&mut self.text, Zeroizing::new(String::new()));
        self.selection_utf16 = 0..0;
        self.selection_reversed = false;
        self.marked_range_utf16 = None;
        taken
    }
}

pub(super) struct WorkspaceUnlockPrompt {
    pub(super) path: std::path::PathBuf,
    pub(super) passphrase: SecretLine,
    pub(super) busy: bool,
    pub(super) error: Option<String>,
    /// The password line's bounds while it paints. The platform asks for them to place the caret a
    /// click asked for and to position the IME candidate window.
    pub(super) bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
}

pub(super) struct MovePickerState {
    pub(super) file_id: FileId,
    pub(super) source: VaultRelativePath,
    pub(super) destination: Option<VaultRelativePath>,
}

impl WorkspaceWindow {
    pub(super) fn is_encrypted(&self) -> bool {
        self.vault.storage.kind() == VaultStorageKind::CryptomatorV8
    }

    /// Whether `path` is an encrypted container that will need a passphrase.
    pub(super) fn path_needs_passphrase(path: &std::path::Path) -> bool {
        matches!(
            detect_vault_format(path),
            Ok(DetectedVaultFormat::CryptomatorV8Candidate)
        )
    }

    /// The prompt's text buffer, for the platform's text-input path.
    pub(super) fn unlock_field(&self) -> Option<&SecretLine> {
        self.unlock_prompt.as_ref().map(|prompt| &prompt.passphrase)
    }

    pub(super) fn unlock_field_mut(&mut self) -> Option<&mut SecretLine> {
        self.unlock_prompt
            .as_mut()
            .map(|prompt| &mut prompt.passphrase)
    }

    /// Open the passphrase prompt over the workspace.
    ///
    /// The keyboard has to be *moved*, not assumed: the surface that owned it when the reader asked
    /// for this vault — the settings font filter, the vault switcher — is being closed by the same
    /// call, and a focus handle whose element is no longer painted delivers no text input at all.
    /// `window` is a handle rather than `&mut Window` because a switch can also be asked for from
    /// an async continuation that holds no window reference.
    pub(super) fn show_unlock_prompt(
        &mut self,
        path: std::path::PathBuf,
        window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        self.unlock_prompt = Some(WorkspaceUnlockPrompt {
            path,
            passphrase: SecretLine::new(),
            busy: false,
            error: None,
            bounds: Rc::new(RefCell::new(None)),
        });
        let focus = self.focus_handle.clone();
        let _ = window.update(cx, |_, window, app| window.focus(&focus, app));
        cx.notify();
    }

    pub(super) fn cancel_unlock_prompt(&mut self, cx: &mut Context<Self>) {
        // Cancelling clears the field before the prompt goes away (§11.3), and dropping the prompt
        // then drops the buffer itself: nothing about the attempt is written to settings, logs or
        // the recent list.
        if let Some(mut prompt) = self.unlock_prompt.take() {
            prompt.passphrase.clear();
        }
        cx.notify();
    }

    /// Whether one of this module's modal dialogs owns the keyboard.
    ///
    /// The two dialogs are modal, but they live inside the workspace entity, so gpui still matches
    /// a chord like `Cmd+V` against the workspace keymap and dispatches the action *here*. Every
    /// action that would read or write the note behind the dialog therefore asks this first; the
    /// answer is the same one `on_key_down` gives when it returns early for the dialogs.
    pub(super) fn encrypted_dialog_owns_keyboard(&self) -> bool {
        self.unlock_prompt.is_some() || self.move_picker.is_some()
    }

    /// `Cmd+V` / `Shift+Cmd+V` while the prompt is open: the clipboard is how a password manager
    /// fills the field (§11.2), so the text lands in the password line and never in the note.
    pub(super) fn paste_into_unlock_prompt(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        let Some(field) = self.unlock_field_mut() else {
            return false;
        };
        let changed = field.replace(None, text, None);
        if changed {
            cx.notify();
        }
        changed
    }

    /// `Cmd+A` while the prompt is open: select the password line, not the note behind it.
    pub(super) fn select_all_in_unlock_prompt(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(field) = self.unlock_field_mut() else {
            return false;
        };
        field.select_all();
        cx.notify();
        true
    }

    pub(super) fn submit_unlock_prompt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(prompt) = self.unlock_prompt.as_mut() else {
            return;
        };
        if prompt.busy {
            return;
        }
        if prompt.passphrase.is_empty() {
            prompt.error = Some(tr("Enter the vault password.").into());
            cx.notify();
            return;
        }
        let path = prompt.path.clone();
        let passphrase = prompt.passphrase.take();
        prompt.busy = true;
        prompt.error = None;
        let window_handle = window.window_handle();
        // The prompt leaves the screen at once: the KDF runs on a blocking worker and the workspace
        // answers with the ordinary "Opening vault…" notice, so the window never freezes (§11.3).
        self.unlock_prompt = None;
        self.request_vault_switch_with_passphrase(path, Some(passphrase), window_handle, cx);
        cx.notify();
    }

    /// Keyboard half of the unlock prompt. Printable text arrives through `EntityInputHandler`.
    ///
    /// Returns whether the keystroke was consumed, which is the same answer as "stop propagation":
    /// a `false` here is the platform being told that this key is text input, exactly as the vault
    /// switcher and the filter fields answer.
    pub(super) fn handle_unlock_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.unlock_prompt.is_none() {
            return false;
        }
        let key = event.keystroke.key.as_str();
        let selection = self
            .unlock_field()
            .map(SecretLine::selection)
            .unwrap_or_default();
        match key {
            "escape" => {
                self.cancel_unlock_prompt(cx);
                cx.stop_propagation();
            }
            "enter" => {
                self.submit_unlock_prompt(window, cx);
                cx.stop_propagation();
            }
            "backspace" | "delete" => {
                let backward = key == "backspace";
                if self
                    .unlock_field_mut()
                    .is_some_and(|field| field.delete(backward))
                {
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "left" | "right" | "home" | "end" => {
                let forward = key == "right" || key == "end";
                let extend = event.keystroke.modifiers.shift;
                if let Some(field) = self.unlock_field_mut() {
                    match key {
                        "home" | "end" => field.move_caret_to_edge(key == "end", extend),
                        _ => {
                            if !selection.is_empty() && !extend {
                                // Collapse to the near edge first, the way every field does.
                                let edge = if forward {
                                    selection.end
                                } else {
                                    selection.start
                                };
                                field.set_selection(edge, edge);
                            } else {
                                field.move_caret(forward, extend);
                            }
                        }
                    }
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "a" | "c" | "v" | "x"
                if (event.keystroke.modifiers.platform || event.keystroke.modifiers.control)
                    && !event.keystroke.modifiers.alt =>
            {
                // Not reached in a normal build: gpui matches the keymap *before* it dispatches a
                // `KeyDown`, so `Cmd+A/C/V/X` arrive as the `SelectAll`/`Copy`/`Paste`/`Cut`
                // actions and are answered by `on_select_all` and friends, which route them here
                // through `select_all_in_unlock_prompt` and `paste_into_unlock_prompt`. The arm
                // stays so that a window whose bindings are missing does not swallow the chord.
                return false;
            }
            _ if !event.keystroke.modifiers.platform
                && !event.keystroke.modifiers.control
                && !event.keystroke.modifiers.alt =>
            {
                // Ordinary text: let the platform deliver it to the input handler, which routes it
                // back to this prompt. Stopping propagation here is what would make typing inert.
                return false;
            }
            _ => {
                cx.stop_propagation();
            }
        }
        true
    }

    /// Open the logical folder picker for `file_id`.
    ///
    /// Encrypted folders have no native path the system picker could show — only ciphertext
    /// directories — so the answer has to come from the tree the storage adapter already decrypted.
    pub(super) fn begin_logical_move(&mut self, file_id: FileId, cx: &mut Context<Self>) {
        let Some(source) = self
            .vault
            .tree
            .node(file_id)
            .map(|node| node.relative_path.clone())
        else {
            return;
        };
        let destination = source
            .0
            .parent()
            .filter(|parent| !parent.as_str().is_empty())
            .map(|parent| VaultRelativePath(parent.to_path_buf()));
        self.move_picker = Some(MovePickerState {
            file_id,
            source,
            destination,
        });
        cx.notify();
    }

    pub(super) fn cancel_logical_move(&mut self, cx: &mut Context<Self>) {
        self.move_picker = None;
        cx.notify();
    }

    pub(super) fn confirm_logical_move(&mut self, cx: &mut Context<Self>) {
        let Some(picker) = self.move_picker.take() else {
            return;
        };
        self.finish_move_to_folder(picker.file_id, picker.destination);
        cx.notify();
    }

    /// Keyboard half of the folder picker. It never takes text, so it answers for every key.
    pub(super) fn handle_move_picker_key(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.move_picker.is_none() {
            return false;
        }
        match event.keystroke.key.as_str() {
            "escape" => self.cancel_logical_move(cx),
            "enter" => self.confirm_logical_move(cx),
            _ => {}
        }
        cx.stop_propagation();
        true
    }

    /// Flush encrypted per-vault state synchronously before the lock is released.
    ///
    /// The order is the one handbook §7.3 fixes: nothing new is accepted (the caller has already
    /// refused a dirty or conflicted document), the session and decorations go into the SQLCipher
    /// private state, the index is flushed, and only then does the window — and with it the storage
    /// handle, the master key and the container lock — go away.
    fn flush_encrypted_state(&mut self) {
        self.capture_active_view_state();
        self.sync_session_model();
        self.persist_vault_metadata();
        let Some(private_state) = self.vault.private_state.clone() else {
            return;
        };
        let result = (|| -> Result<(), String> {
            let database = private_state
                .lock()
                .map_err(|_| "private state lock poisoned".to_owned())?;
            let session = serde_json::to_vec(&self.vault.session)
                .map_err(|_| "session serialization failed".to_owned())?;
            database
                .put_private_state("session", "vault", &session)
                .map_err(|error| error.to_string())?;
            let decorations = serde_json::to_vec(&self.vault.decorations)
                .map_err(|_| "decorations serialization failed".to_owned())?;
            database
                .put_private_state("vault", "decorations", &decorations)
                .map_err(|error| error.to_string())?;
            Ok(())
        })();
        if let Err(error) = result {
            tracing::warn!(%error, "failed to flush encrypted session state");
        }
        if let Err(error) = self.index_writer.flush() {
            tracing::warn!(%error, "failed to flush encrypted search index before lock");
        }
    }

    /// Lock the encrypted vault and return to the landing screen.
    ///
    /// Refuses while any document is dirty, saving, conflicted, missing or in error: the in-memory
    /// copy is the only one at that point, and the handbook forbids clearing it. The refusal is a
    /// notice rather than a dialog because the reader's answer is an ordinary save, after which
    /// Lock works — the command is safe to press twice.
    pub(super) fn lock_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_encrypted() {
            self.show_notice(tr("Lock is available for encrypted vaults"));
            cx.notify();
            return;
        }
        if let Some(document) = self
            .vault
            .documents
            .values()
            .find(|document| !matches!(document.disk.save_state, SaveState::Clean))
        {
            let name = document.relative_path.file_name();
            self.show_notice(tr_args(
                "Save or resolve {name} before locking the vault; nothing was closed.",
                &[("name", name)],
            ));
            cx.notify();
            return;
        }
        self.flush_encrypted_state();
        let settings = self.app.settings.clone();
        let diagnostics = self.app.diagnostics;
        // The encrypted branch of the watcher holds a decrypted storage handle, so it is joined
        // here rather than left to its own Drop: a lock must not wait a poll interval for a thread
        // that is still holding the container's key material.
        if let Some(service) = self.watcher_service.as_mut() {
            service.stop(true);
        }
        let _ = window.replace_root(cx, move |window, _cx| {
            LandingWindow::new(settings, diagnostics, window)
        });
    }

    pub(super) fn on_lock_vault(
        &mut self,
        _: &crate::commands::LockVault,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.context_menu = None;
        self.lock_vault(window, cx);
    }

    /// The persistent lock indicator (handbook §11.4): a chip in the top command bar that says the
    /// open vault is protected. It is not a button — an accidental click that locked the vault would
    /// be a worse neighbour than a status the reader has to read twice — so the command itself lives
    /// in the `⋯` menu and in the application menu.
    pub(super) fn render_vault_lock_indicator(&self) -> gpui::Div {
        let ui_font_size = self.app.settings.ui_font_size * self.app.settings.ui_zoom;
        div()
            .h(rems(TOPBAR_CONTROL_HEIGHT / 16.0))
            .px_2()
            .flex_none()
            .rounded_sm()
            .flex()
            .items_center()
            .gap_1()
            .text_size(scaled_ui_text_px(ui_font_size, 11.0))
            .text_color(TEXT_MUTED)
            .child(icons::icon(icons::LOCK, TOPBAR_ICON_SIZE - 3.0, ACCENT))
            .child(tr("Protected"))
    }

    /// The two modal dialogs, drawn last so they are above every surface of the workspace.
    pub(super) fn render_encrypted_overlays(
        &mut self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        // A dialog layer is a **window-sized overlay**, not a flex row after the shell.
        //
        // `modal_backdrop()` positions itself absolutely, and an absolute child resolves against its
        // nearest positioned ancestor. A plain `div()` is `position: relative` in gpui, so this layer
        // used to be a zero-height flex item after the full-height shell: the backdrop covered a
        // 0 × 0 box at the window's bottom edge, the panel was centred on that edge, and the reader
        // saw the lower half of the unlock prompt cut off by the window (iteration 102, item 1). The
        // landing wizard had the same defect and was fixed in iteration 101; this is the workspace
        // half of that correction. Only a layer with an open dialog takes the size, so a frame with
        // no dialog adds no full-window hitbox behind the editor.
        let modal_open = self.unlock_prompt.is_some() || self.move_picker.is_some();
        let mut root = div().id("encrypted-overlays");
        if modal_open {
            root = root.absolute().top_0().left_0().size_full();
        }
        if let Some(prompt) = self.unlock_prompt.as_ref() {
            let name = prompt
                .path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("Encrypted vault")
                .to_owned();
            let busy = prompt.busy;
            let error = prompt.error.clone();
            let can_submit = !busy && !prompt.passphrase.is_empty();
            let focus = self.focus_handle.clone();
            let paint_focus = focus.clone();
            let input_entity = cx.entity();
            let input_bounds = prompt.bounds.clone();
            root = root.child(
                modal_backdrop()
                    .child(
                        modal_panel("workspace-unlock-prompt", tr("Unlock encrypted vault"))
                            // The prompt owns the keyboard: this handle is what makes a click
                            // inside the dialog keep text input routed to the workspace entity.
                            .track_focus(&focus)
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.app.settings, 12.0))
                                    .text_color(TEXT_MUTED)
                                    .child(name),
                            )
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.app.settings, 11.5))
                                    .text_color(TEXT_MUTED)
                                    .child(tr(
                                        "The password is not saved. Closing this prompt leaves the vault locked.",
                                    )),
                            )
                            // The password line's own input surface: it registers the workspace's
                            // platform input handler for this frame (the editor's own surface may
                            // not be painted at all — an empty vault has no note to paint) and
                            // records the line's bounds for a click and the IME window.
                            .child(
                                div().relative().w_full().child(password_field(
                                    &self.app.settings,
                                    "workspace-unlock-password",
                                    prompt.passphrase.as_str(),
                                    unlock_caret_chars(prompt),
                                    busy,
                                )).child(
                                    canvas(
                                        move |bounds, _, _| {
                                            *input_bounds.borrow_mut() = Some(bounds);
                                        },
                                        move |bounds, _, window, app| {
                                            window.handle_input(
                                                &paint_focus,
                                                ElementInputHandler::new(bounds, input_entity.clone()),
                                                app,
                                            );
                                        },
                                    )
                                    .absolute()
                                    .top(px(0.0))
                                    .right(px(0.0))
                                    .bottom(px(0.0))
                                    .left(px(0.0)),
                                ),
                            )
                            .when_some(error, |panel, error| {
                                panel.child(
                                    div()
                                        .text_size(ui_text_px(&self.app.settings, 11.5))
                                        .text_color(ERROR)
                                        .child(SharedString::from(error)),
                                )
                            })
                            .child(
                                div()
                                    .flex()
                                    .justify_end()
                                    .gap_2()
                                    .child(dialog_button(
                                        "workspace-unlock-cancel",
                                        tr("Cancel"),
                                        false,
                                        false,
                                        cx.listener(|this, _, _, cx| {
                                            this.cancel_unlock_prompt(cx);
                                        }),
                                    ))
                                    .child(dialog_button(
                                        "workspace-unlock-submit",
                                        if busy { tr("Unlocking…") } else { tr("Unlock") },
                                        true,
                                        can_submit,
                                        cx.listener(|this, _, window, cx| {
                                            this.submit_unlock_prompt(window, cx);
                                        }),
                                    )),
                            ),
                    ),
            );
        }
        if let Some(picker) = self.move_picker.as_ref() {
            let source = picker.source.clone();
            let selected = picker.destination.clone();
            let mut folders = self
                .vault
                .tree
                .nodes
                .iter()
                .filter(|node| matches!(&node.kind, VaultNodeKind::Folder))
                .map(|node| node.relative_path.clone())
                .collect::<Vec<_>>();
            folders.sort_by(|left, right| left.0.cmp(&right.0));
            let mut list = div().flex().flex_col().gap_1();
            list = list.child(folder_row(
                &self.app.settings,
                SharedString::from("move-picker-root"),
                tr("Vault root"),
                0,
                selected.is_none(),
                cx.listener(|this, _, _, cx| {
                    if let Some(picker) = this.move_picker.as_mut() {
                        picker.destination = None;
                        cx.notify();
                    }
                }),
            ));
            for (index, folder) in folders.into_iter().enumerate() {
                let depth = folder.0.components().count().saturating_sub(1);
                let label = folder.0.file_name().unwrap_or("Folder").to_owned();
                let is_selected = selected.as_ref() == Some(&folder);
                let target = folder.clone();
                list = list.child(folder_row(
                    &self.app.settings,
                    SharedString::from(format!("move-picker-folder-{index}")),
                    label,
                    depth,
                    is_selected,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(picker) = this.move_picker.as_mut() {
                            picker.destination = Some(target.clone());
                            cx.notify();
                        }
                    }),
                ));
            }
            let invalid = selected
                .as_ref()
                .is_some_and(|folder| path_is_within(folder, &source));
            let focus = self.focus_handle.clone();
            root = root.child(
                modal_backdrop().child(
                    modal_panel("workspace-move-picker", tr("Move to folder"))
                        .track_focus(&focus)
                        .child(
                            div()
                                .text_size(ui_text_px(&self.app.settings, 11.5))
                                .text_color(TEXT_MUTED)
                                .child(tr(
                                    "Encrypted folders are logical names; the system picker cannot see them.",
                                )),
                        )
                        .child(
                            div()
                                .id("workspace-move-picker-list")
                                .max_h(rems(320.0 / 16.0))
                                .overflow_y_scroll()
                                .child(list),
                        )
                        .when(invalid, |panel| {
                            panel.child(
                                div()
                                    .text_size(ui_text_px(&self.app.settings, 11.5))
                                    .text_color(ERROR)
                                    .child(tr(
                                        "A folder cannot be moved into itself or its descendants",
                                    )),
                            )
                        })
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap_2()
                                .child(dialog_button(
                                    "workspace-move-cancel",
                                    tr("Cancel"),
                                    false,
                                    false,
                                    cx.listener(|this, _, _, cx| {
                                        this.cancel_logical_move(cx);
                                    }),
                                ))
                                .child(dialog_button(
                                    "workspace-move-confirm",
                                    tr("Move"),
                                    true,
                                    !invalid && selected != Some(source),
                                    cx.listener(|this, _, _, cx| {
                                        this.confirm_logical_move(cx);
                                    }),
                                )),
                        ),
                ),
            );
        }
        root
    }
}

pub(super) fn modal_backdrop() -> gpui::Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::rgba(0x00000088))
        .occlude()
        // The backdrop is the dialog's own modal barrier: a click that lands on it is consumed
        // rather than falling through to the tree or the editor behind.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

pub(super) fn modal_panel(id: &'static str, title: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        // The dialog's own text input is painted as an absolutely positioned surface inside it
        // (the same shape every field in the shell uses), and an absolute child needs a positioned
        // ancestor.
        .relative()
        .w(rems(460.0 / 16.0))
        .max_w(rems(680.0 / 16.0))
        .p_5()
        .rounded_lg()
        .bg(BG_TAB)
        .border_1()
        .border_color(BORDER)
        .shadow_lg()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .text_size(rems(15.0 / 16.0))
                .text_color(TEXT)
                .child(title),
        )
}

/// The caret the unlock field paints, as a character offset into the password.
///
/// `SecretLine` stores its selection in UTF-16 code units, while the mask is one `•` per character;
/// the two spaces differ for an astral character. Converting here keeps the field a display
/// function and keeps the byte/character conversion in one place.
fn unlock_caret_chars(prompt: &WorkspaceUnlockPrompt) -> usize {
    let selection = prompt.passphrase.selection();
    let caret_utf16 = if prompt.passphrase.selection_reversed() {
        selection.start
    } else {
        selection.end
    };
    let byte = utf8_offset_for_utf16_in_str(prompt.passphrase.as_str(), caret_utf16, false);
    prompt.passphrase.as_str()[..byte].chars().count()
}

/// One masked password line with a caret at `caret_chars`.
///
/// The mask is split around the caret rather than appended as one run, so the caret stands where the
/// insertion point is (iteration 102, item 1). The byte offset is the character count times
/// [`MASKED_GLYPH`]'s length: a bullet is three UTF-8 bytes, so slicing the mask by the character
/// count is the iteration-101 panic in a new place, and one constant keeps the two in step.
pub(super) fn password_field(
    settings: &AppSettings,
    id: &'static str,
    value: &str,
    caret_chars: usize,
    disabled: bool,
) -> gpui::Stateful<gpui::Div> {
    let masked = MASKED_GLYPH.repeat(value.chars().count());
    let caret = (caret_chars.min(value.chars().count()) * MASKED_GLYPH.len()).min(masked.len());
    let (before, after) = if value.is_empty() {
        ("", tr("Password"))
    } else {
        (&masked[..caret], &masked[caret..])
    };
    div()
        .id(id)
        .h(rems(38.0 / 16.0))
        .w_full()
        .px_3()
        .rounded_md()
        .bg(BG_ROOT)
        .border_1()
        .border_color(if disabled { BORDER } else { ACCENT })
        .flex()
        .items_center()
        .text_size(ui_text_px(settings, 13.0))
        .text_color(if value.is_empty() { TEXT_MUTED } else { TEXT })
        .child(SharedString::from(before.to_owned()))
        .child(caret_slot(!disabled, rems(CARET_SLOT_HEIGHT / 16.0)))
        .child(SharedString::from(after.to_owned()))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn folder_row(
    settings: &AppSettings,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    depth: usize,
    selected: bool,
    listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let id: SharedString = id.into();
    let label: SharedString = label.into();
    div()
        .id(id)
        .h(rems(30.0 / 16.0))
        .w_full()
        .pl(rems((8 + depth * 14) as f32 / 16.0))
        .pr_2()
        .rounded_sm()
        .flex()
        .items_center()
        .gap_2()
        .cursor_pointer()
        .text_size(ui_text_px(settings, 12.0))
        .text_color(TEXT)
        .when(selected, |row| row.bg(BG_SELECTED))
        .hover(|style| style.bg(BG_HOVER))
        .on_click(listener)
        .child(
            div()
                .w(rems(14.0 / 16.0))
                .flex_none()
                .text_color(ACCENT)
                .child(if selected { "✓" } else { "" }),
        )
        .child(label)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn dialog_button(
    id: &'static str,
    label: impl Into<SharedString>,
    primary: bool,
    enabled: bool,
    listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let label: SharedString = label.into();
    let mut button = div()
        .id(id)
        .h(rems(34.0 / 16.0))
        .px_4()
        .rounded_md()
        .border_1()
        .border_color(BORDER)
        .flex()
        .items_center()
        .justify_center()
        .text_size(rems(12.0 / 16.0))
        .text_color(if enabled { TEXT } else { TEXT_MUTED })
        .child(label);
    if primary {
        button = button.bg(if enabled { ACCENT } else { BG_SELECTED });
    } else {
        button = button.bg(BG_SELECTED);
    }
    if enabled {
        button = button
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .on_click(listener);
    }
    button
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pasted password is inserted as it is, except for line breaks.
    ///
    /// Every other single-line field in the shell folds a pasted newline into a space. A password
    /// must not silently gain a character, so the break is dropped instead — and this is the one
    /// place a password manager's clipboard can turn a 20-character passphrase into a 19-character
    /// one if the rule ever drifts.
    #[test]
    fn a_pasted_password_drops_line_breaks_instead_of_folding_them() {
        let mut line = SecretLine::new();
        assert!(line.replace(None, "correct horse\nbattery\r\nstaple", None));
        assert_eq!(line.as_str(), "correct horsebatterystaple");
        assert_eq!(line.selection(), 26..26, "the caret follows the insertion");
    }

    /// `Cmd+A` selects the whole line and leaves the caret at its end, which is what the platform
    /// reports back to a select-all it did not perform itself.
    #[test]
    fn select_all_covers_the_whole_line_with_the_caret_at_its_end() {
        let mut line = SecretLine::new();
        line.replace(None, "пароль🔑", None);
        line.select_all();
        assert_eq!(
            line.selection(),
            0..8,
            "eight UTF-16 units, not eight chars"
        );
        assert!(!line.selection_reversed());
    }

    /// Copying is refused for a password line, so the only read-back the wizard has is this: the
    /// selection, in bytes, or nothing at all when nothing is selected.
    #[test]
    fn selected_text_is_the_selection_and_nothing_when_it_is_empty() {
        let mut line = SecretLine::new();
        line.replace(None, "ключ🔑", None);
        assert_eq!(
            line.selected_text(),
            None,
            "a collapsed caret selects nothing"
        );
        line.set_selection(0, 4);
        assert_eq!(line.selected_text().as_deref(), Some("ключ"));
        line.set_selection(4, 6);
        assert_eq!(
            line.selected_text().as_deref(),
            Some("🔑"),
            "a surrogate pair is one character on both sides of the conversion"
        );
    }

    /// Clearing reports whether there was anything to clear, so a caller notifies once and an
    /// already-empty line stays quiet.
    #[test]
    fn clear_empties_the_line_and_reports_whether_it_had_anything() {
        let mut line = SecretLine::new();
        line.replace(None, "secret", None);
        assert!(line.clear());
        assert_eq!(line.as_str(), "");
        assert_eq!(line.selection(), 0..0);
        assert!(!line.clear(), "an empty line has nothing to clear");
    }
}
