//! The window's half of the development control channel (iteration 92, item 4).
//!
//! The socket, the protocol and the request queue live in `crate::debug_bridge`; this file is what
//! the UI thread does with a command. Two rules shape it:
//!
//! * **A command is one call into the reader's own path.** Text goes through the platform input
//!   handler, a key goes through `Window::dispatch_keystroke` and therefore through the keymap and
//!   the action handlers, and a resize goes through `Window::resize`. A harness that reached into
//!   the model directly would be able to prove things about a state the real app cannot reach.
//! * **The snapshot reports what the window holds, not what it intends.** Widths are the ones the
//!   last frame shaped at, the scrollbar reads the same `scrollbar_metrics` the renderer draws from,
//!   and the spelling state is the live one — which is what makes the two open defects measurable
//!   instead of described.

use super::*;
use crate::debug_bridge::Command;

/// The main window's title. The workspace sets it on every frame and the snapshot reports it so a
/// screenshot client can match the window by title after matching it by pid (iteration 123
/// follow-up). The About and Settings windows have their own titles and are never the capture
/// target.
pub(super) const MAIN_WINDOW_TITLE: &str = "InkVault";

/// What the last completed frame painted, for the snapshot.
///
/// Sampled during `render_editor`, because that is the one place the width the glyphs were shaped at
/// exists. Reading it from the snapshot instead would answer with the *next* frame's inputs and make
/// a latency measurement impossible to interpret.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DebugFrame {
    /// Frames built since the window opened. A resize that has not repainted yet shows up as an
    /// unchanged count, which is how "the frame landed" is told apart from "the state changed".
    pub(super) frames: u64,
    /// The width the rows were shaped at, in logical pixels.
    pub(super) readable_width: f32,
    /// The editor list's viewport width as the last frame saw it.
    pub(super) viewport_width: f32,
    /// The width the editor scroll surface actually had when it painted, recorded by the
    /// reconciliation canvas. A value that differs from `viewport_width` means the rows in that
    /// frame were shaped at the previous width and the follow-up frame is already requested.
    pub(super) painted_viewport_width: f32,
    /// The wrap width published to every readout that models wrapping.
    pub(super) wrap_columns: usize,
    /// The window's frame on screen when the frame was built, in logical pixels of the global
    /// coordinate space. `None` before the first frame. This is the identity a screenshot client
    /// reads (with the pid and title) instead of guessing at a window rectangle.
    pub(super) window_bounds: Option<Bounds<Pixels>>,
    /// The display scale factor the frame was rendered at.
    pub(super) window_scale: f32,
    /// Whether the window was the active (key) window when the frame was built.
    pub(super) window_active: bool,
}

/// Apply one input command to the window. Returns the reply the driver receives.
///
/// `State`, `Quit` and the snapshot live on the entity side (`WorkspaceWindow::debug_snapshot`), so
/// this function only sees the commands that need a `&mut Window`.
pub(super) fn apply_window_command(
    command: &Command,
    window: &mut Window,
    cx: &mut App,
) -> serde_json::Value {
    match command {
        Command::Type { text } => {
            let mut typed = 0usize;
            for character in text.chars() {
                let stroke = match character {
                    ' ' => "space".to_owned(),
                    '\n' => "enter".to_owned(),
                    '\t' => "tab".to_owned(),
                    other => other.to_string(),
                };
                if dispatch_stroke(&stroke, window, cx) {
                    typed += 1;
                }
            }
            serde_json::json!({"ok": true, "typed": typed})
        }
        Command::Key { stroke } => {
            let handled = dispatch_stroke(stroke, window, cx);
            serde_json::json!({"ok": true, "handled": handled})
        }
        Command::Resize { width, height } => {
            window.resize(gpui::size(gpui::px(*width), gpui::px(*height)));
            serde_json::json!({"ok": true})
        }
        Command::State
        | Command::Wheel { .. }
        | Command::Click { .. }
        | Command::Paste { .. }
        | Command::Drag { .. }
        | Command::OpenInSplit { .. }
        | Command::ActivatePane { .. }
        | Command::ClosePane { .. }
        | Command::Quit => {
            serde_json::json!({"ok": false, "error": "this command is executed on the entity"})
        }
    }
}

/// One keystroke, through the keymap and the action handlers exactly as a pressed key is.
///
/// `Keystroke::parse_with_os` answers an error for a string that is not a binding, and that is a
/// request error rather than a silent no-op: a driver that typed `cmd+shift+z` instead of
/// `cmd-shift-z` should be told, not left to believe the app ignored the key. The stroke is a
/// command argument, not a `'static` literal, so it goes through the dynamic parser with the
/// host OS that the application already reports.
fn dispatch_stroke(stroke: &str, window: &mut Window, cx: &mut App) -> bool {
    let Ok(keystroke) = gpui::Keystroke::parse_with_os(stroke, cx.platform_info().os) else {
        tracing::warn!(target: "inkvault::debug", stroke, "unparseable keystroke");
        return false;
    };
    window.dispatch_keystroke(keystroke, cx)
}

/// A painted rectangle as JSON, or `null` before the first frame captures it.
///
/// The probe needs a **window-coordinate** target to click. Reporting the painted bounds is the only
/// honest answer: computing one from the viewport or the window size would guess at the inset the
/// renderer applied (minimap margin, scrollbar width, zoom), which is exactly the sort of guess a
/// synthetic click must not make.
fn bounds_json(bounds: Option<Bounds<Pixels>>) -> serde_json::Value {
    bounds.map_or(serde_json::Value::Null, |bounds| {
        serde_json::json!({
            "left": f32::from(bounds.left()),
            "top": f32::from(bounds.top()),
            "right": f32::from(bounds.right()),
            "bottom": f32::from(bounds.bottom()),
            "width": f32::from(bounds.size.width),
            "height": f32::from(bounds.size.height),
        })
    })
}

impl WorkspaceWindow {
    /// One pane of the active tab, as `state.split.panes` reports it (iteration 123 follow-up).
    ///
    /// The active pane's numbers come from the window's own editor list and scrollbar slots; an
    /// inactive pane's come from its persistent read-only surface's handle (`split_pane_handles`).
    /// Both are the values the renderer paints from, so a probe reading `scroll_top`, the list
    /// viewport or the painted scrollbar rectangles sees the same numbers a wheel event or a click
    /// will act on.
    fn debug_pane_snapshot(
        &self,
        index: usize,
        pane: &crate::models::vault_model::TabPane,
        active: bool,
        path: Option<String>,
    ) -> serde_json::Value {
        let has_plan = self.read_aloud_pane_plan(pane.id).is_some();
        let player_visible = self.read_aloud_panel_visible_for(Some(pane.id));
        let handle = (!active)
            .then(|| self.split_pane_handles.get(&pane.id))
            .flatten();
        let list = if active {
            Some(self.editor_list.clone())
        } else {
            handle.map(|handle| handle.list.clone())
        };
        let scrollbar_bounds = if active {
            *self.editor_scrollbar_bounds.borrow()
        } else {
            handle.and_then(|handle| *handle.scrollbar_bounds.borrow())
        };
        let thumb_bounds = if active {
            *self.editor_scrollbar_thumb_bounds.borrow()
        } else {
            handle.and_then(|handle| *handle.scrollbar_thumb_bounds.borrow())
        };
        let hovered = if active {
            *self.editor_scrollbar_hovered.borrow()
        } else {
            handle.is_some_and(|handle| *handle.scrollbar_hovered.borrow())
        };
        let scrollbar = if active {
            self.scrollbar_metrics(ScrollbarKind::Editor)
        } else {
            self.split_pane_scrollbar_metrics(pane.id)
        };
        let pointer_rows = if active {
            self.editor_pointer_rows.borrow().len()
        } else {
            handle.map_or(0, |handle| handle.pointer_rows.borrow().len())
        };
        let surface = active || self.split_pane_surfaces.contains_key(&pane.id);
        let viewport = list.as_ref().map(|list| list.viewport_bounds());
        let top = list.as_ref().map(|list| list.logical_scroll_top());
        serde_json::json!({
            "index": index,
            "id": pane.id.0,
            "active": active,
            "path": path,
            "items": list.as_ref().map_or(0, |list| list.item_count()),
            "scroll_top": top.map(|top| serde_json::json!({
                "item": top.item_ix,
                "offset": f32::from(top.offset_in_item),
            })),
            "list_viewport": viewport.map(|viewport| serde_json::json!({
                "left": f32::from(viewport.origin.x),
                "right": f32::from(viewport.right()),
                "width": f32::from(viewport.size.width),
                "height": f32::from(viewport.size.height),
                "top": f32::from(viewport.origin.y),
                "bottom": f32::from(viewport.bottom()),
            })),
            "scrollbar_track": bounds_json(scrollbar_bounds),
            "scrollbar_thumb": bounds_json(thumb_bounds),
            "scrollbar_hovered": hovered,
            "scrollbar": scrollbar.map(
                |(_origin_y, viewport_height, visible_fraction, progress)| serde_json::json!({
                    "viewport_height": viewport_height,
                    "visible_fraction": visible_fraction,
                    "progress": progress,
                })
            ),
            "pointer_rows": pointer_rows,
            "has_plan": has_plan,
            "player_visible": player_visible,
            "surface": surface,
        })
    }

    /// `{"cmd":"open_in_split","path":"…"}`: open a vault-relative path in a new pane of the
    /// active tab through the same [`Self::open_file_in_split`] flow the file list's "Open in
    /// Split" menu uses. Refusals carry the flow's own notice as the error.
    pub(super) fn debug_open_in_split(
        &mut self,
        path: &str,
        cx: &mut Context<Self>,
    ) -> serde_json::Value {
        let Some(node) = self
            .vault
            .tree
            .by_path(&VaultRelativePath(path.to_owned().into()))
        else {
            return serde_json::json!({
                "ok": false,
                "error": format!("no file at {path:?} in this vault"),
            });
        };
        let file_id = node.id;
        let before_panes = self.vault.active_tab().map_or(0, |tab| tab.panes.len());
        let before_active = self.vault.active_file();
        let before_notice = self
            .app
            .notice
            .as_ref()
            .map(|notice| (notice.message.clone(), notice.expires_at));
        self.open_file_in_split(file_id, cx);
        let after_panes = self.vault.active_tab().map_or(0, |tab| tab.panes.len());
        let opened = after_panes > before_panes || self.vault.active_file() != before_active;
        if opened {
            return serde_json::json!({"ok": true, "path": path, "panes": after_panes});
        }
        let error = self
            .app
            .notice
            .as_ref()
            .filter(|notice| Some((notice.message.clone(), notice.expires_at)) != before_notice)
            .map(|notice| notice.message.clone())
            .unwrap_or_else(|| "the file could not be opened in a split pane".to_owned());
        serde_json::json!({"ok": false, "error": error})
    }

    /// `{"cmd":"activate_pane","pane":1}`: focus pane `index` of the active tab through
    /// [`Self::activate_pane_flow`] — the same path a click on the pane takes.
    pub(super) fn debug_activate_pane(
        &mut self,
        index: usize,
        cx: &mut Context<Self>,
    ) -> serde_json::Value {
        let Some(pane_id) = self
            .vault
            .active_tab()
            .and_then(|tab| tab.panes.get(index))
            .map(|pane| pane.id)
        else {
            return serde_json::json!({
                "ok": false,
                "error": format!("no pane {index} in the active tab"),
            });
        };
        self.activate_pane_flow(pane_id);
        cx.notify();
        serde_json::json!({"ok": true, "active_pane": index})
    }

    /// `{"cmd":"close_pane","pane":1}`: close pane `index` of the active tab through
    /// [`Self::close_split_pane`]. A locked tab and the last remaining pane are refused.
    pub(super) fn debug_close_pane(
        &mut self,
        index: usize,
        cx: &mut Context<Self>,
    ) -> serde_json::Value {
        let Some(pane_id) = self
            .vault
            .active_tab()
            .and_then(|tab| tab.panes.get(index))
            .map(|pane| pane.id)
        else {
            return serde_json::json!({
                "ok": false,
                "error": format!("no pane {index} in the active tab"),
            });
        };
        let before = self.vault.active_tab().map_or(0, |tab| tab.panes.len());
        self.close_split_pane(pane_id, cx);
        let after = self.vault.active_tab().map_or(0, |tab| tab.panes.len());
        if after == before {
            return serde_json::json!({
                "ok": false,
                "error": "the pane was not closed (last pane, locked tab or unknown index)",
            });
        }
        serde_json::json!({"ok": true, "panes": after})
    }

    /// The state the window holds, as JSON.
    ///
    /// Deliberately flat and small: this is read by a script and by a person looking at one line of
    /// output, so the values are the ones a defect has to be described with — the width the last
    /// frame shaped at, whether the scrollbar was drawn, the caret, and the correction records that
    /// `Cmd+Z` reads.
    pub(super) fn debug_snapshot(&self) -> serde_json::Value {
        let viewport = self.editor_list.viewport_bounds();
        let scrollbar = self.scrollbar_metrics(ScrollbarKind::Editor).map(
            |(_origin_y, viewport_height, visible_fraction, progress)| {
                serde_json::json!({
                    "viewport_height": viewport_height,
                    "visible_fraction": visible_fraction,
                    "progress": progress,
                })
            },
        );
        // The text is included for a note small enough to be a fixture. A probe that cannot read
        // the buffer has to infer what happened from offsets, and "the word came back" is exactly
        // what must not be inferred.
        const DEBUG_TEXT_LIMIT: usize = 4096;
        let document = self
            .vault
            .active_document
            .and_then(|document_id| self.vault.documents.get(&document_id))
            .map(|document| {
                (
                    document.relative_path.0.as_str().to_owned(),
                    document.editor.revision().0,
                    document.editor.cursor_offset().0,
                    document
                        .editor
                        .selection()
                        .map(|(start, end)| [start.0, end.0]),
                    {
                        let source = document.editor.source();
                        (source.len() <= DEBUG_TEXT_LIMIT).then_some(source.to_string())
                    },
                )
            });
        let (path, revision, caret, selection, text) = match document {
            Some((path, revision, caret, selection, text)) => {
                (Some(path), Some(revision), Some(caret), selection, text)
            }
            None => (None, None, None, None, None),
        };
        let departed = self
            .spelling
            .departed
            .iter()
            .map(|record| {
                serde_json::json!({
                    "start": record.range.start.0,
                    "end": record.range.end.0,
                    "original": record.original,
                    "corrected": record.corrected,
                })
            })
            .collect::<Vec<_>>();
        let applied = self.spelling.applied.as_ref().map(|record| {
            serde_json::json!({
                "start": record.range.start.0,
                "end": record.range.end.0,
                "original": record.original,
                "corrected": record.corrected,
            })
        });
        let mut suppressed = self
            .spelling
            .suppressed
            .iter()
            .filter(|(document_id, _)| Some(*document_id) == self.vault.active_document)
            .map(|(_, word)| word.clone())
            .collect::<Vec<_>>();
        suppressed.sort();
        let frame = self.debug_frame.get();
        // Why a caret reveal did or did not move the viewport, as the four facts the decision is
        // built from (iteration 116, correction pass). Without them a probe can only see that the
        // scroll did not happen, not which gate declined.
        let reveal_line = self
            .vault
            .active_document
            .and_then(|document_id| self.vault.documents.get(&document_id))
            .map(|document| {
                document
                    .editor
                    .source_line_for_offset(document.editor.cursor_offset().0)
            });
        let reveal_target = reveal_line
            .zip(self.editor.current_projection())
            .and_then(|(line, map)| map.block_index_for_source_line(line));
        let reveal_layout_y = self
            .vault
            .active_document
            .and_then(|document_id| self.vault.documents.get(&document_id))
            .zip(reveal_line)
            .and_then(|(document, line)| {
                let cursor = document.editor.cursor_offset();
                let layouts = self.editor_block_layouts.borrow();
                let current = layouts.iter().find(|layout| layout.line_index == line)?;
                let visible = editor_block::source_to_visible_byte(current.block(), cursor)?;
                let local = editor_body_layout_local_byte(
                    visible,
                    current.visible_offset,
                    current.layout.len(),
                );
                let position = current.layout.caret_position_for_index(local)?;
                Some(f32::from(position.y))
            });
        let reveal_row = reveal_target.and_then(|index| {
            self.editor_pointer_rows
                .borrow()
                .iter()
                .find(|row| row.block_index == index)
                .map(|row| {
                    serde_json::json!({
                        "top": f32::from(row.bounds.top()),
                        "bottom": f32::from(row.bounds.bottom()),
                    })
                })
        });
        let reveal_window = self.editor_painted_window().map(|window| {
            serde_json::json!({
                "first": window.first_ix,
                "last": window.last_ix,
                "fully_visible": window.fully_visible,
            })
        });
        let reveal_pointer_rows = self.editor_pointer_rows.borrow().len();
        // The painted run, in block order, with the window coordinates the reveal measures. Without
        // it a probe can see that the target row is `None` but not whether the row was painted at
        // all or what the rows around it measured.
        let reveal_rows: Vec<_> = {
            let mut rows: Vec<_> = self
                .editor_pointer_rows
                .borrow()
                .iter()
                .map(|row| {
                    (
                        row.block_index,
                        f32::from(row.bounds.top()),
                        f32::from(row.bounds.bottom()),
                    )
                })
                .collect();
            rows.sort_by_key(|row| row.0);
            rows.into_iter()
                .map(|(index, top, bottom)| {
                    serde_json::json!({ "block": index, "top": top, "bottom": bottom })
                })
                .collect()
        };
        // The sidebar's missing-Git notice is the only startup surface for this state, so its
        // visibility is the thing a probe needs to read.
        let git_missing_notice = matches!(self.git.repo_state, GitRepoState::Missing)
            && !self.git_missing_notice_dismissed;
        // The executable the process resolved, so a launch with a stripped `PATH` can name what it
        // found instead of only reporting the state that resulted from it.
        let (git_binary_found, git_binary_searched): (Option<String>, Vec<String>) =
            match crate::git::git_binary() {
                crate::git::GitBinary::Found(program) => {
                    (Some(program.display().to_string()), Vec::new())
                }
                crate::git::GitBinary::Missing { searched } => (None, searched),
            };
        // The active tab's panes as the renderer paints them (iteration 123 follow-up). The active
        // pane reads the window's own editor list; every other pane reads its persistent read-only
        // surface's handle, so the scrollbar rectangles and scroll offsets here are the ones a
        // wheel event or a click on that pane acts on.
        let split_active_pane = self.vault.active_tab().and_then(|tab| {
            let active = tab.active_pane()?;
            tab.panes.iter().position(|pane| pane.id == active.id)
        });
        let split_panes: Vec<serde_json::Value> = self
            .vault
            .active_tab()
            .map(|tab| {
                tab.panes
                    .iter()
                    .enumerate()
                    .map(|(index, pane)| {
                        let path = pane
                            .current_file
                            .and_then(|file_id| self.vault.path_for_file(file_id))
                            .map(|path| path.0.to_string());
                        self.debug_pane_snapshot(
                            index,
                            pane,
                            Some(index) == split_active_pane,
                            path,
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        serde_json::json!({
            "window": {
                "frames": frame.frames,
                // The identity a screenshot client matches the window by (iteration 123
                // follow-up): the process, the title the workspace sets every frame, and the
                // painted bounds and scale of the frame that last shaped the rows.
                "title": MAIN_WINDOW_TITLE,
                "pid": std::process::id(),
                "bounds": bounds_json(frame.window_bounds),
                "scale": frame.window_scale,
                "active": frame.window_active,
            },
            "split": {
                "active_pane": split_active_pane,
                "pane_count": split_panes.len(),
                "panes": split_panes,
            },
            "editor": {
                "path": path,
                "revision": revision,
                "caret": caret,
                "selection": selection,
                "text": text,
                "readable_width": frame.readable_width,
                "viewport_width": frame.viewport_width,
                "wrap_columns": frame.wrap_columns,
                "painted_viewport_width": frame.painted_viewport_width,
                "code_block_wrap": self.app.settings.code_block_wrap,
                "list_viewport": {
                    "width": f32::from(viewport.size.width),
                    "height": f32::from(viewport.size.height),
                    // The window-coordinate band a row must sit inside to be seen. `caret_row`
                    // above is in the same coordinates, so a probe can compare the two directly
                    // (iteration 116, item 4).
                    "top": f32::from(viewport.origin.y),
                    "bottom": f32::from(viewport.bottom()),
                },
                // The scrollbar track's own painted rectangle. A probe clicks its centre to exercise
                // the track jump; the bar sits outside the list viewport, so this cannot be derived
                // from the numbers above.
                "scrollbar_track": bounds_json(*self.editor_scrollbar_bounds.borrow()),
                // The thumb's painted capsule rectangle. The computed progress is continuous; this is
                // the exact rect the path was tessellated at, so a probe can see whether a smooth
                // scroll draws in whole-pixel steps or in fractions.
                "scrollbar_thumb": bounds_json(*self.editor_scrollbar_thumb_bounds.borrow()),
                "scrollbar_hovered": *self.editor_scrollbar_hovered.borrow(),
                "scrollbar": scrollbar,
                // The list's own idea of where it is, and what it thinks the single block measures.
                // A find request that names a row can only land if the list accepts the offset.
                "items": self.editor_list.item_count(),
                "blocks": self.editor.current_projection().map(|map| {
                    map.blocks
                        .iter()
                        .map(|block| {
                            serde_json::json!({
                                "line": block.line_index,
                                "start": block.source.start.0,
                                "end": block.source.end.0,
                            })
                        })
                        .collect::<Vec<_>>()
                }),
                "scroll_top": {
                    "item": self.editor_list.logical_scroll_top().item_ix,
                    "offset": f32::from(self.editor_list.logical_scroll_top().offset_in_item),
                },
                // Where the caret's own painted row is right now, in window coordinates. The
                // arrow-key reveal is about exactly this rectangle: "the caret moved" and "the
                // reader can see it" are different facts, and the probe needs both (iteration 116,
                // item 4).
                "caret_row": self
                    .vault
                    .active_document
                    .and_then(|document_id| {
                        self.vault
                            .documents
                            .get(&document_id)
                            .map(|document| document.editor.cursor_offset())
                    })
                    .and_then(|caret| self.editor_row_bounds_at_offset(caret))
                    .map(|bounds| {
                        serde_json::json!({
                            "top": f32::from(bounds.top()),
                            "bottom": f32::from(bounds.bottom()),
                        })
                    }),
                // The temporary code zoom and horizontal pan, by block. The reader's regression was
                // that the zoom changed one row; these maps let a probe see the key a press wrote
                // and the offset a wheel gesture produced.
                "code_zoom": self
                    .code_block_zoom
                    .iter()
                    .map(|((document, block), zoom)| {
                        (format!("{}-{block}", document.0), *zoom)
                    })
                    .collect::<std::collections::BTreeMap<_, _>>(),
                "code_scroll_x": self
                    .code_block_scroll_x
                    .iter()
                    .map(|((document, block), offset)| {
                        (format!("{}-{block}", document.0), *offset)
                    })
                    .collect::<std::collections::BTreeMap<_, _>>(),
                // The block's measured pan extent, so a probe can tell a zero-width row from a block
                // that simply has not painted a wide line yet (iteration 117, item 4).
                "code_overflow": self
                    .code_block_overflow
                    .borrow()
                    .iter()
                    .map(|((document, block), measured)| {
                        (format!("{}-{block}", document.0), measured.pixels)
                    })
                    .collect::<std::collections::BTreeMap<_, _>>(),
                "first_item": self.editor_list.bounds_for_item(0).map(|bounds| {
                    serde_json::json!({
                        "top": f32::from(bounds.top()),
                        "bottom": f32::from(bounds.bottom()),
                        "height": f32::from(bounds.size.height),
                    })
                }),
            },
            "reveal": {
                "line": reveal_line,
                "projection": self.editor.current_projection().is_some(),
                "target": reveal_target,
                "layout_y": reveal_layout_y,
                "pointer_current": self.editor_pointer_rows_are_current(),
                "pointer_rows": reveal_pointer_rows,
                "rows": reveal_rows,
                "target_row": reveal_row,
                "window": reveal_window,
                // The queued reveal travel, if any. A request that never leaves this slot means the
                // pump did not start it; a request that is absent means the reveal never asked.
                "tween": self.editor_scroll_tween_request.as_ref().map(|request| {
                    serde_json::json!({
                        "line": request.source_line,
                        "landing": request.landing.map(|landing| landing.item_ix),
                    })
                }),
                // The reveal travel that is already moving: its line and how much it still owes.
                // A probe cannot see the driver otherwise — the travel is state, not a queued
                // request — and "the viewport is animating" is exactly what it needs to prove.
                "travel": self.editor_reveal_travel.as_ref().map(|travel| {
                    serde_json::json!({
                        "line": travel.line,
                        "remaining": travel.remaining,
                        "driving": travel.driving,
                    })
                }),
            },
            // Spotlight is the keyboard-only way into a note from a fresh vault (there is no
            // pointer on this host), so a probe that cannot open a note needs to see whether the
            // overlay is focused and what its field holds.
            "spotlight": {
                "mode": format!("{:?}", self.search.mode),
                "focused": self.search.input_focused,
                "query": self.search.query,
                "selected": self.search.selected,
                "paths": self.search.spotlight_paths.len(),
                "recent": self.search.spotlight_recent_files.len(),
                // The field's selection and caret in UTF-16 units (iteration 124): a probe can
                // tell a drag that selected text from a click that only placed the caret.
                "selection": {
                    "start": self
                        .normalized_search_input_utf16_range(&self.search.input_selection_utf16)
                        .map_or(0, |range| range.start),
                    "end": self
                        .normalized_search_input_utf16_range(&self.search.input_selection_utf16)
                        .map_or(0, |range| range.end),
                    "reversed": self.search.input_selection_reversed,
                },
                "caret": self.search_input_caret_utf16(),
                "drag_anchor": self.search_mouse_selection_anchor_utf16,
                "input_bounds": bounds_json(*self.search_input_bounds.borrow()),
            },
            // The find bar's navigation state (iteration 115, correction pass). The UX probe drives
            // `cmd-f`, types a query and presses the steppers; without these four numbers it could
            // only see the viewport move, not which hit the bar names or whether the hit was
            // already revealed.
            "find": {
                "open": self.find.open,
                "active_index": self.find.active_index,
                "matches": self.find.ranges.len(),
                "revealed": self.find.revealed,
                "navigation_caret": self.find.navigation_caret.map(|offset| offset.0),
                "top_line": self.editor.top_visible_line,
                "pending_centred_scroll": self.editor.pending_centred_scroll_offset,
                "tween_queued": self.editor_scroll_tween_request.is_some(),
                "tween_generation": self.editor_scroll_tween_generation,
                // Where the active hit's own row is, so a probe can tell "the bar moved" from "the
                // reader can see it". `row` is absent when no frame has measured it yet.
                "row": self
                    .find
                    .ranges
                    .get(self.find.active_index)
                    .and_then(|range| self.editor_row_bounds_at_offset(range.start))
                    .map(|bounds| {
                        serde_json::json!({
                            "top": f32::from(bounds.top()),
                            "bottom": f32::from(bounds.bottom()),
                        })
                    }),
                "viewport_top": f32::from(self.editor_list.viewport_bounds().top()),
                "row_offset": self
                    .find
                    .ranges
                    .get(self.find.active_index)
                    .and_then(|range| {
                        let (block, _) = self.editor_block_for_offset(range.start.0)?;
                        self.editor_row_offset_in_block(block, range.start.0)
                    })
                    .map(f32::from),
                "start": self
                    .find
                    .ranges
                    .get(self.find.active_index)
                    .map(|range| range.start.0),
            },
            "minimap": {
                "rows": self.minimap_snapshot.as_ref().map(|snapshot| snapshot.visual_row_count),
                "panel_width": self.app.settings.minimap_width,
                "mode": format!("{:?}", self.effective_minimap_mode()),
                // The minimap panel's painted hit surface, so a probe can click a fraction of the
                // picture instead of aiming at a stale window coordinate.
                "bounds": bounds_json(*self.minimap_interaction_bounds.borrow()),
            },
            "git": {
                "state": format!("{:?}", self.git.repo_state),
                "missing_notice": git_missing_notice,
                "binary": git_binary_found,
                "searched": git_binary_searched,
            },
            "spelling": {
                "dictionary": format!("{:?}", self.spelling.status),
                "applied": applied,
                "departed": departed,
                "suppressed": suppressed,
                "shown": self.spelling.shown.is_some(),
                "pending": self.spelling.pending.is_some(),
                "pass_revision": self.spellcheck_revision.map(|revision| revision.0),
                "pass_ranges": self.spellcheck_ranges.len(),
            },
        })
    }
}
