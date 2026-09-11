use crate::{
    app_events::AppEvent,
    bootstrap::{self, WorkspaceInit},
    commands::*,
    find_in_file::{FindRequest, FindResult, FindWorker},
    font_catalog::{FontCatalogWorker, with_recommended_fonts},
    git::{GitRepoState, GitRequest, GitResult, GitWorker},
    inline_image::{
        InlineImageCache, InlineImageOwner, InlineImageRequest, InlineImageState,
        InlineImageWorker, supported_data_image_target,
    },
    minimap::{MinimapRequest, MinimapSnapshot, MinimapWorker},
    models::{
        ActiveGitFileStatus, AppModel, EditorViewState, FindOptions, FindState, GitUiState,
        HistoricalPreview, PendingGitCommit, PendingSearchJump, SPOTLIGHT_FIELD_ANCHOR, SearchMode,
        SearchState, TabId, VaultModel, WorkspaceBlockTarget, spotlight_results_surface_height,
    },
    platform::paths::{
        move_prompt_options, plugin_prompt_options, theme_prompt_options, vault_prompt_options,
    },
    plugins::{
        PluginCatalog, PluginRunRequest, PluginRunResult, PluginStore, PluginWorker,
        TransformInvocation, TransformPlan,
        read_aloud::{
            BufferItemState, PlaybackStatus, READ_ALOUD_BASE_PREFETCH_AHEAD,
            READ_ALOUD_SLOW_PREFETCH_AHEAD, ReadAloudRecorder, ReadAloudState, ReadAloudWorker,
            RecordingRequest, RecordingState, RecordingStatus, SpeakEventKind, SpeakRequest,
            SpeechBackend,
        },
        tts_host::{self, PluginTtsBackend},
    },
    render_telemetry::{self, Counter, Stage},
    search_highlight::{SearchHighlightRequest, SearchHighlightResult, SearchHighlightWorker},
    spotlight::{
        commands::{SpotlightCommandAction, SpotlightCommandMatch},
        frecency,
        model::{SpotlightItem, SpotlightScope, SpotlightScopeKind},
    },
    theme,
    ui::{
        conflict_banner::CONFLICT_COPY,
        editor::{
            EDITOR_BLANK_LINE_HEIGHT, EDITOR_BOTTOM_PADDING, EDITOR_FALLBACK_CH_EM,
            EDITOR_HIDDEN_LINE_HEIGHT, EDITOR_HORIZONTAL_PADDING, EDITOR_READABLE_COLUMNS,
            EDITOR_TOP_PADDING, readable_content_width,
        },
        editor_block,
        file_tree::{
            VisibleTreeRow, move_manual_path_before, ordered_paths, visible_rows_with_manual_order,
        },
        icons,
        quick_open::{MAX_VISIBLE_RESULTS, MODAL_WIDTH},
        search_panel::{
            SEARCH_INPUT_HEIGHT, SEARCH_RESULT_HEIGHT, result_file_name, single_line_snippet,
            snippet_highlights,
        },
        shell::{
            ACCENT, BG_CODE, BG_EDITOR, BG_HOVER, BG_RAIL, BG_ROOT, BG_SELECTED, BG_SIDEBAR,
            BG_TAB, BG_TAB_ACTIVE, BG_TAB_BAR, BG_TAB_INACTIVE, BORDER, CODE, EDITOR_SELECTION_BG,
            ERROR, ICON, ICON_MUTED, LINK, SCROLLBAR_THUMB, SEARCH_MATCH_BG, SUCCESS, TEXT,
            TEXT_CHROME, TEXT_MUTED, UI_FONT_FAMILY, WARNING,
        },
        sidebar::{RAIL_WIDTH, SIDEBAR_TOOLBAR_HEIGHT, TREE_ROW_HEIGHT},
        status_bar::save_label,
        tab_bar::tab_label,
    },
};
use async_channel::{Receiver, Sender};
use gpui::{
    AnyWindowHandle, App, AppContext, Bounds, ClipboardItem, Context, CursorStyle, DefiniteLength,
    ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, FontWeight,
    HighlightStyle, Hsla, KeyDownEvent, ListAlignment, ListOffset, ListState, MouseButton,
    MouseDownEvent, MouseMoveEvent, Pixels, Point, Render, Rgba, ScrollWheelEvent, ShapedLine,
    SharedString, StyledText, TextAlign, TextLayout, TextRun, Timer, UTF16Selection, WeakEntity,
    Window, WindowControlArea, canvas, div, fill, font, img, list, prelude::*, px, rems, size,
};
use inkvault_core::{
    DocumentId, FileId, Revision, SourceOffset, Utf16Offset, VaultRelativePath,
    display_map::{
        CodeBlockPart, DisplayMap, MarkdownTableAlignment, MarkdownTableColumns,
        MarkdownTableRowKind, VisualBlock, distribute_table_column_widths, inline_reveal_spans_at,
        visible_byte_to_source,
    },
    document::{CoordinateMapper, Document, EditorAdapter, encode_utf8, load_note_file},
    external_workspace::{
        DocumentLanguage, ExternalEntry, ExternalFileStatus, ExternalWorkspaceSession,
        create_unsourced_mirror_entry, discard_external_entry, display_name_from_source,
        export_external_entry, export_external_entry_to, external_workspace_root,
        remove_external_entry_if_safe, save_external_session,
    },
    links::{LinkResolution, internal_link_at, resolve_wikilink},
    quick_open::{PathItem, PathItemKind},
    save::{
        ConflictObservation, ConflictToken, ContentFingerprint, SaveBase, SaveFailure, SaveIntent,
        SaveRequest, SaveResult, SaveState, SaveWorker, worker::write_copy_atomic,
    },
    session::{
        AppSettings, DEFAULT_CODE_FONT_FAMILY, DEFAULT_EDITOR_FONT_FAMILY,
        DEFAULT_EDITOR_FONT_SIZE, DEFAULT_TREE_FONT_FAMILY, DEFAULT_TREE_FONT_SIZE,
        DEFAULT_UI_FONT_FAMILY, DEFAULT_UI_FONT_SIZE, MINIMAP_WIDTH_MAX, MINIMAP_WIDTH_MIN,
        MINIMAP_WIDTH_STEP, MinimapMode, SIDEBAR_DEFAULT_WIDTH, SIDEBAR_MAX_WIDTH,
        SIDEBAR_MIN_WIDTH, SettingsSectionPreference, ThemeModePreference, ThemeSelection,
        TreeSortMode, UI_ZOOM_MAX, UI_ZOOM_MIN, VaultSession, save_settings, save_vault_session,
    },
    speech::build_speech_plan,
    vault::{
        TreeLabelColor, VaultDecorations, VaultDelta, VaultMetadata, VaultNodeKind,
        VaultPresentationSettings, VaultTreeSnapshot, VaultWatcher, create_folder, create_note,
        full_reconcile, full_reconcile_after_rename, move_to, move_to_trash,
        reconcile_snapshot_after_known_rename, rename, save_metadata, save_vault_decorations,
        validate_rename_stem,
    },
};
use inkvault_search_index::{
    IndexCommand, IndexDocument, IndexWriter, QueryInterpretationKind, SearchRequest, SearchScope,
    SearchWorker, SearchWorkerResult, keyboard_layout_alternative, query::locate_current_match,
    title_from_source,
};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet, VecDeque},
    ops::Range,
    rc::Rc,
    sync::Arc,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const EVENT_PUMP: Duration = Duration::from_millis(32);
const AUTOSAVE_DELAY: Duration = Duration::from_millis(500);
const SEARCH_DELAY: Duration = Duration::from_millis(75);
const SPOTLIGHT_CONTENT_DELAY: Duration = Duration::from_millis(75);
const CARET_BLINK: Duration = Duration::from_millis(530);
// Follow-up frames allowed for the pixel-accurate caret reveal that finishes an edit-driven scroll.
// The new block is normally laid out on the very next frame; the small budget covers a frame that
// was spent on an unrelated re-projection without ever letting a broken state request frames
// forever.
const CARET_REVEAL_PRECISE_FRAMES: u8 = 4;
const SESSION_WRITE_DELAY: Duration = Duration::from_secs(1);
const LIVE_VIEW_STATE_CAPTURE_INTERVAL: Duration = Duration::from_millis(250);
const SCROLLBAR_INSET: f32 = 4.0;
const SCROLLBAR_WIDTH: f32 = 7.0;
const SCROLLBAR_MIN_THUMB: f32 = 28.0;
const INLINE_TITLE_FONT_SCALE: f32 = 1.10;
const INLINE_TITLE_ROW_HEIGHT: f32 = 32.0;
const TREE_DRAG_THRESHOLD_PX: f32 = 5.0;
const ACTIVITY_RAIL_DRAG_THRESHOLD_PX: f32 = 5.0;
const ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER: [&str; 4] =
    ["search", "read-aloud", "new-note", "open-vault"];
const EDITOR_TOOLBAR_HORIZONTAL_PADDING: f32 = 12.0;
const EDITOR_TOOLBAR_CONTROL_SIZE: f32 = 28.0;
const EDITOR_TOOLBAR_CONTROL_GAP: f32 = 4.0;
const NORMAL_TOPBAR_HEIGHT: f32 = 48.0;
const TABBAR_HEIGHT: f32 = 36.0;
const GIT_HISTORY_POPUP_GAP: f32 = 4.0;
const EDITOR_SCROLL_FALLBACK_ROW_HEIGHT: f32 = 29.0;
// Roughly three editor rows on either side absorb wheel bursts without shaping an extra
// screenful. Nexus converged on the same small bounded-overdraw rule after profiling its large
// virtualized terminal timeline.
const EDITOR_LIST_OVERDRAW_PX: f32 = 96.0;
// Prepared rows are lightweight projection-derived data. Keeping more than the old 512-row
// window prevents immediate re-preparation during long back-and-forth note traversal while still
// bounding memory. The more expensive shaped-line cache below remains smaller.
const EDITOR_PREPARED_BLOCK_CACHE_LIMIT: usize = 2048;
const EDITOR_SHAPED_LINE_CACHE_LIMIT: usize = 1024;
const EDITOR_NUMBER_SHAPE_CACHE_LIMIT: usize = 8192;
/// How many tables keep their measured column widths between frames. Entries are tiny and a hit is
/// a pointer comparison, so the limit only bounds the memory of a document with very many tables.
const EDITOR_TABLE_METRICS_CACHE_LIMIT: usize = 256;
/// Horizontal padding inside a rendered table cell, in logical pixels at 100% zoom.
const TABLE_CELL_PADDING_X: f32 = 8.0;
/// Width of the vertical rule drawn between two rendered table cells, in logical pixels.
const TABLE_CELL_RULE_WIDTH: f32 = 1.0;
/// Width of the border a table row draws along its own left and right edge, in logical pixels.
const TABLE_ROW_EDGE_WIDTH: f32 = 1.0;
const TRANSFORM_PREVIEW_OVERDRAW_PX: f32 = 96.0;
const GIT_STATUS_DELAY: Duration = Duration::from_millis(140);
const GIT_HISTORY_LIMIT: usize = 100;
const MINIMAP_UPDATE_DELAY: Duration = Duration::from_millis(400);
const MINIMAP_RETRY_DELAY: Duration = Duration::from_millis(120);
const MINIMAP_AUTO_LINE_THRESHOLD: u32 = 200;
const MINIMAP_WHEEL_LINE_PX: f32 = 20.0;
const MINIMAP_WHEEL_SCROLL_MULTIPLIER: f32 = 4.0;
const SCROLL_TO_TOP_FRAMES: u8 = 9;
const SCROLL_TO_TOP_FRAME: Duration = Duration::from_millis(14);
const BASE_REM_SIZE: f32 = 16.0;
const UI_ZOOM_STEP: f32 = 0.10;

fn activity_rail_plugin_key(plugin_id: &str, command_id: &str) -> String {
    format!("{plugin_id}::{command_id}")
}

fn ordered_visible_activity_rail_keys(visible: Vec<String>, preferred: &[String]) -> Vec<String> {
    let mut ordered = Vec::with_capacity(visible.len());
    for key in preferred {
        if visible.contains(key) && !ordered.contains(key) {
            ordered.push(key.clone());
        }
    }
    for key in visible {
        if !ordered.contains(&key) {
            ordered.push(key);
        }
    }
    ordered
}

fn reordered_activity_rail_preference(
    visible: Vec<String>,
    preferred: &[String],
    source: &str,
    target: &str,
) -> Vec<String> {
    let visible_order = ordered_visible_activity_rail_keys(visible.clone(), preferred);
    let Some(source_index) = visible_order.iter().position(|key| key == source) else {
        return preferred.to_vec();
    };
    let Some(target_index) = visible_order.iter().position(|key| key == target) else {
        return preferred.to_vec();
    };
    if source_index == target_index {
        return preferred.to_vec();
    }
    let moving_down = source_index < target_index;

    // Reorder inside the complete persisted sequence, not a visible-only copy. Disabled plugin
    // contributions therefore retain their relative slot and reappear where the user left them
    // instead of being silently pushed to the end when another visible item is moved.
    let mut complete = Vec::with_capacity(preferred.len().saturating_add(visible.len()));
    for key in preferred {
        if !complete.contains(key) {
            complete.push(key.clone());
        }
    }
    for key in visible {
        if !complete.contains(&key) {
            complete.push(key);
        }
    }

    let Some(source_full_index) = complete.iter().position(|key| key == source) else {
        return preferred.to_vec();
    };
    let value = complete.remove(source_full_index);
    let Some(target_full_index) = complete.iter().position(|key| key == target) else {
        return preferred.to_vec();
    };
    let insert_index = if moving_down {
        target_full_index.saturating_add(1)
    } else {
        target_full_index
    };
    complete.insert(insert_index.min(complete.len()), value);
    complete
}

fn minimap_wheel_scroll_distance(delta_y: f32) -> f32 {
    -delta_y * MINIMAP_WHEEL_SCROLL_MULTIPLIER
}

const TREE_LABEL_OPTIONS: [TreeLabelColor; 7] = [
    TreeLabelColor::Red,
    TreeLabelColor::Orange,
    TreeLabelColor::Yellow,
    TreeLabelColor::Green,
    TreeLabelColor::Blue,
    TreeLabelColor::Purple,
    TreeLabelColor::Gray,
];

fn tree_label_color(color: TreeLabelColor) -> Rgba {
    match color {
        TreeLabelColor::Red => gpui::rgba(0xff5f57ff),
        TreeLabelColor::Orange => gpui::rgba(0xff9f0aff),
        TreeLabelColor::Yellow => gpui::rgba(0xffd60aff),
        TreeLabelColor::Green => gpui::rgba(0x30d158ff),
        TreeLabelColor::Blue => gpui::rgba(0x0a84ffff),
        TreeLabelColor::Purple => gpui::rgba(0xbf5af2ff),
        TreeLabelColor::Gray => gpui::rgba(0x8e8e93ff),
    }
}

fn unix_now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            duration.as_millis().min(i64::MAX as u128) as i64
        })
}

fn effective_external_status(
    persisted: ExternalFileStatus,
    has_live_unsaved_edits: bool,
) -> ExternalFileStatus {
    if persisted == ExternalFileStatus::Synced && has_live_unsaved_edits {
        ExternalFileStatus::Dirty
    } else {
        persisted
    }
}

// GPUI 0.2.2 maps `text_ellipsis()` to its truncating text-overflow path. On macOS
// that path can leave a font run ending in the middle of a multi-byte UTF-8 codepoint
// while a container is being resized, which panics inside the platform text system.
// Dynamic labels therefore use `overflow_hidden()` + `whitespace_nowrap()` while this
// workspace is pinned to GPUI 0.2.2. This preserves one-line clipping without asking
// GPUI to rewrite the text/run lengths during live sidebar resizing.

#[derive(Clone, Debug)]
struct VaultManagerMenuState {
    path: std::path::PathBuf,
    position: Point<Pixels>,
}

pub struct LandingWindow {
    settings: AppSettings,
    diagnostics: bool,
    error: Option<String>,
    landing_notice: Option<String>,
    target_workspace: Option<AnyWindowHandle>,
    vault_manager_menu: Option<VaultManagerMenuState>,
    _theme_appearance_subscription: gpui::Subscription,
}

impl LandingWindow {
    #[must_use]
    pub fn new(settings: AppSettings, diagnostics: bool, window: &Window) -> Self {
        let theme_appearance_subscription = window.observe_window_appearance(|window, cx| {
            theme::on_system_appearance(window.appearance(), cx);
        });
        Self {
            settings,
            diagnostics,
            error: None,
            landing_notice: None,
            target_workspace: None,
            vault_manager_menu: None,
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
        Self {
            settings,
            diagnostics,
            error: None,
            landing_notice: None,
            target_workspace: Some(target_workspace),
            vault_manager_menu: None,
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
        Self {
            settings,
            diagnostics,
            error: Some(error),
            landing_notice: None,
            target_workspace: None,
            vault_manager_menu: None,
            _theme_appearance_subscription: theme_appearance_subscription,
        }
    }

    fn open_path(
        &mut self,
        path: std::path::PathBuf,
        source_window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        if let Some(target) = self.target_workspace {
            let Some(target) = target.downcast::<WorkspaceWindow>() else {
                self.error =
                    Some("The workspace that opened this manager is no longer available.".into());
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
                            "The workspace that opened this manager is no longer available.".into(),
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
                    .child("Open in New Window")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_path_in_new_window(open_path.clone(), cx);
                    })),
            )
            .child(
                item("vault-context-reveal")
                    .child("Reveal in File Manager")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.vault_manager_menu = None;
                        cx.reveal_path(&reveal_path);
                        cx.notify();
                    })),
            )
            .child(
                item("vault-context-remove")
                    .text_color(ERROR)
                    .child("Remove from list")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.remove_recent_vault(&remove_path, cx);
                    })),
            )
    }

    fn show_sync_mock(&mut self, cx: &mut Context<Self>) {
        self.landing_notice =
            Some("InkVault Sync is planned; local vaults are available now.".into());
        cx.notify();
    }

    fn show_language_mock(&mut self, cx: &mut Context<Self>) {
        self.landing_notice =
            Some("Language switching is not wired yet. UI remains in the current locale.".into());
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
                    .child("Previously opened vaults will appear here."),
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
                                        ),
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
        let recent = self.render_recent_vaults(cx);
        let vault_context_menu = self.render_vault_manager_context_menu(window, cx);
        let open = Self::landing_action_row(
            &self.settings,
            "Open folder as Vault",
            "Choose a folder that contains Markdown files.",
            "Open",
            "landing-open-vault",
            false,
            cx.listener(Self::open_vault),
        );
        let create = Self::landing_action_row(
            &self.settings,
            "Create a new Vault",
            "Choose or create a folder in the system file manager; InkVault will initialize it as a vault.",
            "Create",
            "landing-create-vault",
            true,
            cx.listener(Self::open_vault),
        );
        let temporary = Self::landing_action_row(
            &self.settings,
            "Temporary files",
            "Open InkVault's managed system Vault for external files and durable unsaved mirrors.",
            "Open",
            "landing-open-temporary-vault",
            false,
            cx.listener(Self::open_system_external_vault),
        );
        let sync = Self::landing_action_row(
            &self.settings,
            "Connect InkVault Sync",
            "Cloud synchronization will be connected in a later product stage.",
            "Sign in",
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
                    .pt(rems(66.0 / 16.0))
                    .pb_4()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .px_5()
                            .pb_3()
                            .text_size(ui_text_px(&self.settings, 12.0))
                            .text_color(TEXT_MUTED)
                            .child("Recent Vaults"),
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
                            .child("Local vaults stay on this device unless you connect a sync provider."),
                    ),
            )
            .child(
                div()
                    .id("landing-main-scroll")
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .h_full()
                    .pt(rems(70.0 / 16.0))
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
                                            .child("Language"),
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
                                            .child("System")
                                            .child("⌄"),
                                    ),
                            ),
                    )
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
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RenameSurface {
    Tree,
    Header,
}

#[derive(Clone, Debug)]
struct RenameEdit {
    file_id: FileId,
    relative_path: inkvault_core::VaultRelativePath,
    original_value: String,
    value: String,
    cursor: usize,
    selection_anchor: Option<usize>,
    surface: RenameSurface,
}

#[derive(Clone, Debug)]
struct ExpectedSelfRename {
    from: VaultRelativePath,
    to: VaultRelativePath,
    allow_reverse: bool,
}

#[derive(Clone, Debug)]
struct PendingGitRenameDecision {
    generation: u64,
    file_id: FileId,
    surface: RenameSurface,
    original_value: String,
    from: VaultRelativePath,
    to: VaultRelativePath,
    new_stem: String,
    checking: bool,
}

#[derive(Clone, Debug)]
struct GitRenameInFlight {
    generation: u64,
    from: VaultRelativePath,
    to: VaultRelativePath,
    baseline: VaultTreeSnapshot,
}

#[derive(Clone, Debug)]
enum ContextMenuTarget {
    Editor,
    Tree(FileId),
    Document,
}

#[derive(Clone, Debug)]
struct ContextMenuState {
    position: Point<Pixels>,
    target: ContextMenuTarget,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NavigationDisposition {
    CurrentTab,
    NewTab,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsSection {
    General,
    Appearance,
    Interface,
    Editor,
    FilesAndLinks,
    Hotkeys,
    CorePlugins,
    CommunityPlugins,
}

impl SettingsSection {
    const fn title(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Appearance => "Appearance",
            Self::Interface => "Interface",
            Self::Editor => "Editor",
            Self::FilesAndLinks => "Files & Links",
            Self::Hotkeys => "Hotkeys",
            Self::CorePlugins => "Core Plugins",
            Self::CommunityPlugins => "Community Plugins",
        }
    }

    const fn preference(self) -> SettingsSectionPreference {
        match self {
            Self::General => SettingsSectionPreference::General,
            Self::Appearance => SettingsSectionPreference::Appearance,
            Self::Interface => SettingsSectionPreference::Interface,
            Self::Editor => SettingsSectionPreference::Editor,
            Self::FilesAndLinks => SettingsSectionPreference::FilesAndLinks,
            Self::Hotkeys => SettingsSectionPreference::Hotkeys,
            Self::CorePlugins => SettingsSectionPreference::CorePlugins,
            Self::CommunityPlugins => SettingsSectionPreference::CommunityPlugins,
        }
    }

    const fn from_preference(preference: SettingsSectionPreference) -> Self {
        match preference {
            SettingsSectionPreference::General => Self::General,
            SettingsSectionPreference::Appearance => Self::Appearance,
            SettingsSectionPreference::Interface => Self::Interface,
            SettingsSectionPreference::Editor => Self::Editor,
            SettingsSectionPreference::FilesAndLinks => Self::FilesAndLinks,
            SettingsSectionPreference::Hotkeys => Self::Hotkeys,
            SettingsSectionPreference::CorePlugins => Self::CorePlugins,
            SettingsSectionPreference::CommunityPlugins => Self::CommunityPlugins,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FontSettingTarget {
    Interface,
    Tree,
    Editor,
    Code,
}

impl FontSettingTarget {
    const fn title(self) -> &'static str {
        match self {
            Self::Interface => "Interface font",
            Self::Tree => "File tree font",
            Self::Editor => "Editor font",
            Self::Code => "Code block font",
        }
    }
}

/// Standalone settings root. Settings keep their own presentation state, while every mutation is
/// mirrored back to the originating workspace on that window's GPUI context. This keeps Settings
/// a real independent OS window instead of a modal layer over the editor.
pub struct SettingsWindow {
    settings: AppSettings,
    section: SettingsSection,
    tree_sort: TreeSortMode,
    available_fonts: Vec<String>,
    font_picker: Option<FontSettingTarget>,
    font_picker_list: ListState,
    font_catalog_loading: bool,
    target_workspace: AnyWindowHandle,
    plugin_store: PluginStore,
    plugin_catalog: PluginCatalog,
    plugin_operation_in_flight: bool,
    plugin_status: Option<String>,
    theme_preview_original: Option<ThemeSelection>,
    theme_operation_in_flight: bool,
    theme_status: Option<String>,
    _theme_appearance_subscription: gpui::Subscription,
}

fn validate_tts_manifest_exports(
    manifest: &crate::plugins::manifest::PluginManifest,
    exports: &[inkvault_plugin_runtime::TtsProviderInfo],
) -> Result<(), String> {
    if exports.len() != manifest.tts_providers.len() {
        return Err(format!(
            "manifest declares {} TTS provider(s) but component exports {}",
            manifest.tts_providers.len(),
            exports.len()
        ));
    }
    for declared in &manifest.tts_providers {
        let exported = exports
            .iter()
            .find(|provider| provider.id == declared.id)
            .ok_or_else(|| format!("component does not export TTS provider `{}`", declared.id))?;
        let exported_voices = exported
            .voices
            .iter()
            .map(|voice| voice.id.as_str())
            .collect::<Vec<_>>();
        let declared_voices = declared
            .voices
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let exported_models = exported
            .models
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let declared_models = declared
            .models
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        if exported.name != declared.name
            || exported.default_voice_id != declared.default_voice
            || exported.default_model != declared.default_model
            || exported.requires_network != declared.requires_network
            || exported.supports_language != declared.supports_language
            || exported.supports_speed != declared.supports_speed
            || exported.supports_style != declared.supports_style
            || exported_voices != declared_voices
            || exported_models != declared_models
        {
            return Err(format!(
                "component metadata for TTS provider `{}` does not match plugin.toml",
                declared.id
            ));
        }
    }
    Ok(())
}

impl SettingsWindow {
    #[must_use]
    pub fn new(
        settings: AppSettings,
        tree_sort: TreeSortMode,
        mut available_fonts: Vec<String>,
        target_workspace: AnyWindowHandle,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let theme_appearance_subscription = window.observe_window_appearance(|window, cx| {
            theme::on_system_appearance(window.appearance(), cx);
        });
        available_fonts.extend([
            settings.ui_font_family.clone(),
            settings.tree_font_family.clone(),
            settings.editor_font_family.clone(),
            settings.code_font_family.clone(),
        ]);
        available_fonts = with_recommended_fonts(available_fonts);
        let font_catalog = FontCatalogWorker::spawn(available_fonts.clone());
        cx.spawn(async move |this, cx| {
            let Ok(result) = font_catalog.results.recv().await else {
                let _ = this.update(cx, |settings, cx| {
                    settings.font_catalog_loading = false;
                    cx.notify();
                });
                return;
            };
            let _ = this.update(cx, move |settings, cx| {
                settings.font_catalog_loading = false;
                match result {
                    Ok(fonts) => {
                        settings.available_fonts = with_recommended_fonts(fonts);
                        settings
                            .font_picker_list
                            .reset(settings.available_fonts.len());
                    }
                    Err(message) => {
                        tracing::warn!(%message, "installed font catalog failed in Settings");
                    }
                }
                cx.notify();
            });
        })
        .detach();
        let plugin_store = PluginStore::system();
        let plugin_catalog = plugin_store.discover();
        let section = SettingsSection::from_preference(settings.last_settings_section);
        Self {
            settings,
            section,
            tree_sort,
            font_picker_list: ListState::new(available_fonts.len(), ListAlignment::Top, px(48.0)),
            available_fonts,
            font_picker: None,
            font_catalog_loading: true,
            target_workspace,
            plugin_store,
            plugin_catalog,
            plugin_operation_in_flight: false,
            plugin_status: None,
            theme_preview_original: None,
            theme_operation_in_flight: false,
            theme_status: None,
            _theme_appearance_subscription: theme_appearance_subscription,
        }
    }

    fn apply_to_workspace(&mut self, cx: &mut Context<Self>) {
        self.settings.normalize();
        let settings = self.settings.clone();
        let tree_sort = self.tree_sort;
        let target_workspace = self.target_workspace;
        let Some(target) = target_workspace.downcast::<WorkspaceWindow>() else {
            return;
        };
        cx.spawn(async move |_, cx| {
            let _ = target.update(cx, move |workspace, window, cx| {
                let reading_changed = workspace.app.settings.reading_mode != settings.reading_mode;
                let zoom_changed =
                    (workspace.app.settings.ui_zoom - settings.ui_zoom).abs() >= f32::EPSILON;
                let top_line = workspace.editor_list.logical_scroll_top().item_ix;
                let top_source_line = workspace.editor.source_line_for_block_index(top_line);
                workspace.app.settings = settings.clone();
                workspace.read_aloud.follow = settings.read_aloud.follow;
                workspace.read_aloud_backend = workspace
                    .read_aloud_backend_from_settings()
                    .unwrap_or(SpeechBackend::System);
                workspace.search.loose_search = settings.loose_search;
                workspace.app.sidebar_visible = settings.sidebar_visible;
                workspace.vault.tree_sort = tree_sort;
                workspace.sidebar_resize_active = false;
                if zoom_changed {
                    window.set_rem_size(px(BASE_REM_SIZE * settings.ui_zoom));
                }
                workspace.editor.invalidate_projection();
                workspace.editor_list_document = None;
                workspace.editor_list_revision = None;
                if reading_changed {
                    workspace.editor.pending_scroll_source_line = Some(top_source_line);
                    workspace.editor.pending_scroll_line = None;
                } else if zoom_changed {
                    workspace.editor.pending_scroll_line = Some(top_line);
                }
                workspace.reset_minimap_for_navigation();
                workspace.mark_session_dirty();
                workspace.persist_app_settings();
                cx.notify();
            });
        })
        .detach();
    }

    fn begin_theme_preview(&mut self) {
        if self.theme_preview_original.is_none() {
            self.theme_preview_original = Some(self.settings.theme.clone());
        }
    }

    fn preview_theme_mode(&mut self, mode: ThemeModePreference, cx: &mut Context<Self>) {
        self.begin_theme_preview();
        self.settings.theme.mode = mode;
        theme::preview_selection(cx, self.settings.theme.clone());
        self.theme_status = Some(format!(
            "Previewing {} mode — Apply keeps this selection.",
            match mode {
                ThemeModePreference::System => "System",
                ThemeModePreference::Light => "Light",
                ThemeModePreference::Dark => "Dark",
            }
        ));
        cx.notify();
    }

    fn preview_theme_variant(
        &mut self,
        appearance: theme::ThemeAppearance,
        name: String,
        cx: &mut Context<Self>,
    ) {
        self.begin_theme_preview();
        match appearance {
            theme::ThemeAppearance::Light => self.settings.theme.light = name.clone(),
            theme::ThemeAppearance::Dark => self.settings.theme.dark = name.clone(),
        }
        theme::preview_selection(cx, self.settings.theme.clone());
        self.theme_status = Some(format!(
            "Preview selection changed to {name}. The currently active appearance updates immediately."
        ));
        cx.notify();
    }

    fn preview_default_theme(&mut self, cx: &mut Context<Self>) {
        self.begin_theme_preview();
        self.settings.theme = ThemeSelection::default();
        theme::preview_selection(cx, self.settings.theme.clone());
        self.theme_status = Some("Previewing InkVault default theme selection.".into());
        cx.notify();
    }

    fn commit_theme_preview(&mut self, cx: &mut Context<Self>) {
        if self.theme_preview_original.is_none() {
            return;
        }
        self.settings.normalize();
        let selection = self.settings.theme.clone();
        self.theme_preview_original = None;
        theme::commit_selection(cx, selection.clone());
        self.theme_status = Some("Theme selection saved.".into());
        if let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() {
            cx.spawn(async move |_, cx| {
                let _ = target.update(cx, move |workspace, _, cx| {
                    workspace.app.settings.theme = selection;
                    // A color-only change is paint state: do not invalidate Markdown projection,
                    // editor list identity, source maps, or the search/index path.
                    workspace.persist_app_settings();
                    cx.notify();
                });
            })
            .detach();
        } else if let Err(error) = save_settings(&self.settings) {
            self.theme_status = Some(format!("Theme settings could not be saved: {error}"));
        }
        cx.notify();
    }

    pub fn cancel_theme_preview(&mut self, cx: &mut Context<Self>) {
        let Some(original) = self.theme_preview_original.take() else {
            return;
        };
        self.settings.theme = original;
        theme::cancel_preview(cx);
        self.theme_status = Some("Theme preview cancelled.".into());
        cx.notify();
    }

    fn reload_themes(&mut self, cx: &mut Context<Self>) {
        if self.theme_operation_in_flight {
            return;
        }
        self.theme_operation_in_flight = true;
        self.theme_status = Some("Reloading local theme files…".into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let task = gpui::background_executor().spawn(async { theme::loader::load_registry() });
            let bundle = task.await;
            let diagnostic_count = bundle.diagnostics.len();
            let _ = this.update(cx, move |settings, cx| {
                theme::replace_registry(cx, bundle);
                settings.theme_operation_in_flight = false;
                settings.theme_status = Some(if diagnostic_count == 0 {
                    "Themes reloaded.".into()
                } else {
                    format!("Themes reloaded with {diagnostic_count} diagnostic(s).")
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn install_local_theme(&mut self, cx: &mut Context<Self>) {
        if self.theme_operation_in_flight {
            return;
        }
        let receiver = cx.prompt_for_paths(theme_prompt_options());
        self.theme_operation_in_flight = true;
        self.theme_status = Some("Choose an InkVault theme-family JSON file…".into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                let _ = this.update(cx, |settings, cx| {
                    settings.theme_operation_in_flight = false;
                    settings.theme_status = None;
                    cx.notify();
                });
                return;
            };
            let Some(selected) = paths.into_iter().next() else {
                let _ = this.update(cx, |settings, cx| {
                    settings.theme_operation_in_flight = false;
                    settings.theme_status = None;
                    cx.notify();
                });
                return;
            };
            let task = gpui::background_executor()
                .spawn(async move { theme::loader::install_theme_file(&selected) });
            let result = task.await;
            let _ = this.update(cx, move |settings, cx| {
                settings.theme_operation_in_flight = false;
                match result {
                    Ok((destination, bundle)) => {
                        let diagnostic_count = bundle.diagnostics.len();
                        theme::replace_registry(cx, bundle);
                        settings.theme_status = Some(if diagnostic_count == 0 {
                            format!("Installed {}.", destination.display())
                        } else {
                            format!(
                                "Installed {} with {diagnostic_count} load diagnostic(s).",
                                destination.display()
                            )
                        });
                    }
                    Err(error) => {
                        settings.theme_status = Some(format!("Theme install failed: {error}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn publish_plugin_catalog(
        target_workspace: AnyWindowHandle,
        catalog: PluginCatalog,
        cx: &mut App,
    ) {
        let Some(target) = target_workspace.downcast::<WorkspaceWindow>() else {
            return;
        };
        let _ = target.update(cx, move |workspace, _, cx| {
            workspace.reload_plugin_catalog(catalog, cx);
        });
    }

    fn run_plugin_command_from_settings(
        &self,
        plugin_id: String,
        command_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() else {
            return;
        };
        cx.spawn(async move |_, cx| {
            let _ = target.update(cx, move |workspace, _, cx| {
                workspace.run_plugin_command(plugin_id, command_id, cx);
            });
        })
        .detach();
    }

    fn configure_read_aloud_from_settings(&mut self, plugin_id: String, cx: &mut Context<Self>) {
        let Some(plugin) = self
            .plugin_catalog
            .plugins
            .iter()
            .find(|plugin| plugin.manifest.id == plugin_id)
        else {
            self.plugin_status = Some(format!("Plugin `{plugin_id}` is no longer installed."));
            cx.notify();
            return;
        };
        if !plugin.enabled {
            self.plugin_status =
                Some("Enable the TTS plugin before configuring Read Aloud.".into());
            cx.notify();
            return;
        }
        let Some(provider) = plugin.manifest.tts_providers.first() else {
            self.plugin_status = Some("This plugin does not declare a TTS provider.".into());
            cx.notify();
            return;
        };
        self.settings.read_aloud.plugin_id = plugin_id.clone();
        self.settings.read_aloud.provider = provider.id.clone();
        self.settings.read_aloud.voice = provider.default_voice.clone();
        self.settings.read_aloud.model = provider.default_model.clone();
        let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() else {
            self.plugin_status =
                Some("Workspace is unavailable; Read Aloud was not configured.".into());
            cx.notify();
            return;
        };
        self.plugin_status = Some(format!("Read Aloud source: {}.", provider.name));
        cx.spawn(async move |_, cx| {
            let _ = target.update(cx, move |workspace, _, cx| {
                workspace.configure_read_aloud_plugin(&plugin_id, cx);
            });
        })
        .detach();
        cx.notify();
    }

    fn clear_read_aloud_consent_for_plugin(&mut self, plugin_id: String, cx: &mut Context<Self>) {
        let prefix = format!("{plugin_id}|");
        self.settings
            .read_aloud
            .approved_origins
            .retain(|key| !key.starts_with(&prefix));
        let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() else {
            self.plugin_status = Some("Workspace is unavailable; consent was not changed.".into());
            cx.notify();
            return;
        };
        self.plugin_status = Some("Read Aloud network consent cleared for this plugin.".into());
        cx.spawn(async move |_, cx| {
            let _ = target.update(cx, move |workspace, _, cx| {
                workspace
                    .app
                    .settings
                    .read_aloud
                    .approved_origins
                    .retain(|key| !key.starts_with(&prefix));
                workspace.persist_app_settings();
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn set_plugin_secret_from_clipboard(
        &mut self,
        plugin_id: String,
        slot: String,
        label: String,
        cx: &mut Context<Self>,
    ) {
        if self.plugin_operation_in_flight {
            return;
        }
        let Some(secret) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            self.plugin_status = Some(format!("Clipboard does not contain text for {label}."));
            cx.notify();
            return;
        };
        let secret = secret.trim_end_matches(['\r', '\n']).to_owned();
        if secret.is_empty() {
            self.plugin_status = Some(format!("Clipboard value for {label} is empty."));
            cx.notify();
            return;
        }
        self.plugin_operation_in_flight = true;
        self.plugin_status = Some(format!("Storing {label} in the OS credential store…"));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let task = gpui::background_executor().spawn(async move {
                tts_host::store_secret(&plugin_id, &slot, &secret)
                    .map_err(|error| error.to_string())
            });
            let result = task.await;
            let _ = this.update(cx, move |settings, cx| {
                settings.plugin_operation_in_flight = false;
                settings.plugin_status = Some(match result {
                    Ok(()) => format!("Stored {label} in the OS credential store."),
                    Err(error) => format!("Could not store {label}: {error}"),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn clear_plugin_secret(
        &mut self,
        plugin_id: String,
        slot: String,
        label: String,
        cx: &mut Context<Self>,
    ) {
        if self.plugin_operation_in_flight {
            return;
        }
        self.plugin_operation_in_flight = true;
        self.plugin_status = Some(format!("Clearing {label}…"));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let task = gpui::background_executor().spawn(async move {
                tts_host::delete_secret(&plugin_id, &slot).map_err(|error| error.to_string())
            });
            let result = task.await;
            let _ = this.update(cx, move |settings, cx| {
                settings.plugin_operation_in_flight = false;
                settings.plugin_status = Some(match result {
                    Ok(()) => format!("Cleared {label}."),
                    Err(error) => format!("Could not clear {label}: {error}"),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn install_local_plugin(&mut self, cx: &mut Context<Self>) {
        if self.plugin_operation_in_flight {
            return;
        }
        let receiver = cx.prompt_for_paths(plugin_prompt_options());
        let store = self.plugin_store.clone();
        let target_workspace = self.target_workspace;
        self.plugin_operation_in_flight = true;
        self.plugin_status =
            Some("Choose a compiled plugin component or package directory…".into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                let _ = this.update(cx, |settings, cx| {
                    settings.plugin_operation_in_flight = false;
                    settings.plugin_status = None;
                    cx.notify();
                });
                return;
            };
            let Some(selected) = paths.into_iter().next() else {
                let _ = this.update(cx, |settings, cx| {
                    settings.plugin_operation_in_flight = false;
                    settings.plugin_status = None;
                    cx.notify();
                });
                return;
            };
            let background_store = store.clone();
            let task = gpui::background_executor().spawn(async move {
                let result = background_store.install(&selected);
                let catalog = background_store.discover();
                (result, catalog)
            });
            let (result, catalog) = task.await;
            let workspace_catalog = catalog.clone();
            let _ = this.update(cx, move |settings, cx| {
                settings.plugin_operation_in_flight = false;
                settings.plugin_catalog = catalog;
                settings.plugin_status = Some(match result {
                    Ok(plugin) => format!(
                        "Installed {} {}. Enable it to expose its contributions.",
                        plugin.manifest.name, plugin.manifest.version
                    ),
                    Err(error) => format!("Plugin install failed: {error}"),
                });
                cx.notify();
            });
            let _ = cx
                .update(|cx| Self::publish_plugin_catalog(target_workspace, workspace_catalog, cx));
        })
        .detach();
    }

    fn set_plugin_enabled(&mut self, plugin_id: String, enabled: bool, cx: &mut Context<Self>) {
        if self.plugin_operation_in_flight {
            return;
        }
        self.plugin_operation_in_flight = true;
        let store = self.plugin_store.clone();
        let target_workspace = self.target_workspace;
        cx.spawn(async move |this, cx| {
            let background_store = store.clone();
            let id_for_task = plugin_id.clone();
            let task = gpui::background_executor().spawn(async move {
                let result: Result<(), String> = if enabled {
                    let catalog = background_store.discover();
                    let component = catalog
                        .plugins
                        .iter()
                        .find(|plugin| plugin.manifest.id == id_for_task)
                        .map(|plugin| (plugin.component_path.clone(), plugin.manifest.clone()))
                        .ok_or_else(|| format!("plugin `{id_for_task}` is not installed"));
                    component
                        .and_then(|(component_path, manifest)| {
                            let mut runtime = inkvault_plugin_runtime::PluginRuntime::new(
                                inkvault_plugin_runtime::RuntimeEngine::Pulley,
                            )
                            .map_err(|error| format!("component validation failed: {error}"))?;
                            if manifest.api == inkvault_plugin_runtime::TTS_PROVIDER_API {
                                let exports =
                                    runtime.tts_providers(&component_path).map_err(|error| {
                                        format!("component validation failed: {error}")
                                    })?;
                                validate_tts_manifest_exports(&manifest, &exports).map_err(
                                    |error| format!("component validation failed: {error}"),
                                )
                            } else {
                                runtime
                                    .validate_component_for_api(&component_path, &manifest.api)
                                    .map_err(|error| {
                                        format!("component validation failed: {error}")
                                    })
                            }
                        })
                        .and_then(|()| {
                            background_store
                                .set_enabled(&id_for_task, true)
                                .map_err(|error| error.to_string())
                        })
                } else {
                    background_store
                        .set_enabled(&id_for_task, false)
                        .map_err(|error| error.to_string())
                };
                let catalog = background_store.discover();
                (result, catalog)
            });
            let (result, catalog) = task.await;
            let workspace_catalog = catalog.clone();
            let _ = this.update(cx, move |settings, cx| {
                settings.plugin_operation_in_flight = false;
                settings.plugin_catalog = catalog;
                settings.plugin_status = Some(match result {
                    Ok(()) if enabled => format!("Enabled {plugin_id}"),
                    Ok(()) => format!("Disabled {plugin_id}"),
                    Err(error) => format!("Could not change {plugin_id}: {error}"),
                });
                cx.notify();
            });
            let _ = cx
                .update(|cx| Self::publish_plugin_catalog(target_workspace, workspace_catalog, cx));
        })
        .detach();
    }

    fn uninstall_plugin(&mut self, plugin_id: String, cx: &mut Context<Self>) {
        if self.plugin_operation_in_flight {
            return;
        }
        self.plugin_operation_in_flight = true;
        let store = self.plugin_store.clone();
        let target_workspace = self.target_workspace;
        cx.spawn(async move |this, cx| {
            let background_store = store.clone();
            let id_for_task = plugin_id.clone();
            let task = gpui::background_executor().spawn(async move {
                let result = background_store.uninstall(&id_for_task);
                let catalog = background_store.discover();
                (result, catalog)
            });
            let (result, catalog) = task.await;
            let workspace_catalog = catalog.clone();
            let _ = this.update(cx, move |settings, cx| {
                settings.plugin_operation_in_flight = false;
                settings.plugin_catalog = catalog;
                settings.plugin_status = Some(match result {
                    Ok(()) => format!("Uninstalled {plugin_id}"),
                    Err(error) => format!("Could not uninstall {plugin_id}: {error}"),
                });
                cx.notify();
            });
            let _ = cx
                .update(|cx| Self::publish_plugin_catalog(target_workspace, workspace_catalog, cx));
        })
        .detach();
    }

    fn cycle_font(&mut self, target: FontSettingTarget, forward: bool, cx: &mut Context<Self>) {
        if self.available_fonts.is_empty() {
            return;
        }
        let current = match target {
            FontSettingTarget::Interface => &self.settings.ui_font_family,
            FontSettingTarget::Tree => &self.settings.tree_font_family,
            FontSettingTarget::Editor => &self.settings.editor_font_family,
            FontSettingTarget::Code => &self.settings.code_font_family,
        };
        let current_index = self
            .available_fonts
            .iter()
            .position(|font| font == current)
            .unwrap_or(0);
        let next = if forward {
            (current_index + 1) % self.available_fonts.len()
        } else {
            current_index
                .checked_sub(1)
                .unwrap_or(self.available_fonts.len() - 1)
        };
        let family = self.available_fonts[next].clone();
        match target {
            FontSettingTarget::Interface => self.settings.ui_font_family = family,
            FontSettingTarget::Tree => self.settings.tree_font_family = family,
            FontSettingTarget::Editor => self.settings.editor_font_family = family,
            FontSettingTarget::Code => self.settings.code_font_family = family,
        }
        self.apply_to_workspace(cx);
        cx.notify();
    }

    fn adjust_font(&mut self, target: FontSettingTarget, delta: f32, cx: &mut Context<Self>) {
        match target {
            FontSettingTarget::Interface => {
                self.settings.ui_font_size = (self.settings.ui_font_size + delta).clamp(10.0, 22.0)
            }
            FontSettingTarget::Tree => {
                self.settings.tree_font_size =
                    (self.settings.tree_font_size + delta).clamp(10.0, 22.0)
            }
            FontSettingTarget::Editor => {
                self.settings.font_size = (self.settings.font_size + delta).clamp(12.0, 28.0)
            }
            FontSettingTarget::Code => {}
        }
        self.apply_to_workspace(cx);
        cx.notify();
    }

    fn font_family_for_target(&self, target: FontSettingTarget) -> &str {
        match target {
            FontSettingTarget::Interface => &self.settings.ui_font_family,
            FontSettingTarget::Tree => &self.settings.tree_font_family,
            FontSettingTarget::Editor => &self.settings.editor_font_family,
            FontSettingTarget::Code => &self.settings.code_font_family,
        }
    }

    fn set_font_family(
        &mut self,
        target: FontSettingTarget,
        family: String,
        cx: &mut Context<Self>,
    ) {
        match target {
            FontSettingTarget::Interface => self.settings.ui_font_family = family,
            FontSettingTarget::Tree => self.settings.tree_font_family = family,
            FontSettingTarget::Editor => self.settings.editor_font_family = family,
            FontSettingTarget::Code => self.settings.code_font_family = family,
        }
        self.font_picker = None;
        self.apply_to_workspace(cx);
        cx.notify();
    }

    const fn default_font_family(target: FontSettingTarget) -> &'static str {
        match target {
            FontSettingTarget::Interface => DEFAULT_UI_FONT_FAMILY,
            FontSettingTarget::Tree => DEFAULT_TREE_FONT_FAMILY,
            FontSettingTarget::Editor => DEFAULT_EDITOR_FONT_FAMILY,
            FontSettingTarget::Code => DEFAULT_CODE_FONT_FAMILY,
        }
    }

    fn reset_font_family(&mut self, target: FontSettingTarget, cx: &mut Context<Self>) {
        self.set_font_family(target, Self::default_font_family(target).to_owned(), cx);
    }

    fn reset_font_size(&mut self, target: FontSettingTarget, cx: &mut Context<Self>) {
        match target {
            FontSettingTarget::Interface => self.settings.ui_font_size = DEFAULT_UI_FONT_SIZE,
            FontSettingTarget::Tree => self.settings.tree_font_size = DEFAULT_TREE_FONT_SIZE,
            FontSettingTarget::Editor => self.settings.font_size = DEFAULT_EDITOR_FONT_SIZE,
            FontSettingTarget::Code => return,
        }
        self.apply_to_workspace(cx);
        cx.notify();
    }

    fn apply_editor_font_preset(&mut self, code_like: bool, cx: &mut Context<Self>) {
        self.settings.editor_font_family = if code_like {
            "PT Mono".into()
        } else {
            "PT Sans".into()
        };
        self.settings.code_font_family = "PT Mono".into();
        self.apply_to_workspace(cx);
        cx.notify();
    }

    fn remember_section(&mut self, section: SettingsSection, cx: &mut Context<Self>) {
        self.section = section;
        self.font_picker = None;
        self.settings.last_settings_section = section.preference();
        let preference = self.settings.last_settings_section;
        if let Some(target) = self.target_workspace.downcast::<WorkspaceWindow>() {
            cx.spawn(async move |_, cx| {
                let _ = target.update(cx, move |workspace, _, cx| {
                    workspace.app.settings.last_settings_section = preference;
                    workspace.settings_section = SettingsSection::from_preference(preference);
                    workspace.persist_app_settings();
                    cx.notify();
                });
            })
            .detach();
        } else if let Err(error) = save_settings(&self.settings) {
            tracing::warn!(%error, "could not persist last Settings section");
        }
        cx.notify();
    }

    fn render_standalone_font_picker(
        &mut self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(target) = self.font_picker else {
            return div().id("settings-window-font-picker-empty");
        };
        let selected = self.font_family_for_target(target).to_owned();
        if self.font_picker_list.item_count() != self.available_fonts.len() {
            self.font_picker_list.reset(self.available_fonts.len());
        }
        let fonts = Arc::new(self.available_fonts.clone());
        let weak = cx.weak_entity();
        let row_text_size = ui_text_px(&self.settings, 12.0);
        let rows = list(
            self.font_picker_list.clone(),
            move |index, _window, _app| {
                let family = fonts[index].clone();
                let active = family == selected;
                let choice = family.clone();
                let row_weak = weak.clone();
                let mut row = div()
                    .id(SharedString::from(format!(
                        "settings-window-font-choice-{index}"
                    )))
                    .h(rems(36.0 / 16.0))
                    .mx_1()
                    .px_3()
                    .rounded_md()
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(move |_, _, app| {
                        let _ = row_weak.update(app, |this, cx| {
                            this.set_font_family(target, choice.clone(), cx);
                        });
                    })
                    .child(
                        div()
                            .w(rems(18.0 / 16.0))
                            .flex_none()
                            .text_size(row_text_size)
                            .text_color(TEXT_MUTED)
                            .child(if active { "✓" } else { "" }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(rems(0.0 / 16.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            // Catalog rows deliberately inherit the already loaded UI family.
                            // Only the selected setting control previews the candidate font.
                            .text_size(row_text_size)
                            .text_color(TEXT_CHROME)
                            .child(family),
                    );
                if active {
                    row = row.bg(BG_SELECTED);
                }
                row.into_any_element()
            },
        )
        .h(rems(440.0 / 16.0))
        .w_full();

        div()
            .id("settings-window-font-picker")
            .absolute()
            .top_0()
            .right_0()
            .bottom_0()
            .left_0()
            .bg(gpui::rgba(0x00000066))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(rems(430.0 / 16.0))
                    .max_h(rems(540.0 / 16.0))
                    .rounded_xl()
                    .overflow_hidden()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .occlude()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(rems(48.0 / 16.0))
                            .flex_none()
                            .px_4()
                            .border_b_1()
                            .border_color(BORDER)
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.settings, 13.0))
                                    .text_color(TEXT)
                                    .child(target.title()),
                            )
                            .child(
                                div()
                                    .id("settings-window-font-picker-close")
                                    .size(rems(28.0 / 16.0))
                                    .rounded_sm()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.font_picker = None;
                                        cx.notify();
                                    }))
                                    .child(icons::icon(icons::CLOSE, 14.0, ICON_MUTED)),
                            ),
                    )
                    .child(rows)
                    .when(self.font_catalog_loading, |panel| {
                        panel.child(
                            div()
                                .h(rems(32.0 / 16.0))
                                .flex_none()
                                .px_3()
                                .border_t_1()
                                .border_color(BORDER)
                                .flex()
                                .items_center()
                                .text_size(ui_text_px(&self.settings, 11.0))
                                .text_color(TEXT_MUTED)
                                .child("Loading installed fonts in the background…"),
                        )
                    }),
            )
    }

    fn control_button(
        settings: &AppSettings,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> gpui::Stateful<gpui::Div> {
        let id: SharedString = id.into();
        let label: SharedString = label.into();
        div()
            .id(id)
            .h(rems(34.0 / 16.0))
            .px_3()
            .rounded_md()
            .bg(BG_SELECTED)
            .border_1()
            .border_color(BORDER)
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(settings, 11.5))
            .text_color(TEXT)
            .on_click(listener)
            .child(label)
    }

    fn setting_row(
        settings: &AppSettings,
        label: &'static str,
        description: &'static str,
    ) -> gpui::Div {
        div()
            .min_h(rems(74.0 / 16.0))
            .py_3()
            .flex()
            .items_center()
            .justify_between()
            .gap_5()
            .child(
                div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(ui_text_px(settings, 12.5))
                            .text_color(TEXT)
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(settings, 10.5))
                            .line_height(rems(1.0))
                            .text_color(TEXT_MUTED)
                            .child(description),
                    ),
            )
    }

    fn nav_item(
        &self,
        section: SettingsSection,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let active = self.section == section;
        let mut row = div()
            .id(SharedString::from(format!(
                "standalone-settings-nav-{section:?}"
            )))
            .h(rems(34.0 / 16.0))
            .px_3()
            .rounded_md()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .text_size(ui_text_px(&self.settings, 12.0))
            .text_color(if active { TEXT } else { TEXT_CHROME })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.remember_section(section, cx);
            }));
        if active {
            row = row.bg(BG_SELECTED);
        }
        row.child(section.title())
    }

    fn font_control(&self, target: FontSettingTarget, cx: &mut Context<Self>) -> gpui::Div {
        let family = self.font_family_for_target(target).to_owned();
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-font-prev-{target:?}")),
                "‹",
                cx.listener(move |this, _, _, cx| this.cycle_font(target, false, cx)),
            ))
            .child(
                div()
                    .id(SharedString::from(format!("settings-font-open-{target:?}")))
                    .h(rems(34.0 / 16.0))
                    .w(rems(180.0 / 16.0))
                    .min_w(rems(0.0 / 16.0))
                    .px_2()
                    .rounded_md()
                    .border_1()
                    .border_color(BORDER)
                    .bg(BG_SELECTED)
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_center()
                    .font_family(family.clone())
                    .text_size(ui_text_px(&self.settings, 11.0))
                    .text_color(TEXT_CHROME)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.font_picker = Some(target);
                        cx.notify();
                    }))
                    .child(family),
            )
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-font-next-{target:?}")),
                "›",
                cx.listener(move |this, _, _, cx| this.cycle_font(target, true, cx)),
            ))
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-font-reset-{target:?}")),
                "↺",
                cx.listener(move |this, _, _, cx| this.reset_font_family(target, cx)),
            ))
    }

    fn font_size_control(
        &self,
        target: FontSettingTarget,
        value: String,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-size-down-{target:?}")),
                "−",
                cx.listener(move |this, _, _, cx| this.adjust_font(target, -1.0, cx)),
            ))
            .child(
                div()
                    .w(rems(48.0 / 16.0))
                    .text_center()
                    .text_size(ui_text_px(&self.settings, 11.0))
                    .text_color(TEXT_MUTED)
                    .child(value),
            )
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-size-up-{target:?}")),
                "+",
                cx.listener(move |this, _, _, cx| this.adjust_font(target, 1.0, cx)),
            ))
            .child(Self::control_button(
                &self.settings,
                SharedString::from(format!("settings-size-reset-{target:?}")),
                "↺",
                cx.listener(move |this, _, _, cx| this.reset_font_size(target, cx)),
            ))
    }

    fn theme_mode_button(
        &self,
        mode: ThemeModePreference,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let active = self.settings.theme.mode == mode;
        let mut button = div()
            .id(SharedString::from(format!("settings-theme-mode-{mode:?}")))
            .h(rems(32.0 / 16.0))
            .px_3()
            .rounded_md()
            .border_1()
            .border_color(if active { ACCENT } else { BORDER })
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .text_size(ui_text_px(&self.settings, 10.5))
            .text_color(if active { ACCENT } else { TEXT_CHROME })
            .on_click(cx.listener(move |this, _, _, cx| this.preview_theme_mode(mode, cx)));
        if active {
            button = button.bg(BG_SELECTED);
        }
        button.child(label)
    }

    fn theme_variant_card(
        &self,
        meta: theme::ThemeMeta,
        active_name: &str,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let selected = match meta.appearance {
            theme::ThemeAppearance::Light => self.settings.theme.light == meta.name,
            theme::ThemeAppearance::Dark => self.settings.theme.dark == meta.name,
        };
        let active = active_name == meta.name;
        let source_label = match &meta.source {
            theme::ThemeSource::User(path) => path
                .file_name()
                .and_then(|name| name.to_str())
                .map_or_else(|| "Local".to_owned(), |name| format!("Local · {name}")),
            theme::ThemeSource::BuiltIn | theme::ThemeSource::Fallback => "Built-in".to_owned(),
        };
        let detail = match meta.author.as_deref() {
            Some(author) => format!("{} · {author} · {source_label}", meta.family),
            None => format!("{} · {source_label}", meta.family),
        };
        let name = meta.name.clone();
        let appearance = meta.appearance;
        let background = meta.background;
        let accent = meta.accent;
        let foreground = meta.foreground;
        let mut card = div()
            .id(SharedString::from(format!("settings-theme-{}", meta.name)))
            .w_full()
            .min_h(rems(54.0 / 16.0))
            .px_3()
            .py_2()
            .rounded_md()
            .border_1()
            .border_color(if selected { ACCENT } else { BORDER })
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .gap_3()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.preview_theme_variant(appearance, name.clone(), cx)
            }));
        if selected {
            card = card.bg(BG_SELECTED);
        }
        card.child(
            div()
                .w(rems(50.0 / 16.0))
                .h(rems(30.0 / 16.0))
                .flex_none()
                .rounded_sm()
                .border_1()
                .border_color(BORDER)
                .overflow_hidden()
                .flex()
                .child(div().flex_1().h_full().bg(background))
                .child(div().w(rems(10.0 / 16.0)).h_full().bg(accent))
                .child(div().w(rems(10.0 / 16.0)).h_full().bg(foreground)),
        )
        .child(
            div()
                .flex_1()
                .min_w(rems(0.0 / 16.0))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(ui_text_px(&self.settings, 11.5))
                        .text_color(if active { ACCENT } else { TEXT })
                        .child(if active {
                            format!("{} · active", meta.name)
                        } else {
                            meta.name
                        }),
                )
                .child(
                    div()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(ui_text_px(&self.settings, 9.5))
                        .text_color(TEXT_MUTED)
                        .child(detail),
                ),
        )
    }

    fn theme_controls(&self, cx: &mut Context<Self>) -> gpui::Div {
        let themes = theme::available_themes(cx);
        let active_name = theme::active_name_for_selection(cx, &self.settings.theme);
        let diagnostics = theme::diagnostics(cx);
        let theme_dir = theme::loader::theme_dir()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "application config directory unavailable".into());

        let mut light_list = div().w_full().flex().flex_col().gap_2();
        let mut dark_list = div().w_full().flex().flex_col().gap_2();
        for meta in themes {
            let appearance = meta.appearance;
            let card = self.theme_variant_card(meta, &active_name, cx);
            match appearance {
                theme::ThemeAppearance::Light => light_list = light_list.child(card),
                theme::ThemeAppearance::Dark => dark_list = dark_list.child(card),
            }
        }

        let mut actions = div()
            .w_full()
            .flex()
            .items_center()
            .gap_2()
            .child(Self::control_button(
                &self.settings,
                "settings-theme-install",
                if self.theme_operation_in_flight {
                    "Working…"
                } else {
                    "Install JSON…"
                },
                cx.listener(|this, _, _, cx| this.install_local_theme(cx)),
            ))
            .child(Self::control_button(
                &self.settings,
                "settings-theme-reload",
                "Reload themes",
                cx.listener(|this, _, _, cx| this.reload_themes(cx)),
            ))
            .child(Self::control_button(
                &self.settings,
                "settings-theme-reset",
                "Reset defaults",
                cx.listener(|this, _, _, cx| this.preview_default_theme(cx)),
            ));
        if self.theme_preview_original.is_some() {
            actions = actions
                .child(Self::control_button(
                    &self.settings,
                    "settings-theme-apply",
                    "Apply",
                    cx.listener(|this, _, _, cx| this.commit_theme_preview(cx)),
                ))
                .child(Self::control_button(
                    &self.settings,
                    "settings-theme-cancel",
                    "Cancel",
                    cx.listener(|this, _, _, cx| this.cancel_theme_preview(cx)),
                ));
        }

        let mut content = div()
            .w_full()
            .py_3()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.settings, 12.5))
                                    .text_color(TEXT)
                                    .child("Color scheme"),
                            )
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.settings, 10.5))
                                    .text_color(TEXT_MUTED)
                                    .child(format!("Active now: {active_name}")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(self.theme_mode_button(
                                ThemeModePreference::System,
                                "System",
                                cx,
                            ))
                            .child(self.theme_mode_button(ThemeModePreference::Light, "Light", cx))
                            .child(self.theme_mode_button(ThemeModePreference::Dark, "Dark", cx)),
                    ),
            )
            .child(
                div()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child("Light theme"),
            )
            .child(light_list)
            .child(
                div()
                    .pt_1()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child("Dark theme"),
            )
            .child(dark_list)
            .child(actions)
            .child(
                div()
                    .text_size(ui_text_px(&self.settings, 9.5))
                    .text_color(TEXT_MUTED)
                    .child(format!("Local themes: {theme_dir}")),
            );
        if let Some(status) = &self.theme_status {
            content = content.child(
                div()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(TEXT_CHROME)
                    .child(status.clone()),
            );
        }
        if !diagnostics.is_empty() {
            let first = diagnostics.first().cloned().unwrap_or_default();
            content = content.child(
                div()
                    .rounded_md()
                    .border_1()
                    .border_color(WARNING)
                    .px_3()
                    .py_2()
                    .text_size(ui_text_px(&self.settings, 9.5))
                    .text_color(WARNING)
                    .child(format!(
                        "{} theme diagnostic(s). First: {first}",
                        diagnostics.len()
                    )),
            );
        }
        content
    }

    fn section_content(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut card = div()
            .w_full()
            .rounded_lg()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .px_5();
        match self.section {
            SettingsSection::General => {
                let label = if self.settings.show_status_bar {
                    "On"
                } else {
                    "Off"
                };
                let loose_label = if self.settings.loose_search {
                    "On"
                } else {
                    "Off"
                };
                card = card
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "Status bar",
                            "Show save/indexing state and document statistics at the bottom of the workspace.",
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-status-bar",
                            label,
                            cx.listener(|this, _, _, cx| {
                                this.settings.show_status_bar = !this.settings.show_status_bar;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "Loose search",
                            "Allow typo correction and RU/EN keyboard-layout recovery. Turn off for strictly literal search.",
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-loose-search",
                            loose_label,
                            cx.listener(|this, _, _, cx| {
                                this.settings.loose_search = !this.settings.loose_search;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    );
            }
            SettingsSection::Appearance => {
                let zoom = format!("{}%", (self.settings.ui_zoom * 100.0).round() as u32);
                card = card
                    .child(self.theme_controls(cx))
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "Interface zoom",
                            "Scale shell and editor metrics together while preserving the current scroll anchor.",
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-zoom-out",
                                    "−",
                                    cx.listener(|this, _, _, cx| {
                                        this.settings.ui_zoom =
                                            (this.settings.ui_zoom - UI_ZOOM_STEP).clamp(UI_ZOOM_MIN, UI_ZOOM_MAX);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    }),
                                ))
                                .child(
                                    div()
                                        .w(rems(58.0 / 16.0))
                                        .text_center()
                                        .text_size(ui_text_px(&self.settings, 11.0))
                                        .text_color(TEXT_MUTED)
                                        .child(zoom),
                                )
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-zoom-in",
                                    "+",
                                    cx.listener(|this, _, _, cx| {
                                        this.settings.ui_zoom =
                                            (this.settings.ui_zoom + UI_ZOOM_STEP).clamp(UI_ZOOM_MIN, UI_ZOOM_MAX);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    }),
                                )),
                        ),
                    );
            }
            SettingsSection::Interface => {
                let ui_size = format!("{:.0}", self.settings.ui_font_size);
                let tree_size = format!("{:.0}", self.settings.tree_font_size);
                let sidebar = if self.settings.sidebar_visible {
                    "Shown"
                } else {
                    "Hidden"
                };
                let sidebar_width = format!("{:.0}px", self.settings.sidebar_width);
                let tabs = if self.settings.show_tabs {
                    "Shown"
                } else {
                    "Hidden"
                };
                card = card
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "Interface font",
                            "Use the arrows for quick changes, or click the font name to choose from the catalog.",
                        )
                        .child(self.font_control(FontSettingTarget::Interface, cx)),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "Interface font size",
                            "Toolbar, tab, status and settings chrome size.",
                        )
                        .child(self.font_size_control(
                            FontSettingTarget::Interface,
                            ui_size,
                            cx,
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "File tree font",
                            "Use the arrows for quick changes, or click the font name to choose from the catalog.",
                        )
                        .child(self.font_control(FontSettingTarget::Tree, cx)),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "File tree font size",
                            "Adjust file/folder row text without changing editor text.",
                        )
                        .child(self.font_size_control(
                            FontSettingTarget::Tree,
                            tree_size,
                            cx,
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "Sidebar",
                            "Show or hide the vault navigation pane.",
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-sidebar-visible",
                            sidebar,
                            cx.listener(|this, _, _, cx| {
                                this.settings.sidebar_visible = !this.settings.sidebar_visible;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "Tabs",
                            "Show the navigation-flow tab strip below the top command bar.",
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-tabs-visible",
                            tabs,
                            cx.listener(|this, _, _, cx| {
                                this.settings.show_tabs = !this.settings.show_tabs;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }),
                        )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "Sidebar width",
                            "Set the persisted width used when the sidebar is visible.",
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-sidebar-narrower",
                                    "−",
                                    cx.listener(|this, _, _, cx| {
                                        this.settings.sidebar_width = (this.settings.sidebar_width
                                            - 16.0)
                                            .clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    }),
                                ))
                                .child(
                                    div()
                                        .w(rems(62.0 / 16.0))
                                        .text_center()
                                        .text_size(ui_text_px(&self.settings, 11.0))
                                        .text_color(TEXT_MUTED)
                                        .child(sidebar_width),
                                )
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-sidebar-wider",
                                    "+",
                                    cx.listener(|this, _, _, cx| {
                                        this.settings.sidebar_width = (this.settings.sidebar_width
                                            + 16.0)
                                            .clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    }),
                                )),
                        ),
                    );
            }
            SettingsSection::Editor => {
                let editor_size = format!("{:.0}", self.settings.font_size);
                let reading = if self.settings.reading_mode {
                    "On"
                } else {
                    "Off"
                };
                let minimap = self.settings.minimap_mode.label();
                let minimap_width = format!("{:.0}px", self.settings.minimap_width);
                let source = if self.settings.show_markdown_source {
                    "On"
                } else {
                    "Off"
                };
                let width_mode = if self.settings.limit_editor_width {
                    "83 columns"
                } else {
                    "Full width"
                };
                card = card
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "Font presets",
                            "Default uses PT Sans for notes and PT Mono for code. Code-like uses PT Mono for both.",
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-font-preset-default",
                                    "Default",
                                    cx.listener(|this, _, _, cx| {
                                        this.apply_editor_font_preset(false, cx);
                                    }),
                                ))
                                .child(Self::control_button(
                                    &self.settings,
                                    "settings-window-font-preset-code-like",
                                    "Code-like",
                                    cx.listener(|this, _, _, cx| {
                                        this.apply_editor_font_preset(true, cx);
                                    }),
                                )),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, "Editor font", "Use the arrows for quick changes, or click the font name to choose from the catalog.")
                            .child(self.font_control(FontSettingTarget::Editor, cx)),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, "Code font", "Use the arrows or click the name; this family is used by fenced blocks and whole-document code languages.")
                            .child(self.font_control(FontSettingTarget::Code, cx)),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, "Editor font size", "Adjust document text while retaining the selected UI scale.")
                            .child(self.font_size_control(
                                FontSettingTarget::Editor,
                                editor_size,
                                cx,
                            )),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, "Reading mode", "Read-only rendered mode shared with the book control in the workspace toolbar.")
                            .child(Self::control_button(&self.settings, "settings-window-reading", reading, cx.listener(|this, _, _, cx| {
                                this.settings.reading_mode = !this.settings.reading_mode;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }))),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, "Editor width", "Keep the readable 83-column cap or use all editor viewport width after gutters and minimap.")
                            .child(Self::control_button(&self.settings, "settings-window-editor-width", width_mode, cx.listener(|this, _, _, cx| {
                                this.settings.limit_editor_width = !this.settings.limit_editor_width;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }))),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, "Show source", "Always show Markdown syntax markers instead of revealing them only near the caret.")
                            .child(Self::control_button(&self.settings, "settings-window-show-source", source, cx.listener(|this, _, _, cx| {
                                this.settings.show_markdown_source = !this.settings.show_markdown_source;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }))),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, "Line numbers", "Keep physical file numbers continuous in the outer gutter; fenced code gets its own local numbers inside the code surface.")
                            .child(Self::control_button(&self.settings, "settings-window-line-numbers", if self.settings.show_line_numbers { "On" } else { "Off" }, cx.listener(|this, _, _, cx| {
                                this.settings.show_line_numbers = !this.settings.show_line_numbers;
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }))),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, "Minimap", "Cycle Off, Auto and Always modes for the asynchronous document overview.")
                            .child(Self::control_button(&self.settings, "settings-window-minimap", minimap, cx.listener(|this, _, _, cx| {
                                this.settings.minimap_mode = this.settings.minimap_mode.next();
                                this.apply_to_workspace(cx);
                                cx.notify();
                            }))),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(&self.settings, "Minimap width", "Adjust the right-hand overview strip width.")
                            .child(
                                div().flex().items_center().gap_2()
                                    .child(Self::control_button(&self.settings, "settings-window-minimap-narrower", "−", cx.listener(|this, _, _, cx| {
                                        this.settings.minimap_width = (this.settings.minimap_width - MINIMAP_WIDTH_STEP).clamp(MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_MAX);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    })))
                                    .child(div().w(rems(62.0 / 16.0)).text_center().text_size(ui_text_px(&self.settings, 11.0)).text_color(TEXT_MUTED).child(minimap_width))
                                    .child(Self::control_button(&self.settings, "settings-window-minimap-wider", "+", cx.listener(|this, _, _, cx| {
                                        this.settings.minimap_width = (this.settings.minimap_width + MINIMAP_WIDTH_STEP).clamp(MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_MAX);
                                        this.apply_to_workspace(cx);
                                        cx.notify();
                                    }))),
                            ),
                    );
            }
            SettingsSection::FilesAndLinks => {
                card = card.child(
                    Self::setting_row(
                        &self.settings,
                        "File tree sort",
                        "Cycle the persisted per-vault ordering used by the tree.",
                    )
                    .child(Self::control_button(
                        &self.settings,
                        "settings-window-tree-sort",
                        self.tree_sort.label(),
                        cx.listener(|this, _, _, cx| {
                            this.tree_sort = this.tree_sort.next();
                            this.apply_to_workspace(cx);
                            cx.notify();
                        }),
                    )),
                );
            }
            SettingsSection::Hotkeys => {
                card = card.child(
                    div()
                        .py_5()
                        .text_size(ui_text_px(&self.settings, 11.5))
                        .line_height(rems(18.0 / 16.0))
                        .text_color(TEXT_MUTED)
                        .child("Hotkey customization remains outside this iteration."),
                );
            }
            SettingsSection::CorePlugins => {
                card = card
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "Document Transform host",
                            "InkVault owns document identity, revision checks, preview, Undo and persistence. Plugins receive only an immutable UTF-8 snapshot and return bounded source edits.",
                        )
                        .child(
                            div()
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(BG_SELECTED)
                                .text_size(ui_text_px(&self.settings, 10.5))
                                .text_color(TEXT_MUTED)
                                .child("Experimental v0.1"),
                        ),
                    )
                    .child(div().h(px(1.0)).bg(BORDER))
                    .child(
                        Self::setting_row(
                            &self.settings,
                            "WASM runtime",
                            "Components execute off the GPUI foreground thread through a narrow Wasmtime Component Model boundary. No vault filesystem, network, process, GPUI or core object handles are granted by this profile.",
                        )
                        .child(
                            div()
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(BG_SELECTED)
                                .text_size(ui_text_px(&self.settings, 10.5))
                                .text_color(TEXT_MUTED)
                                .child("Pulley first"),
                        ),
                    );
            }
            SettingsSection::CommunityPlugins => {
                let install_label = if self.plugin_operation_in_flight {
                    "Working…"
                } else {
                    "Install local plugin"
                };
                card = card.child(
                    div()
                        .py_4()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_5()
                        .child(
                            div()
                                .flex_1()
                                .min_w(rems(0.0 / 16.0))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(ui_text_px(&self.settings, 12.5))
                                        .text_color(TEXT)
                                        .child("Local plugins"),
                                )
                                .child(
                                    div()
                                        .text_size(ui_text_px(&self.settings, 10.5))
                                        .line_height(rems(1.0))
                                        .text_color(TEXT_MUTED)
                                        .child("Select a compiled .wasm component or its package directory. InkVault validates and copies known package files into its own plugin store before execution."),
                                ),
                        )
                        .child(Self::control_button(
                            &self.settings,
                            "settings-window-plugin-install",
                            install_label,
                            cx.listener(|this, _, _, cx| this.install_local_plugin(cx)),
                        )),
                );
                if let Some(status) = self.plugin_status.clone() {
                    card = card.child(div().h(px(1.0)).bg(BORDER)).child(
                        div()
                            .py_3()
                            .text_size(ui_text_px(&self.settings, 10.5))
                            .text_color(TEXT_MUTED)
                            .child(status),
                    );
                }
                for warning in self.plugin_catalog.warnings.iter().take(4) {
                    card = card.child(
                        div()
                            .py_2()
                            .text_size(ui_text_px(&self.settings, 10.0))
                            .text_color(WARNING)
                            .child(format!("Plugin package ignored: {warning}")),
                    );
                }
                if self.plugin_catalog.plugins.is_empty() {
                    card = card.child(div().h(px(1.0)).bg(BORDER)).child(
                        div()
                            .py_5()
                            .text_size(ui_text_px(&self.settings, 11.0))
                            .text_color(TEXT_MUTED)
                            .child("No local plugins installed. Build the sample in plugins/markdown-cleanup, then use Install local plugin."),
                    );
                } else {
                    for plugin in self.plugin_catalog.plugins.clone() {
                        let plugin_id_toggle = plugin.manifest.id.clone();
                        let plugin_id_remove = plugin.manifest.id.clone();
                        let enabled = plugin.enabled;
                        let command_titles = plugin
                            .manifest
                            .commands
                            .iter()
                            .map(|command| command.title.as_str())
                            .collect::<Vec<_>>()
                            .join(" · ");
                        let provider_titles = plugin
                            .manifest
                            .tts_providers
                            .iter()
                            .map(|provider| provider.name.as_str())
                            .collect::<Vec<_>>()
                            .join(" · ");
                        let surface_summary = if !command_titles.is_empty() {
                            command_titles
                        } else if !provider_titles.is_empty() {
                            format!("TTS: {provider_titles}")
                        } else {
                            plugin.manifest.api.clone()
                        };
                        let toggle = if enabled { "Disable" } else { "Enable" };
                        let visual_color = plugin_manifest_color(plugin.manifest.color.as_deref());
                        let visual_icon = if plugin.manifest.icon.is_some() {
                            icons::plugin_icon(&plugin.manifest.id, 22.0, visual_color)
                        } else {
                            icons::icon(icons::PLAY, 22.0, visual_color)
                        };
                        let mut plugin_card = div().py_4().flex().flex_col().gap_3();
                        plugin_card = plugin_card.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_4()
                                .child(
                                    div()
                                        .size(rems(34.0 / 16.0))
                                        .rounded_md()
                                        .bg(BG_SELECTED)
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(visual_icon),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(rems(0.0 / 16.0))
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .text_size(ui_text_px(&self.settings, 12.5))
                                                        .text_color(TEXT)
                                                        .child(plugin.manifest.name.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(ui_text_px(&self.settings, 9.5))
                                                        .text_color(if enabled {
                                                            ACCENT
                                                        } else {
                                                            TEXT_MUTED
                                                        })
                                                        .child(if enabled {
                                                            "ENABLED"
                                                        } else {
                                                            "DISABLED"
                                                        }),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_size(ui_text_px(&self.settings, 10.0))
                                                .text_color(TEXT_MUTED)
                                                .child(format!(
                                                    "{} · {}",
                                                    plugin.manifest.id, plugin.manifest.version
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_size(ui_text_px(&self.settings, 10.0))
                                                .text_color(TEXT_MUTED)
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .child(surface_summary),
                                        ),
                                )
                                .child({
                                    let mut controls = div().flex().items_center().gap_2();
                                    if enabled {
                                        for command in plugin.manifest.commands.iter().take(3) {
                                            let plugin_id_run = plugin.manifest.id.clone();
                                            let command_id_run = command.id.clone();
                                            controls = controls.child(Self::control_button(
                                                &self.settings,
                                                SharedString::from(format!(
                                                    "settings-plugin-run-{}-{}",
                                                    plugin.manifest.id, command.id
                                                )),
                                                command.title.clone(),
                                                cx.listener(move |this, _, _, cx| {
                                                    this.run_plugin_command_from_settings(
                                                        plugin_id_run.clone(),
                                                        command_id_run.clone(),
                                                        cx,
                                                    )
                                                }),
                                            ));
                                        }
                                        if !plugin.manifest.tts_providers.is_empty() {
                                            let plugin_id_configure = plugin.manifest.id.clone();
                                            controls = controls.child(Self::control_button(
                                                &self.settings,
                                                SharedString::from(format!(
                                                    "settings-plugin-configure-tts-{}",
                                                    plugin.manifest.id
                                                )),
                                                "Configure Read Aloud",
                                                cx.listener(move |this, _, _, cx| {
                                                    this.configure_read_aloud_from_settings(
                                                        plugin_id_configure.clone(),
                                                        cx,
                                                    )
                                                }),
                                            ));
                                            let plugin_id_consent = plugin.manifest.id.clone();
                                            controls = controls.child(Self::control_button(
                                                &self.settings,
                                                SharedString::from(format!(
                                                    "settings-plugin-clear-tts-consent-{}",
                                                    plugin.manifest.id
                                                )),
                                                "Forget TTS consent",
                                                cx.listener(move |this, _, _, cx| {
                                                    this.clear_read_aloud_consent_for_plugin(
                                                        plugin_id_consent.clone(),
                                                        cx,
                                                    )
                                                }),
                                            ));
                                        }
                                    }
                                    controls
                                        .child(Self::control_button(
                                            &self.settings,
                                            SharedString::from(format!(
                                                "settings-plugin-toggle-{}",
                                                plugin.manifest.id
                                            )),
                                            toggle,
                                            cx.listener(move |this, _, _, cx| {
                                                this.set_plugin_enabled(
                                                    plugin_id_toggle.clone(),
                                                    !enabled,
                                                    cx,
                                                )
                                            }),
                                        ))
                                        .child(Self::control_button(
                                            &self.settings,
                                            SharedString::from(format!(
                                                "settings-plugin-remove-{}",
                                                plugin.manifest.id
                                            )),
                                            "Remove",
                                            cx.listener(move |this, _, _, cx| {
                                                this.uninstall_plugin(plugin_id_remove.clone(), cx)
                                            }),
                                        ))
                                }),
                        );

                        if !plugin.manifest.tts_providers.is_empty() {
                            let origins = plugin
                                .manifest
                                .network_origins
                                .iter()
                                .map(|origin| origin.origin.as_str())
                                .collect::<Vec<_>>()
                                .join(" · ");
                            plugin_card = plugin_card.child(
                                div()
                                    .rounded_md()
                                    .bg(BG_SELECTED)
                                    .px_3()
                                    .py_2()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .text_size(ui_text_px(&self.settings, 10.0))
                                    .text_color(TEXT_MUTED)
                                    .child(if origins.is_empty() {
                                        "Offline TTS provider — note text is not sent to a network origin."
                                            .to_owned()
                                    } else {
                                        format!("Declared TTS network origin(s): {origins}")
                                    })
                                    .child(if enabled {
                                        "Credentials are stored by the host in the OS credential store; plugin guests do not receive a credential-store handle."
                                    } else {
                                        "Enable the plugin before configuring Read Aloud or credentials."
                                    }),
                            );
                            if enabled {
                                for secret in &plugin.manifest.secrets {
                                    let plugin_id_store = plugin.manifest.id.clone();
                                    let slot_store = secret.id.clone();
                                    let label_store = secret.label.clone();
                                    let plugin_id_clear = plugin.manifest.id.clone();
                                    let slot_clear = secret.id.clone();
                                    let label_clear = secret.label.clone();
                                    plugin_card = plugin_card.child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_3()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .text_size(ui_text_px(&self.settings, 10.5))
                                                    .text_color(TEXT)
                                                    .child(format!(
                                                        "{}{}",
                                                        secret.label,
                                                        if secret.optional {
                                                            " (optional)"
                                                        } else {
                                                            ""
                                                        }
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(Self::control_button(
                                                        &self.settings,
                                                        SharedString::from(format!(
                                                            "settings-plugin-secret-set-{}-{}",
                                                            plugin.manifest.id, secret.id
                                                        )),
                                                        "Set from clipboard",
                                                        cx.listener(move |this, _, _, cx| {
                                                            this.set_plugin_secret_from_clipboard(
                                                                plugin_id_store.clone(),
                                                                slot_store.clone(),
                                                                label_store.clone(),
                                                                cx,
                                                            )
                                                        }),
                                                    ))
                                                    .child(Self::control_button(
                                                        &self.settings,
                                                        SharedString::from(format!(
                                                            "settings-plugin-secret-clear-{}-{}",
                                                            plugin.manifest.id, secret.id
                                                        )),
                                                        "Clear",
                                                        cx.listener(move |this, _, _, cx| {
                                                            this.clear_plugin_secret(
                                                                plugin_id_clear.clone(),
                                                                slot_clear.clone(),
                                                                label_clear.clone(),
                                                                cx,
                                                            )
                                                        }),
                                                    )),
                                            ),
                                    );
                                }
                            }
                        }
                        card = card.child(div().h(px(1.0)).bg(BORDER)).child(plugin_card);
                    }
                }
            }
        }
        card
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        theme::sync_selection_color_tokens(cx, &self.settings.theme);
        window.set_rem_size(px(BASE_REM_SIZE * self.settings.ui_zoom));
        window.set_window_title("InkVault Settings");
        let nav = div()
            .w(rems(270.0 / 16.0))
            .h_full()
            .flex_none()
            .bg(BG_SIDEBAR)
            .border_r_1()
            .border_color(BORDER)
            .px_3()
            .pt(rems(58.0 / 16.0))
            .pb_3()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .px_2()
                    .pb_2()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child("SETTINGS"),
            )
            .child(self.nav_item(SettingsSection::General, cx))
            .child(self.nav_item(SettingsSection::Appearance, cx))
            .child(self.nav_item(SettingsSection::Interface, cx))
            .child(self.nav_item(SettingsSection::Editor, cx))
            .child(self.nav_item(SettingsSection::FilesAndLinks, cx))
            .child(self.nav_item(SettingsSection::Hotkeys, cx))
            .child(
                div()
                    .px_2()
                    .pt_4()
                    .pb_1()
                    .text_size(ui_text_px(&self.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child("PLUGINS"),
            )
            .child(self.nav_item(SettingsSection::CorePlugins, cx))
            .child(self.nav_item(SettingsSection::CommunityPlugins, cx));
        let content = self.section_content(cx);
        let font_picker = self.render_standalone_font_picker(cx);
        div()
            .relative()
            .size_full()
            .bg(BG_ROOT)
            .font_family(self.settings.ui_font_family.clone())
            .flex()
            .child(nav)
            .child(
                div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(rems(46.0 / 16.0))
                            .flex_none()
                            .px_5()
                            .bg(BG_TAB)
                            .border_b_1()
                            .border_color(BORDER)
                            .flex()
                            .items_center()
                            .text_size(ui_text_px(&self.settings, 13.0))
                            .text_color(TEXT_CHROME)
                            .child(format!("Settings — {}", self.section.title())),
                    )
                    .child(
                        div()
                            .id("settings-window-content-scroll")
                            .flex_1()
                            .min_h(rems(0.0 / 16.0))
                            .overflow_y_scroll()
                            .px(rems(42.0 / 16.0))
                            .py(rems(34.0 / 16.0))
                            .child(content),
                    ),
            )
            .child(font_picker)
    }
}

fn plugin_manifest_color(value: Option<&str>) -> Hsla {
    let Some(hex) = value.and_then(|value| value.strip_prefix('#')) else {
        return ICON_MUTED.into();
    };
    let Ok(rgb) = u32::from_str_radix(hex, 16) else {
        return ICON_MUTED.into();
    };
    Rgba {
        r: ((rgb >> 16) & 0xff) as f32 / 255.0,
        g: ((rgb >> 8) & 0xff) as f32 / 255.0,
        b: (rgb & 0xff) as f32 / 255.0,
        a: 1.0,
    }
    .into()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScrollbarKind {
    Tree,
    Editor,
}

#[derive(Clone, Copy, Debug)]
struct ScrollbarDrag {
    kind: ScrollbarKind,
    pointer_delta: f32,
}

#[derive(Clone, Copy, Debug)]
struct TreeDragState {
    file_id: FileId,
    origin: Point<Pixels>,
    dragging: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActivityRailSection {
    System,
    Community,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ActivityRailItem {
    section: ActivityRailSection,
    key: String,
}

#[derive(Clone, Debug)]
struct ActivityRailDragState {
    item: ActivityRailItem,
    origin: Point<Pixels>,
    dragging: bool,
}

#[derive(Clone, Debug)]
enum FileOperationKind {
    Rename {
        from: VaultRelativePath,
        new_stem: String,
    },
    GitRename {
        from: VaultRelativePath,
        to: VaultRelativePath,
    },
    Move {
        from: VaultRelativePath,
        destination: Option<VaultRelativePath>,
    },
    Trash {
        from: VaultRelativePath,
        affected_files: Vec<FileId>,
    },
}

impl FileOperationKind {
    fn source(&self) -> &VaultRelativePath {
        match self {
            Self::Rename { from, .. }
            | Self::GitRename { from, .. }
            | Self::Move { from, .. }
            | Self::Trash { from, .. } => from,
        }
    }

    fn progress_message(&self) -> &'static str {
        match self {
            Self::Rename { .. } => "Renaming…",
            Self::GitRename { .. } => "Renaming and committing to Git…",
            Self::Move { .. } => "Moving…",
            Self::Trash { .. } => "Moving to Trash…",
        }
    }
}

#[derive(Clone, Debug)]
struct PendingFileOperation {
    kind: FileOperationKind,
    waiting_for_save: HashSet<DocumentId>,
}

struct PendingVaultSwitch {
    path: std::path::PathBuf,
    window: AnyWindowHandle,
    waiting_for_save: HashSet<DocumentId>,
}

#[derive(Clone, Debug)]
struct ExternalClosePrompt {
    relative_path: VaultRelativePath,
    waiting: bool,
}

#[derive(Clone)]
struct EditorShapedLineLayout {
    line: Arc<ShapedLine>,
    bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    line_height: Pixels,
}

#[derive(Clone)]
enum EditorTextLayout {
    Rich(TextLayout),
    Shaped(EditorShapedLineLayout),
}

impl EditorTextLayout {
    fn len(&self) -> usize {
        match self {
            Self::Rich(layout) => layout.len(),
            Self::Shaped(layout) => layout.line.len(),
        }
    }

    fn line_height(&self) -> Pixels {
        match self {
            Self::Rich(layout) => layout.line_height(),
            Self::Shaped(layout) => layout.line_height,
        }
    }

    fn bounds(&self) -> Bounds<Pixels> {
        match self {
            Self::Rich(layout) => layout.bounds(),
            Self::Shaped(layout) => layout.bounds.borrow().as_ref().copied().unwrap_or_else(|| {
                Bounds::new(Point::new(px(0.0), px(0.0)), size(px(0.0), px(0.0)))
            }),
        }
    }

    fn position_for_index(&self, index: usize) -> Option<Point<Pixels>> {
        match self {
            Self::Rich(layout) => layout.position_for_index(index),
            Self::Shaped(layout) => {
                let bounds = layout.bounds.borrow().as_ref().copied()?;
                let index = index.min(layout.line.len());
                Some(Point::new(
                    bounds.origin.x + layout.line.x_for_index(index),
                    bounds.origin.y,
                ))
            }
        }
    }

    fn index_for_position(&self, position: Point<Pixels>) -> Result<usize, usize> {
        match self {
            Self::Rich(layout) => layout.index_for_position(position),
            Self::Shaped(layout) => {
                let Some(bounds) = layout.bounds.borrow().as_ref().copied() else {
                    return Err(0);
                };
                if position.y < bounds.top() {
                    return Err(0);
                }
                if position.y > bounds.bottom() {
                    return Err(layout.line.len());
                }
                let x = position.x - bounds.left();
                layout
                    .line
                    .index_for_x(x)
                    .ok_or_else(|| layout.line.closest_index_for_x(x))
            }
        }
    }
}

#[derive(Clone)]
struct EditorBlockLayout {
    /// Keep the immutable display-map owner instead of cloning a `VisualBlock` (and all of its
    /// run Strings) for every materialized list row on every scroll frame.
    map: Arc<DisplayMap>,
    block_index: usize,
    line_index: usize,
    layout: EditorTextLayout,
    /// Byte offset in the block's visible text where this shaped layout begins. Hanging-list
    /// prefixes are shaped separately, so their body layout starts after the Markdown marker.
    visible_offset: usize,
}

impl EditorBlockLayout {
    fn block(&self) -> &VisualBlock {
        &self.map.blocks[self.block_index]
    }
}

fn editor_block_layout_for_line(
    layouts: &[EditorBlockLayout],
    line_index: usize,
) -> Option<&EditorBlockLayout> {
    // This is frame-local geometry and normally contains only the materialized viewport rows.
    // A compact linear scan is cheaper than rebuilding/hash-touching a map on every scroll frame,
    // and mirrors Nexus' painted-item geometry ownership.
    layouts
        .iter()
        .find(|layout| layout.line_index == line_index)
}

#[derive(Clone)]
struct EditorPointerRowLayout {
    bounds: Bounds<Pixels>,
    block_index: usize,
    line_index: usize,
    layout: Option<EditorTextLayout>,
    visible_offset: usize,
}

#[derive(Clone)]
struct PendingEditorBlockLayout {
    layout: EditorTextLayout,
    visible_offset: usize,
}

#[derive(Clone, Debug)]
struct PendingTransformPreview {
    plan: TransformPlan,
    before_lines: Arc<[crate::plugins::transform::TransformPreviewLine]>,
    after_lines: Arc<[crate::plugins::transform::TransformPreviewLine]>,
}

#[derive(Clone, Debug)]
struct PluginCommandChoice {
    id: String,
    title: String,
}

#[derive(Clone, Debug)]
struct PluginCommandPicker {
    plugin_id: String,
    plugin_name: String,
    commands: Vec<PluginCommandChoice>,
}

#[derive(Clone, Debug)]
struct EditorFontMetricsCache {
    family: String,
    pixel_size: f32,
    ch_advance: f32,
    space_advance: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct EditorPreparedBlockKey {
    document_id: DocumentId,
    revision: Revision,
    projection_generation: u64,
    block_index: usize,
    theme_generation: u64,
}

struct EditorPreparedBlockCacheEntry {
    prepared: Arc<editor_block::PreparedBlock>,
    stamp: u64,
}

#[derive(Default)]
struct EditorPreparedBlockCache {
    entries: HashMap<EditorPreparedBlockKey, EditorPreparedBlockCacheEntry>,
    lru: VecDeque<(EditorPreparedBlockKey, u64)>,
    clock: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct EditorShapedLineKey {
    prepared: EditorPreparedBlockKey,
    typography_generation: u64,
}

struct EditorShapedLineCacheEntry {
    line: Arc<ShapedLine>,
    stamp: u64,
}

#[derive(Default)]
struct EditorShapedLineCache {
    entries: HashMap<EditorShapedLineKey, EditorShapedLineCacheEntry>,
    lru: VecDeque<(EditorShapedLineKey, u64)>,
    clock: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct EditorNumberShapeKey {
    value: usize,
    typography_generation: u64,
    theme_generation: u64,
}

struct EditorNumberShapeCacheEntry {
    line: Arc<ShapedLine>,
    stamp: u64,
}

#[derive(Default)]
struct EditorNumberShapeCache {
    entries: HashMap<EditorNumberShapeKey, EditorNumberShapeCacheEntry>,
    lru: VecDeque<(EditorNumberShapeKey, u64)>,
    clock: u64,
}

/// Measured pixel widths of one table's columns: the CSS *min-content* and *max-content* width of
/// every column, obtained by shaping the representative strings the projection selected.
struct EditorTableMetrics {
    min: Vec<f32>,
    max: Vec<f32>,
}

struct EditorTableMetricsEntry {
    columns: Arc<MarkdownTableColumns>,
    typography_generation: u64,
    metrics: Arc<EditorTableMetrics>,
}

/// Caches [`EditorTableMetrics`] per table and per typography.
///
/// The key is the `Arc<MarkdownTableColumns>` the projection attached to the rows, compared by
/// pointer. Every row of one table shares that allocation and a re-projection replaces it, so
/// pointer identity is exactly "same table, same content". Measuring is the expensive half of table
/// layout — two shaped lines per representative string — and a table stays on screen for many
/// frames, so this cache is what keeps column widths off the frame budget.
#[derive(Default)]
struct EditorTableMetricsCache {
    entries: Vec<EditorTableMetricsEntry>,
}

impl EditorTableMetricsCache {
    fn get(
        &self,
        columns: &Arc<MarkdownTableColumns>,
        typography_generation: u64,
    ) -> Option<Arc<EditorTableMetrics>> {
        self.entries
            .iter()
            .find(|entry| {
                entry.typography_generation == typography_generation
                    && Arc::ptr_eq(&entry.columns, columns)
            })
            .map(|entry| entry.metrics.clone())
    }

    fn insert(
        &mut self,
        columns: Arc<MarkdownTableColumns>,
        typography_generation: u64,
        metrics: Arc<EditorTableMetrics>,
    ) {
        if self.entries.len() >= EDITOR_TABLE_METRICS_CACHE_LIMIT {
            // A plain FIFO is enough: evicting the oldest table only costs one re-measure the next
            // time that table is on screen, and this keeps the hot path free of LRU bookkeeping.
            self.entries.remove(0);
        }
        self.entries.push(EditorTableMetricsEntry {
            columns,
            typography_generation,
            metrics,
        });
    }
}

impl EditorPreparedBlockCache {
    fn next_stamp(&mut self) -> u64 {
        self.clock = self.clock.wrapping_add(1).max(1);
        self.clock
    }

    fn get_or_insert_with(
        &mut self,
        key: EditorPreparedBlockKey,
        build: impl FnOnce() -> editor_block::PreparedBlock,
    ) -> Arc<editor_block::PreparedBlock> {
        if self.entries.contains_key(&key) {
            // While the resident set is below its hard limit, a hit is intentionally just a hash
            // lookup + Arc clone. Do not turn frame rate into LRU-maintenance rate. Once the cache
            // is full, touches become meaningful for choosing the next eviction candidate.
            if self.entries.len() < EDITOR_PREPARED_BLOCK_CACHE_LIMIT {
                return self
                    .entries
                    .get(&key)
                    .expect("entry checked above")
                    .prepared
                    .clone();
            }
            let stamp = self.next_stamp();
            let entry = self.entries.get_mut(&key).expect("entry checked above");
            entry.stamp = stamp;
            let prepared = entry.prepared.clone();
            self.lru.push_back((key, stamp));
            self.compact_lru_if_needed();
            return prepared;
        }

        let stamp = self.next_stamp();
        let prepared = Arc::new(build());
        self.entries.insert(
            key,
            EditorPreparedBlockCacheEntry {
                prepared: prepared.clone(),
                stamp,
            },
        );
        self.lru.push_back((key, stamp));
        self.prune();
        prepared
    }

    fn compact_lru_if_needed(&mut self) {
        if self.lru.len() > EDITOR_PREPARED_BLOCK_CACHE_LIMIT * 4 {
            let entries = &self.entries;
            self.lru
                .retain(|(key, stamp)| entries.get(key).is_some_and(|entry| entry.stamp == *stamp));
        }
    }

    fn prune(&mut self) {
        self.compact_lru_if_needed();
        while self.entries.len() > EDITOR_PREPARED_BLOCK_CACHE_LIMIT {
            let Some((key, stamp)) = self.lru.pop_front() else {
                self.entries.clear();
                break;
            };
            if self
                .entries
                .get(&key)
                .is_some_and(|entry| entry.stamp == stamp)
            {
                self.entries.remove(&key);
            }
        }
    }
}

impl EditorShapedLineCache {
    fn next_stamp(&mut self) -> u64 {
        self.clock = self.clock.wrapping_add(1).max(1);
        self.clock
    }

    fn get_or_insert_with(
        &mut self,
        key: EditorShapedLineKey,
        build: impl FnOnce() -> ShapedLine,
    ) -> Arc<ShapedLine> {
        if self.entries.contains_key(&key) {
            if self.entries.len() < EDITOR_SHAPED_LINE_CACHE_LIMIT {
                return self
                    .entries
                    .get(&key)
                    .expect("entry checked above")
                    .line
                    .clone();
            }
            let stamp = self.next_stamp();
            let entry = self.entries.get_mut(&key).expect("entry checked above");
            entry.stamp = stamp;
            let line = entry.line.clone();
            self.lru.push_back((key, stamp));
            self.compact_lru_if_needed();
            return line;
        }

        let stamp = self.next_stamp();
        let line = Arc::new(build());
        self.entries.insert(
            key,
            EditorShapedLineCacheEntry {
                line: line.clone(),
                stamp,
            },
        );
        self.lru.push_back((key, stamp));
        self.prune();
        line
    }

    fn compact_lru_if_needed(&mut self) {
        if self.lru.len() > EDITOR_SHAPED_LINE_CACHE_LIMIT * 4 {
            let entries = &self.entries;
            self.lru
                .retain(|(key, stamp)| entries.get(key).is_some_and(|entry| entry.stamp == *stamp));
        }
    }

    fn prune(&mut self) {
        self.compact_lru_if_needed();
        while self.entries.len() > EDITOR_SHAPED_LINE_CACHE_LIMIT {
            let Some((key, stamp)) = self.lru.pop_front() else {
                self.entries.clear();
                break;
            };
            if self
                .entries
                .get(&key)
                .is_some_and(|entry| entry.stamp == stamp)
            {
                self.entries.remove(&key);
            }
        }
    }
}

impl EditorNumberShapeCache {
    fn next_stamp(&mut self) -> u64 {
        self.clock = self.clock.wrapping_add(1).max(1);
        self.clock
    }

    fn get_or_insert_with(
        &mut self,
        key: EditorNumberShapeKey,
        build: impl FnOnce() -> ShapedLine,
    ) -> Arc<ShapedLine> {
        if self.entries.contains_key(&key) {
            if self.entries.len() < EDITOR_NUMBER_SHAPE_CACHE_LIMIT {
                return self
                    .entries
                    .get(&key)
                    .expect("entry checked above")
                    .line
                    .clone();
            }
            let stamp = self.next_stamp();
            let entry = self.entries.get_mut(&key).expect("entry checked above");
            entry.stamp = stamp;
            let line = entry.line.clone();
            self.lru.push_back((key, stamp));
            self.compact_lru_if_needed();
            return line;
        }

        let stamp = self.next_stamp();
        let line = Arc::new(build());
        self.entries.insert(
            key,
            EditorNumberShapeCacheEntry {
                line: line.clone(),
                stamp,
            },
        );
        self.lru.push_back((key, stamp));
        self.prune();
        line
    }

    fn compact_lru_if_needed(&mut self) {
        if self.lru.len() > EDITOR_NUMBER_SHAPE_CACHE_LIMIT * 4 {
            let entries = &self.entries;
            self.lru
                .retain(|(key, stamp)| entries.get(key).is_some_and(|entry| entry.stamp == *stamp));
        }
    }

    fn prune(&mut self) {
        self.compact_lru_if_needed();
        while self.entries.len() > EDITOR_NUMBER_SHAPE_CACHE_LIMIT {
            let Some((key, stamp)) = self.lru.pop_front() else {
                self.entries.clear();
                break;
            };
            if self
                .entries
                .get(&key)
                .is_some_and(|entry| entry.stamp == stamp)
            {
                self.entries.remove(&key);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EditorTypographySignature {
    editor_font_family: String,
    code_font_family: String,
    font_size_bits: u32,
    ui_zoom_bits: u32,
    reading_mode: bool,
}

struct EditorSurface {
    workspace: WeakEntity<WorkspaceWindow>,
    font_metrics_cache: Option<EditorFontMetricsCache>,
    prepared_blocks: Rc<RefCell<EditorPreparedBlockCache>>,
    shaped_lines: Rc<RefCell<EditorShapedLineCache>>,
    number_lines: Rc<RefCell<EditorNumberShapeCache>>,
    table_metrics: Rc<RefCell<EditorTableMetricsCache>>,
    viewport_scene: crate::ui::editor_viewport_paint::ViewportScene,
    last_projection: Option<Arc<DisplayMap>>,
    projection_generation: u64,
    typography_signature: Option<EditorTypographySignature>,
    typography_generation: u64,
}

impl EditorSurface {
    fn new(workspace: Entity<WorkspaceWindow>, cx: &mut Context<Self>) -> Self {
        // Parent state changes still invalidate the editor, but ListState scroll notifications are
        // owned by this child entity and therefore do not rebuild the whole workspace shell.
        cx.observe(&workspace, |_, _, cx| cx.notify()).detach();
        Self {
            workspace: workspace.downgrade(),
            font_metrics_cache: None,
            prepared_blocks: Rc::new(RefCell::new(EditorPreparedBlockCache::default())),
            shaped_lines: Rc::new(RefCell::new(EditorShapedLineCache::default())),
            number_lines: Rc::new(RefCell::new(EditorNumberShapeCache::default())),
            table_metrics: Rc::new(RefCell::new(EditorTableMetricsCache::default())),
            viewport_scene: crate::ui::editor_viewport_paint::ViewportScene::default(),
            last_projection: None,
            projection_generation: 0,
            typography_signature: None,
            typography_generation: 0,
        }
    }

    fn projection_generation(&mut self, map: &Arc<DisplayMap>) -> u64 {
        if !self
            .last_projection
            .as_ref()
            .is_some_and(|previous| Arc::ptr_eq(previous, map))
        {
            self.projection_generation = self.projection_generation.wrapping_add(1).max(1);
            self.last_projection = Some(map.clone());
        }
        self.projection_generation
    }

    fn typography_generation(
        &mut self,
        editor_font_family: &str,
        code_font_family: &str,
        font_size: f32,
        ui_zoom: f32,
        reading_mode: bool,
    ) -> u64 {
        let signature = EditorTypographySignature {
            editor_font_family: editor_font_family.to_owned(),
            code_font_family: code_font_family.to_owned(),
            font_size_bits: font_size.to_bits(),
            ui_zoom_bits: ui_zoom.to_bits(),
            reading_mode,
        };
        if self.typography_signature.as_ref() != Some(&signature) {
            self.typography_signature = Some(signature);
            self.typography_generation = self.typography_generation.wrapping_add(1).max(1);
        }
        self.typography_generation
    }

    fn editor_text_metrics(
        &mut self,
        workspace: &WorkspaceWindow,
        window: &mut Window,
        use_code_font: bool,
    ) -> (f32, f32) {
        let family = if use_code_font {
            workspace.app.settings.code_font_family.clone()
        } else {
            workspace.app.settings.editor_font_family.clone()
        };
        let pixel_size = workspace.app.settings.font_size * workspace.app.settings.ui_zoom;
        if let Some(cache) = self.font_metrics_cache.as_ref()
            && cache.family == family
            && cache.pixel_size.to_bits() == pixel_size.to_bits()
        {
            return (cache.ch_advance, cache.space_advance);
        }

        let editor_font_id = window.text_system().resolve_font(&font(family.clone()));
        let ch_advance = window
            .text_system()
            .ch_advance(editor_font_id, px(pixel_size))
            .map(f32::from)
            .unwrap_or(pixel_size * EDITOR_FALLBACK_CH_EM);
        let space_advance = window
            .text_system()
            .advance(editor_font_id, px(pixel_size), ' ')
            .map(|advance| f32::from(advance.width))
            .unwrap_or(ch_advance);
        self.font_metrics_cache = Some(EditorFontMetricsCache {
            family,
            pixel_size,
            ch_advance,
            space_advance,
        });
        (ch_advance, space_advance)
    }
}

struct TreeProjectionCache {
    tree_version: u64,
    tree_nodes: Arc<[inkvault_core::vault::VaultNode]>,
    sort_mode: TreeSortMode,
    expanded_epoch: u64,
    manual_epoch: u64,
    rows: Arc<[VisibleTreeRow]>,
}

fn tree_projection_cache_matches(
    cache: &TreeProjectionCache,
    tree: &VaultTreeSnapshot,
    sort_mode: TreeSortMode,
    expanded_epoch: u64,
    manual_epoch: u64,
) -> bool {
    cache.tree_version == tree.version
        // Reconcile producers keep independent version counters. A local rename and the watcher
        // echo can therefore publish different snapshots with the same numeric version. Snapshot
        // identity prevents row closures from retaining FileIds owned by the older snapshot.
        && Arc::ptr_eq(&cache.tree_nodes, &tree.nodes)
        && cache.sort_mode == sort_mode
        && cache.expanded_epoch == expanded_epoch
        && cache.manual_epoch == manual_epoch
}

struct TtsControlTooltip {
    text: SharedString,
}

impl Render for TtsControlTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .rounded_sm()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .shadow_sm()
            .text_size(px(11.0))
            .text_color(TEXT_CHROME)
            .child(self.text.clone())
    }
}

#[derive(Clone)]
struct PendingTtsConsent {
    backend: PluginTtsBackend,
    action: PendingTtsAction,
}

#[derive(Clone)]
enum PendingTtsAction {
    Playback(inkvault_core::speech::SpeechPlan),
    Recording(inkvault_core::speech::SpeechPlan),
}

pub struct WorkspaceWindow {
    app: AppModel,
    vault: VaultModel,
    vault_metadata: VaultMetadata,
    editor: EditorViewState,
    search: SearchState,
    find: FindState,
    find_worker: FindWorker,
    events_tx: Sender<AppEvent>,
    events_rx: Receiver<AppEvent>,
    index_writer: IndexWriter,
    search_worker: SearchWorker,
    search_highlight_worker: SearchHighlightWorker,
    save_worker: SaveWorker,
    git_worker: GitWorker,
    git: GitUiState,
    minimap_worker: MinimapWorker,
    inline_image_worker: InlineImageWorker,
    inline_image_cache: Rc<RefCell<InlineImageCache>>,
    plugin_catalog: PluginCatalog,
    plugin_worker: PluginWorker,
    read_aloud: ReadAloudState,
    read_aloud_worker: ReadAloudWorker,
    read_aloud_recorder: ReadAloudRecorder,
    read_aloud_recording: RecordingState,
    read_aloud_backend: SpeechBackend,
    read_aloud_panel_open: bool,
    pending_tts_consent: Option<PendingTtsConsent>,
    plugin_request_generation: u64,
    plugin_in_flight: Option<u64>,
    plugin_preview_build_in_flight: Option<u64>,
    plugin_fault_counts: HashMap<String, u8>,
    plugin_session_blocked: HashSet<String>,
    plugin_command_picker: Option<PluginCommandPicker>,
    pending_transform_preview: Option<PendingTransformPreview>,
    transform_diff_list: ListState,
    minimap_generation: u64,
    minimap_observed_signature: Option<(DocumentId, Revision, usize)>,
    minimap_dispatched_signature: Option<(DocumentId, Revision, usize)>,
    minimap_dispatch_due: Option<Instant>,
    minimap_snapshot: Option<Arc<MinimapSnapshot>>,
    minimap_texture_cache: Rc<RefCell<crate::ui::minimap::MinimapTextureCache>>,
    minimap_drag_active: bool,
    font_catalog: FontCatalogWorker,
    font_catalog_loading: bool,
    focus_handle: FocusHandle,
    tree_list: ListState,
    tree_list_ids: Vec<FileId>,
    tree_projection_cache: Option<TreeProjectionCache>,
    tree_expanded_epoch: u64,
    tree_manual_epoch: u64,
    tree_drag: Option<TreeDragState>,
    activity_rail_drag: Option<ActivityRailDragState>,
    editor_surface: Entity<EditorSurface>,
    editor_list: ListState,
    editor_list_document: Option<DocumentId>,
    editor_list_revision: Option<Revision>,
    editor_list_reveal_line: usize,
    editor_list_reveal_spans: Vec<Range<SourceOffset>>,
    vertical_caret_column: Option<usize>,
    vertical_caret_x: Option<f32>,
    editor_block_layouts: Rc<RefCell<Vec<EditorBlockLayout>>>,
    editor_pointer_rows: Rc<RefCell<Vec<EditorPointerRowLayout>>>,
    /// Logical list offset at the moment `editor_pointer_rows` was captured. The rows are read one
    /// render later, so a "document end is visible" observation only holds if the list has not
    /// moved since; otherwise a stale tail would snap the scrollbar thumb to the track end while
    /// the document still has scrollable distance left.
    editor_pointer_rows_offset: Rc<RefCell<Option<ListOffset>>>,
    /// Intrinsic height of the Spotlight result rows, in CSS pixels, captured from the previous
    /// prepaint. Zero until the surface has been laid out once.
    spotlight_results_content_height: Rc<Cell<f32>>,
    ime_document: Option<DocumentId>,
    ime_marked_range: Option<Range<SourceOffset>>,
    /// Geometry/drag authority for whichever one-line search field is currently active. Only one
    /// of Spotlight/global search can be visible, so they intentionally share this input surface.
    search_input_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    search_mouse_selection_anchor_utf16: Option<usize>,
    git_history_list: ListState,
    caret_visible: bool,
    next_caret_toggle: Instant,
    rename_edit: Option<RenameEdit>,
    expected_self_rename: Option<ExpectedSelfRename>,
    pending_git_rename: Option<PendingGitRenameDecision>,
    git_rename_in_flight: Option<GitRenameInFlight>,
    mouse_selection_anchor: Option<SourceOffset>,
    context_menu: Option<ContextMenuState>,
    vault_switcher_open: bool,
    settings_open: bool,
    settings_section: SettingsSection,
    font_picker: Option<FontSettingTarget>,
    available_fonts: Vec<String>,
    font_picker_list: ListState,
    sidebar_resize_active: bool,
    scrollbar_drag: Option<ScrollbarDrag>,
    scroll_to_top_generation: u64,
    pending_tab_close: HashMap<DocumentId, Vec<TabId>>,
    pending_file_operation: Option<PendingFileOperation>,
    pending_vault_switch: Option<PendingVaultSwitch>,
    external_workspace: Option<ExternalWorkspaceSession>,
    pending_external_exports: HashSet<DocumentId>,
    pending_external_save_targets: HashMap<DocumentId, std::path::PathBuf>,
    external_close_prompt: Option<ExternalClosePrompt>,
    pending_external_remove_after_save: HashMap<DocumentId, VaultRelativePath>,
    pending_external_discard_after_save: HashMap<DocumentId, VaultRelativePath>,
    pending_external_remove_after_export: Option<VaultRelativePath>,
    session_dirty_since: Option<Instant>,
    last_live_view_state_capture: Option<Instant>,
    last_persisted_session: VaultSession,
    session_write_thread: Option<thread::JoinHandle<(VaultSession, Result<(), String>)>>,
    decorations_dirty_since: Option<Instant>,
    last_persisted_decorations: VaultDecorations,
    decorations_write_thread: Option<thread::JoinHandle<(VaultDecorations, Result<(), String>)>>,
    _theme_appearance_subscription: gpui::Subscription,
}

impl WorkspaceWindow {
    pub fn new(
        init: WorkspaceInit,
        mut app: AppModel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let external_workspace = init.external_session.clone();
        let initial_relative_path = init.initial_relative_path.clone();
        let warm_tree_reconcile = init.warm_tree_reconcile;
        if external_workspace.is_none() {
            app.settings.remember_vault(init.root.native.clone());
        }
        // Bootstrap already resolved the per-vault presentation before creating this window.
        // Do not reapply a special external-vault override here or the first frame would differ
        // from the durable vault metadata.
        app.sidebar_visible = app.settings.sidebar_visible;
        let persisted_focus_path = init
            .metadata
            .presentation
            .as_ref()
            .and_then(|presentation| presentation.editor_focus_path.clone());
        if let Err(error) = save_settings(&app.settings) {
            tracing::warn!(%error, "failed to persist app settings");
        }
        let (events_tx, events_rx) = async_channel::bounded::<AppEvent>(4096);
        let external_index_names = external_workspace.as_ref().map(|session| {
            session
                .entries
                .iter()
                .map(|entry| {
                    (
                        entry.cache_relative_path.clone(),
                        entry.display_name.clone(),
                    )
                })
                .collect::<HashMap<_, _>>()
        });
        start_watcher_service(
            init.root.clone(),
            init.tree.clone(),
            warm_tree_reconcile,
            events_tx.clone(),
        );
        start_initial_index(
            init.root.clone(),
            init.tree.clone(),
            external_index_names,
            init.index_writer.commands.clone(),
            events_tx.clone(),
        );

        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);
        let workspace_entity = cx.entity();
        let editor_surface =
            cx.new(move |surface_cx| EditorSurface::new(workspace_entity.clone(), surface_cx));
        let theme_appearance_subscription = window.observe_window_appearance(|window, cx| {
            theme::on_system_appearance(window.appearance(), cx);
        });
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(EVENT_PUMP).await;
                if this
                    .update(cx, |workspace, cx| {
                        if workspace.tick(cx) {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();

        let last_persisted_session = init.session.clone();
        let last_persisted_decorations = init.decorations.clone();
        let available_fonts = with_recommended_fonts(vec![
            app.settings.ui_font_family.clone(),
            app.settings.tree_font_family.clone(),
            app.settings.editor_font_family.clone(),
            app.settings.code_font_family.clone(),
            UI_FONT_FAMILY.to_owned(),
        ]);
        let settings_section = SettingsSection::from_preference(app.settings.last_settings_section);
        let font_catalog = FontCatalogWorker::spawn(available_fonts.clone());
        let git_worker = GitWorker::spawn(init.root.native.clone(), 32);
        let minimap_worker = MinimapWorker::spawn(4);
        let inline_image_worker = InlineImageWorker::spawn(8);
        let plugin_store = PluginStore::system();
        let plugin_catalog = plugin_store.discover();
        let plugin_worker = PluginWorker::spawn(64);
        let read_aloud_worker = ReadAloudWorker::spawn();
        let read_aloud_recorder = ReadAloudRecorder::spawn();
        let read_aloud_follow = app.settings.read_aloud.follow;
        for plugin in plugin_catalog
            .plugins
            .iter()
            .filter(|plugin| plugin.enabled)
        {
            plugin_worker.warm_component(plugin.manifest.id.clone(), plugin.component_path.clone());
        }
        let mut git = GitUiState::default();
        let repo_generation = git.next_generation();
        git.repo_generation = repo_generation;
        let _ = git_worker.requests.try_send(GitRequest::ProbeRepo {
            generation: repo_generation,
        });
        let loose_search = app.settings.loose_search;
        let mut search = SearchState::default();
        search.loose_search = loose_search;
        let mut workspace = Self {
            vault: VaultModel::new(
                init.root,
                init.tree,
                init.lock,
                init.session,
                init.decorations,
            ),
            vault_metadata: init.metadata,
            app,
            editor: EditorViewState::default(),
            search,
            find: FindState::default(),
            find_worker: FindWorker::spawn(8),
            events_tx,
            events_rx,
            index_writer: init.index_writer,
            search_worker: init.search_worker,
            search_highlight_worker: SearchHighlightWorker::spawn(8),
            save_worker: SaveWorker::spawn(64),
            git_worker,
            git,
            minimap_worker,
            inline_image_worker,
            inline_image_cache: Rc::new(RefCell::new(InlineImageCache::default())),
            plugin_catalog,
            plugin_worker,
            read_aloud: ReadAloudState::with_follow(read_aloud_follow),
            read_aloud_worker,
            read_aloud_recorder,
            read_aloud_recording: RecordingState::default(),
            read_aloud_backend: SpeechBackend::System,
            read_aloud_panel_open: false,
            pending_tts_consent: None,
            plugin_request_generation: 0,
            plugin_in_flight: None,
            plugin_preview_build_in_flight: None,
            plugin_fault_counts: HashMap::new(),
            plugin_session_blocked: HashSet::new(),
            plugin_command_picker: None,
            pending_transform_preview: None,
            transform_diff_list: ListState::new(
                0,
                ListAlignment::Top,
                px(TRANSFORM_PREVIEW_OVERDRAW_PX),
            ),
            minimap_generation: 0,
            minimap_observed_signature: None,
            minimap_dispatched_signature: None,
            minimap_dispatch_due: Some(Instant::now()),
            minimap_snapshot: None,
            minimap_texture_cache: Rc::new(RefCell::new(
                crate::ui::minimap::MinimapTextureCache::default(),
            )),
            minimap_drag_active: false,
            font_catalog,
            font_catalog_loading: true,
            focus_handle,
            tree_list: ListState::new(0, ListAlignment::Top, px(240.0)),
            tree_list_ids: Vec::new(),
            tree_projection_cache: None,
            tree_expanded_epoch: 0,
            tree_manual_epoch: 0,
            tree_drag: None,
            activity_rail_drag: None,
            editor_surface,
            editor_list: ListState::new(0, ListAlignment::Top, px(EDITOR_LIST_OVERDRAW_PX)),
            editor_list_document: None,
            editor_list_revision: None,
            editor_list_reveal_line: 0,
            editor_list_reveal_spans: Vec::new(),
            vertical_caret_column: None,
            vertical_caret_x: None,
            editor_block_layouts: Rc::new(RefCell::new(Vec::new())),
            editor_pointer_rows: Rc::new(RefCell::new(Vec::new())),
            editor_pointer_rows_offset: Rc::new(RefCell::new(None)),
            spotlight_results_content_height: Rc::new(Cell::new(0.0)),
            ime_document: None,
            ime_marked_range: None,
            search_input_bounds: Rc::new(RefCell::new(None)),
            search_mouse_selection_anchor_utf16: None,
            git_history_list: ListState::new(0, ListAlignment::Top, px(190.0)),
            caret_visible: true,
            next_caret_toggle: Instant::now() + CARET_BLINK,
            rename_edit: None,
            expected_self_rename: None,
            pending_git_rename: None,
            git_rename_in_flight: None,
            mouse_selection_anchor: None,
            context_menu: None,
            vault_switcher_open: false,
            settings_open: false,
            settings_section,
            font_picker: None,
            available_fonts: available_fonts.clone(),
            font_picker_list: ListState::new(available_fonts.len(), ListAlignment::Top, px(220.0)),
            sidebar_resize_active: false,
            scrollbar_drag: None,
            scroll_to_top_generation: 0,
            pending_tab_close: HashMap::new(),
            pending_file_operation: None,
            pending_vault_switch: None,
            external_workspace,
            pending_external_exports: HashSet::new(),
            pending_external_save_targets: HashMap::new(),
            external_close_prompt: None,
            pending_external_remove_after_save: HashMap::new(),
            pending_external_discard_after_save: HashMap::new(),
            pending_external_remove_after_export: None,
            session_dirty_since: None,
            last_live_view_state_capture: None,
            last_persisted_session,
            session_write_thread: None,
            decorations_dirty_since: None,
            last_persisted_decorations,
            decorations_write_thread: None,
            _theme_appearance_subscription: theme_appearance_subscription,
        };
        if workspace.vault.tree_sort == TreeSortMode::Manual {
            workspace.ensure_manual_tree_order_seeded();
        }
        let restore_files = workspace
            .vault
            .tabs
            .iter()
            .filter_map(|tab| tab.current_file)
            .collect::<HashSet<_>>();
        for file_id in restore_files {
            workspace.ensure_note_loaded(file_id);
        }

        let requested_path = initial_relative_path
            .clone()
            .or_else(|| persisted_focus_path.clone());
        let mut requested_path_opened = false;
        if let Some(relative_path) = requested_path
            && let Some(file_id) = workspace
                .vault
                .tree
                .by_path(&relative_path)
                .map(|node| node.id)
        {
            workspace.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
            requested_path_opened = true;
        }
        if persisted_focus_path.is_some() && requested_path_opened {
            workspace
                .app
                .workspace_block_focus
                .toggle(WorkspaceBlockTarget::Editor);
            // An explicit launch path wins over the previously focused document, but the mode is
            // still restored and its durable path is updated to the newly opened file below.
            workspace.persist_vault_presentation();
        } else if persisted_focus_path.is_some() {
            // Do not silently move a persisted focused-editor state to an unrelated session tab
            // when its recorded file disappeared. A missing durable path invalidates the focus
            // restore and is repaired in metadata immediately.
            if let Some(presentation) = workspace.vault_metadata.presentation.as_mut() {
                presentation.editor_focus_path = None;
            }
            workspace.persist_vault_metadata();
        }
        workspace.refresh_external_quick_open_items();
        workspace.read_aloud_backend = workspace
            .read_aloud_backend_from_settings()
            .unwrap_or(SpeechBackend::System);
        // Legacy session tabs are migrated to flow tabs on the first coalesced session flush.
        workspace.mark_session_dirty();
        workspace
    }

    fn tick(&mut self, cx: &mut Context<Self>) -> bool {
        let focus_cleared = if self.vault.active_file().is_none() {
            self.app
                .workspace_block_focus
                .clear_if_active(WorkspaceBlockTarget::Editor)
        } else {
            false
        };
        if focus_cleared {
            self.persist_vault_presentation();
        }
        let mut changed = focus_cleared;
        while let Ok(event) = self.events_rx.try_recv() {
            self.apply_event(event);
            changed = true;
        }
        while let Ok(result) = self.save_worker.results.try_recv() {
            self.apply_save_result(result, cx);
            changed = true;
        }
        while let Ok(result) = self.search_worker.results.try_recv() {
            self.apply_search_result(result);
            changed = true;
        }
        while let Ok(result) = self.search_highlight_worker.results.try_recv() {
            changed |= self.apply_search_highlight_result(result);
        }
        while let Ok(result) = self.find_worker.results.try_recv() {
            changed |= self.apply_find_result(result);
        }
        while let Ok(result) = self.git_worker.results.try_recv() {
            self.apply_git_result(result, cx);
            changed = true;
        }
        while let Ok(result) = self.plugin_worker.results.try_recv() {
            self.apply_plugin_result(result, cx);
            changed = true;
        }
        while let Ok(event) = self.read_aloud_worker.results.try_recv() {
            let observed = self.read_aloud.observe_worker_event(&event);
            match &event.kind {
                SpeakEventKind::Started if self.read_aloud.started(&event) => {
                    if self.read_aloud.follow {
                        self.ensure_current_read_aloud_visible();
                    }
                    self.prefetch_read_aloud_following(self.read_aloud.generation);
                }
                SpeakEventKind::Prepared(_) if observed => {
                    // A measured slow provider unlocks the third lookahead slot as soon as the
                    // first usable throughput sample arrives.
                    self.prefetch_read_aloud_following(self.read_aloud.generation);
                }
                SpeakEventKind::Finished(_) => {
                    let _ = self.read_aloud.completed(&event);
                }
                SpeakEventKind::Queued
                | SpeakEventKind::Synthesizing
                | SpeakEventKind::Prepared(_) => {}
                SpeakEventKind::Started => {}
            }
            changed = true;
        }
        while let Ok(event) = self.read_aloud_recorder.results.try_recv() {
            let terminal_notice = match &event.kind {
                crate::plugins::read_aloud::RecordingEventKind::Finished { path, .. } => {
                    Some(format!("TTS recording saved to {}", path.display()))
                }
                crate::plugins::read_aloud::RecordingEventKind::Failed { error, .. } => {
                    Some(format!("TTS recording failed: {error}"))
                }
                _ => None,
            };
            if self.read_aloud_recording.apply(&event) {
                if let Some(message) = terminal_notice {
                    self.show_notice(message);
                }
                changed = true;
            }
        }
        if let Some(document_id) = self.vault.active_document
            && let Some(document) = self.vault.documents.get(&document_id)
            && self
                .read_aloud
                .invalidate_if_stale(document_id, document.editor.revision())
        {
            self.read_aloud_worker.stop();
            self.show_notice("Read Aloud stopped because the document changed");
            changed = true;
        }
        while let Ok(result) = self.minimap_worker.results.try_recv() {
            changed |= self.apply_minimap_result(result);
        }
        while let Ok(result) = self.inline_image_worker.results.try_recv() {
            let waiters = self.inline_image_cache.borrow_mut().apply_result(result);
            for owner in waiters {
                if self.vault.active_document == Some(owner.document_id)
                    && self
                        .vault
                        .documents
                        .get(&owner.document_id)
                        .is_some_and(|document| document.editor.revision() == owner.revision)
                    && owner.line_index < self.editor_list.item_count()
                {
                    // Image readiness changes row height, so invalidate only waiting current rows.
                    self.editor_list
                        .splice(owner.line_index..owner.line_index + 1, 1);
                }
            }
            changed = true;
        }
        if self.font_catalog_loading
            && let Ok(result) = self.font_catalog.results.try_recv()
        {
            self.font_catalog_loading = false;
            match result {
                Ok(fonts) => {
                    self.available_fonts = fonts;
                    self.font_picker_list.reset(self.available_fonts.len());
                }
                Err(message) => {
                    tracing::warn!(%message, "installed font catalog failed");
                }
            }
            changed = true;
        }
        changed |= self.maybe_autosave();
        changed |= self.maybe_dispatch_search();
        changed |= self.maybe_dispatch_search_highlights();
        changed |= self.maybe_dispatch_find();
        changed |= self.maybe_dispatch_git_status();
        changed |= self.maybe_dispatch_minimap();
        changed |= self.capture_live_view_state_if_changed();
        changed |= self.maybe_persist_session();
        changed |= self.maybe_persist_decorations();
        if (self.vault.active_document.is_some()
            || self.search.mode != SearchMode::None
            || self.rename_edit.is_some())
            && Instant::now() >= self.next_caret_toggle
        {
            self.caret_visible = !self.caret_visible;
            self.next_caret_toggle = Instant::now() + CARET_BLINK;
            changed = true;
        }
        if self
            .app
            .notice
            .as_ref()
            .is_some_and(|notice| notice.expires_at <= Instant::now())
        {
            self.app.notice = None;
            changed = true;
        }
        changed
    }

    fn reset_caret_blink(&mut self) {
        self.caret_visible = true;
        self.next_caret_toggle = Instant::now() + CARET_BLINK;
    }

    fn show_notice(&mut self, message: impl Into<String>) {
        self.app.notice = Some(crate::models::app_model::TransientNotice {
            message: message.into(),
            expires_at: Instant::now() + Duration::from_millis(2200),
        });
    }

    fn plugin_tts_backend(&self, plugin_id: &str, provider_id: &str) -> Option<PluginTtsBackend> {
        let (plugin, provider) = self
            .plugin_catalog
            .enabled_tts_provider(plugin_id, provider_id)?;
        let origin = provider
            .origin_id
            .as_deref()
            .and_then(|id| plugin.manifest.origin(id))
            .cloned();
        let secret = provider
            .secret_slot
            .as_deref()
            .and_then(|id| plugin.manifest.secret(id))
            .cloned();
        Some(PluginTtsBackend {
            plugin_id: plugin.manifest.id.clone(),
            component_path: plugin.component_path.clone(),
            provider: provider.clone(),
            origin,
            secret,
        })
    }

    fn read_aloud_backend_from_settings(&self) -> Result<SpeechBackend, String> {
        let settings = &self.app.settings.read_aloud;
        if settings.provider == "system" || settings.plugin_id.is_empty() {
            return Ok(SpeechBackend::System);
        }
        self.plugin_tts_backend(&settings.plugin_id, &settings.provider)
            .map(|backend| SpeechBackend::Plugin(Box::new(backend)))
            .ok_or_else(|| {
                format!(
                    "TTS provider `{}:{}` is not enabled or installed",
                    settings.plugin_id, settings.provider
                )
            })
    }

    fn select_read_aloud_provider(&mut self, plugin_id: &str, provider_id: &str) -> bool {
        if plugin_id.is_empty() || provider_id == "system" {
            self.read_aloud_backend = SpeechBackend::System;
            self.app.settings.read_aloud.plugin_id.clear();
            self.app.settings.read_aloud.provider = "system".into();
            self.app.settings.read_aloud.voice.clear();
            self.app.settings.read_aloud.model.clear();
            self.persist_app_settings();
            return true;
        }
        let Some(backend) = self.plugin_tts_backend(plugin_id, provider_id) else {
            return false;
        };
        self.app.settings.read_aloud.plugin_id = plugin_id.to_owned();
        self.app.settings.read_aloud.provider = provider_id.to_owned();
        self.app.settings.read_aloud.voice = backend.provider.default_voice.clone();
        self.app.settings.read_aloud.model = backend.provider.default_model.clone();
        self.read_aloud_backend = SpeechBackend::Plugin(Box::new(backend));
        self.persist_app_settings();
        true
    }

    fn cycle_read_aloud_provider(&mut self, cx: &mut Context<Self>) {
        let mut choices = vec![(String::new(), "system".to_owned())];
        choices.extend(
            self.plugin_catalog
                .enabled_tts_providers()
                .map(|(plugin, provider)| (plugin.manifest.id.clone(), provider.id.clone())),
        );
        let current = choices
            .iter()
            .position(|(plugin_id, provider_id)| {
                plugin_id == &self.app.settings.read_aloud.plugin_id
                    && provider_id == &self.app.settings.read_aloud.provider
            })
            .unwrap_or(0);
        let (plugin_id, provider_id) = choices[(current + 1) % choices.len()].clone();
        if !matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished
        ) {
            self.stop_read_aloud(cx);
        }
        if self.select_read_aloud_provider(&plugin_id, &provider_id) {
            self.pending_tts_consent = None;
        }
        cx.notify();
    }

    fn cycle_read_aloud_voice(&mut self, cx: &mut Context<Self>) {
        let Ok(SpeechBackend::Plugin(backend)) = self.read_aloud_backend_from_settings() else {
            return;
        };
        let voices = backend.provider.voices;
        if voices.is_empty() {
            return;
        }
        let current = voices
            .iter()
            .position(|voice| voice == &self.app.settings.read_aloud.voice)
            .unwrap_or(0);
        self.app.settings.read_aloud.voice = voices[(current + 1) % voices.len()].clone();
        self.persist_app_settings();
        cx.notify();
    }

    fn cycle_read_aloud_model(&mut self, cx: &mut Context<Self>) {
        let Ok(SpeechBackend::Plugin(backend)) = self.read_aloud_backend_from_settings() else {
            return;
        };
        let models = backend.provider.models;
        if models.is_empty() {
            return;
        }
        let current = models
            .iter()
            .position(|model| model == &self.app.settings.read_aloud.model)
            .unwrap_or(0);
        self.app.settings.read_aloud.model = models[(current + 1) % models.len()].clone();
        self.persist_app_settings();
        cx.notify();
    }

    fn adjust_read_aloud_speed(&mut self, delta: f32, cx: &mut Context<Self>) {
        self.app.settings.read_aloud.speed =
            (self.app.settings.read_aloud.speed + delta).clamp(0.5, 2.0);
        self.persist_app_settings();
        cx.notify();
    }

    fn set_read_aloud_follow(&mut self, follow: bool, cx: &mut Context<Self>) {
        let reveal_current = follow
            && !self.read_aloud.follow
            && !matches!(
                self.read_aloud.status,
                PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error
            );
        self.read_aloud.follow = follow;
        self.app.settings.read_aloud.follow = follow;
        if reveal_current {
            self.ensure_current_read_aloud_visible();
        }
        self.persist_app_settings();
        cx.notify();
    }

    fn disable_read_aloud_follow_for_manual_scroll(&mut self) {
        let active = !matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error
        );
        if active && self.read_aloud.follow {
            self.read_aloud.follow = false;
            self.app.settings.read_aloud.follow = false;
            self.persist_app_settings();
        }
    }

    fn open_read_aloud_panel(&mut self, cx: &mut Context<Self>) {
        self.search.mode = SearchMode::None;
        self.read_aloud_panel_open = true;
        self.set_sidebar_visible(true, cx);
    }

    fn configure_read_aloud_plugin(&mut self, plugin_id: &str, cx: &mut Context<Self>) -> bool {
        let Some((provider_id, _)) = self
            .plugin_catalog
            .enabled_tts_providers()
            .find(|(plugin, _)| plugin.manifest.id == plugin_id)
            .map(|(_, provider)| (provider.id.clone(), provider.name.clone()))
        else {
            self.show_notice("Enable the TTS plugin before configuring it");
            return false;
        };
        if !matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished
        ) {
            self.stop_read_aloud(cx);
        }
        if !self.select_read_aloud_provider(plugin_id, &provider_id) {
            return false;
        }
        self.open_read_aloud_panel(cx);
        true
    }

    fn read_aloud_status_label(&self) -> String {
        match self.read_aloud.status {
            PlaybackStatus::Idle => "Ready".into(),
            PlaybackStatus::Preparing => match &self.read_aloud_backend {
                SpeechBackend::Plugin(backend) => {
                    format!(
                        "TTS request in progress · waiting for {} synthesis…",
                        backend.display_name()
                    )
                }
                SpeechBackend::System => "Starting system voice…".into(),
            },
            PlaybackStatus::Playing => "Playing".into(),
            PlaybackStatus::Paused => "Paused".into(),
            PlaybackStatus::Error => "Error".into(),
            PlaybackStatus::Finished => "Finished".into(),
        }
    }

    fn read_aloud_buffer_debug_line(&self, offset: usize) -> String {
        let slot = match offset {
            0 => "NOW",
            1 => "NEXT",
            _ => "+2",
        };
        let Some(plan) = self.read_aloud.plan.as_ref() else {
            return format!("{slot} · empty");
        };
        let segment_index = self.read_aloud.index.saturating_add(offset);
        let Some(segment) = plan.segments.get(segment_index) else {
            return format!("{slot} · end");
        };
        let debug = self.read_aloud.buffer_item(segment_index);
        let state = match debug.state {
            BufferItemState::Waiting => "waiting",
            BufferItemState::Rendering => "rendering",
            BufferItemState::Ready => "ready",
            BufferItemState::Playing => "playing",
            BufferItemState::Failed => "failed",
        };
        let characters = debug.metrics.map_or_else(
            || segment.text.chars().count(),
            |metrics| metrics.characters,
        );
        let Some(metrics) = debug.metrics else {
            return format!("{slot} · {state} · {characters} chars");
        };
        if metrics.render_seconds <= f64::EPSILON {
            return format!("{slot} · {state} · {characters} chars · system voice");
        }
        let mut line = format!(
            "{slot} · {state} · {characters} chars · {:.2}s render",
            metrics.render_seconds
        );
        if let Some(chars_per_second) = metrics.chars_per_second() {
            line.push_str(&format!(" · {chars_per_second:.0} char/s"));
        }
        if let Some(audio_seconds) = metrics.audio_seconds {
            line.push_str(&format!(" · {audio_seconds:.2}s audio"));
        }
        if let Some(factor) = metrics.audio_realtime_factor() {
            line.push_str(&format!(" · {factor:.2}× audio/render"));
        }
        if metrics.attempts > 1 {
            line.push_str(&format!(" · {} attempts", metrics.attempts));
        }
        line
    }

    fn read_aloud_buffer_state_color(&self, offset: usize) -> Hsla {
        let Some(plan) = self.read_aloud.plan.as_ref() else {
            return TEXT_MUTED.into();
        };
        let segment_index = self.read_aloud.index.saturating_add(offset);
        if segment_index >= plan.segments.len() {
            return BORDER.into();
        }
        match self.read_aloud.buffer_item(segment_index).state {
            // Floating buffer health uses traffic-light semantics: green is consumable/current,
            // yellow is actively being synthesized, red is known/queued but not ready yet.
            BufferItemState::Waiting | BufferItemState::Failed => ERROR.into(),
            BufferItemState::Rendering => WARNING.into(),
            BufferItemState::Ready | BufferItemState::Playing => SUCCESS.into(),
        }
    }

    fn read_aloud_recording_debug_line(&self) -> String {
        match self.read_aloud_recording.status {
            RecordingStatus::Idle => {
                "Idle · provider output is rendered independently from playback".into()
            }
            RecordingStatus::Rendering => {
                let mut line = format!(
                    "Rendering {} / {} chunks",
                    self.read_aloud_recording.rendered, self.read_aloud_recording.total
                );
                if let Some(metrics) = self.read_aloud_recording.last_metrics {
                    line.push_str(&format!(
                        " · {} chars in {:.2}s",
                        metrics.characters, metrics.render_seconds
                    ));
                    if let Some(factor) = metrics.audio_realtime_factor() {
                        line.push_str(&format!(" · {factor:.2}× audio/render"));
                    }
                    if metrics.attempts > 1 {
                        line.push_str(&format!(" · {} attempts", metrics.attempts));
                    }
                }
                line
            }
            RecordingStatus::Finished => self
                .read_aloud_recording
                .output_path
                .as_ref()
                .map(|path| {
                    format!(
                        "Finished · {} / {} chunks · {}",
                        self.read_aloud_recording.rendered,
                        self.read_aloud_recording.total,
                        path.display()
                    )
                })
                .unwrap_or_else(|| "Finished".into()),
            RecordingStatus::Error => format!(
                "Failed after {} / {} chunks · {}",
                self.read_aloud_recording.rendered,
                self.read_aloud_recording.total,
                self.read_aloud_recording
                    .error
                    .as_deref()
                    .unwrap_or("unknown recording error")
            ),
        }
    }

    fn start_read_aloud_plan(
        &mut self,
        plan: inkvault_core::speech::SpeechPlan,
        backend: SpeechBackend,
    ) -> bool {
        self.read_aloud_backend = backend;
        if let Some((generation, _)) = self.read_aloud.start(plan) {
            self.queue_read_aloud_window(generation);
            true
        } else {
            false
        }
    }

    fn approve_pending_tts_consent(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_tts_consent.take() else {
            return;
        };
        if let Some(key) = pending.backend.approval_key()
            && !self.app.settings.read_aloud.approved_origins.contains(&key)
        {
            self.app.settings.read_aloud.approved_origins.push(key);
            self.persist_app_settings();
        }
        match pending.action {
            PendingTtsAction::Playback(plan) => {
                let backend = SpeechBackend::Plugin(Box::new(pending.backend));
                if !self.start_read_aloud_plan(plan, backend) {
                    self.show_notice("No readable text at the caret");
                }
            }
            PendingTtsAction::Recording(plan) => {
                if let Err(error) = self.start_read_aloud_recording(plan, pending.backend) {
                    self.show_notice(error);
                }
            }
        }
        cx.notify();
    }

    fn cancel_pending_tts_consent(&mut self, cx: &mut Context<Self>) {
        self.pending_tts_consent = None;
        cx.notify();
    }

    fn ensure_current_read_aloud_visible(&mut self) {
        let Some(plan) = self.read_aloud.plan.as_ref() else {
            return;
        };
        let Some(segment) = self.read_aloud.current() else {
            return;
        };
        let Some(document) = self.vault.documents.get(&plan.document_id) else {
            return;
        };
        let source = document.editor.source();
        let byte = segment.source.start.0.min(source.len());
        let line = source[..byte]
            .bytes()
            .filter(|value| *value == b'\n')
            .count();
        self.editor.pending_scroll_source_line = Some(line);
    }

    fn queue_read_aloud_window(&mut self, generation: u64) {
        let current = self.read_aloud.index;
        let Some(segment) = self
            .read_aloud
            .plan
            .as_ref()
            .and_then(|plan| plan.segments.get(current))
            .cloned()
        else {
            return;
        };
        self.dispatch_read_aloud_segment(generation, current, segment);
    }

    fn prefetch_read_aloud_following(&mut self, generation: u64) {
        let Some(plan) = self.read_aloud.plan.as_ref() else {
            return;
        };
        let start = self.read_aloud.index.saturating_add(1);
        let prefetch_ahead = if self.read_aloud.should_prefetch_third() {
            READ_ALOUD_SLOW_PREFETCH_AHEAD
        } else {
            READ_ALOUD_BASE_PREFETCH_AHEAD
        };
        let end = start
            .saturating_add(prefetch_ahead)
            .min(plan.segments.len());
        let segments = (start..end)
            .filter_map(|index| {
                plan.segments
                    .get(index)
                    .cloned()
                    .map(|segment| (index, segment))
            })
            .collect::<Vec<_>>();
        for (index, segment) in segments {
            self.dispatch_read_aloud_segment(generation, index, segment);
        }
    }

    fn dispatch_read_aloud_segment(
        &mut self,
        generation: u64,
        segment_index: usize,
        segment: inkvault_core::speech::SpeechSegment,
    ) {
        let Some((plan_document_id, plan_revision)) = self
            .read_aloud
            .plan
            .as_ref()
            .map(|plan| (plan.document_id, plan.revision))
        else {
            return;
        };
        let (voice, model) = match &self.read_aloud_backend {
            SpeechBackend::System => (String::new(), String::new()),
            SpeechBackend::Plugin(backend) => (
                if self.app.settings.read_aloud.voice.is_empty() {
                    backend.provider.default_voice.clone()
                } else {
                    self.app.settings.read_aloud.voice.clone()
                },
                if self.app.settings.read_aloud.model.is_empty() {
                    backend.provider.default_model.clone()
                } else {
                    self.app.settings.read_aloud.model.clone()
                },
            ),
        };
        let request = SpeakRequest {
            generation,
            document_id: plan_document_id,
            revision: plan_revision,
            segment_index,
            text: segment.text,
            backend: self.read_aloud_backend.clone(),
            voice,
            model,
            speed: self.app.settings.read_aloud.speed,
            style: self.app.settings.read_aloud.style.clone(),
        };
        if self.read_aloud_worker.speak(request) {
            if segment_index == self.read_aloud.index
                && !self.read_aloud.is_audible()
                && self.read_aloud.status != PlaybackStatus::Paused
            {
                // Stay Preparing until the worker reports that audio actually started. Future
                // segments are queued for bounded synthesis without changing current playback UI.
                self.read_aloud.status = PlaybackStatus::Preparing;
            }
        } else if segment_index == self.read_aloud.index {
            self.read_aloud.status = PlaybackStatus::Error;
            self.read_aloud.error = Some("speech worker queue is busy".into());
        }
    }

    fn toggle_read_aloud(&mut self, cx: &mut Context<Self>) {
        match self.read_aloud.status {
            PlaybackStatus::Preparing | PlaybackStatus::Playing => {
                if self.read_aloud.pause() {
                    self.read_aloud_worker.pause();
                }
            }
            PlaybackStatus::Paused => {
                if self.read_aloud.resume() {
                    self.read_aloud_worker.resume();
                }
            }
            _ => {
                let Some(document_id) = self.vault.active_document else {
                    self.show_notice("Open a note before Read Aloud");
                    return;
                };
                let Some(document) = self.vault.documents.get(&document_id) else {
                    return;
                };
                let snapshot = document.snapshot();
                let plan = build_speech_plan(
                    &snapshot,
                    document.editor.cursor_offset(),
                    document.editor.selection(),
                );
                if plan.segments.is_empty() {
                    self.show_notice("No readable text at the caret");
                    return;
                }
                let backend = match self.read_aloud_backend_from_settings() {
                    Ok(backend) => backend,
                    Err(error) => {
                        self.show_notice(error);
                        return;
                    }
                };
                if let SpeechBackend::Plugin(plugin_backend) = &backend
                    && let Some(key) = plugin_backend.approval_key()
                    && !self.app.settings.read_aloud.approved_origins.contains(&key)
                {
                    self.pending_tts_consent = Some(PendingTtsConsent {
                        backend: (**plugin_backend).clone(),
                        action: PendingTtsAction::Playback(plan),
                    });
                    self.open_read_aloud_panel(cx);
                    self.show_notice(
                        "Read Aloud needs permission to send the current speech segments to the selected provider",
                    );
                    return;
                }
                if !self.start_read_aloud_plan(plan, backend) {
                    self.show_notice("No readable text at the caret");
                }
            }
        }
        cx.notify();
    }

    fn start_read_aloud_recording(
        &mut self,
        plan: inkvault_core::speech::SpeechPlan,
        backend: PluginTtsBackend,
    ) -> Result<(), String> {
        let total = plan.segments.len();
        if total == 0 {
            return Err("No readable text to record".into());
        }
        let voice = if self.app.settings.read_aloud.voice.is_empty() {
            backend.provider.default_voice.clone()
        } else {
            self.app.settings.read_aloud.voice.clone()
        };
        let model = if self.app.settings.read_aloud.model.is_empty() {
            backend.provider.default_model.clone()
        } else {
            self.app.settings.read_aloud.model.clone()
        };
        let request = RecordingRequest {
            segments: plan
                .segments
                .into_iter()
                .map(|segment| segment.text)
                .collect(),
            backend,
            voice,
            model,
            speed: self.app.settings.read_aloud.speed,
            style: self.app.settings.read_aloud.style.clone(),
        };
        let generation = self.read_aloud_recorder.start(request)?;
        self.read_aloud_recording.begin(generation, total);
        Ok(())
    }

    fn toggle_read_aloud_recording(&mut self, cx: &mut Context<Self>) {
        if self.read_aloud_recording.status == RecordingStatus::Rendering {
            self.read_aloud_recorder.cancel();
            self.read_aloud_recording.cancel();
            self.show_notice("TTS recording canceled");
            cx.notify();
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            self.show_notice("Open a note before recording TTS");
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let snapshot = document.snapshot();
        let plan = build_speech_plan(&snapshot, SourceOffset(0), None);
        if plan.segments.is_empty() {
            self.show_notice("No readable text to record");
            return;
        }
        let backend = match self.read_aloud_backend_from_settings() {
            Ok(SpeechBackend::Plugin(backend)) => *backend,
            Ok(SpeechBackend::System) => {
                self.show_notice("Recording requires an enabled TTS provider (MP3/WAV output)");
                return;
            }
            Err(error) => {
                self.show_notice(error);
                return;
            }
        };
        if let Some(key) = backend.approval_key()
            && !self.app.settings.read_aloud.approved_origins.contains(&key)
        {
            self.pending_tts_consent = Some(PendingTtsConsent {
                backend,
                action: PendingTtsAction::Recording(plan),
            });
            self.open_read_aloud_panel(cx);
            self.show_notice(
                "TTS recording needs permission to send the note to the selected provider",
            );
            return;
        }
        if let Err(error) = self.start_read_aloud_recording(plan, backend) {
            self.show_notice(error);
        }
        cx.notify();
    }

    fn move_read_aloud(&mut self, delta: isize, paragraph: bool, cx: &mut Context<Self>) {
        self.read_aloud_worker.stop();
        let next = if paragraph {
            self.read_aloud.move_paragraph(delta)
        } else {
            self.read_aloud.move_sentence(delta)
        };
        if let Some((generation, _)) = next {
            self.queue_read_aloud_window(generation);
        }
        cx.notify();
    }

    fn stop_read_aloud(&mut self, cx: &mut Context<Self>) {
        self.read_aloud.stop();
        self.read_aloud_worker.stop();
        cx.notify();
    }
    fn on_toggle_read_aloud(
        &mut self,
        _: &ToggleReadAloud,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toggle_read_aloud(cx);
    }
    fn on_read_aloud_previous(
        &mut self,
        _: &ReadAloudPrevious,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_read_aloud(-1, false, cx);
    }
    fn on_read_aloud_next(&mut self, _: &ReadAloudNext, _: &mut Window, cx: &mut Context<Self>) {
        self.move_read_aloud(1, false, cx);
    }
    fn on_read_aloud_previous_paragraph(
        &mut self,
        _: &ReadAloudPreviousParagraph,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_read_aloud(-1, true, cx);
    }
    fn on_read_aloud_next_paragraph(
        &mut self,
        _: &ReadAloudNextParagraph,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_read_aloud(1, true, cx);
    }
    fn on_stop_read_aloud(&mut self, _: &StopReadAloud, _: &mut Window, cx: &mut Context<Self>) {
        self.stop_read_aloud(cx);
    }
    fn on_toggle_read_aloud_follow(
        &mut self,
        _: &ToggleReadAloudFollow,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_read_aloud_follow(!self.read_aloud.follow, cx);
    }

    fn plugin_transform_preflight(&mut self, plugin_id: &str) -> bool {
        if self.plugin_in_flight.is_some() || self.plugin_preview_build_in_flight.is_some() {
            self.show_notice("A plugin transform or preview build is already running");
            return false;
        }
        if self.pending_transform_preview.is_some() {
            self.show_notice("Apply or cancel the pending plugin preview first");
            return false;
        }
        if self.plugin_session_blocked.contains(plugin_id) {
            self.show_notice(
                "Plugin is blocked for this session after repeated failures; disable and enable it to retry",
            );
            return false;
        }
        if self.editor_is_read_only() {
            self.show_notice("Plugin transforms are unavailable in read-only mode");
            return false;
        }
        if self.vault.active_document.is_none() {
            self.show_notice("Open a note before running a document transform");
            return false;
        }
        true
    }

    fn open_plugin_command_picker_or_run(
        &mut self,
        plugin_id: String,
        command_id: String,
        cx: &mut Context<Self>,
    ) {
        if !self.plugin_transform_preflight(&plugin_id) {
            cx.notify();
            return;
        }
        let Some((plugin, _)) = self.plugin_catalog.enabled_command(&plugin_id, &command_id) else {
            self.show_notice("Plugin command is disabled or unavailable");
            cx.notify();
            return;
        };
        if plugin.manifest.commands.len() <= 1 {
            self.run_plugin_command(plugin_id, command_id, cx);
            return;
        }
        let plugin_name = plugin.manifest.name.clone();
        let commands = plugin
            .manifest
            .commands
            .iter()
            .map(|command| PluginCommandChoice {
                id: command.id.clone(),
                title: command.title.clone(),
            })
            .collect();
        self.plugin_command_picker = Some(PluginCommandPicker {
            plugin_id,
            plugin_name,
            commands,
        });
        cx.notify();
    }

    fn reload_plugin_catalog(&mut self, catalog: PluginCatalog, cx: &mut Context<Self>) {
        let installed_ids = catalog
            .plugins
            .iter()
            .map(|plugin| plugin.manifest.id.clone())
            .collect::<HashSet<_>>();
        self.plugin_fault_counts
            .retain(|plugin_id, _| installed_ids.contains(plugin_id));
        self.plugin_session_blocked
            .retain(|plugin_id| installed_ids.contains(plugin_id));

        // Explicitly disabling then enabling a plugin is the recovery gesture for a
        // session circuit breaker. Only that user action clears repeated-fault state.
        for plugin in &catalog.plugins {
            let was_enabled = self
                .plugin_catalog
                .plugins
                .iter()
                .find(|old| old.manifest.id == plugin.manifest.id)
                .is_some_and(|old| old.enabled);
            if plugin.enabled && !was_enabled {
                self.plugin_fault_counts.remove(&plugin.manifest.id);
                self.plugin_session_blocked.remove(&plugin.manifest.id);
                self.plugin_worker
                    .warm_component(plugin.manifest.id.clone(), plugin.component_path.clone());
            }
        }
        if self.plugin_command_picker.as_ref().is_some_and(|picker| {
            !catalog
                .plugins
                .iter()
                .any(|plugin| plugin.enabled && plugin.manifest.id == picker.plugin_id)
        }) {
            self.plugin_command_picker = None;
        }
        if self
            .pending_transform_preview
            .as_ref()
            .is_some_and(|preview| {
                catalog
                    .enabled_command(
                        &preview.plan.source.plugin_id,
                        &preview.plan.source.command_id,
                    )
                    .is_none()
            })
        {
            self.pending_transform_preview = None;
            self.transform_diff_list.reset(0);
            self.show_notice("Plugin changed while a transform was pending; preview discarded");
        }
        self.plugin_catalog = catalog;
        if self.read_aloud_backend_from_settings().is_err()
            && self.app.settings.read_aloud.provider != "system"
        {
            if !matches!(
                self.read_aloud.status,
                PlaybackStatus::Idle | PlaybackStatus::Finished
            ) {
                self.stop_read_aloud(cx);
            }
            self.pending_tts_consent = None;
            self.select_read_aloud_provider("", "system");
            self.show_notice(
                "Selected TTS provider is unavailable; Read Aloud returned to System voice",
            );
        }
        cx.notify();
    }

    fn run_plugin_command(
        &mut self,
        plugin_id: String,
        command_id: String,
        cx: &mut Context<Self>,
    ) {
        if !self.plugin_transform_preflight(&plugin_id) {
            return;
        }
        let Some((plugin, command)) = self.plugin_catalog.enabled_command(&plugin_id, &command_id)
        else {
            self.show_notice("Plugin command is disabled or unavailable");
            return;
        };
        let component_path = plugin.component_path.clone();
        let command_title = command.title.clone();
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            self.show_notice("The active document is not loaded yet");
            return;
        };
        let snapshot = document.snapshot();
        let preferred_line_ending = document.disk.line_ending;
        if snapshot.source.len() > inkvault_plugin_runtime::MAX_INPUT_BYTES {
            self.show_notice("This note is larger than the 8 MiB plugin transform limit");
            return;
        }
        self.plugin_request_generation = self.plugin_request_generation.wrapping_add(1).max(1);
        let request_id = self.plugin_request_generation;
        let invocation = TransformInvocation {
            request_id,
            plugin_id,
            command_id,
            component_path,
            document_id: snapshot.document_id,
            expected_revision: snapshot.revision,
            source: Arc::<str>::from(snapshot.source),
            preferred_line_ending,
        };
        if self.plugin_worker.try_run(PluginRunRequest { invocation }) {
            self.plugin_in_flight = Some(request_id);
            self.show_notice(format!("Running {command_title}…"));
        } else {
            self.show_notice("Plugin worker queue is busy; try again");
        }
        cx.notify();
    }

    fn apply_plugin_result(&mut self, result: PluginRunResult, cx: &mut Context<Self>) {
        let PluginRunResult { invocation, result } = result;
        if self.plugin_in_flight != Some(invocation.request_id) {
            return;
        }
        self.plugin_in_flight = None;
        if self
            .plugin_catalog
            .enabled_command(&invocation.plugin_id, &invocation.command_id)
            .is_none()
        {
            self.show_notice("Plugin was disabled or removed before it finished; result discarded");
            cx.notify();
            return;
        }
        let output = match result {
            Ok(output) => output,
            Err(error) => {
                self.record_plugin_fault(&invocation.plugin_id);
                self.show_notice(format!("Plugin transform failed: {error}"));
                cx.notify();
                return;
            }
        };
        let plan = match crate::plugins::transform::validate_output(&invocation, output) {
            Ok(plan) => plan,
            Err(error) => {
                self.record_plugin_fault(&invocation.plugin_id);
                self.show_notice(format!("Plugin output rejected: {error}"));
                cx.notify();
                return;
            }
        };
        self.plugin_fault_counts.remove(&invocation.plugin_id);
        let is_current = self.vault.active_document == Some(plan.document_id)
            && self
                .vault
                .documents
                .get(&plan.document_id)
                .is_some_and(|document| document.editor.revision() == plan.expected_revision);
        if !is_current {
            self.show_notice("Document changed while plugin was running; result is stale");
            cx.notify();
            return;
        }
        if plan.edits.is_empty() {
            let message = if plan.summary.is_empty() {
                "Plugin transform found no changes".to_owned()
            } else {
                plan.summary.clone()
            };
            self.show_notice(message);
            cx.notify();
            return;
        }
        let request_id = invocation.request_id;
        let source = invocation.source.clone();
        let edits = plan.edits.clone();
        self.plugin_preview_build_in_flight = Some(request_id);
        self.show_notice("Preparing complete transform preview…");
        cx.notify();
        cx.spawn(async move |this, cx| {
            let task = gpui::background_executor().spawn(async move {
                let started = Instant::now();
                let diff = crate::plugins::transform::build_preview_diff(source.as_ref(), &edits);
                (diff, started.elapsed())
            });
            let (diff, elapsed) = task.await;
            let _ = this.update(cx, move |workspace, cx| {
                if workspace.plugin_preview_build_in_flight != Some(request_id) {
                    return;
                }
                workspace.plugin_preview_build_in_flight = None;
                let still_enabled = workspace
                    .plugin_catalog
                    .enabled_command(&plan.source.plugin_id, &plan.source.command_id)
                    .is_some();
                let is_current = workspace.vault.active_document == Some(plan.document_id)
                    && workspace
                        .vault
                        .documents
                        .get(&plan.document_id)
                        .is_some_and(|document| document.editor.revision() == plan.expected_revision);
                if !still_enabled || !is_current {
                    workspace.show_notice(
                        "Document or plugin changed while the preview was being prepared; result discarded",
                    );
                    cx.notify();
                    return;
                }
                tracing::debug!(
                    target: "inkvault::plugins",
                    request_id,
                    before_rows = diff.before.len(),
                    after_rows = diff.after.len(),
                    elapsed_ms = elapsed.as_millis() as u64,
                    "complete transform preview prepared"
                );
                workspace
                    .transform_diff_list
                    .reset(diff.before.len().max(diff.after.len()));
                workspace.pending_transform_preview = Some(PendingTransformPreview {
                    plan,
                    before_lines: diff.before,
                    after_lines: diff.after,
                });
                workspace.show_notice("Transform preview ready");
                cx.notify();
            });
        })
        .detach();
    }

    fn record_plugin_fault(&mut self, plugin_id: &str) {
        let count = self
            .plugin_fault_counts
            .entry(plugin_id.to_owned())
            .or_insert(0);
        *count = count.saturating_add(1);
        if *count >= 3 {
            self.plugin_session_blocked.insert(plugin_id.to_owned());
        }
    }

    fn cancel_transform_preview(&mut self, cx: &mut Context<Self>) {
        if self.pending_transform_preview.take().is_some() {
            self.transform_diff_list.reset(0);
            self.show_notice("Plugin transform cancelled; note was not changed");
        }
        cx.notify();
    }

    fn apply_transform_preview(&mut self, cx: &mut Context<Self>) {
        let Some(preview) = self.pending_transform_preview.take() else {
            return;
        };
        self.transform_diff_list.reset(0);
        if self.vault.active_document != Some(preview.plan.document_id) {
            self.show_notice("Active note changed; plugin preview is stale");
            cx.notify();
            return;
        }
        let document_id = preview.plan.document_id;
        let summary = preview.plan.summary.clone();
        let result = self.vault.documents.get_mut(&document_id).map(|document| {
            let result = document
                .editor
                .apply_batch_as_transaction(preview.plan.expected_revision, &preview.plan.edits);
            if matches!(result, Ok(Some(_))) {
                document.mark_edited();
            }
            result
        });
        match result {
            Some(Ok(Some(_))) => {
                self.platform_edit_applied(document_id, cx);
                self.reset_minimap_for_navigation();
                let label = if summary.is_empty() {
                    "Plugin transform applied".to_owned()
                } else {
                    summary
                };
                self.show_notice(format!("{label} · one Undo step"));
            }
            Some(Ok(None)) => self.show_notice("Plugin transform produced no source change"),
            Some(Err(error)) => {
                self.show_notice(format!("Plugin preview could not be applied: {error}"));
            }
            None => self.show_notice("Plugin target document is no longer loaded"),
        }
        cx.notify();
    }

    fn apply_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::VaultReconciled { tree, deltas } => {
                let (tree, deltas) = if let Some(expected) = self.expected_self_rename.as_ref()
                    && watcher_echo_matches_known_rename(&deltas, &expected.from, &expected.to)
                {
                    reconcile_snapshot_after_known_rename(
                        &self.vault.tree,
                        tree,
                        &expected.from,
                        &expected.to,
                    )
                } else if let Some(expected) = self.expected_self_rename.as_ref()
                    && expected.allow_reverse
                    && watcher_echo_matches_known_rename(&deltas, &expected.to, &expected.from)
                {
                    // `git mv` is rolled back when its follow-up commit fails. Normalize the
                    // rollback watcher echo too, otherwise a transient new-path snapshot can put
                    // an already-open document into Missing state before the rollback settles.
                    reconcile_snapshot_after_known_rename(
                        &self.vault.tree,
                        tree,
                        &expected.to,
                        &expected.from,
                    )
                } else {
                    (tree, deltas)
                };
                self.handle_external_deltas(&deltas);
                self.reindex_vault_deltas(&deltas);
                // Reconcile scanners may allocate a fresh FileId for a renamed path. Bridge the
                // explicit rename delta before replacing the snapshot so active tabs/documents do
                // not retain an id that no longer exists in the tree.
                for delta in &deltas {
                    if let VaultDelta::Renamed {
                        file_id: Some(previous),
                        to,
                        ..
                    } = delta
                        && let Some(current) = tree.by_path(to)
                    {
                        self.vault.remap_file_identity(*previous, current.id);
                    }
                }
                self.vault.replace_tree(tree);
                self.reconcile_manual_created_paths(&deltas);
                self.refresh_external_quick_open_items();
                match self.search.mode {
                    SearchMode::Spotlight => self.refresh_spotlight_fast(),
                    SearchMode::Global => self.refresh_global_search_fast(),
                    SearchMode::None => {}
                }
                self.mark_session_dirty();
                self.schedule_git_status_refresh();
            }
            AppEvent::NoteLoaded {
                file_id,
                relative_path,
                native_path,
                decoded,
                fingerprint,
            } => {
                if self.vault.file_to_document.contains_key(&file_id) {
                    self.vault.loading_files.remove(&file_id);
                    return;
                }
                let document = Document::from_decoded(
                    file_id,
                    relative_path,
                    native_path,
                    decoded,
                    fingerprint,
                );
                let document_id = document.id;
                self.vault.attach_document(document);
                if self.vault.active_file() == Some(file_id) {
                    self.restore_active_view_state();
                    self.apply_pending_search_jump(document_id);
                }
            }
            AppEvent::NoteLoadFailed {
                file_id,
                path,
                message,
            } => {
                self.vault.loading_files.remove(&file_id);
                self.app.status_message =
                    Some(format!("Failed to open {}: {message}", path.display()))
            }
            AppEvent::OperationFailed { message } => {
                self.expected_self_rename = None;
                self.app.status_message = Some(message.clone());
                self.show_notice(message);
            }
            AppEvent::ItemCreated {
                relative_path,
                open_note,
                display_name,
            } => {
                self.show_notice(format!("Created {display_name}"));
                let created_id = self.vault.tree.by_path(&relative_path).map(|node| node.id);
                if let Some(file_id) = created_id
                    && let Some(parent_id) =
                        self.vault.tree.node(file_id).and_then(|node| node.parent)
                    && let Some(parent) = self.vault.tree.node(parent_id)
                    && self
                        .vault
                        .expanded
                        .insert(parent.relative_path.0.to_string())
                {
                    self.tree_expanded_epoch = self.tree_expanded_epoch.wrapping_add(1);
                }
                self.vault.selected_node = created_id;
                if open_note && let Some(file_id) = created_id {
                    self.search.pending_jump = None;
                    self.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
                    let is_unsourced_mirror = self
                        .external_workspace
                        .as_ref()
                        .and_then(|session| session.entry_for_cache(&relative_path))
                        .is_some_and(|entry| entry.original_path.is_none());
                    if !is_unsourced_mirror {
                        // Normal Obsidian-style notes enter the filename editor. Managed
                        // unsourced mirrors instead keep their opaque UUID filename hidden and
                        // derive their visible title from content, so focus stays in the editor.
                        self.begin_rename_on(file_id, RenameSurface::Header);
                        let _ = self.select_all_rename();
                    }
                }
                self.mark_session_dirty();
            }
            AppEvent::ExternalWorkspaceEntryCreated { entry } => {
                let entry_path = entry.cache_relative_path.clone();
                let entry_language = entry.language.clone();
                let persist_error = if let Some(session) = self.external_workspace.as_mut() {
                    if session.entries.iter().any(|candidate| {
                        candidate.entry_id == entry.entry_id
                            || candidate.mirror_file_name == entry.mirror_file_name
                    }) {
                        Some(
                            "Managed mirror identity collision; new mirror was not registered"
                                .to_owned(),
                        )
                    } else {
                        session.entries.push(entry);
                        save_external_session(&self.vault.root.native, session)
                            .err()
                            .map(|error| {
                                tracing::warn!(
                                    %error,
                                    "failed to persist new external mirror metadata"
                                );
                                "Mirror exists on disk, but its metadata could not be persisted"
                                    .to_owned()
                            })
                    }
                } else {
                    Some("Managed mirror was created outside an external workspace".to_owned())
                };
                if let Some(message) = persist_error {
                    self.show_notice(message);
                } else if self
                    .vault_metadata
                    .set_document_language(entry_path, entry_language)
                {
                    self.persist_vault_metadata();
                    self.editor.invalidate_projection();
                }
            }
            AppEvent::ExternalObserved {
                document_id,
                decoded,
                fingerprint,
            } => {
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    if document.disk.base_fingerprint == Some(fingerprint) {
                        return;
                    }
                    let dirty = matches!(
                        document.disk.save_state,
                        SaveState::Dirty { .. }
                            | SaveState::Saving { .. }
                            | SaveState::Conflict { .. }
                    );
                    if dirty {
                        document.disk.save_state = SaveState::Conflict {
                            local_revision: document.editor.revision(),
                            observed_disk: ConflictObservation {
                                fingerprint: Some(fingerprint),
                                path: document.native_path.clone(),
                                message: "File changed outside InkVault".into(),
                            },
                        };
                    } else {
                        document.reload_from_decoded(decoded, fingerprint);
                        self.editor.invalidate_projection();
                    }
                }
            }
            AppEvent::DiskReloaded {
                document_id,
                decoded,
                fingerprint,
            } => {
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.reload_from_decoded(decoded, fingerprint);
                    self.editor.dirty_since.remove(&document_id);
                    self.editor.save_in_flight.remove(&document_id);
                    self.editor.invalidate_projection();
                    self.app.status_message = Some("Reloaded disk version".into());
                }
                self.close_pending_tabs_for_document(document_id);
                self.advance_pending_file_operation(document_id);
            }
            AppEvent::IndexProgress { indexed, total } => {
                self.search.indexing = Some((indexed, total))
            }
            AppEvent::IndexFinished {
                indexed,
                total,
                failed,
            } => {
                self.search.indexing = None;
                self.app.status_message = Some(if failed == 0 {
                    format!("Indexed {indexed}/{total} notes")
                } else {
                    format!("Indexed {indexed}/{total} notes · {failed} unreadable")
                });
            }
            AppEvent::WatcherFailed { message } => {
                self.app.status_message = Some(format!("File watching unavailable: {message}"))
            }
            AppEvent::WatcherUsingPolling => {
                self.app.status_message = Some("Using polling for file changes".into())
            }
            AppEvent::OperationSucceeded { message } => {
                self.expected_self_rename = None;
                self.app.status_message = Some(message.clone());
                self.show_notice(message);
            }
            AppEvent::ExternalExportFinished {
                relative_path,
                original_path,
                result,
            } => match result {
                Ok(updated) => {
                    let updated_path = updated.cache_relative_path.clone();
                    let updated_language = updated.language.clone();
                    if let Some(session) = self.external_workspace.as_mut() {
                        if let Some(entry) = session.entry_for_cache_mut(&relative_path) {
                            *entry = updated.clone();
                        } else if let Some(entry) = session
                            .entries
                            .iter_mut()
                            .find(|entry| entry.entry_id == updated.entry_id)
                        {
                            *entry = updated.clone();
                        }
                    }
                    if self
                        .vault_metadata
                        .set_document_language(updated_path, updated_language)
                    {
                        self.persist_vault_metadata();
                        self.editor.invalidate_projection();
                    }
                    if let Some(session) = self.external_workspace.as_ref()
                        && let Err(error) = save_external_session(&self.vault.root.native, session)
                    {
                        tracing::warn!(%error, "failed to persist external workspace session");
                        self.show_notice(
                            "Original file was saved, but external workspace metadata could not be persisted",
                        );
                    } else {
                        self.show_notice(format!(
                            "Saved original file: {}",
                            original_path.display()
                        ));
                    }
                    if self.pending_external_remove_after_export.as_ref() == Some(&relative_path) {
                        self.pending_external_remove_after_export = None;
                        self.remove_external_entry_now(&relative_path, false);
                    }
                }
                Err(message) => {
                    self.app.status_message = Some(message.clone());
                    self.show_notice(format!("Original file was not overwritten: {message}"));
                    if self.pending_external_remove_after_export.as_ref() == Some(&relative_path) {
                        self.pending_external_remove_after_export = None;
                        if let Some(prompt) = self.external_close_prompt.as_mut()
                            && prompt.relative_path == relative_path
                        {
                            prompt.waiting = false;
                        }
                    }
                }
            },
            AppEvent::ItemsTrashed { file_ids, message } => {
                let trashed_paths = file_ids
                    .iter()
                    .filter_map(|file_id| {
                        self.vault
                            .tree
                            .node(*file_id)
                            .map(|node| node.relative_path.clone())
                    })
                    .collect::<Vec<_>>();
                let mut decorations_changed = false;
                for path in &trashed_paths {
                    decorations_changed |= self.vault.decorations.remove_path_prefix(path);
                }
                if decorations_changed {
                    self.mark_decorations_dirty();
                }
                let removed = file_ids.iter().copied().collect::<HashSet<_>>();
                self.vault.remove_files_from_navigation(&removed);
                for file_id in file_ids {
                    self.vault.loading_files.remove(&file_id);
                    if let Some(document_id) = self.vault.file_to_document.remove(&file_id) {
                        self.editor.dirty_since.remove(&document_id);
                        self.editor.save_in_flight.remove(&document_id);
                        self.pending_tab_close.remove(&document_id);
                        self.vault.documents.remove(&document_id);
                    }
                }
                self.vault.selected_node = self.vault.active_file();
                self.restore_active_view_state();
                self.mark_session_dirty();
                self.app.status_message = Some(message.clone());
                self.show_notice(message);
            }
        }
    }

    fn handle_external_deltas(&mut self, deltas: &[VaultDelta]) {
        for delta in deltas {
            match delta {
                VaultDelta::Changed(observation) => {
                    let document_id = self.vault.documents.iter().find_map(|(id, doc)| {
                        (doc.relative_path == observation.path).then_some(*id)
                    });
                    if let Some(document_id) = document_id {
                        let path = self.vault.root.resolve(&observation.path);
                        let tx = self.events_tx.clone();
                        thread::spawn(move || {
                            if let Ok(loaded) = load_note_file(&path) {
                                let _ = tx.send_blocking(AppEvent::ExternalObserved {
                                    document_id,
                                    decoded: loaded.decoded,
                                    fingerprint: loaded.fingerprint,
                                });
                            }
                        });
                    }
                }
                VaultDelta::Deleted { path, .. } => {
                    self.remove_vault_metadata_path_prefix(path);
                    if self.vault.decorations.remove_path_prefix(path) {
                        self.mark_decorations_dirty();
                    }
                    let document_id = self
                        .vault
                        .documents
                        .iter()
                        .find_map(|(id, doc)| (&doc.relative_path == path).then_some(*id));
                    if let Some(document_id) = document_id
                        && let Some(document) = self.vault.documents.get_mut(&document_id)
                    {
                        let dirty = !matches!(document.disk.save_state, SaveState::Clean);
                        document.disk.save_state = SaveState::Missing {
                            local_revision: document.editor.revision(),
                            dirty,
                        };
                        self.editor.dirty_since.remove(&document_id);
                        self.editor.save_in_flight.remove(&document_id);
                        self.show_notice(if dirty {
                            "File was deleted outside InkVault; autosave paused"
                        } else {
                            "File was deleted outside InkVault"
                        });
                    }
                }
                VaultDelta::Renamed { file_id, from, to } => {
                    self.rewrite_vault_metadata_path_prefix(from, to);
                    let external_metadata_error = {
                        let vault_root = self.vault.root.native.clone();
                        self.external_workspace.as_mut().and_then(|session| {
                            session
                                .rewrite_cache_path_prefix(from, to)
                                .then(|| save_external_session(&vault_root, session).err())
                                .flatten()
                        })
                    };
                    if let Some(error) = external_metadata_error {
                        tracing::warn!(%error, "failed to persist moved external mirror metadata");
                        self.show_notice(
                            "Mirror moved, but its external-link metadata could not be persisted",
                        );
                    }
                    if self.vault.decorations.rewrite_path_prefix(from, to) {
                        self.mark_decorations_dirty();
                    }
                    self.vault.expanded = std::mem::take(&mut self.vault.expanded)
                        .into_iter()
                        .map(|value| {
                            let path = VaultRelativePath(value.into());
                            rewritten_relative_path(&path, from, to)
                                .unwrap_or(path)
                                .0
                                .to_string()
                        })
                        .collect();
                    self.tree_expanded_epoch = self.tree_expanded_epoch.wrapping_add(1);
                    self.vault.session.rewrite_path_prefix(from, to);
                    if let Some(pending) = self.search.pending_jump.as_mut()
                        && pending.relative_path == from.0.as_str()
                    {
                        pending.relative_path = to.0.to_string();
                    }
                    let document_id = file_id
                        .as_ref()
                        .and_then(|file_id| self.vault.file_to_document.get(file_id).copied())
                        .or_else(|| {
                            self.vault.documents.iter().find_map(|(id, document)| {
                                (&document.relative_path == from).then_some(*id)
                            })
                        });
                    if let Some(document_id) = document_id
                        && let Some(document) = self.vault.documents.get_mut(&document_id)
                    {
                        document.relative_path = to.clone();
                        document.native_path = self.vault.root.resolve(to);
                    }
                }
                VaultDelta::Created(_) | VaultDelta::UnsupportedChanged => {}
            }
        }
    }

    fn reindex_vault_deltas(&mut self, deltas: &[VaultDelta]) {
        let mut deletes = Vec::new();
        let mut upserts = Vec::new();
        for delta in deltas {
            match delta {
                VaultDelta::Created(observation) | VaultDelta::Changed(observation) => {
                    if is_markdown_path(&observation.path) {
                        upserts.push(observation.path.clone());
                    }
                }
                VaultDelta::Renamed { from, to, .. } => {
                    if is_markdown_path(from) {
                        deletes.push(from.clone());
                    }
                    if is_markdown_path(to) {
                        upserts.push(to.clone());
                    }
                }
                VaultDelta::Deleted { path, .. } => {
                    if is_markdown_path(path) {
                        deletes.push(path.clone());
                    }
                }
                VaultDelta::UnsupportedChanged => {}
            }
        }
        if deletes.is_empty() && upserts.is_empty() {
            return;
        }

        let root = self.vault.root.clone();
        let commands = self.index_writer.commands.clone();
        let external_index_names = self.external_workspace.as_ref().map(|session| {
            session
                .entries
                .iter()
                .map(|entry| {
                    (
                        entry.cache_relative_path.clone(),
                        entry.display_name.clone(),
                    )
                })
                .collect::<HashMap<_, _>>()
        });
        thread::spawn(move || {
            for path in deletes {
                let _ = commands.send_blocking(IndexCommand::DeleteByPath(path.0.to_string()));
            }
            for relative_path in upserts {
                let native_path = root.resolve(&relative_path);
                let Ok(loaded) = load_note_file(&native_path) else {
                    continue;
                };
                let file_name = match external_index_names.as_ref() {
                    Some(names) => {
                        let Some(name) = names.get(&relative_path) else {
                            continue;
                        };
                        name.clone()
                    }
                    None => relative_path.file_name().to_owned(),
                };
                let title = title_from_source(&loaded.decoded.text, &file_name);
                let mtime_ns = loaded
                    .modified
                    .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                    .map_or(0, |duration| {
                        duration.as_nanos().min(i64::MAX as u128) as i64
                    });
                let index_document = IndexDocument {
                    relative_path: relative_path.0.to_string(),
                    file_name,
                    title: Some(title),
                    body: loaded.decoded.text,
                    mtime_ns,
                    size_bytes: loaded.raw_len.min(i64::MAX as u64) as i64,
                    content_hash: Some(loaded.fingerprint.blake3.to_vec()),
                };
                let _ = commands.send_blocking(IndexCommand::Upsert(index_document));
            }
        });
        self.search.last_dispatched_query.clear();
        self.search.last_dispatched_scope = None;
    }

    fn ensure_note_loaded(&mut self, file_id: FileId) {
        if self.vault.file_to_document.contains_key(&file_id)
            || !self.vault.loading_files.insert(file_id)
        {
            return;
        }
        let Some(node) = self.vault.tree.node(file_id).cloned() else {
            self.vault.loading_files.remove(&file_id);
            return;
        };
        if !matches!(node.kind, VaultNodeKind::Markdown) {
            self.vault.loading_files.remove(&file_id);
            return;
        }
        let path = self.vault.root.resolve(&node.relative_path);
        let relative_path = node.relative_path;
        let tx = self.events_tx.clone();
        thread::spawn(move || {
            let result = (|| {
                let loaded = load_note_file(&path).map_err(|e| e.to_string())?;
                Ok(AppEvent::NoteLoaded {
                    file_id,
                    relative_path,
                    native_path: path.clone(),
                    decoded: loaded.decoded,
                    fingerprint: loaded.fingerprint,
                })
            })();
            let event = result.unwrap_or_else(|message| AppEvent::NoteLoadFailed {
                file_id,
                path,
                message,
            });
            let _ = tx.send_blocking(event);
        });
    }

    fn navigate_to_file(&mut self, file_id: FileId, disposition: NavigationDisposition) {
        let Some(node) = self.vault.tree.node(file_id) else {
            return;
        };
        if !matches!(&node.kind, VaultNodeKind::Markdown) {
            return;
        }
        let relative_path = node.relative_path.clone();
        self.capture_active_view_state();
        self.reset_git_view_for_navigation();
        self.reset_minimap_for_navigation();
        match disposition {
            NavigationDisposition::CurrentTab => {
                self.vault.navigate_active(file_id);
            }
            NavigationDisposition::NewTab => {
                self.vault.open_new_tab(file_id);
            }
        }
        self.vault.selected_node = Some(file_id);
        self.context_menu = None;
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        self.ensure_note_loaded(file_id);
        self.restore_active_view_state();
        if let Some(document_id) = self.vault.active_document {
            self.apply_pending_search_jump(document_id);
        }
        self.reset_caret_blink();
        self.prune_unreferenced_clean_documents();
        let _ = self
            .vault
            .session
            .touch_spotlight_file(&relative_path, unix_now_ms());
        self.mark_session_dirty();
        if self.editor_focus_mode_active() {
            self.persist_vault_presentation();
        }
    }

    fn spawn_open_note(&mut self, file_id: FileId) {
        self.search.pending_jump = None;
        self.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
    }

    fn open_empty_tab(&mut self) {
        self.capture_active_view_state();
        self.search.pending_jump = None;
        self.reset_git_view_for_navigation();
        self.reset_minimap_for_navigation();
        self.vault.open_empty_tab();
        self.vault.selected_node = None;
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        self.reset_caret_blink();
        self.prune_unreferenced_clean_documents();
        self.mark_session_dirty();
    }

    fn activate_tab_flow(&mut self, tab_id: TabId) {
        if self.vault.active_tab == Some(tab_id) {
            return;
        }
        self.capture_active_view_state();
        self.search.pending_jump = None;
        self.reset_git_view_for_navigation();
        self.reset_minimap_for_navigation();
        if !self.vault.activate_tab(tab_id) {
            return;
        }
        self.vault.selected_node = self.vault.active_file();
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        if let Some(file_id) = self.vault.active_file() {
            self.ensure_note_loaded(file_id);
        }
        self.restore_active_view_state();
        self.reset_caret_blink();
        if let Some(path) = self
            .vault
            .active_file()
            .and_then(|file_id| self.vault.path_for_file(file_id))
        {
            let _ = self
                .vault
                .session
                .touch_spotlight_file(&path, unix_now_ms());
        }
        self.mark_session_dirty();
    }

    fn navigate_history(&mut self, back: bool) {
        self.capture_active_view_state();
        self.search.pending_jump = None;
        self.reset_git_view_for_navigation();
        self.reset_minimap_for_navigation();
        let target = if back {
            self.vault.go_back()
        } else {
            self.vault.go_forward()
        };
        let Some(file_id) = target else {
            return;
        };
        self.vault.selected_node = Some(file_id);
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        self.ensure_note_loaded(file_id);
        self.restore_active_view_state();
        self.reset_caret_blink();
        if let Some(path) = self.vault.path_for_file(file_id) {
            let _ = self
                .vault
                .session
                .touch_spotlight_file(&path, unix_now_ms());
        }
        self.mark_session_dirty();
    }

    fn capture_active_view_state(&mut self) {
        self.finish_ime_composition();
        if self.editor_is_historical_preview() {
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let top = if self.editor_list_document == Some(document_id) {
            self.editor_list.logical_scroll_top()
        } else {
            ListOffset {
                item_ix: self.editor.top_visible_line,
                offset_in_item: px(0.0),
            }
        };
        let top_line = top.item_ix;
        let top_source_line = self.editor.source_line_for_block_index(top_line);
        self.editor.top_visible_line = top_line;
        self.editor.scrolled_from_top = top_line > 0 || f32::from(top.offset_in_item).abs() > 0.5;
        if self.vault.session.upsert_file_view_state(
            document.relative_path.clone(),
            document.editor.cursor_offset().0,
            editor_selection_anchor_offset(document),
            top_source_line,
        ) {
            self.schedule_session_write();
        }
    }

    fn capture_live_view_state_if_changed(&mut self) -> bool {
        if self.editor_is_historical_preview() {
            return false;
        }
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        // A platform IME composition is transient marked text until it is committed. Do not
        // persist offsets into that transient snapshot: after a crash the file on disk may still
        // contain the pre-composition text, and restoring a marked-text caret would be misleading.
        if self.ime_document == Some(document_id) {
            return false;
        }
        if self.editor_list_document != Some(document_id) {
            return false;
        }
        let top = self.editor_list.logical_scroll_top();
        let top_line = top.item_ix;
        let scrolled_from_top = top_line > 0 || f32::from(top.offset_in_item).abs() > 0.5;
        let visual_state_changed = self.editor.scrolled_from_top != scrolled_from_top;
        self.editor.top_visible_line = top_line;
        self.editor.scrolled_from_top = scrolled_from_top;

        // Scroll position persistence is session bookkeeping, not frame state. The 32 ms event
        // pump used to rewrite the per-file LRU on almost every crossed line (up to ~31 times/s),
        // scanning/retaining as many as 200 entries while GPUI was already doing the real scroll
        // repaint. Coalesce that durable anchor to 4 Hz. Explicit navigation/close paths still
        // call `capture_active_view_state` immediately, so switching away never loses the final
        // position.
        let capture_due = self
            .last_live_view_state_capture
            .is_none_or(|captured| captured.elapsed() >= LIVE_VIEW_STATE_CAPTURE_INTERVAL);
        if !capture_due {
            return visual_state_changed;
        }
        self.last_live_view_state_capture = Some(Instant::now());

        let top_source_line = self.editor.source_line_for_block_index(top_line);
        let Some(document) = self.vault.documents.get(&document_id) else {
            return visual_state_changed;
        };
        let session_changed = self.vault.session.upsert_file_view_state(
            document.relative_path.clone(),
            document.editor.cursor_offset().0,
            editor_selection_anchor_offset(document),
            top_source_line,
        );
        if session_changed {
            self.schedule_session_write();
        }
        // Persisting a new top-line anchor is not itself visible UI state. Only the one-time
        // scrolled/top visual transition needs an additional root notification.
        visual_state_changed
    }

    fn restore_active_view_state(&mut self) {
        let Some(document_id) = self.vault.active_document else {
            self.editor.top_visible_line = 0;
            self.editor.scrolled_from_top = false;
            self.editor.pending_scroll_line = None;
            self.editor.pending_scroll_source_line = None;
            return;
        };
        let Some(document) = self.vault.documents.get_mut(&document_id) else {
            return;
        };
        let state = self
            .vault
            .session
            .file_view_state(&document.relative_path)
            .cloned();
        let (cursor_offset, selection_anchor_offset, top_line) = state
            .map(|state| {
                (
                    state.cursor_offset,
                    state.selection_anchor_offset,
                    state.top_line,
                )
            })
            .unwrap_or((document.editor.cursor_offset().0, None, 0));
        let source = document.editor.source();
        let cursor_offset = clamp_char_boundary(&source, cursor_offset.min(source.len()));
        let selection_anchor_offset = selection_anchor_offset
            .map(|anchor| clamp_char_boundary(&source, anchor.min(source.len())))
            .filter(|anchor| *anchor != cursor_offset);
        if let Some(anchor) = selection_anchor_offset {
            let _ = document
                .editor
                .select(SourceOffset(anchor), SourceOffset(cursor_offset));
        } else {
            let _ = document
                .editor
                .set_cursor(SourceOffset(cursor_offset), false);
        }
        self.editor.reveal_line = source[..cursor_offset]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        self.editor.top_visible_line = top_line;
        self.editor.scrolled_from_top = top_line > 0;
        self.editor.pending_scroll_source_line = Some(top_line);
        self.editor.pending_scroll_line = None;
        self.editor.invalidate_projection();
    }

    fn on_tree_click(&mut self, file_id: FileId, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .rename_edit
            .as_ref()
            .is_some_and(|edit| edit.file_id == file_id)
        {
            window.focus(&self.focus_handle);
            return;
        }
        if self.rename_edit.is_some() && !self.commit_rename() {
            window.focus(&self.focus_handle);
            cx.notify();
            return;
        }
        self.context_menu = None;
        self.vault.selected_node = Some(file_id);
        let Some(node) = self.vault.tree.node(file_id).cloned() else {
            return;
        };
        match node.kind {
            // Handbook interaction: a folder single-click selects it. Expansion belongs to the
            // disclosure control or a double-click, so selecting a create target is stable.
            VaultNodeKind::Folder | VaultNodeKind::Image(_) => {}
            VaultNodeKind::Markdown => {
                self.spawn_open_note(file_id);
                window.focus(&self.focus_handle);
            }
        }
        cx.notify();
    }

    fn toggle_tree_folder(&mut self, file_id: FileId) {
        let Some(node) = self.vault.tree.node(file_id) else {
            return;
        };
        if !matches!(&node.kind, VaultNodeKind::Folder) {
            return;
        }
        let key = node.relative_path.0.to_string();
        if !self.vault.expanded.remove(&key) {
            self.vault.expanded.insert(key);
        }
        self.tree_expanded_epoch = self.tree_expanded_epoch.wrapping_add(1);
        self.mark_session_dirty();
    }

    fn on_tree_double_click(&mut self, file_id: FileId, cx: &mut Context<Self>) {
        let Some(node) = self.vault.tree.node(file_id).cloned() else {
            return;
        };
        match node.kind {
            VaultNodeKind::Folder => self.toggle_tree_folder(file_id),
            VaultNodeKind::Markdown => self.begin_rename_on(file_id, RenameSurface::Tree),
            VaultNodeKind::Image(_) => {
                cx.open_with_system(&self.vault.root.resolve(&node.relative_path))
            }
        }
        cx.notify();
    }

    fn open_context_menu(&mut self, target: ContextMenuTarget, position: Point<Pixels>) {
        self.context_menu = Some(ContextMenuState { position, target });
    }

    fn open_tree_context_menu(
        &mut self,
        file_id: FileId,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if self.rename_edit.is_some() && !self.commit_rename() {
            cx.notify();
            return;
        }
        self.vault.selected_node = Some(file_id);
        self.open_context_menu(ContextMenuTarget::Tree(file_id), position);
        cx.notify();
    }

    fn toggle_task_checkbox_at(&mut self, offset: SourceOffset, cx: &mut Context<Self>) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        if self.editor_is_read_only() {
            return false;
        }
        let edited = self
            .vault
            .documents
            .get_mut(&document_id)
            .is_some_and(|document| {
                let edited = document
                    .editor
                    .toggle_task_checkbox_at(offset)
                    .ok()
                    .flatten()
                    .is_some();
                if edited {
                    document.mark_edited();
                }
                edited
            });
        if edited {
            self.editor.dirty_since.insert(document_id, Instant::now());
            self.app.status_message = None;
            self.editor.invalidate_projection();
            self.sync_reveal_to_active_cursor();
            cx.notify();
        }
        edited
    }

    fn begin_editor_selection(&mut self, line: usize, offset: SourceOffset, extend: bool) {
        self.reset_caret_blink();
        self.vertical_caret_column = None;
        self.vertical_caret_x = None;
        if self.search.mode == SearchMode::Global {
            self.search.input_focused = false;
        }
        self.context_menu = None;
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        if self.editor_is_historical_preview() {
            self.mouse_selection_anchor = None;
            return;
        }
        let mut anchor = offset;
        if let Some(document) = self.vault.documents.get_mut(&document_id) {
            let safe = SourceOffset(offset.0.min(document.editor.len()));
            if extend {
                let cursor = document.editor.cursor_offset();
                anchor = document
                    .editor
                    .selection()
                    .map(|(a, b)| if cursor == a { b } else { a })
                    .unwrap_or(cursor);
                let _ = document.editor.select(anchor, safe);
            } else {
                anchor = safe;
                let _ = document.editor.set_cursor(safe, false);
            }
        }
        self.mouse_selection_anchor = Some(anchor);
        if !self.app.settings.reading_mode && self.editor.reveal_line != line {
            self.editor.reveal_line = line;
            self.editor.invalidate_projection();
        }
    }

    fn begin_editor_click_selection(
        &mut self,
        line: usize,
        offset: SourceOffset,
        click_count: usize,
        extend: bool,
    ) {
        if extend || click_count < 2 {
            self.begin_editor_selection(line, offset, extend);
            return;
        }
        self.reset_caret_blink();
        self.vertical_caret_column = None;
        self.vertical_caret_x = None;
        if self.search.mode == SearchMode::Global {
            self.search.input_focused = false;
        }
        self.context_menu = None;
        self.mouse_selection_anchor = None;
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        if self.editor_is_historical_preview() {
            return;
        }
        if let Some(document) = self.vault.documents.get_mut(&document_id) {
            let safe = SourceOffset(offset.0.min(document.editor.len()));
            if click_count >= 3 {
                let _ = document.editor.select_line_at(safe);
            } else {
                let _ = document.editor.select_word_at(safe);
            }
        }
        if !self.app.settings.reading_mode && self.editor.reveal_line != line {
            self.editor.reveal_line = line;
            self.editor.invalidate_projection();
        }
    }

    fn extend_editor_selection(&mut self, line: usize, offset: SourceOffset) {
        self.vertical_caret_column = None;
        self.vertical_caret_x = None;
        let Some(anchor) = self.mouse_selection_anchor else {
            return;
        };
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        if self.editor_is_historical_preview() {
            self.mouse_selection_anchor = None;
            return;
        }
        if let Some(document) = self.vault.documents.get_mut(&document_id) {
            let safe = SourceOffset(offset.0.min(document.editor.len()));
            let _ = document.editor.select(anchor, safe);
        }
        if !self.app.settings.reading_mode && self.editor.reveal_line != line {
            self.editor.reveal_line = line;
            self.editor.invalidate_projection();
        }
        self.reset_caret_blink();
    }

    fn end_editor_selection(&mut self) {
        self.mouse_selection_anchor = None;
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.reset_caret_blink();
        if self.pending_git_rename.is_some() {
            if event.keystroke.key == "escape" {
                self.pending_git_rename = None;
                self.app.status_message = Some("Rename cancelled".into());
            }
            cx.stop_propagation();
            cx.notify();
            return;
        }
        if event.keystroke.key == "escape" && self.plugin_command_picker.take().is_some() {
            cx.notify();
            cx.stop_propagation();
            return;
        }
        if event.keystroke.key == "escape" && self.pending_transform_preview.is_some() {
            self.cancel_transform_preview(cx);
            cx.stop_propagation();
            return;
        }
        if event.keystroke.key == "escape" && self.find.open {
            self.close_find_in_file(cx);
            return;
        }
        if event.keystroke.key == "escape" {
            if self.font_picker.take().is_some() {
                cx.notify();
                return;
            }
            if self.settings_open {
                self.settings_open = false;
                cx.notify();
                return;
            }
            if self.vault_switcher_open {
                self.vault_switcher_open = false;
                cx.notify();
                return;
            }
            if self.context_menu.take().is_some() {
                cx.notify();
                return;
            }
        }
        if self.rename_edit.is_some() {
            self.handle_rename_key(event, cx);
            cx.stop_propagation();
            cx.notify();
            return;
        }
        if self.find.open && self.find.input_focused {
            self.handle_find_key(event, cx);
            cx.stop_propagation();
            cx.notify();
            return;
        }
        let search_captures_keyboard = self.search.mode == SearchMode::Spotlight
            || (self.search.mode == SearchMode::Global && self.search.input_focused);
        if search_captures_keyboard {
            if self.handle_search_key(event, window, cx) {
                cx.stop_propagation();
                cx.notify();
            }
            return;
        }

        let key = event.keystroke.key.as_str();
        if self.git.history_open
            && matches!(key, "up" | "down")
            && self.step_git_history_preview(key == "down", cx)
        {
            return;
        }

        let Some(document_id) = self.vault.active_document else {
            return;
        };
        if self.editor_is_read_only() {
            if Self::keystroke_attempts_edit(event) {
                self.show_read_only_edit_notice();
                cx.notify();
            }
            return;
        }

        if matches!(
            key,
            "backspace" | "delete" | "enter" | "tab" | "left" | "right" | "up" | "down"
        ) && self.ime_document == Some(document_id)
        {
            // A command key ends the current marked-text transaction before applying an editor
            // command. This keeps the platform marked range from surviving a cursor/delete move.
            self.finish_ime_composition();
        }

        if matches!(key, "up" | "down") {
            let before = self
                .vault
                .documents
                .get(&document_id)
                .map(|document| document.editor.cursor_offset());
            if let Some(preferred_x) =
                self.move_vertical_caret_visual(key == "down", event.keystroke.modifiers.shift)
            {
                cx.stop_propagation();
                self.vertical_caret_x = Some(preferred_x);
                self.vertical_caret_column = None;
                let after = self
                    .vault
                    .documents
                    .get(&document_id)
                    .map(|document| document.editor.cursor_offset());
                if before != after {
                    self.sync_reveal_to_active_cursor();
                    self.ensure_active_caret_visible();
                    cx.notify();
                }
                return;
            }
            self.vertical_caret_x = None;
        }

        let preferred_vertical = self.vertical_caret_column;
        let (edited, moved, vertical_column) = {
            let Some(document) = self.vault.documents.get_mut(&document_id) else {
                return;
            };
            let mut moved = false;
            let mut vertical_column = None;
            let edited = match key {
                "backspace" => document.editor.backspace().ok().flatten().is_some(),
                "delete" => document.editor.delete_forward().ok().flatten().is_some(),
                "enter" => document.editor.insert_markdown_newline().is_ok(),
                "tab" => {
                    if event.keystroke.modifiers.shift {
                        document
                            .editor
                            .unindent_selection_or_line()
                            .ok()
                            .flatten()
                            .is_some()
                    } else {
                        document
                            .editor
                            .indent_selection_or_insert()
                            .ok()
                            .flatten()
                            .is_some()
                    }
                }
                "left" => {
                    let before = document.editor.cursor_offset();
                    if document
                        .editor
                        .move_grapheme(false, event.keystroke.modifiers.shift)
                        .is_ok()
                    {
                        moved = document.editor.cursor_offset() != before;
                    }
                    false
                }
                "right" => {
                    let before = document.editor.cursor_offset();
                    if document
                        .editor
                        .move_grapheme(true, event.keystroke.modifiers.shift)
                        .is_ok()
                    {
                        moved = document.editor.cursor_offset() != before;
                    }
                    false
                }
                "up" | "down" => {
                    let before = document.editor.cursor_offset();
                    if let Ok(column) = document.editor.move_vertical_line(
                        key == "down",
                        preferred_vertical,
                        event.keystroke.modifiers.shift,
                    ) {
                        vertical_column = Some(column);
                        moved = document.editor.cursor_offset() != before;
                    }
                    false
                }
                _ => {
                    // Printable text is delivered by GPUI's platform `InputHandler` after this
                    // key event propagates. Keeping a second key_char insertion path here would
                    // duplicate input and bypass UTF-16/IME composition semantics.
                    false
                }
            };
            if edited {
                document.mark_edited();
            }
            (edited, moved, vertical_column)
        };

        self.vertical_caret_column = if matches!(key, "up" | "down") {
            vertical_column.or(preferred_vertical)
        } else {
            self.vertical_caret_x = None;
            None
        };
        if edited {
            self.editor.dirty_since.insert(document_id, Instant::now());
            self.app.status_message = None;
            self.editor.invalidate_projection();
        }
        if edited || moved {
            self.sync_reveal_to_active_cursor();
            if edited && key == "enter" {
                // `insert_markdown_newline` can add a visual-list item. Reveal only after the
                // next projection/list sync; querying the old ListState here leaves a new tail
                // caret below the viewport.
                self.queue_active_caret_reveal_after_layout();
            } else if moved {
                self.ensure_active_caret_visible();
            }
            cx.notify();
        }
        if matches!(
            key,
            "backspace" | "delete" | "enter" | "tab" | "left" | "right" | "up" | "down"
        ) {
            // These editor commands are handled above. Prevent GPUI from subsequently forwarding
            // their key_char to the platform input handler (ordinary printable keys intentionally
            // keep propagating and are handled by EntityInputHandler below).
            cx.stop_propagation();
        }
    }

    fn editor_accepts_platform_input(&self) -> bool {
        self.vault.active_document.is_some()
            && !self.editor_is_read_only()
            && self.rename_edit.is_none()
            && self.pending_transform_preview.is_none()
            && !self.settings_open
            && !self.vault_switcher_open
            && self.font_picker.is_none()
            && !(self.find.open && self.find.input_focused)
            && self.search.mode != SearchMode::Spotlight
            && !(self.search.mode == SearchMode::Global && self.search.input_focused)
    }

    fn finish_ime_composition(&mut self) {
        if let Some(document_id) = self.ime_document.take()
            && let Some(document) = self.vault.documents.get_mut(&document_id)
        {
            document.editor.finish_composition();
        }
        self.ime_marked_range = None;
    }

    fn platform_edit_applied(&mut self, document_id: DocumentId, cx: &mut Context<Self>) {
        self.vertical_caret_column = None;
        self.vertical_caret_x = None;
        self.editor.dirty_since.insert(document_id, Instant::now());
        self.app.status_message = None;
        self.editor.invalidate_projection();
        self.sync_reveal_to_active_cursor();
        cx.notify();
    }

    fn sync_reveal_to_active_cursor(&mut self) {
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let source = document.editor.source();
        let cursor = document.editor.cursor_offset().0.min(source.len());
        let line = source[..cursor]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        if self.editor.reveal_line != line {
            self.editor.reveal_line = line;
            self.editor.invalidate_projection();
        }
    }

    fn queue_active_caret_reveal_after_layout(&mut self) {
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let source = document.editor.source();
        let cursor = document.editor.cursor_offset().0.min(source.len());
        let line = source[..cursor]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        self.editor.pending_caret_reveal_source_line = Some(line);
        // The coarse reveal below runs in the same frame that created the row, so the block is still
        // unmeasured. Budget a few follow-up frames for the shaped-cache pass that finishes the job.
        self.editor.pending_caret_reveal_precise = CARET_REVEAL_PRECISE_FRAMES;
    }

    /// Keep keyboard-driven caret navigation inside the editor viewport. The paint-ready
    /// `TextLayout` cache gives us the caret's exact shaped y coordinate, including soft wraps.
    /// When the target block has not been painted yet, fall back to revealing its virtual-list
    /// item; the next key event can then use the shaped cache without synchronously laying out the
    /// document.
    ///
    /// Returns `true` when the pixel-accurate shaped path was used, so callers can tell a finished
    /// reveal apart from the coarse fallback that still needs a follow-up frame.
    fn ensure_active_caret_visible(&mut self) -> bool {
        self.reveal_active_caret(false)
    }

    /// Deferred finish for an edit-driven reveal.
    ///
    /// Unlike plain caret navigation this requires the shaped geometry to belong to the projection
    /// that is still current. `Enter` shifts every following row index, so a stale layout can match
    /// the caret's line while describing different text; rejecting it leaves the coarse reveal in
    /// place until the next frame, when the new block has genuinely been laid out.
    fn ensure_active_caret_visible_after_edit(&mut self) -> bool {
        self.reveal_active_caret(true)
    }

    fn reveal_active_caret(&mut self, require_current_projection: bool) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return false;
        };
        let source = document.editor.source();
        let cursor = document.editor.cursor_offset();
        let cursor_byte = cursor.0.min(source.len());
        let line = source[..cursor_byte]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();

        let viewport = self.editor_list.viewport_bounds();
        let viewport_top = f32::from(viewport.top());
        let viewport_bottom = f32::from(viewport.bottom());
        let viewport_ready = viewport_bottom - viewport_top > 0.5;
        let scroll_delta = viewport_ready.then(|| {
            let layouts = self.editor_block_layouts.borrow();
            editor_block_layout_for_line(&layouts, line).and_then(|current| {
                if require_current_projection && !self.editor.is_current_projection(&current.map) {
                    return None;
                }
                let visible = editor_block::source_to_visible_byte(current.block(), cursor)?;
                if visible < current.visible_offset {
                    return None;
                }
                let local = visible
                    .saturating_sub(current.visible_offset)
                    .min(current.layout.len());
                let position = current.layout.position_for_index(local)?;
                let line_height = f32::from(current.layout.line_height()).max(1.0);
                Some(caret_visibility_scroll_delta(
                    f32::from(position.y),
                    line_height,
                    viewport_top,
                    viewport_bottom,
                ))
            })
        });

        let precise = scroll_delta.is_some();
        match scroll_delta.flatten() {
            Some(delta) if delta.abs() > 0.5 => self.editor_list.scroll_by(px(delta)),
            Some(_) => {}
            None => {
                let item_ix = self
                    .editor
                    .current_projection()
                    .and_then(|map| map.block_index_for_source_line(line))
                    .unwrap_or(line);
                if item_ix < self.editor_list.item_count() {
                    self.editor_list.scroll_to_reveal_item(item_ix);
                }
            }
        }

        let top = self.editor_list.logical_scroll_top();
        self.editor.top_visible_line = top.item_ix;
        self.editor.scrolled_from_top =
            top.item_ix > 0 || f32::from(top.offset_in_item).abs() > 0.5;
        precise
    }

    /// Move the caret by one *shaped visual row*, rather than one source line. The cache is
    /// populated from the exact GPUI `TextLayout`s used to paint visible editor blocks, so this
    /// uses the same soft-wrap decisions, proportional glyph advances, list hanging indents and
    /// font metrics the user sees on screen. Returns `None` when the target is outside the shaped
    /// viewport cache; callers then fall back to the rope/logical-line mover.
    fn move_vertical_caret_visual(&mut self, down: bool, extend: bool) -> Option<f32> {
        let document_id = self.vault.active_document?;
        let cursor = self
            .vault
            .documents
            .get(&document_id)?
            .editor
            .cursor_offset();

        let layouts = self.editor_block_layouts.borrow();
        let current = editor_block_layout_for_line(&layouts, self.editor.reveal_line)?.clone();
        let visible = editor_block::source_to_visible_byte(current.block(), cursor)?;
        if visible < current.visible_offset {
            return None;
        }
        let local = visible
            .saturating_sub(current.visible_offset)
            .min(current.layout.len());
        let position = current.layout.position_for_index(local)?;
        let preferred_x = self.vertical_caret_x.unwrap_or(f32::from(position.x));
        let line_height = f32::from(current.layout.line_height()).max(1.0);
        let target_y = f32::from(position.y)
            + if down {
                line_height * 1.5
            } else {
                -line_height * 0.5
            };
        let current_bounds = current.layout.bounds();
        let current_top = f32::from(current_bounds.top());
        let current_bottom = f32::from(current_bounds.bottom());

        let (target, y) = if target_y >= current_top && target_y < current_bottom {
            (current, target_y)
        } else {
            let adjacent_line = if down {
                self.editor.reveal_line.checked_add(1)?
            } else {
                self.editor.reveal_line.checked_sub(1)?
            };
            let adjacent = editor_block_layout_for_line(&layouts, adjacent_line)?.clone();
            let bounds = adjacent.layout.bounds();
            let half_line = f32::from(adjacent.layout.line_height()) * 0.5;
            let y = if down {
                f32::from(bounds.top()) + half_line
            } else {
                f32::from(bounds.bottom()) - half_line
            };
            (adjacent, y)
        };

        let local = target
            .layout
            .index_for_position(Point::new(px(preferred_x), px(y)))
            .unwrap_or_else(|nearest| nearest)
            .min(target.layout.len());
        let visible = target
            .visible_offset
            .saturating_add(local)
            .min(target.block().visible_text().len());
        let source = visible_byte_to_source(target.block(), visible);
        drop(layouts);

        self.vault
            .documents
            .get_mut(&document_id)?
            .editor
            .set_cursor(source, extend)
            .ok()?;
        Some(preferred_x)
    }

    fn begin_rename_selected(&mut self) {
        let file_id = self.vault.selected_node.or_else(|| {
            self.vault
                .active_document
                .and_then(|id| self.vault.documents.get(&id))
                .map(|document| document.file_id)
        });
        let Some(file_id) = file_id else {
            self.show_notice("Select a file or folder to rename");
            return;
        };
        self.begin_rename_on(file_id, RenameSurface::Tree);
    }

    fn begin_rename_on(&mut self, file_id: FileId, surface: RenameSurface) {
        self.search.mode = SearchMode::None;
        self.search.input_focused = false;
        self.context_menu = None;
        self.vault.selected_node = Some(file_id);
        let Some(node) = self.vault.tree.node(file_id).cloned() else {
            return;
        };
        if self
            .external_workspace
            .as_ref()
            .and_then(|session| session.entry_for_cache(&node.relative_path))
            .is_some()
        {
            self.show_notice(
                "External-file names are owned by the original path; rename the original outside InkVault",
            );
            return;
        }
        let value = match node.kind {
            VaultNodeKind::Folder => node.name.clone(),
            VaultNodeKind::Markdown | VaultNodeKind::Image(_) => node
                .relative_path
                .0
                .file_stem()
                .unwrap_or(node.name.as_str())
                .to_owned(),
        };
        self.rename_edit = Some(RenameEdit {
            file_id,
            relative_path: node.relative_path,
            original_value: value.clone(),
            cursor: value.len(),
            selection_anchor: None,
            value,
            surface,
        });
        self.reset_caret_blink();
    }

    fn handle_rename_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let shortcut = (event.keystroke.modifiers.platform || event.keystroke.modifiers.control)
            && !event.keystroke.modifiers.alt;
        if shortcut {
            match event.keystroke.key.as_str() {
                "a" => {
                    self.select_all_rename();
                    return;
                }
                "c" => {
                    self.copy_rename_selection(cx);
                    return;
                }
                "x" => {
                    self.cut_rename_selection(cx);
                    return;
                }
                "v" => {
                    self.paste_rename_clipboard(cx);
                    return;
                }
                _ => return,
            }
        }
        let extend = event.keystroke.modifiers.shift;
        match event.keystroke.key.as_str() {
            "escape" => {
                self.rename_edit = None;
                return;
            }
            "enter" => {
                self.commit_rename();
                return;
            }
            "left" => {
                if let Some(edit) = self.rename_edit.as_mut() {
                    if !extend && let Some(range) = rename_selection_range(edit) {
                        edit.cursor = range.start;
                        edit.selection_anchor = None;
                    } else {
                        rename_prepare_selection(edit, extend);
                        edit.cursor = previous_char_boundary(&edit.value, edit.cursor);
                        rename_finish_selection(edit, extend);
                    }
                }
                return;
            }
            "right" => {
                if let Some(edit) = self.rename_edit.as_mut() {
                    if !extend && let Some(range) = rename_selection_range(edit) {
                        edit.cursor = range.end;
                        edit.selection_anchor = None;
                    } else {
                        rename_prepare_selection(edit, extend);
                        edit.cursor = next_char_boundary(&edit.value, edit.cursor);
                        rename_finish_selection(edit, extend);
                    }
                }
                return;
            }
            "home" => {
                if let Some(edit) = self.rename_edit.as_mut() {
                    rename_prepare_selection(edit, extend);
                    edit.cursor = 0;
                    rename_finish_selection(edit, extend);
                }
                return;
            }
            "end" => {
                if let Some(edit) = self.rename_edit.as_mut() {
                    rename_prepare_selection(edit, extend);
                    edit.cursor = edit.value.len();
                    rename_finish_selection(edit, extend);
                }
                return;
            }
            "backspace" => {
                if let Some(edit) = self.rename_edit.as_mut()
                    && !delete_rename_selection(edit)
                {
                    let previous = previous_char_boundary(&edit.value, edit.cursor);
                    if previous < edit.cursor {
                        edit.value.replace_range(previous..edit.cursor, "");
                        edit.cursor = previous;
                    }
                }
                return;
            }
            "delete" => {
                if let Some(edit) = self.rename_edit.as_mut()
                    && !delete_rename_selection(edit)
                {
                    let next = next_char_boundary(&edit.value, edit.cursor);
                    if next > edit.cursor {
                        edit.value.replace_range(edit.cursor..next, "");
                    }
                }
                return;
            }
            _ => {}
        }
        if event.keystroke.modifiers.platform
            || event.keystroke.modifiers.control
            || event.keystroke.modifiers.alt
        {
            return;
        }
        if let Some(text) = event.keystroke.key_char.as_deref()
            && !text.is_empty()
            && let Some(edit) = self.rename_edit.as_mut()
        {
            replace_rename_selection(edit, text);
        }
    }

    fn copy_rename_selection(&self, cx: &mut Context<Self>) -> bool {
        let Some(edit) = self.rename_edit.as_ref() else {
            return false;
        };
        let Some(range) = rename_selection_range(edit) else {
            return false;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(edit.value[range].to_owned()));
        true
    }

    fn cut_rename_selection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(text) = self.rename_edit.as_ref().and_then(|edit| {
            rename_selection_range(edit).map(|range| edit.value[range].to_owned())
        }) else {
            return false;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.rename_edit
            .as_mut()
            .is_some_and(delete_rename_selection)
    }

    fn paste_rename_clipboard(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return false;
        };
        let text = text.replace("\r\n", " ").replace(['\r', '\n'], " ");
        let Some(edit) = self.rename_edit.as_mut() else {
            return false;
        };
        replace_rename_selection(edit, &text);
        true
    }

    fn select_all_rename(&mut self) -> bool {
        let Some(edit) = self.rename_edit.as_mut() else {
            return false;
        };
        edit.selection_anchor = Some(0);
        edit.cursor = edit.value.len();
        true
    }

    fn commit_rename(&mut self) -> bool {
        let Some(edit) = self.rename_edit.as_ref() else {
            return true;
        };
        if edit.value == edit.original_value {
            self.rename_edit = None;
            return true;
        }
        if let Err(error) = validate_rename_stem(&edit.value) {
            let message = format!("Rename rejected: {error}");
            self.app.status_message = Some(message.clone());
            self.show_notice(message);
            return false;
        }

        // A history-preserving Git rename must be decided before touching the filesystem: after
        // a plain rename the old path is no longer available to `git mv`. Keep folders on the
        // ordinary vault path and only preflight files inside a Git repository owned by this
        // vault. Temporary/external vaults retain their managed-identity restriction below.
        let git_preflight = self.external_workspace.is_none()
            && matches!(self.git.repo_state, GitRepoState::Ready)
            && self
                .vault
                .tree
                .node(edit.file_id)
                .is_some_and(|node| !matches!(node.kind, VaultNodeKind::Folder));
        if git_preflight {
            let from = edit.relative_path.clone();
            let to = rename_target_relative_path(&from, &edit.value, true);
            let generation = self.git.next_generation();
            let request = GitRequest::HasHistory {
                generation,
                path: from.0.to_string(),
            };
            if self.git_worker.requests.try_send(request).is_err() {
                self.app.status_message = Some("Git worker is busy; rename was not started".into());
                self.show_notice("Git history check is busy; rename was not started");
                return false;
            }
            let edit = self.rename_edit.take().expect("rename edit checked above");
            self.pending_git_rename = Some(PendingGitRenameDecision {
                generation,
                file_id: edit.file_id,
                surface: edit.surface,
                original_value: edit.original_value,
                from,
                to,
                new_stem: edit.value,
                checking: true,
            });
            self.app.status_message = Some("Checking Git history before rename…".into());
            self.show_notice("Checking Git history before rename…");
            return true;
        }

        let edit = self.rename_edit.take().expect("rename edit checked above");
        self.begin_file_operation(FileOperationKind::Rename {
            from: edit.relative_path,
            new_stem: edit.value,
        });
        true
    }

    fn begin_file_operation(&mut self, kind: FileOperationKind) {
        if self.external_workspace.is_some() && !matches!(&kind, FileOperationKind::Move { .. }) {
            self.show_notice(
                "Mirror filenames are identity-managed; move mirrors/folders instead of renaming or trashing them",
            );
            return;
        }
        if self.pending_file_operation.is_some() || self.pending_vault_switch.is_some() {
            self.show_notice("Another file operation is waiting for save completion");
            return;
        }
        let source = kind.source().clone();
        let affected_documents = self
            .vault
            .documents
            .iter()
            .filter_map(|(document_id, document)| {
                path_is_within(&document.relative_path, &source).then_some(*document_id)
            })
            .collect::<Vec<_>>();

        if affected_documents.iter().any(|document_id| {
            self.vault
                .documents
                .get(document_id)
                .is_some_and(|document| {
                    matches!(
                        document.disk.save_state,
                        SaveState::Conflict { .. } | SaveState::Missing { .. }
                    )
                })
        }) {
            self.app.status_message =
                Some("Resolve missing/conflicted affected notes before the file operation".into());
            self.show_notice("File operation blocked by unresolved note state");
            return;
        }

        let waiting_for_save = affected_documents
            .into_iter()
            .filter(|document_id| {
                self.vault
                    .documents
                    .get(document_id)
                    .is_some_and(|document| !matches!(document.disk.save_state, SaveState::Clean))
            })
            .collect::<HashSet<_>>();

        if waiting_for_save.is_empty() {
            self.spawn_file_operation(kind);
            return;
        }

        self.app.status_message = Some("Saving affected notes before file operation…".into());
        self.show_notice("Saving affected notes before file operation…");
        let to_queue = waiting_for_save
            .iter()
            .copied()
            .filter(|document_id| !self.editor.save_in_flight.contains_key(document_id))
            .collect::<Vec<_>>();
        self.pending_file_operation = Some(PendingFileOperation {
            kind,
            waiting_for_save,
        });
        for document_id in to_queue {
            if !self.queue_save(document_id, SaveIntent::CloseFlush, None) {
                self.cancel_pending_file_operation_for(
                    document_id,
                    "File operation cancelled because the save queue is unavailable",
                );
                break;
            }
        }
    }

    fn advance_pending_file_operation(&mut self, document_id: DocumentId) {
        let ready = if let Some(pending) = self.pending_file_operation.as_mut() {
            pending.waiting_for_save.remove(&document_id);
            pending.waiting_for_save.is_empty()
        } else {
            false
        };
        if ready {
            let pending = self
                .pending_file_operation
                .take()
                .expect("pending operation checked above");
            self.spawn_file_operation(pending.kind);
        }
    }

    fn cancel_pending_file_operation_for(&mut self, document_id: DocumentId, message: &str) {
        let affected = self
            .pending_file_operation
            .as_ref()
            .is_some_and(|pending| pending.waiting_for_save.contains(&document_id));
        if affected {
            self.pending_file_operation = None;
            self.app.status_message = Some(message.into());
            self.show_notice(message);
        }
    }

    fn spawn_file_operation(&mut self, kind: FileOperationKind) {
        if let FileOperationKind::GitRename { from, to } = &kind {
            self.dispatch_git_rename_operation(from.clone(), to.clone());
            return;
        }
        if let FileOperationKind::Rename { from, new_stem } = &kind
            && let Some(node) = self.vault.tree.by_path(from)
        {
            let is_file = !matches!(node.kind, VaultNodeKind::Folder);
            self.expected_self_rename = Some(ExpectedSelfRename {
                from: from.clone(),
                to: rename_target_relative_path(from, new_stem, is_file),
                allow_reverse: false,
            });
        }
        let root = self.vault.root.clone();
        let baseline = self.vault.tree.clone();
        let tx = self.events_tx.clone();
        self.show_notice(kind.progress_message());
        thread::spawn(move || match kind {
            FileOperationKind::Rename { from, new_stem } => {
                let result = (|| {
                    let target =
                        rename(&root, &from, &new_stem).map_err(|error| error.to_string())?;
                    let to = root
                        .relative_utf8(&target)
                        .map_err(|error| error.to_string())?;
                    let (tree, deltas) = full_reconcile_after_rename(&root, &baseline, &from, &to)
                        .map_err(|error| error.to_string())?;
                    Ok::<_, String>((tree, deltas, to))
                })();
                match result {
                    Ok((tree, deltas, to)) => {
                        let _ = tx.send_blocking(AppEvent::VaultReconciled { tree, deltas });
                        let _ = tx.send_blocking(AppEvent::OperationSucceeded {
                            message: format!("Renamed to {}", to.file_name()),
                        });
                    }
                    Err(message) => {
                        let _ = tx.send_blocking(AppEvent::OperationFailed {
                            message: format!("Rename failed: {message}"),
                        });
                    }
                }
            }
            FileOperationKind::GitRename { .. } => {
                unreachable!("Git rename is dispatched through the serialized Git worker")
            }
            FileOperationKind::Move { from, destination } => {
                let result = (|| {
                    let target = move_to(&root, &from, destination.as_ref())
                        .map_err(|error| error.to_string())?;
                    let to = root
                        .relative_utf8(&target)
                        .map_err(|error| error.to_string())?;
                    let (tree, deltas) = full_reconcile_after_rename(&root, &baseline, &from, &to)
                        .map_err(|error| error.to_string())?;
                    Ok::<_, String>((tree, deltas, to))
                })();
                match result {
                    Ok((tree, deltas, to)) => {
                        let _ = tx.send_blocking(AppEvent::VaultReconciled { tree, deltas });
                        let _ = tx.send_blocking(AppEvent::OperationSucceeded {
                            message: format!(
                                "Moved to {}",
                                to.0.parent().unwrap_or(to.0.as_path())
                            ),
                        });
                    }
                    Err(message) => {
                        let _ = tx.send_blocking(AppEvent::OperationFailed {
                            message: format!("Move failed: {message}"),
                        });
                    }
                }
            }
            FileOperationKind::Trash {
                from,
                affected_files,
            } => match move_to_trash(&root, &from) {
                Ok(()) => {
                    let message = format!("Moved {} to Trash", from.file_name());
                    let _ = tx.send_blocking(AppEvent::ItemsTrashed {
                        file_ids: affected_files,
                        message,
                    });
                    match full_reconcile(&root, &baseline) {
                        Ok((tree, deltas)) => {
                            let _ = tx.send_blocking(AppEvent::VaultReconciled { tree, deltas });
                        }
                        Err(error) => {
                            let _ = tx.send_blocking(AppEvent::OperationFailed {
                                message: format!(
                                    "Item was moved to Trash, but vault refresh failed: {error}"
                                ),
                            });
                        }
                    }
                }
                Err(error) => {
                    let _ = tx.send_blocking(AppEvent::OperationFailed {
                        message: format!("Trash failed: {error}"),
                    });
                }
            },
        });
    }

    fn dispatch_git_rename_operation(&mut self, from: VaultRelativePath, to: VaultRelativePath) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            self.show_notice("Git is no longer ready; rename was not started");
            return;
        }
        if self.git.operation_in_flight || self.git_rename_in_flight.is_some() {
            self.show_notice("Another Git operation is already running");
            return;
        }

        let generation = self.git.next_generation();
        let request = GitRequest::RenameFile {
            generation,
            from: from.0.to_string(),
            to: to.0.to_string(),
        };
        if self.git_worker.requests.try_send(request).is_err() {
            self.app.status_message = Some("Git worker is busy; rename was not started".into());
            self.show_notice("Git worker is busy; rename was not started");
            return;
        }

        self.expected_self_rename = Some(ExpectedSelfRename {
            from: from.clone(),
            to: to.clone(),
            allow_reverse: true,
        });
        self.git.operation_in_flight = true;
        self.git.operation_generation = generation;
        self.git_rename_in_flight = Some(GitRenameInFlight {
            generation,
            from,
            to,
            baseline: self.vault.tree.clone(),
        });
        self.app.status_message = Some("Renaming file with Git…".into());
        self.show_notice("Renaming and committing to Git…");
    }

    fn begin_move(&mut self, file_id: FileId, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(move_prompt_options());
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |workspace, cx| {
                    workspace.finish_move_destination(file_id, path);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn finish_move_destination(&mut self, file_id: FileId, path: std::path::PathBuf) {
        let Some(source) = self
            .vault
            .tree
            .node(file_id)
            .map(|node| node.relative_path.clone())
        else {
            return;
        };
        let selected = path.canonicalize().unwrap_or(path);
        let destination = if selected == self.vault.root.native {
            None
        } else {
            let Ok(relative) = self.vault.root.relative_utf8(&selected) else {
                self.show_notice("Move destination must be inside the open vault");
                return;
            };
            let Some(node) = self.vault.tree.by_path(&relative) else {
                self.show_notice("Move destination is not a tracked vault folder");
                return;
            };
            if !matches!(&node.kind, VaultNodeKind::Folder) {
                self.show_notice("Move destination must be a folder");
                return;
            }
            Some(relative)
        };
        if destination
            .as_ref()
            .is_some_and(|folder| path_is_within(folder, &source))
        {
            self.show_notice("A folder cannot be moved into itself or its descendants");
            return;
        }
        self.begin_file_operation(FileOperationKind::Move {
            from: source,
            destination,
        });
    }

    fn begin_trash(&mut self, file_id: FileId) {
        let Some(source) = self
            .vault
            .tree
            .node(file_id)
            .map(|node| node.relative_path.clone())
        else {
            return;
        };
        let affected_files = self
            .vault
            .tree
            .nodes
            .iter()
            .filter(|node| path_is_within(&node.relative_path, &source))
            .map(|node| node.id)
            .collect::<Vec<_>>();
        self.begin_file_operation(FileOperationKind::Trash {
            from: source,
            affected_files,
        });
    }

    fn reveal_in_file_manager(&mut self, file_id: FileId, cx: &mut Context<Self>) {
        let Some(node) = self.vault.tree.node(file_id) else {
            return;
        };
        if let Some(original_path) = self
            .external_workspace
            .as_ref()
            .and_then(|session| session.entry_for_cache(&node.relative_path))
            .and_then(|entry| entry.original_path.clone())
        {
            cx.reveal_path(&original_path);
        } else {
            cx.reveal_path(&self.vault.root.resolve(&node.relative_path));
        }
        self.context_menu = None;
    }

    fn on_rename_selected(
        &mut self,
        _: &RenameSelected,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.begin_rename_selected();
        window.focus(&self.focus_handle);
        cx.notify();
    }

    fn handle_search_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match self.search.mode {
            SearchMode::Spotlight => self.handle_spotlight_key(event, window, cx),
            SearchMode::Global => self.handle_global_search_key(event, window, cx),
            SearchMode::None => false,
        }
    }

    fn handle_global_search_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = event.keystroke.key.as_str();
        match key {
            "escape" => {
                self.search.input_focused = false;
                true
            }
            "up" => {
                self.search.selected = self.search.selected.saturating_sub(1);
                true
            }
            "down" => {
                self.search.selected = self
                    .search
                    .selected
                    .saturating_add(1)
                    .min(self.current_search_len().saturating_sub(1));
                true
            }
            "enter" => {
                self.activate_search_selection(window, cx);
                true
            }
            "backspace" => {
                self.delete_search_input_text(true);
                true
            }
            "delete" => {
                self.delete_search_input_text(false);
                true
            }
            "left" => {
                self.move_search_input_caret(false, event.keystroke.modifiers.shift);
                true
            }
            "right" => {
                self.move_search_input_caret(true, event.keystroke.modifiers.shift);
                true
            }
            "home" => {
                self.move_search_input_caret_to_edge(false, event.keystroke.modifiers.shift);
                true
            }
            "end" => {
                self.move_search_input_caret_to_edge(true, event.keystroke.modifiers.shift);
                true
            }
            "z" if (event.keystroke.modifiers.platform || event.keystroke.modifiers.control)
                && !event.keystroke.modifiers.alt =>
            {
                self.apply_search_input_history(event.keystroke.modifiers.shift);
                true
            }
            "a" | "c" | "v" | "x"
                if (event.keystroke.modifiers.platform || event.keystroke.modifiers.control)
                    && !event.keystroke.modifiers.alt =>
            {
                // Let GPUI's existing actions reach the search-aware clipboard/select handlers.
                false
            }
            _ if !event.keystroke.modifiers.platform
                && !event.keystroke.modifiers.control
                && !event.keystroke.modifiers.alt =>
            {
                // Printable text and IME are platform input, exactly like Spotlight/editor input.
                false
            }
            _ => true,
        }
    }

    fn search_accepts_platform_input(&self) -> bool {
        self.search.mode != SearchMode::None && self.search.input_focused
    }

    fn normalized_search_input_utf16_range(&self, range: &Range<usize>) -> Option<Range<usize>> {
        let total = self.search.query.encode_utf16().count();
        if range.start > total || range.end > total {
            return None;
        }
        Some(range.start.min(range.end)..range.start.max(range.end))
    }

    fn search_input_caret_utf16(&self) -> usize {
        let range = self
            .normalized_search_input_utf16_range(&self.search.input_selection_utf16)
            .unwrap_or_else(|| {
                let end = self.search.query.encode_utf16().count();
                end..end
            });
        if self.search.input_selection_reversed {
            range.start
        } else {
            range.end
        }
    }

    fn set_search_input_selection(&mut self, anchor: usize, caret: usize) {
        let total = self.search.query.encode_utf16().count();
        let anchor = anchor.min(total);
        let caret = caret.min(total);
        self.search.input_selection_utf16 = anchor.min(caret)..anchor.max(caret);
        self.search.input_selection_reversed = caret < anchor;
        self.search.input_marked_range_utf16 = None;
    }

    fn search_input_utf16_for_point(&self, point: Point<Pixels>, window: &mut Window) -> usize {
        let Some(bounds) = self.search_input_bounds.borrow().as_ref().cloned() else {
            return self.search_input_caret_utf16();
        };
        let x = (f32::from(point.x) - f32::from(bounds.origin.x)).max(0.0);
        let ui_font = font(self.app.settings.ui_font_family.clone());
        let font_id = window.text_system().resolve_font(&ui_font);
        let font_size = ui_text_px(&self.app.settings, 14.0);
        let mut width = 0.0_f32;
        let mut utf16 = 0usize;
        for ch in self.search.query.chars() {
            let advance = window
                .text_system()
                .advance(font_id, font_size, ch)
                .map(|advance| f32::from(advance.width))
                .unwrap_or(f32::from(font_size) * 0.5);
            if x < width + advance * 0.5 {
                return utf16;
            }
            width += advance;
            utf16 = utf16.saturating_add(ch.len_utf16());
        }
        utf16
    }

    fn begin_search_input_pointer(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search.input_focused = true;
        let caret = self.search_input_utf16_for_point(event.position, window);
        let anchor = if event.modifiers.shift {
            let range = self
                .normalized_search_input_utf16_range(&self.search.input_selection_utf16)
                .unwrap_or(caret..caret);
            if self.search.input_selection_reversed {
                range.end
            } else {
                range.start
            }
        } else {
            caret
        };
        self.set_search_input_selection(anchor, caret);
        self.search_mouse_selection_anchor_utf16 = Some(anchor);
        self.reset_caret_blink();
        window.focus(&self.focus_handle);
        cx.notify();
    }

    fn update_search_input_drag(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.pressed_button != Some(MouseButton::Left) || !self.search_accepts_platform_input()
        {
            return;
        }
        let Some(anchor) = self.search_mouse_selection_anchor_utf16 else {
            return;
        };
        let caret = self.search_input_utf16_for_point(event.position, window);
        if caret != self.search_input_caret_utf16() {
            self.set_search_input_selection(anchor, caret);
            self.reset_caret_blink();
            cx.notify();
        }
    }

    fn end_search_input_drag(&mut self) {
        self.search_mouse_selection_anchor_utf16 = None;
    }

    fn search_input_adjacent_caret_utf16(&self, caret: usize, forward: bool) -> usize {
        let total = self.search.query.encode_utf16().count();
        let caret = caret.min(total);
        let byte = utf8_offset_for_utf16_in_str(&self.search.query, caret, false);
        if forward {
            self.search.query[byte..]
                .chars()
                .next()
                .map(|ch| caret.saturating_add(ch.len_utf16()).min(total))
                .unwrap_or(total)
        } else {
            self.search.query[..byte]
                .chars()
                .next_back()
                .map(|ch| caret.saturating_sub(ch.len_utf16()))
                .unwrap_or(0)
        }
    }

    fn move_search_input_caret(&mut self, forward: bool, extend: bool) {
        let range = self
            .normalized_search_input_utf16_range(&self.search.input_selection_utf16)
            .unwrap_or_else(|| {
                let end = self.search.query.encode_utf16().count();
                end..end
            });
        let caret = if self.search.input_selection_reversed {
            range.start
        } else {
            range.end
        };
        if !extend && !range.is_empty() {
            let collapsed = if forward { range.end } else { range.start };
            self.set_search_input_selection(collapsed, collapsed);
            return;
        }
        let anchor = if self.search.input_selection_reversed {
            range.end
        } else {
            range.start
        };
        let next = self.search_input_adjacent_caret_utf16(caret, forward);
        self.set_search_input_selection(if extend { anchor } else { next }, next);
    }

    fn move_search_input_caret_to_edge(&mut self, end: bool, extend: bool) {
        let range = self
            .normalized_search_input_utf16_range(&self.search.input_selection_utf16)
            .unwrap_or(0..0);
        let anchor = if self.search.input_selection_reversed {
            range.end
        } else {
            range.start
        };
        let caret = if end {
            self.search.query.encode_utf16().count()
        } else {
            0
        };
        self.set_search_input_selection(if extend { anchor } else { caret }, caret);
    }

    fn search_query_mutated(&mut self) {
        self.invalidate_search_dispatch();
        self.search.selected = 0;
        match self.search.mode {
            SearchMode::Spotlight => {
                self.search.spotlight_content.clear();
                self.search.changed_at = (!self.search.query.trim().is_empty()).then(Instant::now);
                self.refresh_spotlight_fast();
            }
            SearchMode::Global => {
                self.search.global_results.clear();
                self.search.changed_at = (!self.search.query.trim().is_empty()).then(Instant::now);
                self.refresh_global_search_fast();
            }
            SearchMode::None => {}
        }
    }

    fn apply_search_input_history(&mut self, redo: bool) -> bool {
        let changed = if redo {
            self.search.redo_input_edit()
        } else {
            self.search.undo_input_edit()
        };
        if changed {
            self.search_query_mutated();
        }
        changed
    }

    fn replace_search_input_text(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        marked_selection_utf16: Option<Range<usize>>,
    ) -> bool {
        let fallback = self
            .search
            .input_marked_range_utf16
            .clone()
            .or_else(|| Some(self.search.input_selection_utf16.clone()));
        let range = match range_utf16 {
            Some(range) => self.normalized_search_input_utf16_range(&range),
            None => fallback.and_then(|range| self.normalized_search_input_utf16_range(&range)),
        };
        let Some(range) = range else {
            return false;
        };
        let byte_start = utf8_offset_for_utf16_in_str(&self.search.query, range.start, false);
        let byte_end = utf8_offset_for_utf16_in_str(&self.search.query, range.end, true);
        let continuing_ime = self.search.input_marked_range_utf16.is_some();
        if !continuing_ime {
            self.search.checkpoint_input_edit();
        }
        self.search
            .query
            .replace_range(byte_start..byte_end, new_text);

        let inserted_len = new_text.encode_utf16().count();
        let inserted = range.start..range.start.saturating_add(inserted_len);
        if let Some(relative) = marked_selection_utf16 {
            if new_text.is_empty() {
                self.search.input_marked_range_utf16 = None;
                self.set_search_input_selection(range.start, range.start);
            } else {
                self.search.input_marked_range_utf16 = Some(inserted.clone());
                let relative_start = relative.start.min(inserted_len);
                let relative_end = relative.end.min(inserted_len);
                let selection_start = range.start.saturating_add(relative_start);
                let selection_end = range.start.saturating_add(relative_end);
                self.search.input_selection_utf16 =
                    selection_start.min(selection_end)..selection_start.max(selection_end);
                self.search.input_selection_reversed = selection_end < selection_start;
            }
        } else {
            self.search.input_marked_range_utf16 = None;
            self.search.input_selection_utf16 = inserted.end..inserted.end;
            self.search.input_selection_reversed = false;
        }
        self.search_query_mutated();
        true
    }

    fn delete_search_input_text(&mut self, backward: bool) -> bool {
        let range = self
            .normalized_search_input_utf16_range(&self.search.input_selection_utf16)
            .unwrap_or_else(|| {
                let end = self.search.query.encode_utf16().count();
                end..end
            });
        let delete = if !range.is_empty() {
            range
        } else {
            let caret = self.search_input_caret_utf16();
            let adjacent = self.search_input_adjacent_caret_utf16(caret, !backward);
            if adjacent == caret {
                return false;
            }
            adjacent.min(caret)..adjacent.max(caret)
        };
        self.replace_search_input_text(Some(delete), "", None)
    }

    fn handle_spotlight_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = event.keystroke.key.as_str();
        if event.keystroke.modifiers.platform
            && !event.keystroke.modifiers.alt
            && !event.keystroke.modifiers.control
            && matches!(key, "1" | "2" | "3" | "4" | "5")
        {
            let index = key.parse::<usize>().unwrap_or(1).saturating_sub(1);
            if let Some(command) = self.search.spotlight_commands.get(index).cloned() {
                self.execute_spotlight_command(command, window, cx);
            }
            return true;
        }

        match key {
            "escape" => {
                if self.search.spotlight_scope.is_some() {
                    self.leave_spotlight_scope();
                } else {
                    self.close_spotlight();
                }
                true
            }
            "up" => {
                self.search.selected = self.search.selected.saturating_sub(1);
                true
            }
            "down" => {
                self.search.selected = self
                    .search
                    .selected
                    .saturating_add(1)
                    .min(self.search.spotlight_len().saturating_sub(1));
                true
            }
            "enter" => {
                self.activate_search_selection(window, cx);
                true
            }
            "tab" => {
                match self.search.spotlight_item_at(self.search.selected) {
                    Some(SpotlightItem::Path(item)) => self.enter_spotlight_scope(item),
                    Some(SpotlightItem::Command(command))
                        if command.spec.action == SpotlightCommandAction::SearchCurrentFile =>
                    {
                        self.enter_current_file_spotlight_scope();
                    }
                    _ => {}
                }
                true
            }
            "backspace"
                if self.search.spotlight_scope.is_some() && self.search.query.is_empty() =>
            {
                self.leave_spotlight_scope();
                true
            }
            "backspace" => {
                self.delete_search_input_text(true);
                true
            }
            "delete" => {
                self.delete_search_input_text(false);
                true
            }
            "left" => {
                self.move_search_input_caret(false, event.keystroke.modifiers.shift);
                true
            }
            "right" => {
                self.move_search_input_caret(true, event.keystroke.modifiers.shift);
                true
            }
            "home" => {
                self.move_search_input_caret_to_edge(false, event.keystroke.modifiers.shift);
                true
            }
            "end" => {
                self.move_search_input_caret_to_edge(true, event.keystroke.modifiers.shift);
                true
            }
            "z" if (event.keystroke.modifiers.platform || event.keystroke.modifiers.control)
                && !event.keystroke.modifiers.alt =>
            {
                self.apply_search_input_history(event.keystroke.modifiers.shift);
                true
            }
            "a" | "c" | "v" | "x"
                if (event.keystroke.modifiers.platform || event.keystroke.modifiers.control)
                    && !event.keystroke.modifiers.alt =>
            {
                // Let the existing GPUI actions dispatch to Spotlight-aware copy/cut/paste/select
                // handlers instead of accidentally editing the document behind the modal.
                false
            }
            _ if !event.keystroke.modifiers.platform
                && !event.keystroke.modifiers.control
                && !event.keystroke.modifiers.alt =>
            {
                // Ordinary text and IME composition are owned by EntityInputHandler. Do not append
                // `key_char` here: platform text input may differ from the physical key event.
                false
            }
            _ => true,
        }
    }

    fn current_search_len(&self) -> usize {
        match self.search.mode {
            SearchMode::Spotlight => self.search.spotlight_len(),
            SearchMode::Global => self
                .search
                .global_paths
                .len()
                .saturating_add(self.search.global_results.len()),
            SearchMode::None => 0,
        }
    }

    fn close_spotlight(&mut self) {
        self.invalidate_search_dispatch();
        self.search.mode = SearchMode::None;
        self.search.input_focused = false;
        self.search.spotlight_scope = None;
        self.search.query.clear();
        self.search.reset_input_caret_to_end();
        self.search.clear_input_history();
        self.search_mouse_selection_anchor_utf16 = None;
        *self.search_input_bounds.borrow_mut() = None;
        self.search.spotlight_commands.clear();
        self.search.spotlight_paths.clear();
        self.search.spotlight_content.clear();
        self.search.spotlight_recent_files.clear();
        self.search.spotlight_recent_queries.clear();
        self.search.selected = 0;
        // Tear the surface size down with the surface itself so a later open cannot inherit it.
        self.search.spotlight_results_height.reset();
        self.spotlight_results_content_height.set(0.0);
    }

    fn invalidate_search_dispatch(&mut self) {
        self.search_worker.interrupt.interrupt();
        self.search.generation.0 = self.search.generation.0.wrapping_add(1);
        self.search.changed_at = None;
        self.search.last_dispatched_query.clear();
        self.search.last_dispatched_scope = None;
        self.search.last_dispatched_forced_raw = false;
        self.search.forced_raw = false;
        self.search.interpretation = None;
        self.search.spotlight_navigation_layout = None;
    }

    fn search_as_typed(&mut self) {
        self.invalidate_search_dispatch();
        self.search.forced_raw = true;
        self.search.selected = 0;
        self.search.changed_at = Some(Instant::now());
        match self.search.mode {
            SearchMode::Spotlight => self.refresh_spotlight_fast(),
            SearchMode::Global => {
                self.search.global_results.clear();
                self.refresh_global_search_fast();
            }
            SearchMode::None => {}
        }
    }

    fn accept_search_suggestion(&mut self, suggestion: String) {
        self.invalidate_search_dispatch();
        self.search.query = suggestion;
        self.search.reset_input_caret_to_end();
        self.search.selected = 0;
        self.search.changed_at = Some(Instant::now());
        match self.search.mode {
            SearchMode::Spotlight => self.refresh_spotlight_fast(),
            SearchMode::Global => {
                self.search.global_results.clear();
                self.refresh_global_search_fast();
            }
            SearchMode::None => {}
        }
    }

    fn toggle_loose_search(&mut self) {
        self.search.loose_search = !self.search.loose_search;
        self.app.settings.loose_search = self.search.loose_search;
        self.persist_app_settings();
        self.invalidate_search_dispatch();
        self.search.selected = 0;
        self.search.changed_at = Some(Instant::now());
        match self.search.mode {
            SearchMode::Spotlight => {
                self.search.spotlight_content.clear();
                self.refresh_spotlight_fast();
            }
            SearchMode::Global => {
                self.search.global_results.clear();
                self.refresh_global_search_fast();
            }
            SearchMode::None => {}
        }
    }

    fn external_display_name_for_path(&self, path: &VaultRelativePath) -> Option<&str> {
        self.external_workspace
            .as_ref()
            .and_then(|session| session.entry_for_cache(path))
            .map(|entry| entry.display_name.as_str())
            .filter(|name| !name.is_empty())
    }

    fn display_name_for_path(&self, path: &VaultRelativePath, fallback: &str) -> String {
        self.external_display_name_for_path(path)
            .unwrap_or(fallback)
            .to_owned()
    }

    fn document_language_for_path(&self, path: &VaultRelativePath) -> DocumentLanguage {
        self.vault_metadata
            .document_language(path)
            .cloned()
            .or_else(|| {
                self.external_workspace
                    .as_ref()
                    .and_then(|session| session.entry_for_cache(path))
                    .map(|entry| entry.language.clone())
            })
            .unwrap_or(DocumentLanguage::Markdown)
    }

    fn display_name_for_search_path(&self, relative_path: &str) -> String {
        let path = VaultRelativePath(relative_path.into());
        self.external_display_name_for_path(&path)
            .map(str::to_owned)
            .unwrap_or_else(|| result_file_name(relative_path).to_owned())
    }

    fn display_path_item_detail(&self, item: &PathItem) -> String {
        if item.kind == PathItemKind::Markdown
            && self
                .external_display_name_for_path(&item.relative_path)
                .is_some()
        {
            String::new()
        } else {
            item.relative_path.0.to_string()
        }
    }

    fn refresh_external_quick_open_items(&mut self) {
        let Some(session) = self.external_workspace.as_ref() else {
            return;
        };
        let items = self
            .vault
            .tree
            .nodes
            .iter()
            .filter_map(|node| match &node.kind {
                VaultNodeKind::Markdown => {
                    let entry = session.entry_for_cache(&node.relative_path)?;
                    let display_name = entry.display_name.clone();
                    Some(PathItem {
                        file_id: node.id,
                        kind: PathItemKind::Markdown,
                        relative_path: node.relative_path.clone(),
                        file_name: display_name.clone(),
                        title: Some(display_name),
                    })
                }
                VaultNodeKind::Folder => Some(PathItem {
                    file_id: node.id,
                    kind: PathItemKind::Folder,
                    relative_path: node.relative_path.clone(),
                    file_name: node.name.clone(),
                    title: None,
                }),
                VaultNodeKind::Image(_) => None,
            })
            .collect::<Vec<_>>();
        self.vault.replace_quick_open_items(items);
    }

    fn refresh_spotlight_fast(&mut self) {
        if self.search.mode != SearchMode::Spotlight {
            return;
        }
        if self.search.spotlight_scope.is_some() {
            self.search.spotlight_commands.clear();
            self.search.spotlight_paths.clear();
            self.search.spotlight_recent_files.clear();
            self.search.spotlight_recent_queries.clear();
            return;
        }

        let now_ms = unix_now_ms();
        let query = self.search.query.trim().to_owned();
        if query.is_empty() {
            self.search.spotlight_commands = if self.vault.active_document.is_some() {
                vec![crate::spotlight::commands::current_file_search()]
            } else {
                Vec::new()
            };
            self.search.spotlight_paths.clear();
            self.search.spotlight_content.clear();

            let mut file_history = self.vault.session.spotlight_files.clone();
            file_history.sort_by(|left, right| {
                frecency::score(right, now_ms)
                    .total_cmp(&frecency::score(left, now_ms))
                    .then_with(|| right.last_used_ms.cmp(&left.last_used_ms))
            });
            let mut recent_files = file_history
                .into_iter()
                .filter_map(|entry| {
                    let path = VaultRelativePath(entry.key.into());
                    let node = self.vault.tree.by_path(&path)?;
                    matches!(&node.kind, VaultNodeKind::Markdown).then(|| {
                        inkvault_core::quick_open::PathItem {
                            file_id: node.id,
                            kind: PathItemKind::Markdown,
                            relative_path: node.relative_path.clone(),
                            file_name: self.display_name_for_path(&node.relative_path, &node.name),
                            title: None,
                        }
                    })
                })
                .take(5)
                .collect::<Vec<_>>();
            // Existing schema-1 sessions predate Spotlight frecency. Fill the first launcher open
            // from the already-persisted per-file view-state LRU, then let real frecency take over.
            if recent_files.len() < 5 {
                for state in self
                    .vault
                    .session
                    .per_file_cursor_and_scroll_lru
                    .iter()
                    .rev()
                {
                    if recent_files
                        .iter()
                        .any(|item| item.relative_path == state.path)
                    {
                        continue;
                    }
                    let Some(node) = self.vault.tree.by_path(&state.path) else {
                        continue;
                    };
                    if !matches!(&node.kind, VaultNodeKind::Markdown) {
                        continue;
                    }
                    recent_files.push(inkvault_core::quick_open::PathItem {
                        file_id: node.id,
                        kind: PathItemKind::Markdown,
                        relative_path: node.relative_path.clone(),
                        file_name: self.display_name_for_path(&node.relative_path, &node.name),
                        title: None,
                    });
                    if recent_files.len() == 5 {
                        break;
                    }
                }
            }
            self.search.spotlight_recent_files = recent_files;

            let mut query_history = self.vault.session.spotlight_queries.clone();
            query_history.sort_by(|left, right| {
                frecency::score(right, now_ms)
                    .total_cmp(&frecency::score(left, now_ms))
                    .then_with(|| right.last_used_ms.cmp(&left.last_used_ms))
            });
            self.search.spotlight_recent_queries = query_history
                .into_iter()
                .map(|entry| entry.key)
                .take(5)
                .collect();
            return;
        }

        self.search.spotlight_recent_files.clear();
        self.search.spotlight_recent_queries.clear();
        self.search.spotlight_commands = crate::spotlight::commands::ranked(
            &query,
            &self.vault.session.spotlight_commands,
            now_ms,
            5,
        );

        self.search.spotlight_navigation_layout = None;
        let mut paths = self
            .vault
            .quick_open
            .query(&query, MAX_VISIBLE_RESULTS.saturating_mul(2));
        if paths.is_empty()
            && self.search.loose_search
            && !self.search.forced_raw
            && let Some(remapped) = keyboard_layout_alternative(&query)
        {
            let remapped_paths = self
                .vault
                .quick_open
                .query(&remapped, MAX_VISIBLE_RESULTS.saturating_mul(2));
            if !remapped_paths.is_empty() {
                paths = remapped_paths;
                self.search.spotlight_navigation_layout = Some(remapped);
            }
        }
        let file_history = &self.vault.session.spotlight_files;
        let mut ranked_paths = paths
            .drain(..)
            .enumerate()
            .map(|(index, item)| {
                let recent =
                    frecency::score_for_key(file_history, item.relative_path.0.as_str(), now_ms)
                        .min(120.0);
                let composite = index as f32 * 1_000.0 - recent * 10.0;
                (composite, index, item)
            })
            .collect::<Vec<_>>();
        ranked_paths.sort_by(|left, right| {
            left.0
                .total_cmp(&right.0)
                .then_with(|| left.1.cmp(&right.1))
        });
        self.search.spotlight_paths = ranked_paths
            .into_iter()
            .map(|(_, _, item)| item)
            .take(12)
            .collect();
    }

    fn refresh_global_search_fast(&mut self) {
        if self.search.mode != SearchMode::Global {
            return;
        }
        let query = self.search.query.trim();
        if query.is_empty() {
            self.search.global_paths.clear();
            self.search.spotlight_navigation_layout = None;
            return;
        }

        self.search.spotlight_navigation_layout = None;
        let mut paths = self
            .vault
            .quick_open
            .query(query, MAX_VISIBLE_RESULTS.saturating_mul(2));
        if paths.is_empty()
            && self.search.loose_search
            && !self.search.forced_raw
            && let Some(remapped) = keyboard_layout_alternative(query)
        {
            let remapped_paths = self
                .vault
                .quick_open
                .query(&remapped, MAX_VISIBLE_RESULTS.saturating_mul(2));
            if !remapped_paths.is_empty() {
                paths = remapped_paths;
                self.search.spotlight_navigation_layout = Some(remapped);
            }
        }
        self.search.global_paths = paths
            .into_iter()
            .filter(|item| item.kind == PathItemKind::Markdown)
            .take(12)
            .collect();
    }

    fn enter_spotlight_scope(&mut self, item: inkvault_core::quick_open::PathItem) {
        self.invalidate_search_dispatch();
        self.search.spotlight_scope = Some(SpotlightScope::from_path(&item));
        self.search.query.clear();
        self.search.reset_input_caret_to_end();
        self.search.selected = 0;
        self.search.spotlight_content.clear();
        self.refresh_spotlight_fast();
    }

    fn enter_current_file_spotlight_scope(&mut self) {
        let Some(file_id) = self.vault.active_file() else {
            self.show_notice("Open a note before searching the current file");
            return;
        };
        let Some(path) = self.vault.path_for_file(file_id) else {
            self.show_notice("The current note path is unavailable");
            return;
        };
        let fallback = self
            .vault
            .tree
            .node(file_id)
            .map(|node| node.name.as_str())
            .unwrap_or_else(|| path.file_name());
        let display_name = self.display_name_for_path(&path, fallback);
        self.invalidate_search_dispatch();
        self.search.spotlight_scope = Some(SpotlightScope::current_file(
            path.0.to_string(),
            display_name,
        ));
        self.search.query.clear();
        self.search.reset_input_caret_to_end();
        self.search.selected = 0;
        self.search.spotlight_commands.clear();
        self.search.spotlight_paths.clear();
        self.search.spotlight_content.clear();
        let _ = self.clear_search_highlights();
    }

    fn leave_spotlight_scope(&mut self) {
        self.invalidate_search_dispatch();
        self.search.spotlight_scope = None;
        self.search.query.clear();
        self.search.reset_input_caret_to_end();
        self.search.selected = 0;
        self.search.spotlight_content.clear();
        let _ = self.clear_search_highlights();
        self.refresh_spotlight_fast();
    }

    fn execute_spotlight_command(
        &mut self,
        command: SpotlightCommandMatch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .vault
            .session
            .touch_spotlight_command(command.spec.id, unix_now_ms())
        {
            self.mark_session_dirty();
        }
        if command.spec.action == SpotlightCommandAction::SearchCurrentFile {
            self.enter_current_file_spotlight_scope();
            cx.notify();
            return;
        }
        self.close_spotlight();
        match command.spec.action {
            SpotlightCommandAction::NewNote => self.on_new_note(&NewNote, window, cx),
            SpotlightCommandAction::NewFolder => self.on_new_folder(&NewFolder, window, cx),
            SpotlightCommandAction::SearchAll => self.on_search_all(&SearchAll, window, cx),
            SpotlightCommandAction::SearchCurrentFile => unreachable!("handled before close"),
            SpotlightCommandAction::SaveNote => self.on_save_note(&SaveNote, window, cx),
            SpotlightCommandAction::ToggleSidebar => {
                self.on_toggle_sidebar(&ToggleSidebar, window, cx)
            }
            SpotlightCommandAction::ToggleEditorFocus => {
                self.on_toggle_editor_focus(&ToggleEditorFocus, window, cx)
            }
            SpotlightCommandAction::OpenSettings => {
                self.on_open_settings(&OpenSettings, window, cx)
            }
            SpotlightCommandAction::OpenVaultManager => {
                self.on_open_vault_manager(&OpenVaultManager, window, cx)
            }
        }
    }

    fn activate_search_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.search.mode {
            SearchMode::Spotlight => {
                let Some(item) = self.search.spotlight_item_at(self.search.selected) else {
                    return;
                };
                match item {
                    SpotlightItem::Command(command) => {
                        self.execute_spotlight_command(command, window, cx);
                    }
                    SpotlightItem::Path(path) if path.kind == PathItemKind::Folder => {
                        self.enter_spotlight_scope(path);
                    }
                    SpotlightItem::Path(path) => {
                        self.search.pending_jump = None;
                        self.close_spotlight();
                        self.navigate_to_file(path.file_id, NavigationDisposition::CurrentTab);
                    }
                    SpotlightItem::Content(hit) => {
                        let file_id = self
                            .vault
                            .tree
                            .nodes
                            .iter()
                            .find(|node| node.relative_path.0.as_str() == hit.relative_path)
                            .map(|node| node.id);
                        let Some(file_id) = file_id else {
                            return;
                        };
                        if self
                            .vault
                            .session
                            .touch_spotlight_query(&self.search.query, unix_now_ms())
                        {
                            self.mark_session_dirty();
                        }
                        self.search.pending_jump = Some(PendingSearchJump {
                            relative_path: hit.relative_path,
                            terms: hit.terms,
                            range_hint: hit.match_range,
                        });
                        self.close_spotlight();
                        self.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
                    }
                    SpotlightItem::RecentQuery(query) => {
                        if self
                            .vault
                            .session
                            .touch_spotlight_query(&query, unix_now_ms())
                        {
                            self.mark_session_dirty();
                        }
                        self.invalidate_search_dispatch();
                        self.search.query = query;
                        self.search.reset_input_caret_to_end();
                        self.search.selected = 0;
                        self.search.spotlight_content.clear();
                        self.search.changed_at = Some(Instant::now());
                        self.refresh_spotlight_fast();
                    }
                }
            }
            SearchMode::Global => {
                if let Some(path) = self.search.global_paths.get(self.search.selected).cloned() {
                    self.search.pending_jump = None;
                    if self
                        .vault
                        .session
                        .touch_spotlight_query(&self.search.query, unix_now_ms())
                    {
                        self.mark_session_dirty();
                    }
                    self.navigate_to_file(path.file_id, NavigationDisposition::CurrentTab);
                    self.search.input_focused = false;
                    return;
                }

                let hit_index = self
                    .search
                    .selected
                    .saturating_sub(self.search.global_paths.len());
                let hit = self.search.global_results.get(hit_index).cloned();
                let Some(hit) = hit else {
                    self.search.pending_jump = None;
                    return;
                };
                let file_id = self
                    .vault
                    .tree
                    .nodes
                    .iter()
                    .find(|node| node.relative_path.0.as_str() == hit.relative_path)
                    .map(|node| node.id);
                self.search.pending_jump = file_id.map(|_| PendingSearchJump {
                    relative_path: hit.relative_path,
                    terms: hit.terms,
                    range_hint: hit.match_range,
                });
                if let Some(file_id) = file_id {
                    if self
                        .vault
                        .session
                        .touch_spotlight_query(&self.search.query, unix_now_ms())
                    {
                        self.mark_session_dirty();
                    }
                    self.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
                    self.search.input_focused = false;
                }
            }
            SearchMode::None => {}
        }
    }

    fn apply_pending_search_jump(&mut self, document_id: DocumentId) {
        let Some(pending) = self.search.pending_jump.clone() else {
            return;
        };
        let match_line = {
            let Some(document) = self.vault.documents.get_mut(&document_id) else {
                return;
            };
            if document.relative_path.0.as_str() != pending.relative_path {
                return;
            }
            let source = document.editor.source();
            let hinted = pending.range_hint.clone().filter(|range| {
                range.start < range.end
                    && range.end <= source.len()
                    && source.is_char_boundary(range.start)
                    && source.is_char_boundary(range.end)
                    && !snippet_highlights(&source[range.clone()], &pending.terms).is_empty()
            });
            if let Some(range) = hinted.or_else(|| locate_current_match(&source, &pending.terms)) {
                let _ = document
                    .editor
                    .select(SourceOffset(range.start), SourceOffset(range.end));
                Some(
                    source[..range.start]
                        .bytes()
                        .filter(|byte| *byte == b'\n')
                        .count(),
                )
            } else {
                let _ = document.editor.set_cursor(SourceOffset(0), false);
                None
            }
        };
        let line = match_line.unwrap_or(0);
        self.editor.reveal_line = line;
        self.editor.pending_scroll_source_line = Some(line);
        self.editor.pending_scroll_line = None;
        self.editor.invalidate_projection();
        self.reset_caret_blink();
        self.app.status_message = Some(if match_line.is_some() {
            format!("Search match: {}", pending.relative_path)
        } else {
            format!(
                "Search match changed on disk; opened {} at the start",
                pending.relative_path
            )
        });
        self.search.pending_jump = None;
    }

    fn maybe_dispatch_search(&mut self) -> bool {
        let (delay, scope) = match self.search.mode {
            SearchMode::Global => (SEARCH_DELAY, None),
            SearchMode::Spotlight => {
                if self
                    .search
                    .spotlight_scope
                    .as_ref()
                    .is_some_and(|scope| scope.kind == SpotlightScopeKind::CurrentFile)
                {
                    if !self.search.spotlight_content.is_empty() {
                        self.search.spotlight_content.clear();
                        return true;
                    }
                    return false;
                }
                if self.search.query.trim().is_empty() {
                    if !self.search.spotlight_content.is_empty() {
                        self.search.spotlight_content.clear();
                        return true;
                    }
                    return false;
                }
                let scope = self
                    .search
                    .spotlight_scope
                    .as_ref()
                    .map(|scope| match scope.kind {
                        SpotlightScopeKind::File => SearchScope::File(scope.relative_path.clone()),
                        SpotlightScopeKind::Folder => {
                            SearchScope::Folder(scope.relative_path.clone())
                        }
                        SpotlightScopeKind::CurrentFile => unreachable!(
                            "current-file highlight scope does not dispatch indexed search"
                        ),
                    });
                (SPOTLIGHT_CONTENT_DELAY, scope)
            }
            SearchMode::None => return false,
        };
        let Some(changed_at) = self.search.changed_at else {
            return false;
        };
        let forced_raw = self.search.forced_raw || !self.search.loose_search;
        if changed_at.elapsed() < delay
            || (self.search.query == self.search.last_dispatched_query
                && scope == self.search.last_dispatched_scope
                && forced_raw == self.search.last_dispatched_forced_raw)
        {
            return false;
        }

        self.search_worker.interrupt.interrupt();
        self.search.generation.0 = self.search.generation.0.wrapping_add(1);
        let request = SearchRequest {
            generation: self.search.generation,
            user_query: self.search.query.clone(),
            scope: scope.clone(),
            forced_raw,
        };
        if self.search_worker.requests.try_send(request).is_ok() {
            self.search.last_dispatched_query = self.search.query.clone();
            self.search.last_dispatched_scope = scope;
            self.search.last_dispatched_forced_raw = forced_raw;
            return true;
        }
        false
    }

    fn apply_search_result(&mut self, result: SearchWorkerResult) {
        match result {
            SearchWorkerResult::Results {
                generation,
                hits,
                interpretation,
            } if generation == self.search.generation => {
                self.search.interpretation = Some(interpretation);
                match self.search.mode {
                    SearchMode::Global => {
                        let selected_path = if self.search.selected < self.search.global_paths.len()
                        {
                            self.search
                                .global_paths
                                .get(self.search.selected)
                                .map(|item| item.relative_path.0.to_string())
                        } else {
                            self.search
                                .global_results
                                .get(
                                    self.search
                                        .selected
                                        .saturating_sub(self.search.global_paths.len()),
                                )
                                .map(|hit| hit.relative_path.clone())
                        };
                        let authoritative_paths = hits
                            .iter()
                            .map(|hit| hit.relative_path.as_str())
                            .collect::<HashSet<_>>();
                        self.search.global_paths.retain(|item| {
                            !authoritative_paths.contains(item.relative_path.0.as_str())
                        });
                        self.search.global_results = hits;
                        if let Some(selected_path) = selected_path {
                            if let Some(index) = self.search.global_paths.iter().position(|item| {
                                item.relative_path.0.as_str() == selected_path.as_str()
                            }) {
                                self.search.selected = index;
                            } else if let Some(index) =
                                self.search.global_results.iter().position(|hit| {
                                    hit.relative_path.as_str() == selected_path.as_str()
                                })
                            {
                                self.search.selected =
                                    self.search.global_paths.len().saturating_add(index);
                            } else {
                                self.search.selected = self
                                    .search
                                    .selected
                                    .min(self.current_search_len().saturating_sub(1));
                            }
                        }
                    }
                    SearchMode::Spotlight => {
                        let selected_key = self.search.spotlight_key_at(self.search.selected);
                        self.search.spotlight_content = hits;
                        self.search.restore_spotlight_selection(selected_key);
                    }
                    SearchMode::None => {}
                }
            }
            SearchWorkerResult::InvalidQuery {
                generation,
                message,
            }
            | SearchWorkerResult::Failed {
                generation,
                message,
            } if generation == self.search.generation => {
                match self.search.mode {
                    SearchMode::Spotlight => self.search.spotlight_content.clear(),
                    SearchMode::Global => self.search.global_results.clear(),
                    SearchMode::None => {}
                }
                self.app.status_message = Some(message);
            }
            SearchWorkerResult::Cancelled { .. }
            | SearchWorkerResult::Results { .. }
            | SearchWorkerResult::InvalidQuery { .. }
            | SearchWorkerResult::Failed { .. } => {}
        }
    }

    fn maybe_dispatch_search_highlights(&mut self) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return self.clear_search_highlights();
        };
        let highlight_mode = self.search.mode == SearchMode::Global
            || (self.search.mode == SearchMode::Spotlight
                && self
                    .search
                    .spotlight_scope
                    .as_ref()
                    .is_some_and(|scope| scope.kind == SpotlightScopeKind::CurrentFile));
        if !highlight_mode || self.search.query.trim().is_empty() {
            return self.clear_search_highlights();
        }
        let Some(document) = self.vault.documents.get(&document_id) else {
            return self.clear_search_highlights();
        };
        let revision = document.editor.revision();
        let query = self.search.query.trim().to_owned();
        let signature = (document_id, revision, query.clone());
        if self.search.highlight_last_request.as_ref() == Some(&signature) {
            return false;
        }

        self.search.highlight_generation = self.search.highlight_generation.wrapping_add(1).max(1);
        let request = SearchHighlightRequest {
            generation: self.search.highlight_generation,
            document_id,
            revision,
            query,
            source: Arc::<str>::from(document.editor.source()),
        };
        if self
            .search_highlight_worker
            .requests
            .try_send(request)
            .is_ok()
        {
            self.search.highlight_last_request = Some(signature);
            true
        } else {
            false
        }
    }

    fn apply_search_highlight_result(&mut self, result: SearchHighlightResult) -> bool {
        let highlight_mode = self.search.mode == SearchMode::Global
            || (self.search.mode == SearchMode::Spotlight
                && self
                    .search
                    .spotlight_scope
                    .as_ref()
                    .is_some_and(|scope| scope.kind == SpotlightScopeKind::CurrentFile));
        if result.generation != self.search.highlight_generation
            || !highlight_mode
            || self.search.query.trim() != result.query
            || self.vault.active_document != Some(result.document_id)
        {
            return false;
        }
        let Some(document) = self.vault.documents.get(&result.document_id) else {
            return false;
        };
        if document.editor.revision() != result.revision {
            return false;
        }
        self.search.highlight_document = Some(result.document_id);
        self.search.highlight_revision = Some(result.revision);
        self.search.highlight_query = result.query;
        self.search.highlight_ranges = result.ranges;
        true
    }

    fn clear_search_highlights(&mut self) -> bool {
        let changed = self.search.highlight_document.take().is_some()
            || self.search.highlight_revision.take().is_some()
            || !self.search.highlight_query.is_empty()
            || !self.search.highlight_ranges.is_empty()
            || self.search.highlight_last_request.take().is_some();
        self.search.highlight_query.clear();
        self.search.highlight_ranges = Arc::from([]);
        changed
    }

    fn open_find_in_file(&mut self, cx: &mut Context<Self>) {
        self.find.open = true;
        self.find.input_focused = true;
        self.search.input_focused = false;
        self.context_menu = None;
        self.reset_caret_blink();
        cx.notify();
    }

    fn close_find_in_file(&mut self, cx: &mut Context<Self>) {
        if !self.find.open {
            return;
        }
        self.find.open = false;
        self.find.input_focused = false;
        self.find.last_request = None;
        self.find.error = None;
        cx.notify();
    }

    fn handle_find_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => {
                self.close_find_in_file(cx);
                return;
            }
            "enter" => {
                self.navigate_find_match(!event.keystroke.modifiers.shift);
                return;
            }
            "backspace" => {
                self.find.query.pop();
            }
            _ => {
                if !event.keystroke.modifiers.platform
                    && !event.keystroke.modifiers.control
                    && !event.keystroke.modifiers.alt
                {
                    if let Some(text) = event.keystroke.key_char.as_deref() {
                        self.find.query.push_str(text);
                    }
                } else {
                    return;
                }
            }
        }
        self.find.active_index = 0;
        self.find.last_request = None;
        self.find.error = None;
    }

    fn set_find_options(&mut self, options: FindOptions, cx: &mut Context<Self>) {
        if self.find.options == options {
            return;
        }
        self.find.options = options;
        self.find.active_index = 0;
        self.find.last_request = None;
        self.find.error = None;
        cx.notify();
    }

    fn maybe_dispatch_find(&mut self) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return self.clear_find_results();
        };
        if !self.find.open || self.find.query.is_empty() {
            return self.clear_find_results();
        }
        let Some(document) = self.vault.documents.get(&document_id) else {
            return self.clear_find_results();
        };
        let revision = document.editor.revision();
        let query = self.find.query.clone();
        let options = self.find.options;
        let signature = (document_id, revision, query.clone(), options);
        if self.find.last_request.as_ref() == Some(&signature) {
            return false;
        }

        self.find.generation = self.find.generation.wrapping_add(1).max(1);
        let request = FindRequest {
            generation: self.find.generation,
            document_id,
            revision,
            query,
            options,
            source: Arc::<str>::from(document.editor.source()),
        };
        if self.find_worker.requests.try_send(request).is_ok() {
            self.find.last_request = Some(signature);
            true
        } else {
            false
        }
    }

    fn apply_find_result(&mut self, result: FindResult) -> bool {
        if result.generation != self.find.generation
            || !self.find.open
            || self.find.query != result.query
            || self.find.options != result.options
            || self.vault.active_document != Some(result.document_id)
        {
            return false;
        }
        let Some(document) = self.vault.documents.get(&result.document_id) else {
            return false;
        };
        if document.editor.revision() != result.revision {
            return false;
        }

        let cursor = document.editor.cursor_offset().0;
        self.find.document = Some(result.document_id);
        self.find.revision = Some(result.revision);
        self.find.result_query = result.query;
        self.find.result_options = result.options;
        self.find.error = result.error;
        self.find.ranges = result.ranges;
        if self.find.ranges.is_empty() {
            self.find.active_index = 0;
            return true;
        }
        self.find.active_index = self
            .find
            .ranges
            .iter()
            .position(|range| range.start.0 >= cursor)
            .unwrap_or(0);
        self.scroll_to_active_find_match();
        true
    }

    fn clear_find_results(&mut self) -> bool {
        let changed = self.find.document.take().is_some()
            || self.find.revision.take().is_some()
            || !self.find.result_query.is_empty()
            || !self.find.ranges.is_empty()
            || self.find.error.take().is_some()
            || self.find.last_request.take().is_some();
        self.find.result_query.clear();
        self.find.ranges = Arc::from([]);
        self.find.active_index = 0;
        changed
    }

    fn navigate_find_match(&mut self, forward: bool) {
        if self.find.ranges.is_empty() {
            return;
        }
        let len = self.find.ranges.len();
        self.find.active_index = if forward {
            (self.find.active_index + 1) % len
        } else if self.find.active_index == 0 {
            len - 1
        } else {
            self.find.active_index - 1
        };
        self.scroll_to_active_find_match();
    }

    fn scroll_to_active_find_match(&mut self) {
        let Some(range) = self.find.ranges.get(self.find.active_index) else {
            return;
        };
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let source = document.editor.source();
        let offset = range.start.0.min(source.len());
        let line = source[..offset]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        self.editor.pending_scroll_source_line = Some(line);
        self.editor.pending_scroll_line = None;
    }

    fn open_internal_link_at(&mut self, offset: SourceOffset, cx: &mut Context<Self>) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        let Some((current_path, target)) =
            self.vault.documents.get(&document_id).and_then(|document| {
                let source = document.editor.source();
                internal_link_at(&source, offset)
                    .map(|link| (document.relative_path.clone(), link.target))
            })
        else {
            return false;
        };

        match resolve_wikilink(&self.vault.tree, &current_path, &target) {
            LinkResolution::Resolved(file_id) => {
                self.search.pending_jump = None;
                self.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
                cx.notify();
                true
            }
            LinkResolution::Ambiguous(matches) => {
                self.show_notice(format!(
                    "Link is ambiguous: {target} ({} matching notes)",
                    matches.len()
                ));
                cx.notify();
                true
            }
            LinkResolution::Missing => {
                self.show_notice(format!("Link target not found: {target}"));
                cx.notify();
                true
            }
        }
    }

    fn on_open_link(&mut self, _: &OpenLink, _: &mut Window, cx: &mut Context<Self>) {
        let Some(offset) = self
            .vault
            .active_document
            .and_then(|id| self.vault.documents.get(&id))
            .map(|document| document.editor.cursor_offset())
        else {
            return;
        };
        if !self.open_internal_link_at(offset, cx) {
            self.show_notice("No internal link at caret");
            cx.notify();
        }
    }

    fn on_find_in_file(&mut self, _: &FindInFile, _: &mut Window, cx: &mut Context<Self>) {
        self.open_find_in_file(cx);
    }

    fn on_open_settings(&mut self, _: &OpenSettings, window: &mut Window, cx: &mut Context<Self>) {
        self.open_settings(window, cx);
    }

    fn on_open_vault_manager(
        &mut self,
        _: &OpenVaultManager,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_vault_manager(window, cx);
    }

    fn set_ui_zoom(&mut self, requested: f32, window: &mut Window, cx: &mut Context<Self>) {
        let top_line = self.editor_list.logical_scroll_top().item_ix;
        let previous = self.app.settings.ui_zoom;
        let zoom = requested.clamp(UI_ZOOM_MIN, UI_ZOOM_MAX);
        if (previous - zoom).abs() < f32::EPSILON {
            return;
        }
        self.app.settings.ui_zoom = zoom;
        window.set_rem_size(px(BASE_REM_SIZE * zoom));
        // Tree rows are fixed in rem units, so cached ListState measurements must not survive a
        // global rem-scale change. Rebuild its lightweight row geometry on the next render.
        self.tree_list.reset(0);
        self.tree_list_ids.clear();
        // Direct-pixel editor metrics and rem-based shell metrics change together. Reset the
        // virtual list so cached row heights cannot survive the scale transition.
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        self.editor_list_revision = None;
        self.editor.pending_scroll_line = Some(top_line);
        self.persist_app_settings();
        self.show_notice(format!("Zoom {}%", (zoom * 100.0).round() as u32));
        cx.notify();
    }

    fn on_zoom_in(&mut self, _: &ZoomIn, window: &mut Window, cx: &mut Context<Self>) {
        self.set_ui_zoom(self.app.settings.ui_zoom + UI_ZOOM_STEP, window, cx);
    }

    fn on_zoom_out(&mut self, _: &ZoomOut, window: &mut Window, cx: &mut Context<Self>) {
        self.set_ui_zoom(self.app.settings.ui_zoom - UI_ZOOM_STEP, window, cx);
    }

    fn on_zoom_reset(&mut self, _: &ZoomReset, window: &mut Window, cx: &mut Context<Self>) {
        self.set_ui_zoom(1.0, window, cx);
    }

    fn toggle_reading_mode(&mut self, cx: &mut Context<Self>) {
        // Reading mode can collapse several physical source lines into one visual paragraph.
        // Preserve a physical source-line anchor, not the current visual item index, so toggling
        // presentation cannot teleport the document.
        let top_line = self.editor_list.logical_scroll_top().item_ix;
        let top_source_line = self.editor.source_line_for_block_index(top_line);
        self.app.settings.reading_mode = !self.app.settings.reading_mode;
        self.mouse_selection_anchor = None;
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        self.editor.pending_scroll_source_line = Some(top_source_line);
        self.editor.pending_scroll_line = None;
        self.persist_app_settings();
        self.show_notice(if self.app.settings.reading_mode {
            "Reading mode enabled"
        } else {
            "Reading mode disabled"
        });
        cx.notify();
    }

    fn toggle_show_markdown_source(&mut self, cx: &mut Context<Self>) {
        let top_line = self.editor_list.logical_scroll_top().item_ix;
        let top_source_line = self.editor.source_line_for_block_index(top_line);
        self.app.settings.show_markdown_source = !self.app.settings.show_markdown_source;
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        self.editor_list_revision = None;
        self.editor.pending_scroll_source_line = Some(top_source_line);
        self.editor.pending_scroll_line = None;
        self.persist_app_settings();
        self.show_notice(if self.app.settings.show_markdown_source {
            "Markdown source markers always visible"
        } else {
            "Markdown source markers follow the caret"
        });
        cx.notify();
    }

    fn toggle_editor_width_mode(&mut self, cx: &mut Context<Self>) {
        let top_line = self.editor_list.logical_scroll_top().item_ix;
        self.app.settings.limit_editor_width = !self.app.settings.limit_editor_width;
        self.editor_list_document = None;
        self.editor_list_revision = None;
        self.editor.pending_scroll_line = Some(top_line);
        self.persist_app_settings();
        self.show_notice(if self.app.settings.limit_editor_width {
            "Editor width limited to 83 columns"
        } else {
            "Editor uses full available width"
        });
        cx.notify();
    }

    fn editor_is_read_only(&self) -> bool {
        self.editor_is_historical_preview() || self.app.settings.reading_mode
    }

    fn keystroke_attempts_edit(event: &KeyDownEvent) -> bool {
        matches!(
            event.keystroke.key.as_str(),
            "backspace" | "delete" | "enter" | "tab"
        ) || (!event.keystroke.modifiers.platform
            && !event.keystroke.modifiers.control
            && !event.keystroke.modifiers.alt
            && event
                .keystroke
                .key_char
                .as_deref()
                .is_some_and(|text| !text.is_empty()))
    }

    fn show_read_only_edit_notice(&mut self) {
        let message = if self.editor_is_historical_preview() {
            "Git history preview is read-only. Press Cancel before editing."
        } else {
            "Reading mode is read-only. Disable Reading mode before editing."
        };
        self.show_notice(message);
    }

    fn step_git_history_preview(&mut self, down: bool, cx: &mut Context<Self>) -> bool {
        if !self.git.history_open || self.git.history_entries.is_empty() {
            return false;
        }
        let current_oid = self.git.preview_loading_oid.as_deref().or_else(|| {
            self.git
                .preview
                .as_ref()
                .map(|preview| preview.commit_oid.as_str())
        });
        let current = current_oid.and_then(|oid| {
            self.git
                .history_entries
                .iter()
                .position(|entry| entry.oid == oid)
        });
        let next = match current {
            Some(index) if down => (index + 1).min(self.git.history_entries.len() - 1),
            Some(index) => index.saturating_sub(1),
            None => 0,
        };
        self.git_history_list.scroll_to(ListOffset {
            item_ix: next,
            offset_in_item: px(0.0),
        });
        let oid = self.git.history_entries[next].oid.clone();
        self.request_git_preview(oid, false, cx);
        true
    }

    fn reset_minimap_for_navigation(&mut self) {
        self.minimap_generation = self.minimap_generation.wrapping_add(1).max(1);
        self.minimap_observed_signature = None;
        self.minimap_dispatched_signature = None;
        self.minimap_snapshot = None;
        self.minimap_drag_active = false;
        self.minimap_dispatch_due =
            (!matches!(self.app.settings.minimap_mode, MinimapMode::Off)).then(Instant::now);
    }

    fn apply_minimap_result(&mut self, result: crate::minimap::MinimapResult) -> bool {
        if result.generation != self.minimap_generation
            || matches!(self.app.settings.minimap_mode, MinimapMode::Off)
            || self.editor_is_historical_preview()
        {
            return false;
        }
        let snapshot = result.snapshot;
        let current_matches =
            self.vault
                .documents
                .get(&snapshot.document_id)
                .is_some_and(|document| {
                    self.vault.active_document == Some(snapshot.document_id)
                        && document.editor.revision() == snapshot.revision
                        && self.minimap_effective_max_columns() == usize::from(snapshot.max_columns)
                });
        if !current_matches {
            return false;
        }
        self.minimap_snapshot = Some(snapshot);
        true
    }

    fn maybe_dispatch_minimap(&mut self) -> bool {
        // Focus mode intentionally owns the full editor width. Do not keep rasterizing a hidden
        // minimap in the background; when focus exits, the observed document signature below
        // will naturally schedule a refresh if the document changed while the overview was hidden.
        if self.editor_focus_mode_active() {
            return false;
        }
        if matches!(self.app.settings.minimap_mode, MinimapMode::Off)
            || self.editor_is_historical_preview()
        {
            let changed = self.minimap_snapshot.take().is_some()
                || self.minimap_dispatch_due.take().is_some()
                || self.minimap_observed_signature.take().is_some()
                || self.minimap_dispatched_signature.take().is_some();
            return changed;
        }
        let Some(document_id) = self.vault.active_document else {
            return self.minimap_snapshot.take().is_some();
        };
        let Some(revision) = self
            .vault
            .documents
            .get(&document_id)
            .map(|document| document.editor.revision())
        else {
            return false;
        };
        let signature = (document_id, revision, self.minimap_effective_max_columns());
        if self.minimap_observed_signature != Some(signature) {
            let document_changed = self
                .minimap_observed_signature
                .is_none_or(|(observed_document, _, _)| observed_document != document_id);
            self.minimap_observed_signature = Some(signature);
            if document_changed {
                self.minimap_snapshot = None;
                self.minimap_dispatch_due = Some(Instant::now());
            } else if self.minimap_dispatch_due.is_none() {
                self.minimap_dispatch_due = Some(Instant::now() + MINIMAP_UPDATE_DELAY);
            }
        }
        let Some(due) = self.minimap_dispatch_due else {
            return false;
        };
        if Instant::now() < due {
            return false;
        }
        if self.minimap_dispatched_signature == Some(signature) {
            self.minimap_dispatch_due = None;
            return false;
        }

        let Some(document) = self.vault.documents.get(&document_id) else {
            self.minimap_dispatch_due = Some(Instant::now() + MINIMAP_RETRY_DELAY);
            return false;
        };
        if document.editor.revision() != signature.1 {
            self.minimap_dispatch_due = Some(Instant::now() + MINIMAP_RETRY_DELAY);
            return false;
        }
        let source = self
            .editor
            .source_snapshot(document_id, signature.1, || document.editor.source());
        let generation = self.minimap_generation.wrapping_add(1).max(1);
        let request = MinimapRequest {
            generation,
            document_id,
            revision: signature.1,
            source,
            max_columns: signature.2,
        };
        if self.minimap_worker.requests.try_send(request).is_ok() {
            self.minimap_generation = generation;
            self.minimap_dispatched_signature = Some(signature);
            self.minimap_dispatch_due = None;
            true
        } else {
            self.minimap_dispatch_due = Some(Instant::now() + MINIMAP_RETRY_DELAY);
            false
        }
    }

    fn minimap_effective_max_columns(&self) -> usize {
        self.app
            .settings
            .minimap_max_columns
            .min(EDITOR_READABLE_COLUMNS as usize)
            .max(16)
    }

    fn minimap_should_reserve(&self) -> bool {
        if self.editor_focus_mode_active() || self.editor_is_historical_preview() {
            return false;
        }
        match self.app.settings.minimap_mode {
            MinimapMode::Off => false,
            MinimapMode::Always => self.vault.active_document.is_some(),
            MinimapMode::Auto => {
                self.editor
                    .current_projection()
                    .is_some_and(|map| map.source_line_count as u32 > MINIMAP_AUTO_LINE_THRESHOLD)
                    || self.minimap_snapshot.as_ref().is_some_and(|snapshot| {
                        snapshot.source_line_count > MINIMAP_AUTO_LINE_THRESHOLD
                    })
            }
        }
    }

    fn minimap_viewport_rows(&self, map: &DisplayMap) -> (f32, f32) {
        let Some(snapshot) = self.minimap_snapshot.as_ref() else {
            return (0.0, 1.0);
        };
        if map.blocks.is_empty() {
            return (0.0, snapshot.visual_row_count.max(1) as f32);
        }

        let viewport_height = f32::from(self.editor_list.viewport_bounds().size.height);
        if viewport_height <= 0.5 {
            return (0.0, 1.0);
        }
        // The minimap thumb must use the same stable source-line scroll authority as the editor
        // scrollbar. Reading incrementally materialized virtual-row bounds here made the start row
        // depend on which rows GPUI happened to measure this frame; while scrolling upward those
        // measurements arrive/disappear and the thumb visibly jumps.
        let (total_source_units, visible_source_units, top_source_units) =
            self.editor_scrollbar_units(viewport_height, map.blocks.len());
        let total_visual = snapshot.visual_row_count.max(1) as f32;
        let start = crate::ui::minimap::visual_row_for_source_units(
            snapshot,
            total_source_units,
            top_source_units,
        )
        .clamp(0.0, total_visual);
        let span = crate::ui::minimap::stable_viewport_visual_span(
            snapshot,
            total_source_units,
            visible_source_units,
            top_source_units,
        );
        let end = (start + span).clamp(start, total_visual);
        (start, end.max((start + 1.0).min(total_visual)))
    }

    fn scroll_editor_to_minimap_ratio(&mut self, ratio: f32, cx: &mut Context<Self>) {
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        if self.editor_is_historical_preview() {
            return;
        }
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let revision = document.editor.revision();
        let source = self
            .editor
            .source_snapshot(document_id, revision, || document.editor.source());
        let reveal_cursor =
            (!self.app.settings.reading_mode).then(|| document.editor.cursor_offset());
        let reveal_line = if self.app.settings.reading_mode {
            usize::MAX
        } else {
            self.editor.reveal_line
        };
        let language = self.document_language_for_path(&document.relative_path);
        let reveal_spans = if language.is_markdown() {
            reveal_cursor
                .map(|cursor| inline_reveal_spans_at(&source, reveal_line, cursor))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let map = self.editor.projection_for_language(
            document_id,
            revision,
            &source,
            reveal_line,
            reveal_cursor,
            self.app.settings.reading_mode,
            self.app.settings.show_markdown_source,
            &language,
        );
        if map.blocks.is_empty() {
            return;
        }
        self.sync_editor_list(document_id, revision, map.blocks.len(), &reveal_spans);
        let total_lines = source.bytes().filter(|byte| *byte == b'\n').count() + 1;
        let target_line = self.minimap_snapshot.as_ref().map_or_else(
            || ((total_lines.saturating_sub(1) as f32) * ratio.clamp(0.0, 1.0)).round() as usize,
            |snapshot| {
                let visual_row = self
                    .minimap_texture_cache
                    .borrow()
                    .visual_row_for_pointer(ratio, snapshot);
                snapshot.source_line_for_visual_row(visual_row)
            },
        );
        let item_ix = map
            .block_index_for_source_line(target_line)
            .unwrap_or(0)
            .min(map.blocks.len().saturating_sub(1));
        self.editor_list.scroll_to(ListOffset {
            item_ix,
            offset_in_item: px(0.0),
        });
        self.editor.top_visible_line = item_ix;
        self.editor.scrolled_from_top = item_ix > 0;
        cx.notify();
    }

    fn scroll_editor_from_minimap_wheel(
        &mut self,
        event: &ScrollWheelEvent,
        cx: &mut Context<Self>,
    ) {
        if self.vault.active_document.is_none() || self.editor_is_historical_preview() {
            return;
        }
        let delta = event.delta.pixel_delta(px(MINIMAP_WHEEL_LINE_PX));
        let distance = minimap_wheel_scroll_distance(f32::from(delta.y));
        if distance.abs() <= 0.5 {
            return;
        }
        self.disable_read_aloud_follow_for_manual_scroll();
        self.editor_list.scroll_by(px(distance));
        let top = self.editor_list.logical_scroll_top();
        self.editor.top_visible_line = top.item_ix;
        self.editor.scrolled_from_top =
            top.item_ix > 0 || f32::from(top.offset_in_item).abs() > 0.5;
        cx.notify();
    }

    fn begin_minimap_drag(&mut self, pointer_y: f32, cx: &mut Context<Self>) {
        if !self.minimap_should_reserve() {
            return;
        }
        self.disable_read_aloud_follow_for_manual_scroll();
        self.minimap_drag_active = true;
        self.update_minimap_pointer(pointer_y, cx);
    }

    fn update_minimap_pointer(&mut self, pointer_y: f32, cx: &mut Context<Self>) {
        let bounds = self.editor_list.viewport_bounds();
        let height = f32::from(bounds.size.height);
        if height <= 1.0 {
            return;
        }
        let ratio = ((pointer_y - f32::from(bounds.origin.y)) / height).clamp(0.0, 1.0);
        self.scroll_editor_to_minimap_ratio(ratio, cx);
    }

    fn update_minimap_drag(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if !self.minimap_drag_active {
            return;
        }
        if event.pressed_button != Some(MouseButton::Left) {
            self.end_minimap_drag(cx);
            return;
        }
        self.update_minimap_pointer(f32::from(event.position.y), cx);
    }

    fn end_minimap_drag(&mut self, cx: &mut Context<Self>) {
        if self.minimap_drag_active {
            self.minimap_drag_active = false;
            cx.notify();
        }
    }

    fn editor_is_historical_preview(&self) -> bool {
        self.git.preview.as_ref().is_some_and(|preview| {
            self.vault.active_document == Some(preview.document_id)
                && self
                    .vault
                    .documents
                    .get(&preview.document_id)
                    .is_some_and(|document| document.relative_path.0.as_str() == preview.path)
        })
    }

    fn current_editor_top_source_line(&self, document_id: DocumentId) -> usize {
        // A snapshot switch installs a physical-line scroll anchor that is consumed by the next
        // editor render. If the user switches snapshots again before that render, preserve the
        // pending anchor instead of sampling stale ListState geometry from the previous snapshot.
        if let Some(source_line) = self.editor.pending_scroll_source_line {
            return source_line;
        }
        let top_block = if self.editor_list_document == Some(document_id) {
            self.editor_list.logical_scroll_top().item_ix
        } else {
            self.editor.top_visible_line
        };
        self.editor.source_line_for_block_index(top_block)
    }

    fn close_git_preview(&mut self) -> bool {
        let source_line = self
            .vault
            .active_document
            .map(|document_id| self.current_editor_top_source_line(document_id));
        let changed = self.git.preview.take().is_some()
            || self.git.preview_loading_oid.take().is_some()
            || self.git.restore_after_preview.take().is_some();
        if changed {
            let generation = self.git.next_generation();
            self.git.preview_generation = generation;
            self.editor.invalidate_projection();
            self.editor_list_document = None;
            self.mouse_selection_anchor = None;
            self.editor.pending_scroll_source_line = source_line;
            self.editor.pending_scroll_line = None;
        }
        self.git.preview_source_line_anchor = None;
        changed
    }

    fn reset_git_view_for_navigation(&mut self) {
        self.close_git_preview();
        let generation = self.git.next_generation();
        self.git.status_generation = generation;
        self.git.history_generation = generation;
        self.git.preview_generation = generation;
        self.git.active_status = None;
        self.git.last_status_signature = None;
        self.git.status_refresh_due =
            matches!(self.git.repo_state, GitRepoState::Ready).then(Instant::now);
        self.git.history_open = false;
        self.git.history_loading = false;
        self.git.history_for_document = None;
        self.git.history_for_path = None;
        self.git.history_entries = Arc::from([]);
        self.git.preview_loading_oid = None;
        self.git.restore_after_preview = None;
        self.git.preview_source_line_anchor = None;
    }

    fn schedule_git_status_refresh(&mut self) {
        if matches!(self.git.repo_state, GitRepoState::Ready) {
            self.git.last_status_signature = None;
            self.git.status_refresh_due = Some(Instant::now() + GIT_STATUS_DELAY);
        }
    }

    fn maybe_dispatch_git_status(&mut self) -> bool {
        if !matches!(self.git.repo_state, GitRepoState::Ready)
            || self.git.operation_in_flight
            || self.editor_is_historical_preview()
        {
            return false;
        }
        if self
            .git
            .status_refresh_due
            .is_some_and(|due| Instant::now() < due)
        {
            return false;
        }
        let Some(document_id) = self.vault.active_document else {
            self.git.active_status = None;
            self.git.last_status_signature = None;
            return false;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return false;
        };
        if !matches!(document.disk.save_state, SaveState::Clean) {
            return false;
        }
        let revision = document.editor.revision();
        let path = document.relative_path.0.to_string();
        let signature = (document_id, revision, path.clone());
        if self.git.last_status_signature.as_ref() == Some(&signature)
            && self.git.status_refresh_due.is_none()
        {
            return false;
        }
        let generation = self.git.next_generation();
        let request = GitRequest::StatusFile {
            generation,
            document_id,
            path,
            document_revision: revision,
        };
        if self.git_worker.requests.try_send(request).is_ok() {
            self.git.status_generation = generation;
            self.git.last_status_signature = Some(signature);
            self.git.status_refresh_due = None;
            true
        } else {
            false
        }
    }

    fn apply_git_result(&mut self, result: GitResult, cx: &mut Context<Self>) {
        match result {
            GitResult::RepoState { generation, state } => {
                if generation != self.git.repo_generation {
                    return;
                }
                self.git.operation_in_flight = false;
                self.git.repo_state = state.clone();
                self.git.error = match &state {
                    GitRepoState::Error(message) | GitRepoState::Unavailable(message) => {
                        Some(message.clone())
                    }
                    _ => None,
                };
                self.git.clear_file_state();
                if matches!(state, GitRepoState::Ready) {
                    self.git.status_refresh_due = Some(Instant::now());
                    self.show_notice("Git repository ready");
                }
            }
            GitResult::Status {
                generation,
                document_id,
                path,
                document_revision,
                status,
            } => {
                if generation != self.git.status_generation {
                    return;
                }
                let current_matches = self.vault.active_document == Some(document_id)
                    && self
                        .vault
                        .documents
                        .get(&document_id)
                        .is_some_and(|document| {
                            document.relative_path.0.as_str() == path
                                && document.editor.revision() == document_revision
                                && matches!(document.disk.save_state, SaveState::Clean)
                        });
                if !current_matches {
                    return;
                }
                match status {
                    Ok(status) => {
                        self.git.error = None;
                        self.git.active_status = Some(ActiveGitFileStatus {
                            document_id,
                            path,
                            document_revision,
                            status,
                        });
                    }
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.app.status_message = Some(format!("Git status: {message}"));
                    }
                }
            }
            GitResult::Commit {
                generation,
                document_id,
                path,
                expected_revision,
                status,
            } => {
                if generation != self.git.operation_generation {
                    return;
                }
                self.git.operation_in_flight = false;
                self.git.pending_commit = None;
                match status {
                    Ok(status) => {
                        let still_same_revision = self
                            .vault
                            .documents
                            .get(&document_id)
                            .is_some_and(|document| {
                                document.relative_path.0.as_str() == path
                                    && document.editor.revision() == expected_revision
                                    && matches!(document.disk.save_state, SaveState::Clean)
                            });
                        if still_same_revision && self.vault.active_document == Some(document_id) {
                            self.git.active_status = Some(ActiveGitFileStatus {
                                document_id,
                                path: path.clone(),
                                document_revision: expected_revision,
                                status,
                            });
                        } else {
                            self.schedule_git_status_refresh();
                        }
                        self.git.history_cache.remove(&path);
                        self.show_notice("Committed active note to Git");
                        if self.git.history_open && self.vault.active_document == Some(document_id)
                        {
                            self.request_git_history(cx);
                        }
                    }
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.app.status_message = Some(format!("Git commit failed: {message}"));
                        self.show_notice("Git commit failed");
                    }
                }
            }
            GitResult::History {
                generation,
                document_id,
                path,
                entries,
            } => {
                let current_matches = self.vault.active_document == Some(document_id)
                    && self
                        .vault
                        .documents
                        .get(&document_id)
                        .is_some_and(|document| document.relative_path.0.as_str() == path);
                if generation != self.git.history_generation || !current_matches {
                    return;
                }
                self.git.history_loading = false;
                match entries {
                    Ok(entries) => {
                        self.git.error = None;
                        let entries: Arc<[crate::git::GitHistoryEntry]> = entries.into();
                        self.git.history_cache.insert(path.clone(), entries.clone());
                        self.git.history_entries = entries;
                        self.git.history_for_document = Some(document_id);
                        self.git.history_for_path = Some(path);
                        if self.git_history_list.item_count() != self.git.history_entries.len() {
                            self.git_history_list.reset(self.git.history_entries.len());
                        }
                    }
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.app.status_message = Some(format!("Git history: {message}"));
                    }
                }
            }
            GitResult::HistoricalFile {
                generation,
                document_id,
                path,
                commit_oid,
                source,
            } => {
                let current_matches = self.vault.active_document == Some(document_id)
                    && self
                        .vault
                        .documents
                        .get(&document_id)
                        .is_some_and(|document| document.relative_path.0.as_str() == path);
                if generation != self.git.preview_generation || !current_matches {
                    return;
                }
                self.git.preview_loading_oid = None;
                match source {
                    Ok(source) => {
                        let restore_now =
                            self.git.restore_after_preview.as_deref() == Some(commit_oid.as_str());
                        let committed_at = self
                            .git
                            .history_entries
                            .iter()
                            .find(|entry| entry.oid == commit_oid)
                            .map(|entry| entry.committed_at.clone());
                        self.git.preview = Some(HistoricalPreview {
                            document_id,
                            path,
                            commit_oid: commit_oid.clone(),
                            committed_at,
                            source: Arc::<str>::from(source),
                        });
                        let source_line_anchor = self.git.preview_source_line_anchor.take();
                        self.editor.invalidate_projection();
                        self.editor_list_document = None;
                        self.editor.pending_scroll_source_line = source_line_anchor;
                        self.editor.pending_scroll_line = None;
                        if restore_now {
                            self.git.preview_source_line_anchor = source_line_anchor;
                            self.git.restore_after_preview = None;
                            self.restore_git_preview(cx);
                        }
                    }
                    Err(message) => {
                        self.git.restore_after_preview = None;
                        self.git.error = Some(message.clone());
                        self.app.status_message = Some(format!("Git preview: {message}"));
                    }
                }
            }
            GitResult::HasHistory {
                generation,
                path,
                has_history,
            } => {
                let Some(pending) = self.pending_git_rename.as_ref() else {
                    return;
                };
                if generation != pending.generation || path != pending.from.0.as_str() {
                    return;
                }
                match has_history {
                    Ok(true) => {
                        if let Some(pending) = self.pending_git_rename.as_mut() {
                            pending.checking = false;
                        }
                        self.git.error = None;
                        self.app.status_message =
                            Some("Git history found; choose how to rename the file".into());
                    }
                    Ok(false) => {
                        let pending = self
                            .pending_git_rename
                            .take()
                            .expect("Git rename preflight matched pending state");
                        self.git.error = None;
                        self.begin_file_operation(FileOperationKind::Rename {
                            from: pending.from,
                            new_stem: pending.new_stem,
                        });
                    }
                    Err(message) => {
                        let pending = self
                            .pending_git_rename
                            .take()
                            .expect("Git rename preflight matched pending state");
                        self.restore_git_rename_edit(pending);
                        self.git.error = Some(message.clone());
                        self.app.status_message =
                            Some(format!("Git history check failed: {message}"));
                        self.show_notice(
                            "Git history could not be checked; rename was not started",
                        );
                    }
                }
            }
            GitResult::RenameFile {
                generation,
                from,
                to,
                result,
            } => {
                let Some(in_flight) = self.git_rename_in_flight.as_ref() else {
                    return;
                };
                if generation != in_flight.generation
                    || from != in_flight.from.0.as_str()
                    || to != in_flight.to.0.as_str()
                {
                    return;
                }
                let in_flight = self
                    .git_rename_in_flight
                    .take()
                    .expect("Git rename result matched in-flight state");
                self.git.operation_in_flight = false;
                match result {
                    Ok(()) => {
                        self.git.error = None;
                        self.git.active_status = None;
                        self.git.last_status_signature = None;
                        self.git.history_cache.remove(in_flight.from.0.as_str());
                        self.git.history_cache.remove(in_flight.to.0.as_str());
                        self.git.history_entries = Arc::from([]);
                        self.git.history_for_document = None;
                        self.git.history_for_path = None;
                        self.git_history_list.reset(0);
                        self.schedule_git_status_refresh();

                        let root = self.vault.root.clone();
                        let tx = self.events_tx.clone();
                        thread::spawn(move || {
                            match full_reconcile_after_rename(
                                &root,
                                &in_flight.baseline,
                                &in_flight.from,
                                &in_flight.to,
                            ) {
                                Ok((tree, deltas)) => {
                                    let _ = tx
                                        .send_blocking(AppEvent::VaultReconciled { tree, deltas });
                                    let _ = tx.send_blocking(AppEvent::OperationSucceeded {
                                        message: format!(
                                            "Renamed to {} and committed the rename to Git",
                                            in_flight.to.file_name()
                                        ),
                                    });
                                }
                                Err(error) => {
                                    let _ = tx.send_blocking(AppEvent::OperationFailed {
                                        message: format!(
                                            "Git rename was committed, but vault refresh failed: {error}"
                                        ),
                                    });
                                }
                            }
                        });
                    }
                    Err(message) => {
                        self.git.error = Some(message.clone());
                        self.app.status_message = Some(format!("Git rename failed: {message}"));
                        self.show_notice("Git rename failed; reconciling the vault state");

                        // The Git command attempts to roll `git mv` back if its commit fails.
                        // Reconcile after that serialized command settles, while keeping the
                        // expected rename echo alive until OperationFailed clears it. This covers
                        // both successful rollback and the actionable partial-failure case.
                        let root = self.vault.root.clone();
                        let tx = self.events_tx.clone();
                        thread::spawn(move || match full_reconcile(&root, &in_flight.baseline) {
                            Ok((tree, deltas)) => {
                                let _ =
                                    tx.send_blocking(AppEvent::VaultReconciled { tree, deltas });
                                let _ = tx.send_blocking(AppEvent::OperationFailed {
                                    message: format!("Git rename failed: {message}"),
                                });
                            }
                            Err(error) => {
                                let _ = tx.send_blocking(AppEvent::OperationFailed {
                                    message: format!(
                                        "Git rename failed: {message}. Vault refresh also failed: {error}"
                                    ),
                                });
                            }
                        });
                    }
                }
            }
        }
    }

    fn initialize_git_repo(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.git.repo_state, GitRepoState::NotRepository)
            || self.git.operation_in_flight
        {
            return;
        }
        let generation = self.git.next_generation();
        self.git.repo_generation = generation;
        self.git.operation_in_flight = true;
        self.git.repo_state = GitRepoState::Probing;
        if self
            .git_worker
            .requests
            .try_send(GitRequest::InitRepo { generation })
            .is_err()
        {
            self.git.operation_in_flight = false;
            self.git.repo_state = GitRepoState::NotRepository;
            self.app.status_message = Some("Git worker is busy; try again".into());
        }
        cx.notify();
    }

    fn restore_git_rename_edit(&mut self, pending: PendingGitRenameDecision) {
        if self.vault.tree.by_path(&pending.from).is_none() {
            return;
        }
        let cursor = pending.new_stem.len();
        self.rename_edit = Some(RenameEdit {
            file_id: pending.file_id,
            relative_path: pending.from,
            original_value: pending.original_value,
            value: pending.new_stem,
            cursor,
            selection_anchor: None,
            surface: pending.surface,
        });
    }

    fn dispatch_git_commit(&mut self, pending: PendingGitCommit, cx: &mut Context<Self>) {
        let generation = self.git.next_generation();
        let file_name = pending
            .path
            .rsplit('/')
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("note.md");
        let request = GitRequest::CommitFile {
            generation,
            document_id: pending.document_id,
            path: pending.path.clone(),
            expected_revision: pending.expected_revision,
            message: file_name.to_owned(),
        };
        if self.git_worker.requests.try_send(request).is_ok() {
            self.git.operation_generation = generation;
            self.git.operation_in_flight = true;
            self.git.pending_commit = None;
            self.app.status_message = Some("Committing active note…".into());
        } else {
            self.git.pending_commit = None;
            self.app.status_message = Some("Git worker is busy; try commit again".into());
        }
        cx.notify();
    }

    fn request_git_commit(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.git.repo_state, GitRepoState::Ready)
            || self.git.operation_in_flight
            || self.editor_is_historical_preview()
        {
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let status_changed = self.git.active_status.as_ref().is_some_and(|active| {
            active.document_id == document_id
                && active.path == document.relative_path.0.as_str()
                && active.document_revision == document.editor.revision()
                && active.status.changed
        });
        if !status_changed && matches!(document.disk.save_state, SaveState::Clean) {
            self.show_notice("No Git changes for the active note");
            cx.notify();
            return;
        }
        if matches!(
            document.disk.save_state,
            SaveState::Conflict { .. } | SaveState::Missing { .. } | SaveState::Error { .. }
        ) {
            self.show_notice("Resolve the note save state before committing");
            cx.notify();
            return;
        }
        let pending = PendingGitCommit {
            document_id,
            path: document.relative_path.0.to_string(),
            expected_revision: document.editor.revision(),
        };
        if matches!(document.disk.save_state, SaveState::Clean)
            && !self.editor.save_in_flight.contains_key(&document_id)
        {
            self.dispatch_git_commit(pending, cx);
            return;
        }
        self.git.pending_commit = Some(pending);
        self.app.status_message = Some("Saving the active note before Git commit…".into());
        if !self.editor.save_in_flight.contains_key(&document_id)
            && !self.queue_save(document_id, SaveIntent::Explicit, None)
        {
            self.git.pending_commit = None;
            self.app.status_message = Some("Could not queue the note save before commit".into());
        }
        cx.notify();
    }

    fn advance_pending_git_commit(&mut self, document_id: DocumentId, cx: &mut Context<Self>) {
        let Some(pending) = self.git.pending_commit.clone() else {
            return;
        };
        if pending.document_id != document_id {
            return;
        }
        let ready = self
            .vault
            .documents
            .get(&document_id)
            .is_some_and(|document| {
                document.relative_path.0.as_str() == pending.path
                    && document.editor.revision() == pending.expected_revision
                    && matches!(document.disk.save_state, SaveState::Clean)
            });
        if ready {
            self.dispatch_git_commit(pending, cx);
        } else {
            self.git.pending_commit = None;
            self.show_notice("New edits arrived; press Commit again when ready");
        }
    }

    fn request_git_history(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let generation = self.git.next_generation();
        let path = document.relative_path.0.to_string();
        let request = GitRequest::HistoryFile {
            generation,
            document_id,
            path: path.clone(),
            limit: GIT_HISTORY_LIMIT,
        };
        if self.git_worker.requests.try_send(request).is_ok() {
            let same_scope = self.git.history_for_document == Some(document_id)
                && self.git.history_for_path.as_deref() == Some(path.as_str());
            self.git.history_generation = generation;
            self.git.history_loading = true;
            self.git.history_for_document = Some(document_id);
            self.git.history_for_path = Some(path.clone());
            if let Some(cached) = self.git.history_cache.get(&path) {
                self.git.history_entries = cached.clone();
                if !same_scope
                    || self.git_history_list.item_count() != self.git.history_entries.len()
                {
                    self.git_history_list.reset(self.git.history_entries.len());
                }
            } else if !same_scope {
                self.git.history_entries = Arc::from([]);
                self.git_history_list.reset(0);
            }
        } else {
            self.git.history_loading = false;
            self.app.status_message =
                Some("Git worker is busy; history will not refresh yet".into());
        }
        cx.notify();
    }

    fn toggle_git_history(&mut self, cx: &mut Context<Self>) {
        if self.git.history_open {
            self.git.history_open = false;
            self.close_git_preview();
        } else {
            self.git.history_open = true;
            self.request_git_history(cx);
        }
        cx.notify();
    }

    fn request_git_preview(
        &mut self,
        commit_oid: String,
        restore_after_load: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        self.git.preview_source_line_anchor =
            Some(self.current_editor_top_source_line(document_id));
        if restore_after_load
            && self.git.preview.as_ref().is_some_and(|preview| {
                preview.document_id == document_id
                    && preview.path == document.relative_path.0.as_str()
                    && preview.commit_oid == commit_oid
            })
        {
            self.restore_git_preview(cx);
            return;
        }
        let generation = self.git.next_generation();
        let current_path = document.relative_path.0.to_string();
        let historical_path = self
            .git
            .history_entries
            .iter()
            .find(|entry| entry.oid == commit_oid)
            .map(|entry| entry.historical_path.clone())
            .filter(|path| !path.is_empty())
            .unwrap_or_else(|| current_path.clone());
        let request = GitRequest::ReadHistoricalFile {
            generation,
            document_id,
            path: current_path,
            historical_path,
            commit_oid: commit_oid.clone(),
        };
        if self.git_worker.requests.try_send(request).is_ok() {
            self.git.preview_generation = generation;
            self.git.preview_loading_oid = Some(commit_oid.clone());
            self.git.restore_after_preview = restore_after_load.then_some(commit_oid);
        } else {
            self.app.status_message =
                Some("Git worker is busy; preview could not be loaded".into());
        }
        cx.notify();
    }

    fn restore_git_preview(&mut self, cx: &mut Context<Self>) {
        let source_line_anchor = self.git.preview_source_line_anchor.take().or_else(|| {
            self.vault
                .active_document
                .map(|document_id| self.current_editor_top_source_line(document_id))
        });
        let Some(preview) = self.git.preview.take() else {
            return;
        };
        let current_matches = self.vault.active_document == Some(preview.document_id)
            && self
                .vault
                .documents
                .get(&preview.document_id)
                .is_some_and(|document| document.relative_path.0.as_str() == preview.path);
        if !current_matches {
            return;
        }
        let restored_at = preview
            .committed_at
            .as_deref()
            .map(git_history_date_label)
            .unwrap_or_else(|| "unknown date".to_owned());
        let Some(document) = self.vault.documents.get_mut(&preview.document_id) else {
            return;
        };
        match document.editor.replace_all_as_transaction(&preview.source) {
            Ok(_) => {
                document.mark_edited();
                self.editor
                    .dirty_since
                    .insert(preview.document_id, Instant::now());
                self.editor.invalidate_projection();
                self.editor_list_document = None;
                self.editor.pending_scroll_source_line = source_line_anchor;
                self.editor.pending_scroll_line = None;
                self.sync_reveal_to_active_cursor();
                self.git.last_status_signature = None;
                self.git.active_status = None;
                self.git.history_open = false;
                self.git.history_loading = false;
                self.git.history_for_document = None;
                self.git.history_for_path = None;
                self.git.preview_loading_oid = None;
                self.git.restore_after_preview = None;
                let generation = self.git.next_generation();
                self.git.preview_generation = generation;
                self.show_notice(format!(
                    "Restored Git version from {restored_at}; not committed"
                ));
            }
            Err(error) => {
                self.git.preview = Some(preview);
                self.app.status_message = Some(format!("Could not restore Git revision: {error}"));
            }
        }
        cx.notify();
    }

    fn maybe_autosave(&mut self) -> bool {
        let now = Instant::now();
        let due = self
            .editor
            .dirty_since
            .iter()
            .filter_map(|(id, since)| {
                // Marked IME text is not committed user input yet. Saving it while the candidate
                // window is still active would make a crash persist an intermediate composition.
                (self.ime_document != Some(*id) && now.duration_since(*since) >= AUTOSAVE_DELAY)
                    .then_some(*id)
            })
            .collect::<Vec<_>>();
        let mut queued = false;
        for document_id in due {
            if self.editor.save_in_flight.contains_key(&document_id) {
                continue;
            }
            queued |= self.queue_save(document_id, SaveIntent::Autosave, None);
        }
        queued
    }

    fn queue_save(
        &mut self,
        document_id: DocumentId,
        intent: SaveIntent,
        forced_base: Option<SaveBase>,
    ) -> bool {
        let Some(document) = self.vault.documents.get_mut(&document_id) else {
            return false;
        };
        if matches!(document.disk.save_state, SaveState::Conflict { .. }) && forced_base.is_none() {
            return false;
        }
        let revision = document.editor.revision();
        let raw = encode_utf8(
            &document.editor.source(),
            document.disk.line_ending,
            document.disk.had_utf8_bom,
        );
        let expected_base = forced_base.unwrap_or_else(|| {
            document
                .disk
                .base_fingerprint
                .map_or(SaveBase::Missing, SaveBase::Existing)
        });
        let request = SaveRequest {
            document_id,
            file_id: document.file_id,
            target_path: document.native_path.clone(),
            snapshot_revision: revision,
            raw_bytes: Arc::from(raw),
            expected_base,
            intent,
            queued_at: Instant::now(),
        };
        document.disk.save_state = SaveState::Saving {
            snapshot_revision: revision,
            current_revision: revision,
        };
        if self.save_worker.requests.try_send(request).is_ok() {
            self.editor.save_in_flight.insert(document_id, revision.0);
            self.editor.dirty_since.remove(&document_id);
            true
        } else {
            document.disk.save_state = SaveState::Error {
                local_revision: revision,
                error: SaveFailure::Io("save queue is full".into()),
            };
            false
        }
    }

    fn apply_save_result(&mut self, result: SaveResult, cx: &mut Context<Self>) {
        match result {
            SaveResult::Committed {
                document_id,
                revision,
                fingerprint,
            } => {
                self.editor.save_in_flight.remove(&document_id);
                if let Some(relative_path) = self
                    .pending_external_discard_after_save
                    .remove(&document_id)
                {
                    self.remove_external_entry_now(&relative_path, true);
                    cx.notify();
                    return;
                }
                let mut clean = false;
                let mut flush_latest = false;
                let mut committed_relative_path = None;
                let mut committed_source = None;
                let external_index_name =
                    self.vault.documents.get(&document_id).and_then(|document| {
                        self.external_workspace
                            .as_ref()
                            .and_then(|session| session.entry_for_cache(&document.relative_path))
                            .map(|entry| {
                                if entry.original_path.is_none() {
                                    display_name_from_source(&document.editor.source())
                                } else {
                                    entry.display_name.clone()
                                }
                            })
                    });
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    committed_relative_path = Some(document.relative_path.clone());
                    committed_source = Some(document.editor.source());
                    document.disk.base_fingerprint = Some(fingerprint);
                    document.last_saved_revision = revision;
                    if document.editor.revision() == revision {
                        document.disk.save_state = SaveState::Clean;
                        let doc =
                            index_document(document, fingerprint, external_index_name.as_deref());
                        let _ = self
                            .index_writer
                            .commands
                            .try_send(IndexCommand::Upsert(doc));
                        clean = true;
                    } else {
                        document.disk.save_state = SaveState::Dirty {
                            revision: document.editor.revision(),
                        };
                        self.editor.dirty_since.insert(document_id, Instant::now());
                        flush_latest = self.pending_tab_close.contains_key(&document_id)
                            || self.pending_file_operation.as_ref().is_some_and(|pending| {
                                pending.waiting_for_save.contains(&document_id)
                            })
                            || self.pending_vault_switch.as_ref().is_some_and(|pending| {
                                pending.waiting_for_save.contains(&document_id)
                            })
                            || self.pending_external_exports.contains(&document_id)
                            || self
                                .pending_external_remove_after_save
                                .contains_key(&document_id);
                    }
                }
                let external_metadata_error = {
                    let vault_root = self.vault.root.native.clone();
                    if let (Some(relative_path), Some(source), Some(session)) = (
                        committed_relative_path.as_ref(),
                        committed_source.as_deref(),
                        self.external_workspace.as_mut(),
                    ) {
                        session
                            .mark_cache_saved(relative_path, fingerprint, source)
                            .then(|| save_external_session(&vault_root, session).err())
                            .flatten()
                    } else {
                        None
                    }
                };
                if let Some(error) = external_metadata_error {
                    tracing::warn!(%error, "failed to persist external mirror save metadata");
                    self.show_notice("Mirror was saved, but its metadata could not be persisted");
                }
                self.refresh_external_quick_open_items();
                if clean {
                    if let Some(relative_path) =
                        self.pending_external_remove_after_save.remove(&document_id)
                    {
                        if let Some(prompt) = self.external_close_prompt.as_mut()
                            && prompt.relative_path == relative_path
                        {
                            prompt.waiting = false;
                        }
                        self.confirm_external_close_save(cx);
                    }
                    if self.pending_external_exports.remove(&document_id)
                        && let Some(relative_path) = committed_relative_path
                    {
                        self.spawn_external_export(document_id, relative_path);
                    }
                    self.schedule_git_status_refresh();
                    self.close_pending_tabs_for_document(document_id);
                    self.advance_pending_file_operation(document_id);
                    self.advance_pending_vault_switch(document_id, cx);
                    self.advance_pending_git_commit(document_id, cx);
                    self.prune_unreferenced_clean_documents();
                } else if self
                    .git
                    .pending_commit
                    .as_ref()
                    .is_some_and(|pending| pending.document_id == document_id)
                {
                    self.git.pending_commit = None;
                    self.show_notice("New edits arrived while saving; press Commit again");
                } else if flush_latest && !self.editor.save_in_flight.contains_key(&document_id) {
                    let retry_intent = if self.pending_external_exports.contains(&document_id) {
                        SaveIntent::Explicit
                    } else {
                        SaveIntent::CloseFlush
                    };
                    let queued = if self
                        .pending_external_remove_after_save
                        .contains_key(&document_id)
                    {
                        self.queue_managed_mirror_flush(document_id)
                    } else {
                        self.queue_save(document_id, retry_intent, None)
                    };
                    if queued {
                        self.app.status_message =
                            Some(if self.pending_external_exports.contains(&document_id) {
                                "Waiting for the latest edits before saving the original file"
                                    .into()
                            } else {
                                "Waiting for the latest edits to reach disk".into()
                            });
                    } else {
                        self.pending_external_exports.remove(&document_id);
                        self.pending_external_save_targets.remove(&document_id);
                        self.pending_external_remove_after_save.remove(&document_id);
                        if let Some(prompt) = self.external_close_prompt.as_mut() {
                            prompt.waiting = false;
                        }
                        self.pending_tab_close.remove(&document_id);
                        self.cancel_pending_file_operation_for(
                            document_id,
                            "File operation cancelled because the save queue is unavailable",
                        );
                        self.cancel_pending_vault_switch_for(
                            document_id,
                            "Vault switch cancelled because the save queue is unavailable",
                        );
                        self.app.status_message =
                            Some("Could not queue the latest edits for durable save".into());
                    }
                }
            }
            SaveResult::Conflict {
                document_id,
                revision: _,
                observed,
            } => {
                self.editor.save_in_flight.remove(&document_id);
                if let Some(relative_path) = self
                    .pending_external_discard_after_save
                    .remove(&document_id)
                {
                    self.remove_external_entry_now(&relative_path, true);
                    cx.notify();
                    return;
                }
                self.pending_external_exports.remove(&document_id);
                self.pending_external_save_targets.remove(&document_id);
                if self
                    .git
                    .pending_commit
                    .as_ref()
                    .is_some_and(|pending| pending.document_id == document_id)
                {
                    self.git.pending_commit = None;
                }
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.disk.save_state = SaveState::Conflict {
                        local_revision: document.editor.revision(),
                        observed_disk: ConflictObservation {
                            fingerprint: observed,
                            path: document.native_path.clone(),
                            message: "File changed on disk during save".into(),
                        },
                    };
                }

                let managed_retry = self.external_workspace.is_some()
                    && (self
                        .pending_external_remove_after_save
                        .contains_key(&document_id)
                        || self.pending_vault_switch.as_ref().is_some_and(|pending| {
                            pending.waiting_for_save.contains(&document_id)
                        }));
                if managed_retry && self.queue_managed_mirror_flush(document_id) {
                    self.app.status_message =
                        Some("Refreshing the Temporary mirror before continuing…".into());
                } else {
                    if self
                        .pending_external_remove_after_save
                        .remove(&document_id)
                        .is_some()
                        && let Some(prompt) = self.external_close_prompt.as_mut()
                    {
                        prompt.waiting = false;
                    }
                    self.cancel_pending_file_operation_for(
                        document_id,
                        "File operation paused because a note has a disk conflict",
                    );
                    self.cancel_pending_vault_switch_for(
                        document_id,
                        if self.external_workspace.is_some() {
                            "Temporary mirror could not be refreshed safely; switch paused to prevent data loss"
                        } else {
                            "Vault switch blocked because a note has a disk conflict"
                        },
                    );
                }
            }
            SaveResult::Failed {
                document_id,
                revision: _,
                message,
            } => {
                self.editor.save_in_flight.remove(&document_id);
                if let Some(relative_path) = self
                    .pending_external_discard_after_save
                    .remove(&document_id)
                {
                    self.remove_external_entry_now(&relative_path, true);
                    cx.notify();
                    return;
                }
                self.pending_external_exports.remove(&document_id);
                self.pending_external_save_targets.remove(&document_id);
                if self
                    .pending_external_remove_after_save
                    .remove(&document_id)
                    .is_some()
                    && let Some(prompt) = self.external_close_prompt.as_mut()
                {
                    prompt.waiting = false;
                }
                if self
                    .git
                    .pending_commit
                    .as_ref()
                    .is_some_and(|pending| pending.document_id == document_id)
                {
                    self.git.pending_commit = None;
                }
                if let Some(document) = self.vault.documents.get_mut(&document_id) {
                    document.disk.save_state = SaveState::Error {
                        local_revision: document.editor.revision(),
                        error: SaveFailure::Io(message),
                    };
                }
                self.cancel_pending_file_operation_for(
                    document_id,
                    "File operation cancelled because a note could not be saved",
                );
                self.cancel_pending_vault_switch_for(
                    document_id,
                    if self.external_workspace.is_some() {
                        "Temporary mirror could not be saved; switch paused to prevent data loss"
                    } else {
                        "Vault switch cancelled because a note could not be saved"
                    },
                );
            }
        }
    }

    fn request_vault_switch(
        &mut self,
        path: std::path::PathBuf,
        window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        self.vault_switcher_open = false;
        self.settings_open = false;
        self.context_menu = None;

        if path == self.vault.root.native {
            self.show_notice("This vault is already open");
            cx.notify();
            return;
        }
        if self.pending_vault_switch.is_some()
            || self.pending_file_operation.is_some()
            || self.pending_git_rename.is_some()
            || self.git_rename_in_flight.is_some()
        {
            self.show_notice("Finish the current save/file operation before switching vaults");
            cx.notify();
            return;
        }

        let managed_external = self.external_workspace.is_some();
        if !managed_external
            && self.vault.documents.values().any(|document| {
                matches!(
                    document.disk.save_state,
                    SaveState::Conflict { .. } | SaveState::Missing { .. }
                )
            })
        {
            self.app.status_message =
                Some("Resolve conflicted or missing notes before switching vaults".into());
            self.show_notice("Vault switch blocked by unresolved note state");
            cx.notify();
            return;
        }

        let waiting_for_save = self
            .vault
            .documents
            .iter()
            .filter_map(|(document_id, document)| {
                (!matches!(document.disk.save_state, SaveState::Clean)).then_some(*document_id)
            })
            .collect::<HashSet<_>>();

        if waiting_for_save.is_empty() {
            self.spawn_workspace_switch(path, window, cx);
            return;
        }

        let saving_message = if managed_external {
            "Saving Temporary mirrors before switching vaults…"
        } else {
            "Saving notes before switching vaults…"
        };
        self.app.status_message = Some(saving_message.into());
        self.show_notice(saving_message);
        let to_queue = waiting_for_save
            .iter()
            .copied()
            .filter(|document_id| !self.editor.save_in_flight.contains_key(document_id))
            .collect::<Vec<_>>();
        self.pending_vault_switch = Some(PendingVaultSwitch {
            path,
            window,
            waiting_for_save,
        });
        for document_id in to_queue {
            let queued = if managed_external {
                self.queue_managed_mirror_flush(document_id)
            } else {
                self.queue_save(document_id, SaveIntent::CloseFlush, None)
            };
            if !queued {
                self.cancel_pending_vault_switch_for(
                    document_id,
                    if managed_external {
                        "Temporary mirror could not be queued for save; switch paused to prevent data loss"
                    } else {
                        "Vault switch cancelled because the save queue is unavailable"
                    },
                );
                break;
            }
        }
        cx.notify();
    }

    fn advance_pending_vault_switch(&mut self, document_id: DocumentId, cx: &mut Context<Self>) {
        let ready = if let Some(pending) = self.pending_vault_switch.as_mut() {
            pending.waiting_for_save.remove(&document_id);
            pending.waiting_for_save.is_empty()
        } else {
            false
        };
        if ready {
            let pending = self
                .pending_vault_switch
                .take()
                .expect("pending vault switch checked above");
            self.spawn_workspace_switch(pending.path, pending.window, cx);
        }
    }

    fn cancel_pending_vault_switch_for(&mut self, document_id: DocumentId, message: &str) {
        let affected = self
            .pending_vault_switch
            .as_ref()
            .is_some_and(|pending| pending.waiting_for_save.contains(&document_id));
        if affected {
            self.pending_vault_switch = None;
            self.app.status_message = Some(message.into());
            self.show_notice(message);
        }
    }

    fn spawn_workspace_switch(
        &mut self,
        path: std::path::PathBuf,
        window_handle: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        // Keep the current tree as a bounded process-local warm snapshot. Returning to this vault
        // can paint from it immediately; bootstrap marks it for an eager background reconcile so
        // filesystem truth still wins if the vault changed while inactive.
        bootstrap::remember_warm_tree(&self.vault.root, &self.vault.tree);
        let settings = self.app.settings.clone();
        let diagnostics = self.app.diagnostics;
        let retry_path = path.clone();
        self.app.status_message = Some("Opening vault…".into());
        let task = gpui::background_executor()
            .spawn(async move { bootstrap::prepare_workspace(path, false) });
        cx.spawn(async move |this, cx| match task.await {
            Ok(mut init) => {
                // Resolve the destination vault's persisted theme/fonts/sidebar/focus state before
                // replacing the current GPUI root. Otherwise an in-window vault switch would
                // briefly inherit (and potentially persist) the source vault's presentation.
                let mut resolved_settings = settings;
                bootstrap::resolve_workspace_presentation(&mut init, &mut resolved_settings);
                let Some(workspace_handle) = window_handle.downcast::<WorkspaceWindow>() else {
                    return;
                };
                let can_replace =
                    workspace_handle
                        .update(cx, |workspace, _, _| {
                            workspace.vault.documents.values().all(|document| {
                                matches!(document.disk.save_state, SaveState::Clean)
                            })
                        })
                        .unwrap_or(false);
                if !can_replace {
                    bootstrap::remember_warm_tree(&init.root, &init.tree);
                    drop(init);
                    let _ = workspace_handle.update(cx, move |workspace, window, cx| {
                        workspace.show_notice(
                            "New edits arrived while opening the next vault; saving them first…",
                        );
                        workspace.request_vault_switch(retry_path, window.window_handle(), cx);
                    });
                    return;
                }
                let replaced = window_handle.update(cx, move |_, window, app| {
                    theme::commit_selection(app, resolved_settings.theme.clone());
                    window.replace_root(app, move |window, cx| {
                        WorkspaceWindow::new(
                            init,
                            AppModel::new(resolved_settings, diagnostics),
                            window,
                            cx,
                        )
                    });
                });
                if let Err(error) = replaced {
                    let _ = this.update(cx, |workspace, cx| {
                        workspace.app.status_message =
                            Some(format!("Could not switch vault window: {error}"));
                        workspace.show_notice("Could not switch vault window");
                        cx.notify();
                    });
                }
            }
            Err(message) => {
                let _ = this.update(cx, |workspace, cx| {
                    workspace.app.status_message = Some(message.clone());
                    workspace.show_notice(format!("Could not open vault: {message}"));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn begin_open_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(vault_prompt_options());
        let window_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |workspace, cx| {
                    workspace.request_vault_switch(path, window_handle, cx)
                });
            }
        })
        .detach();
    }

    fn on_open_vault(&mut self, _: &OpenVault, window: &mut Window, cx: &mut Context<Self>) {
        self.begin_open_vault(window, cx);
    }

    fn ensure_manual_tree_order_seeded(&mut self) {
        let seed_sort = if self.vault.tree_sort == TreeSortMode::Manual {
            TreeSortMode::NameAscending
        } else {
            self.vault.tree_sort
        };
        let next = if self.vault_metadata.manual_tree_order.is_empty() {
            ordered_paths(&self.vault.tree, seed_sort, &[])
        } else {
            ordered_paths(
                &self.vault.tree,
                TreeSortMode::Manual,
                &self.vault_metadata.manual_tree_order,
            )
        };
        if next != self.vault_metadata.manual_tree_order {
            self.vault_metadata.manual_tree_order = next;
            self.tree_manual_epoch = self.tree_manual_epoch.wrapping_add(1);
            self.persist_vault_metadata();
        }
    }

    fn rewrite_vault_metadata_path_prefix(
        &mut self,
        from: &VaultRelativePath,
        to: &VaultRelativePath,
    ) {
        let mut changed = self.vault_metadata.rewrite_document_path_prefix(from, to);
        for path in &mut self.vault_metadata.manual_tree_order {
            if let Some(rewritten) = rewritten_relative_path(path, from, to)
                && *path != rewritten
            {
                *path = rewritten;
                changed = true;
            }
        }
        if let Some(focus_path) = self
            .vault_metadata
            .presentation
            .as_mut()
            .and_then(|presentation| presentation.editor_focus_path.as_mut())
            && let Some(rewritten) = rewritten_relative_path(focus_path, from, to)
            && *focus_path != rewritten
        {
            *focus_path = rewritten;
            changed = true;
        }
        if changed {
            self.tree_manual_epoch = self.tree_manual_epoch.wrapping_add(1);
            self.persist_vault_metadata();
        }
    }

    fn remove_vault_metadata_path_prefix(&mut self, removed: &VaultRelativePath) {
        let mut changed = self.vault_metadata.remove_document_path_prefix(removed);
        let before = self.vault_metadata.manual_tree_order.len();
        self.vault_metadata
            .manual_tree_order
            .retain(|path| !path_is_within(path, removed));
        changed |= before != self.vault_metadata.manual_tree_order.len();
        if self
            .vault_metadata
            .presentation
            .as_ref()
            .and_then(|presentation| presentation.editor_focus_path.as_ref())
            .is_some_and(|path| path_is_within(path, removed))
        {
            if let Some(presentation) = self.vault_metadata.presentation.as_mut() {
                presentation.editor_focus_path = None;
            }
            changed = true;
        }
        if changed {
            self.tree_manual_epoch = self.tree_manual_epoch.wrapping_add(1);
            self.persist_vault_metadata();
        }
    }

    fn place_manual_tree_path_after(
        &mut self,
        path: &VaultRelativePath,
        reference: Option<&VaultRelativePath>,
    ) {
        if self.vault.tree_sort != TreeSortMode::Manual {
            return;
        }
        self.ensure_manual_tree_order_seeded();
        let Some(node) = self.vault.tree.by_path(path) else {
            return;
        };
        let parent = node.parent;
        self.vault_metadata
            .manual_tree_order
            .retain(|known| known != path);

        let reference_index = reference.and_then(|reference| {
            let reference_node = self.vault.tree.by_path(reference)?;
            (reference_node.parent == parent)
                .then(|| {
                    self.vault_metadata
                        .manual_tree_order
                        .iter()
                        .position(|known| known == reference)
                })
                .flatten()
        });
        let insert_at = reference_index.map_or_else(
            || {
                self.vault_metadata
                    .manual_tree_order
                    .iter()
                    .enumerate()
                    .filter_map(|(index, known)| {
                        self.vault
                            .tree
                            .by_path(known)
                            .is_some_and(|known_node| known_node.parent == parent)
                            .then_some(index + 1)
                    })
                    .max()
                    .unwrap_or(self.vault_metadata.manual_tree_order.len())
            },
            |index| index + 1,
        );
        self.vault_metadata.manual_tree_order.insert(
            insert_at.min(self.vault_metadata.manual_tree_order.len()),
            path.clone(),
        );
        self.tree_manual_epoch = self.tree_manual_epoch.wrapping_add(1);
        self.persist_vault_metadata();
    }

    fn reconcile_manual_created_paths(&mut self, deltas: &[VaultDelta]) {
        if self.vault.tree_sort != TreeSortMode::Manual {
            return;
        }
        let mut reference = self
            .vault
            .active_file()
            .and_then(|file_id| self.vault.path_for_file(file_id));
        for delta in deltas {
            if let VaultDelta::Created(observation) = delta {
                self.place_manual_tree_path_after(&observation.path, reference.as_ref());
                reference = Some(observation.path.clone());
            }
        }
    }

    fn begin_tree_drag_candidate(&mut self, file_id: FileId, origin: Point<Pixels>) {
        self.tree_drag = Some(TreeDragState {
            file_id,
            origin,
            dragging: false,
        });
    }

    fn update_tree_drag(&mut self, event: &MouseMoveEvent) {
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let Some(drag) = self.tree_drag.as_mut() else {
            return;
        };
        if drag.dragging {
            return;
        }
        let dx = f32::from(event.position.x) - f32::from(drag.origin.x);
        let dy = f32::from(event.position.y) - f32::from(drag.origin.y);
        if dx.mul_add(dx, dy * dy).sqrt() >= TREE_DRAG_THRESHOLD_PX {
            drag.dragging = true;
        }
    }

    fn finish_tree_drag(&mut self, target: FileId, cx: &mut Context<Self>) {
        let Some(drag) = self.tree_drag.take() else {
            return;
        };
        if !drag.dragging || drag.file_id == target {
            return;
        }
        let Some(source_node) = self.vault.tree.node(drag.file_id).cloned() else {
            return;
        };
        let Some(target_node) = self.vault.tree.node(target).cloned() else {
            return;
        };
        if source_node.parent != target_node.parent {
            self.show_notice("Manual sorting reorders siblings; filesystem moves still use Move");
            cx.notify();
            return;
        }

        let seed_sort = self.vault.tree_sort;
        if self.vault_metadata.manual_tree_order.is_empty() {
            self.vault_metadata.manual_tree_order = ordered_paths(&self.vault.tree, seed_sort, &[]);
        } else {
            self.vault_metadata.manual_tree_order = ordered_paths(
                &self.vault.tree,
                TreeSortMode::Manual,
                &self.vault_metadata.manual_tree_order,
            );
        }
        if !move_manual_path_before(
            &mut self.vault_metadata.manual_tree_order,
            &source_node.relative_path,
            &target_node.relative_path,
        ) {
            return;
        }
        self.vault.tree_sort = TreeSortMode::Manual;
        self.vault.session.tree_sort = TreeSortMode::Manual;
        self.tree_manual_epoch = self.tree_manual_epoch.wrapping_add(1);
        self.mark_session_dirty();
        self.persist_vault_metadata();
        self.show_notice("Manual file order enabled");
        cx.notify();
    }

    fn persist_vault_metadata(&mut self) {
        if let Some(presentation) = self.vault_metadata.presentation.as_mut() {
            presentation.normalize();
        }
        if let Err(error) = save_metadata(&self.vault.root.native, &self.vault_metadata) {
            tracing::warn!(%error, "failed to persist vault metadata");
            self.app.status_message = Some(format!("Vault metadata persistence failed: {error}"));
        }
    }

    fn persist_vault_presentation(&mut self) {
        let focus_path = self
            .editor_focus_mode_active()
            .then(|| {
                self.vault
                    .active_file()
                    .and_then(|file_id| self.vault.path_for_file(file_id))
            })
            .flatten();
        let presentation = self.vault_metadata.presentation.get_or_insert_with(|| {
            VaultPresentationSettings::from_app_settings(
                &self.app.settings,
                self.app.sidebar_visible,
            )
        });
        presentation.theme = self.app.settings.theme.clone();
        presentation.ui_font_family = self.app.settings.ui_font_family.clone();
        presentation.tree_font_family = self.app.settings.tree_font_family.clone();
        presentation.editor_font_family = self.app.settings.editor_font_family.clone();
        presentation.code_font_family = self.app.settings.code_font_family.clone();
        presentation.ui_font_size = self.app.settings.ui_font_size;
        presentation.tree_font_size = self.app.settings.tree_font_size;
        presentation.editor_font_size = self.app.settings.font_size;
        presentation.sidebar_visible = self.app.sidebar_visible;
        presentation.editor_focus_path = focus_path;
        self.persist_vault_metadata();
    }

    fn persist_app_settings(&mut self) {
        // Keep app-global settings for landing/auxiliary UI and non-vault preferences. The active
        // vault owns theme/typography/sidebar/focus and overrides those fields during bootstrap.
        self.app.settings.sidebar_visible = self.app.sidebar_visible;
        self.app.settings.normalize();
        if let Err(error) = save_settings(&self.app.settings) {
            tracing::warn!(%error, "failed to persist app settings");
            self.app.status_message = Some(format!("Settings persistence failed: {error}"));
        }
        self.persist_vault_presentation();
    }

    fn set_sidebar_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        self.app.sidebar_visible = visible;
        self.app.settings.sidebar_visible = visible;
        if !visible {
            self.sidebar_resize_active = false;
        }
        self.persist_app_settings();
        cx.notify();
    }

    fn show_file_tree(&mut self, cx: &mut Context<Self>) {
        self.search.mode = SearchMode::None;
        self.read_aloud_panel_open = false;
        self.set_sidebar_visible(true, cx);
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.set_sidebar_visible(!self.app.sidebar_visible, cx);
    }

    fn on_toggle_editor_focus(
        &mut self,
        _: &ToggleEditorFocus,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toggle_editor_focus_mode(cx);
    }

    fn on_toggle_sidebar(&mut self, _: &ToggleSidebar, _: &mut Window, cx: &mut Context<Self>) {
        self.toggle_sidebar(cx);
    }

    fn toggle_vault_switcher(&mut self, cx: &mut Context<Self>) {
        self.context_menu = None;
        self.settings_open = false;
        self.vault_switcher_open = !self.vault_switcher_open;
        cx.notify();
    }

    fn open_known_vault(
        &mut self,
        path: std::path::PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.request_vault_switch(path, window.window_handle(), cx);
    }

    fn open_vault_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.vault_switcher_open = false;
        let settings = self.app.settings.clone();
        let diagnostics = self.app.diagnostics;
        let target_workspace = window.window_handle();
        cx.spawn(async move |_, cx| {
            let _ = cx.update(|cx| {
                bootstrap::open_vault_manager(settings, diagnostics, target_workspace, cx)
            });
        })
        .detach();
        cx.notify();
    }

    fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.vault_switcher_open = false;
        self.context_menu = None;
        self.font_picker = None;
        self.settings_open = false;
        let mut settings = self.app.settings.clone();
        if self.external_workspace.is_some() {
            settings.sidebar_visible = self.app.sidebar_visible;
        }
        let tree_sort = self.vault.tree_sort;
        let available_fonts = self.available_fonts.clone();
        let target_workspace = window.window_handle();
        cx.spawn(async move |_, cx| {
            let _ = cx.update(|cx| {
                bootstrap::open_settings_window(
                    settings,
                    tree_sort,
                    available_fonts,
                    target_workspace,
                    cx,
                );
            });
        })
        .detach();
        cx.notify();
    }

    fn close_settings(&mut self, cx: &mut Context<Self>) {
        if self.settings_open {
            self.font_picker = None;
            self.settings_open = false;
            cx.notify();
        }
    }

    fn begin_sidebar_resize(&mut self, cx: &mut Context<Self>) {
        self.sidebar_resize_active = true;
        cx.notify();
    }

    fn update_sidebar_resize(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if !self.sidebar_resize_active || event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let x = f32::from(event.position.x);
        let logical_x = x / self.app.settings.ui_zoom.max(UI_ZOOM_MIN);
        let width = (logical_x - RAIL_WIDTH).clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
        if (self.app.settings.sidebar_width - width).abs() >= 0.5 {
            self.app.settings.sidebar_width = width;
            cx.notify();
        }
    }

    fn end_sidebar_resize(&mut self, cx: &mut Context<Self>) {
        if !self.sidebar_resize_active {
            return;
        }
        self.sidebar_resize_active = false;
        self.persist_app_settings();
        cx.notify();
    }

    fn editor_scrollbar_units(&self, viewport_height: f32, item_count: usize) -> (f32, f32, f32) {
        // Keep the thumb geometry independent from GPUI's incrementally measured row bounds.
        // Selection/caret changes can re-shape materialized rows; using those live measurements for
        // thumb extent made the scrollbar flicker and resize while dragging a selection. Stable
        // source-line units plus the configured text metric keep short documents deterministically
        // scrollbar-free and long documents visually steady for the whole revision.
        let scale = (self.app.settings.font_size / 16.0).clamp(0.75, 1.75);
        let estimated_row =
            (EDITOR_SCROLL_FALLBACK_ROW_HEIGHT * scale * self.app.settings.ui_zoom).max(18.0);
        let map = self
            .editor
            .current_projection()
            .filter(|map| map.blocks.len() == item_count);
        let total_units = map.map_or(item_count.max(1), |map| map.source_line_count.max(1)) as f32;
        let visible_units = (viewport_height / estimated_row).max(1.0).min(total_units);

        let logical_top = self.editor_list.logical_scroll_top();
        let item_ix = logical_top.item_ix.min(item_count.saturating_sub(1));
        let top_units = if let Some(map) = map {
            map.source_line_range_for_block(item_ix).map_or_else(
                || item_ix as f32,
                |range| {
                    let span = range.end.saturating_sub(range.start).max(1) as f32;
                    let stable_item_height = (estimated_row * span).max(estimated_row);
                    let within_item = (f32::from(logical_top.offset_in_item).abs()
                        / stable_item_height)
                        .clamp(0.0, 0.999);
                    range.start as f32 + within_item * span
                },
            )
        } else {
            let within_item =
                (f32::from(logical_top.offset_in_item).abs() / estimated_row).clamp(0.0, 0.999);
            item_ix as f32 + within_item
        };

        (
            total_units,
            visible_units,
            top_units.clamp(0.0, total_units),
        )
    }

    fn editor_scrollbar_observed_units(&self, item_count: usize) -> Option<(f32, f32, bool)> {
        let map = self
            .editor
            .current_projection()
            .filter(|map| map.blocks.len() == item_count)?;
        let viewport = self.editor_list.viewport_bounds();
        let viewport_top = f32::from(viewport.origin.y);
        let viewport_bottom = viewport_top + f32::from(viewport.size.height);
        if viewport_bottom <= viewport_top + 0.5 {
            return None;
        }

        // These bounds are from the previous completed prepaint. Keeping them for one render is
        // deliberate: GPUI only supplies the real shaped-row heights after the scrollbar element
        // has already been built. The stable source-unit thumb extent remains unchanged; observed
        // geometry is used only to map the thumb's *position* to the genuinely visible content.
        //
        // Because they are one frame old, a "document end is visible" observation is only meaningful
        // while the list has not moved since the capture. During a scroll gesture the rows describe
        // where the viewport *was*, so trusting them would snap the thumb to the track end while the
        // document still has scrollable distance left.
        let rows_are_current = self
            .editor_pointer_rows_offset
            .borrow()
            .is_some_and(|captured| {
                let current = self.editor_list.logical_scroll_top();
                captured.item_ix == current.item_ix
                    && (f32::from(captured.offset_in_item) - f32::from(current.offset_in_item))
                        .abs()
                        < 0.5
            });
        let rows = self.editor_pointer_rows.borrow();
        let mut seen = HashSet::new();
        let mut visible_units = 0.0_f32;
        let mut top_candidate: Option<(f32, f32)> = None;
        let mut last_item_fully_visible = false;

        for row in rows.iter() {
            if row.block_index >= item_count || !seen.insert(row.block_index) {
                continue;
            }
            let row_top = f32::from(row.bounds.origin.y);
            let row_height = f32::from(row.bounds.size.height).max(1.0);
            let row_bottom = row_top + row_height;
            let overlap = (row_bottom.min(viewport_bottom) - row_top.max(viewport_top)).max(0.0);
            if overlap <= 0.0 {
                continue;
            }
            let Some(range) = map.source_line_range_for_block(row.block_index) else {
                continue;
            };
            let span = range.end.saturating_sub(range.start).max(1) as f32;
            let visible_fraction = (overlap / row_height).clamp(0.0, 1.0);
            visible_units += span * visible_fraction;

            let hidden_above = ((viewport_top - row_top) / row_height).clamp(0.0, 1.0);
            let observed_top = range.start as f32 + span * hidden_above;
            match top_candidate {
                Some((candidate_y, _)) if candidate_y <= row_top => {}
                _ => top_candidate = Some((row_top, observed_top)),
            }

            if rows_are_current
                && row.block_index + 1 == item_count
                && row_bottom <= viewport_bottom + 1.0
            {
                last_item_fully_visible = true;
            }
        }

        let (_, top_units) = top_candidate?;
        if visible_units <= f32::EPSILON {
            return None;
        }
        let total_units = map.source_line_count.max(1) as f32;
        Some((
            top_units.clamp(0.0, total_units),
            visible_units.clamp(1.0, total_units),
            last_item_fully_visible,
        ))
    }

    fn editor_scrollbar_target_offset(
        &self,
        target_progress: f32,
        viewport_height: f32,
        item_count: usize,
    ) -> ListOffset {
        if item_count == 0 {
            return ListOffset {
                item_ix: 0,
                offset_in_item: px(0.0),
            };
        }
        if target_progress >= 0.999 {
            // Let ListState perform its own bottom clamp from the final item. Source-unit estimates
            // cannot know the cold row's final wrapped height, and using them here used to stop a
            // scrollbar drag before the document's real bottom.
            return ListOffset {
                item_ix: item_count.saturating_sub(1),
                offset_in_item: px(0.0),
            };
        }
        let (total_units, visible_units, _) =
            self.editor_scrollbar_units(viewport_height, item_count);
        let max_top_units = (total_units - visible_units).max(0.0);
        let target_units = max_top_units * target_progress.clamp(0.0, 1.0);
        if let Some(map) = self
            .editor
            .current_projection()
            .filter(|map| map.blocks.len() == item_count)
        {
            let item_ix = map
                .block_index_for_source_line(target_units.floor() as usize)
                .unwrap_or(0)
                .min(item_count.saturating_sub(1));
            let offset_in_item = map
                .source_line_range_for_block(item_ix)
                .and_then(|range| {
                    let span = range.end.saturating_sub(range.start).max(1) as f32;
                    let fraction = ((target_units - range.start as f32) / span).clamp(0.0, 0.999);
                    self.editor_list
                        .bounds_for_item(item_ix)
                        .map(|bounds| px(-f32::from(bounds.size.height).max(1.0) * fraction))
                })
                .unwrap_or(px(0.0));
            return ListOffset {
                item_ix,
                offset_in_item,
            };
        }
        ListOffset {
            item_ix: (target_units.round() as usize).min(item_count.saturating_sub(1)),
            offset_in_item: px(0.0),
        }
    }

    /// Returns `(origin_y, viewport_height, visible_fraction, progress)`.
    ///
    /// Editor progress is expressed in stable source-document units. The minimap is a separate
    /// overview projection and GPUI's cold-row pixel maximum is deliberately not authoritative.
    fn scrollbar_metrics(&self, kind: ScrollbarKind) -> Option<(f32, f32, f32, f32)> {
        match kind {
            ScrollbarKind::Tree => {
                let bounds = self.tree_list.viewport_bounds();
                let origin_y = f32::from(bounds.origin.y);
                let viewport_height = f32::from(bounds.size.height);
                let item_count = self.tree_list.item_count();
                if viewport_height <= 0.5 || item_count == 0 {
                    return None;
                }
                let row_height = (TREE_ROW_HEIGHT * self.app.settings.ui_zoom).max(1.0);
                let total_units = item_count as f32;
                let visible_units = (viewport_height / row_height).max(1.0).min(total_units);
                if visible_units >= total_units {
                    return None;
                }
                let top = self.tree_list.logical_scroll_top();
                let item_ix = top.item_ix.min(item_count.saturating_sub(1));
                let within = (f32::from(top.offset_in_item).abs() / row_height).clamp(0.0, 0.999);
                let top_units = item_ix as f32 + within;
                let max_top_units = total_units - visible_units;
                Some((
                    origin_y,
                    viewport_height,
                    (visible_units / total_units).clamp(0.0, 1.0),
                    (top_units.min(max_top_units) / max_top_units).clamp(0.0, 1.0),
                ))
            }
            ScrollbarKind::Editor => {
                let bounds = self.editor_list.viewport_bounds();
                let origin_y = f32::from(bounds.origin.y);
                let viewport_height = f32::from(bounds.size.height);
                let item_count = self.editor_list.item_count();
                if viewport_height <= 0.5 || item_count == 0 {
                    return None;
                }
                let (total_units, stable_visible_units, stable_top_units) =
                    self.editor_scrollbar_units(viewport_height, item_count);
                if stable_visible_units >= total_units {
                    return None;
                }
                let max_top_units = total_units - stable_visible_units;
                if max_top_units <= f32::EPSILON {
                    return None;
                }
                let (top_units, progress_visible_units, at_real_bottom) = self
                    .editor_scrollbar_observed_units(item_count)
                    .unwrap_or((stable_top_units, stable_visible_units, false));
                // `at_real_bottom` is derived from the previous prepaint's painted rows, so during fast
                // scrolling it can still describe the tail of an earlier frame. `editor_scrollbar_observed_units`
                // only reports it while the list has not moved since that capture, which keeps the thumb from
                // resting against the track end while the document still has scrollable distance left.
                let progress = if at_real_bottom {
                    1.0
                } else {
                    scrollbar_progress_from_units(top_units, total_units, progress_visible_units)
                };
                Some((
                    origin_y,
                    viewport_height,
                    (stable_visible_units / total_units).clamp(0.0, 1.0),
                    progress,
                ))
            }
        }
    }

    fn begin_scrollbar_drag(
        &mut self,
        kind: ScrollbarKind,
        pointer_y: f32,
        cx: &mut Context<Self>,
    ) {
        let Some((origin_y, viewport_height, visible_fraction, progress)) =
            self.scrollbar_metrics(kind)
        else {
            return;
        };
        let Some((thumb_top, _)) = vertical_scrollbar_geometry(
            viewport_height,
            visible_fraction,
            progress,
            SCROLLBAR_MIN_THUMB * self.app.settings.ui_zoom,
        ) else {
            return;
        };
        match kind {
            ScrollbarKind::Tree => self.tree_list.scrollbar_drag_started(),
            ScrollbarKind::Editor => {
                self.disable_read_aloud_follow_for_manual_scroll();
                self.editor_list.scrollbar_drag_started();
            }
        }
        self.scrollbar_drag = Some(ScrollbarDrag {
            kind,
            pointer_delta: pointer_y - origin_y - thumb_top,
        });
        cx.notify();
    }

    fn update_scrollbar_drag(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(drag) = self.scrollbar_drag else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.end_scrollbar_drag(cx);
            return;
        }
        let Some((origin_y, viewport_height, visible_fraction, progress)) =
            self.scrollbar_metrics(drag.kind)
        else {
            return;
        };
        let Some((_, thumb_height)) = vertical_scrollbar_geometry(
            viewport_height,
            visible_fraction,
            progress,
            SCROLLBAR_MIN_THUMB * self.app.settings.ui_zoom,
        ) else {
            return;
        };
        let travel = (viewport_height - thumb_height).max(0.0);
        if travel <= 0.0 {
            return;
        }
        let thumb_top =
            (f32::from(event.position.y) - origin_y - drag.pointer_delta).clamp(0.0, travel);
        let target_progress = (thumb_top / travel).clamp(0.0, 1.0);
        match drag.kind {
            ScrollbarKind::Tree => {
                let item_count = self.tree_list.item_count();
                if item_count > 0 {
                    let row_height = (TREE_ROW_HEIGHT * self.app.settings.ui_zoom).max(1.0);
                    let visible_units = (viewport_height / row_height)
                        .max(1.0)
                        .min(item_count as f32);
                    let max_top_units = (item_count as f32 - visible_units).max(0.0);
                    let item_ix = ((max_top_units * target_progress).round() as usize)
                        .min(item_count.saturating_sub(1));
                    self.tree_list.scroll_to(ListOffset {
                        item_ix,
                        offset_in_item: px(0.0),
                    });
                }
            }
            ScrollbarKind::Editor => {
                let item_count = self.editor_list.item_count();
                let target = self.editor_scrollbar_target_offset(
                    target_progress,
                    viewport_height,
                    item_count,
                );
                self.editor_list.scroll_to(target);
            }
        }
        cx.notify();
    }

    fn end_scrollbar_drag(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.scrollbar_drag.take() else {
            return;
        };
        match drag.kind {
            ScrollbarKind::Tree => self.tree_list.scrollbar_drag_ended(),
            ScrollbarKind::Editor => self.editor_list.scrollbar_drag_ended(),
        }
        cx.notify();
    }

    fn render_scrollbar(
        &self,
        kind: ScrollbarKind,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let id = match kind {
            ScrollbarKind::Tree => "tree-scrollbar-thumb",
            ScrollbarKind::Editor => "editor-scrollbar-thumb",
        };
        let Some((_origin_y, viewport_height, visible_fraction, progress)) =
            self.scrollbar_metrics(kind)
        else {
            return div().id(id);
        };
        let Some((thumb_top, thumb_height)) = vertical_scrollbar_geometry(
            viewport_height,
            visible_fraction,
            progress,
            SCROLLBAR_MIN_THUMB * self.app.settings.ui_zoom,
        ) else {
            return div().id(id);
        };
        let weak = cx.weak_entity();
        let zoom = self.app.settings.ui_zoom;
        let inset = SCROLLBAR_INSET * zoom;
        let width = SCROLLBAR_WIDTH * zoom;
        div()
            .id(id)
            .absolute()
            .top(px(thumb_top + inset))
            .right(px(inset))
            .w(px(width))
            .h(px((thumb_height - inset * 2.0).max(width)))
            .rounded_full()
            .bg(SCROLLBAR_THUMB)
            .cursor(CursorStyle::ResizeUpDown)
            .hover(|style| style.bg(TEXT_MUTED))
            .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, app| {
                app.stop_propagation();
                let pointer_y = f32::from(event.position.y);
                let _ = weak.update(app, |this, cx| {
                    this.begin_scrollbar_drag(kind, pointer_y, cx);
                });
            })
    }
    fn on_quick_open(&mut self, _: &QuickOpen, window: &mut Window, cx: &mut Context<Self>) {
        self.reset_caret_blink();
        if self.rename_edit.is_some() && !self.commit_rename() {
            window.focus(&self.focus_handle);
            cx.notify();
            return;
        }
        self.invalidate_search_dispatch();
        self.search.mode = SearchMode::Spotlight;
        self.search.input_focused = true;
        self.search.query.clear();
        self.search.reset_input_caret_to_end();
        self.search.clear_input_history();
        self.search_mouse_selection_anchor_utf16 = None;
        *self.search_input_bounds.borrow_mut() = None;
        self.search.spotlight_scope = None;
        self.search.selected = 0;
        self.search.clear_spotlight_async_results();
        // The result surface is rebuilt from scratch, so drop both the height the previous session
        // left on screen and its content measurement. Without this the first frame sizes the surface
        // from the stale row count and the opening animation starts from the wrong height.
        self.search.spotlight_results_height.reset();
        self.spotlight_results_content_height.set(0.0);
        self.refresh_spotlight_fast();
        window.focus(&self.focus_handle);
        cx.notify();
    }
    fn activate_global_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reset_caret_blink();
        if self.rename_edit.is_some() && !self.commit_rename() {
            window.focus(&self.focus_handle);
            cx.notify();
            return;
        }
        self.set_sidebar_visible(true, cx);
        self.read_aloud_panel_open = false;
        self.invalidate_search_dispatch();
        self.search.mode = SearchMode::Global;
        self.search.input_focused = true;
        self.search.reset_input_caret_to_end();
        self.search.clear_input_history();
        self.search_mouse_selection_anchor_utf16 = None;
        *self.search_input_bounds.borrow_mut() = None;
        self.search.selected = 0;
        self.search.global_results.clear();
        self.search.changed_at = Some(Instant::now());
        self.refresh_global_search_fast();
        window.focus(&self.focus_handle);
        cx.notify();
    }

    fn on_search_all(&mut self, _: &SearchAll, window: &mut Window, cx: &mut Context<Self>) {
        self.activate_global_search(window, cx);
    }
    fn spawn_external_export_target(
        &mut self,
        relative_path: VaultRelativePath,
        save_as_target: Option<std::path::PathBuf>,
    ) {
        let Some(entry) = self
            .external_workspace
            .as_ref()
            .and_then(|session| session.entry_for_cache(&relative_path))
            .cloned()
        else {
            if self.pending_external_remove_after_export.as_ref() == Some(&relative_path) {
                self.pending_external_remove_after_export = None;
            }
            if let Some(prompt) = self.external_close_prompt.as_mut()
                && prompt.relative_path == relative_path
            {
                prompt.waiting = false;
            }
            return;
        };
        let root = self.vault.root.native.clone();
        let tx = self.events_tx.clone();
        let original_path = save_as_target
            .clone()
            .or_else(|| entry.original_path.clone())
            .unwrap_or_else(|| root.join(entry.cache_relative_path.0.as_std_path()));
        thread::spawn(move || {
            let result = if let Some(target) = save_as_target.as_deref() {
                export_external_entry_to(&root, &entry, target)
            } else {
                export_external_entry(&root, &entry)
            }
            .map_err(|error| error.to_string());
            let _ = tx.send_blocking(AppEvent::ExternalExportFinished {
                relative_path,
                original_path,
                result,
            });
        });
    }

    fn spawn_external_export(&mut self, document_id: DocumentId, relative_path: VaultRelativePath) {
        let save_as_target = self.pending_external_save_targets.remove(&document_id);
        self.spawn_external_export_target(relative_path, save_as_target);
    }

    fn on_save_note(&mut self, _: &SaveNote, _: &mut Window, cx: &mut Context<Self>) {
        if self.editor_is_historical_preview() {
            self.show_notice("Historical preview is read-only");
            cx.notify();
            return;
        }
        let Some(id) = self.vault.active_document else {
            return;
        };
        let external_entry = self.vault.documents.get(&id).and_then(|document| {
            self.external_workspace
                .as_ref()
                .and_then(|session| session.entry_for_cache(&document.relative_path))
                .cloned()
        });

        if let Some(entry) = external_entry.as_ref() {
            if entry.original_path.is_none() {
                // Mirrors are already durably autosaved in the managed vault. Explicit Save on an
                // unsourced mirror only attaches an external source of truth through the native
                // Save dialog; cancelling it cannot discard the mirror.
                let suggested = format!("{}.md", sanitize_save_suggestion(&entry.display_name));
                let base =
                    std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
                let receiver = cx.prompt_for_new_path(&base, Some(&suggested));
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(path))) = receiver.await {
                        let _ = this.update(cx, |workspace, cx| {
                            workspace.pending_external_save_targets.insert(id, path);
                            workspace.pending_external_exports.insert(id);
                            if !workspace.queue_save(id, SaveIntent::Explicit, None) {
                                workspace.pending_external_exports.remove(&id);
                                workspace.pending_external_save_targets.remove(&id);
                                workspace.show_notice("Could not queue external-file save");
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
                return;
            }
            self.pending_external_exports.insert(id);
        }

        let export_original = external_entry.is_some();
        if !self.queue_save(id, SaveIntent::Explicit, None) && export_original {
            self.pending_external_exports.remove(&id);
            self.pending_external_save_targets.remove(&id);
            self.show_notice("Could not queue external-file save");
        }
        cx.notify();
    }

    fn on_undo(&mut self, _: &Undo, _: &mut Window, cx: &mut Context<Self>) {
        if self.search_accepts_platform_input() {
            self.apply_search_input_history(false);
        } else {
            self.edit_history(true);
        }
        cx.notify();
    }
    fn on_redo(&mut self, _: &Redo, _: &mut Window, cx: &mut Context<Self>) {
        if self.search_accepts_platform_input() {
            self.apply_search_input_history(true);
        } else {
            self.edit_history(false);
        }
        cx.notify();
    }

    fn formatting_targets_editor(&self) -> bool {
        self.rename_edit.is_none()
            && !self.settings_open
            && self.search.mode != SearchMode::Spotlight
            && !(self.search.mode == SearchMode::Global && self.search.input_focused)
            && !self.editor_is_read_only()
    }

    fn apply_markdown_wrap(&mut self, marker: &str, cx: &mut Context<Self>) {
        if !self.formatting_targets_editor() {
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let edited = self
            .vault
            .documents
            .get_mut(&document_id)
            .is_some_and(|document| {
                let edited = document.editor.toggle_markdown_wrap(marker).is_ok();
                if edited {
                    document.mark_edited();
                }
                edited
            });
        if edited {
            self.editor.dirty_since.insert(document_id, Instant::now());
            self.app.status_message = None;
            self.editor.invalidate_projection();
            self.sync_reveal_to_active_cursor();
            cx.notify();
        }
    }

    fn apply_markdown_heading(&mut self, level: usize, cx: &mut Context<Self>) {
        if !self.formatting_targets_editor() {
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let edited = self
            .vault
            .documents
            .get_mut(&document_id)
            .is_some_and(|document| {
                let edited = document.editor.toggle_markdown_heading(level).is_ok();
                if edited {
                    document.mark_edited();
                }
                edited
            });
        if edited {
            self.editor.dirty_since.insert(document_id, Instant::now());
            self.app.status_message = None;
            self.editor.invalidate_projection();
            self.sync_reveal_to_active_cursor();
            cx.notify();
        }
    }

    fn apply_markdown_code_block(&mut self, cx: &mut Context<Self>) {
        if !self.formatting_targets_editor() {
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let edited = self
            .vault
            .documents
            .get_mut(&document_id)
            .is_some_and(|document| {
                let edited = document.editor.toggle_markdown_code_block().is_ok();
                if edited {
                    document.mark_edited();
                }
                edited
            });
        if edited {
            self.editor.dirty_since.insert(document_id, Instant::now());
            self.app.status_message = None;
            self.editor.invalidate_projection();
            self.sync_reveal_to_active_cursor();
            cx.notify();
        }
    }

    fn on_toggle_bold(&mut self, _: &ToggleBold, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_wrap("**", cx);
    }

    fn on_toggle_italic(&mut self, _: &ToggleItalic, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_wrap("*", cx);
    }

    fn on_toggle_strikethrough(
        &mut self,
        _: &ToggleStrikethrough,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_markdown_wrap("~~", cx);
    }

    fn on_toggle_inline_code(
        &mut self,
        _: &ToggleInlineCode,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_markdown_wrap("`", cx);
    }

    fn on_toggle_code_block(
        &mut self,
        _: &ToggleCodeBlock,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_markdown_code_block(cx);
    }

    fn on_toggle_heading_1(&mut self, _: &ToggleHeading1, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_heading(1, cx);
    }

    fn on_toggle_heading_2(&mut self, _: &ToggleHeading2, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_heading(2, cx);
    }

    fn on_toggle_heading_3(&mut self, _: &ToggleHeading3, _: &mut Window, cx: &mut Context<Self>) {
        self.apply_markdown_heading(3, cx);
    }
    fn copy_editor_selection(&mut self, cx: &mut Context<Self>) -> bool {
        if self.editor_is_historical_preview() {
            return false;
        }
        let Some(id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get(&id) else {
            return false;
        };
        let Some((a, b)) = document.editor.selection().filter(|(a, b)| a != b) else {
            return false;
        };
        let source = document.editor.source();
        let range = a.0.min(b.0)..a.0.max(b.0);
        cx.write_to_clipboard(ClipboardItem::new_string(source[range].to_owned()));
        true
    }

    fn cut_editor_selection(&mut self, cx: &mut Context<Self>) -> bool {
        if self.editor_is_read_only() {
            self.show_read_only_edit_notice();
            cx.notify();
            return false;
        }
        let Some(id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get_mut(&id) else {
            return false;
        };
        let Some((a, b)) = document.editor.selection().filter(|(a, b)| a != b) else {
            return false;
        };
        let source = document.editor.source();
        let range = a.0.min(b.0)..a.0.max(b.0);
        cx.write_to_clipboard(ClipboardItem::new_string(source[range.clone()].to_owned()));
        if document.editor.replace(range, "").is_err() {
            return false;
        }
        document.mark_edited();
        self.vertical_caret_column = None;
        self.vertical_caret_x = None;
        self.editor.dirty_since.insert(id, Instant::now());
        self.editor.invalidate_projection();
        self.sync_reveal_to_active_cursor();
        true
    }

    fn search_input_selected_text(&self) -> Option<String> {
        let range = self.normalized_search_input_utf16_range(&self.search.input_selection_utf16)?;
        if range.is_empty() {
            return None;
        }
        let start = utf8_offset_for_utf16_in_str(&self.search.query, range.start, false);
        let end = utf8_offset_for_utf16_in_str(&self.search.query, range.end, true);
        self.search.query.get(start..end).map(str::to_owned)
    }

    fn copy_search_input_selection(&self, cx: &mut Context<Self>) -> bool {
        let Some(text) = self.search_input_selected_text() else {
            return false;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        true
    }

    fn cut_search_input_selection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(text) = self.search_input_selected_text() else {
            return false;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.replace_search_input_text(Some(self.search.input_selection_utf16.clone()), "", None)
    }

    fn paste_search_input_clipboard(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return false;
        };
        let text = text.replace("\r\n", " ").replace(['\r', '\n'], " ");
        self.replace_search_input_text(None, &text, None)
    }

    fn select_all_search_input(&mut self) -> bool {
        let end = self.search.query.encode_utf16().count();
        self.search.input_selection_utf16 = 0..end;
        self.search.input_selection_reversed = false;
        self.search.input_marked_range_utf16 = None;
        true
    }

    fn paste_editor_clipboard(&mut self, cx: &mut Context<Self>) -> bool {
        if self.editor_is_read_only() {
            self.show_read_only_edit_notice();
            cx.notify();
            return false;
        }
        let Some(plain_text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return false;
        };
        let text =
            crate::rich_clipboard::markdown_from_rich_clipboard(&plain_text).unwrap_or(plain_text);
        let Some(id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get_mut(&id) else {
            return false;
        };
        if document.editor.insert(&text).is_err() {
            return false;
        }
        document.mark_edited();
        self.vertical_caret_column = None;
        self.vertical_caret_x = None;
        self.editor.dirty_since.insert(id, Instant::now());
        self.editor.invalidate_projection();
        self.sync_reveal_to_active_cursor();
        true
    }

    fn select_all_editor(&mut self) -> bool {
        if self.editor_is_historical_preview() {
            return false;
        }
        let Some(id) = self.vault.active_document else {
            return false;
        };
        let Some(document) = self.vault.documents.get_mut(&id) else {
            return false;
        };
        let len = document.editor.len();
        document
            .editor
            .select(SourceOffset(0), SourceOffset(len))
            .is_ok()
    }

    fn on_copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        let changed = if self.rename_edit.is_some() {
            self.copy_rename_selection(cx)
        } else if self.search_accepts_platform_input() {
            self.copy_search_input_selection(cx)
        } else {
            self.copy_editor_selection(cx)
        };
        if changed {
            cx.notify();
        }
    }
    fn on_cut(&mut self, _: &Cut, _: &mut Window, cx: &mut Context<Self>) {
        let changed = if self.rename_edit.is_some() {
            self.cut_rename_selection(cx)
        } else if self.search_accepts_platform_input() {
            self.cut_search_input_selection(cx)
        } else {
            self.cut_editor_selection(cx)
        };
        if changed {
            cx.notify();
        }
    }
    fn on_paste(&mut self, _: &Paste, _: &mut Window, cx: &mut Context<Self>) {
        let changed = if self.rename_edit.is_some() {
            self.paste_rename_clipboard(cx)
        } else if self.search_accepts_platform_input() {
            self.paste_search_input_clipboard(cx)
        } else {
            self.paste_editor_clipboard(cx)
        };
        if changed {
            cx.notify();
        }
    }
    fn on_select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        let changed = if self.rename_edit.is_some() {
            self.select_all_rename()
        } else if self.search_accepts_platform_input() {
            self.select_all_search_input()
        } else {
            self.select_all_editor()
        };
        if changed {
            cx.notify();
        }
    }
    fn edit_history(&mut self, undo: bool) {
        if self.editor_is_read_only() {
            return;
        }
        let Some(id) = self.vault.active_document else {
            return;
        };
        let changed = if let Some(document) = self.vault.documents.get_mut(&id) {
            let changed = if undo {
                document.editor.undo()
            } else {
                document.editor.redo()
            };
            if changed {
                document.mark_edited();
                self.editor.dirty_since.insert(id, Instant::now());
                self.editor.invalidate_projection();
            }
            changed
        } else {
            false
        };
        if changed {
            self.sync_reveal_to_active_cursor();
        }
    }
    fn request_close_tab(&mut self, tab_id: TabId, cx: &mut Context<Self>) {
        let document_id = self
            .vault
            .tabs
            .iter()
            .find(|tab| tab.id == tab_id)
            .and_then(|tab| tab.current_file)
            .and_then(|file_id| self.vault.file_to_document.get(&file_id).copied());
        let Some(document_id) = document_id else {
            self.close_tab(tab_id);
            cx.notify();
            return;
        };
        if let Some(document) = self.vault.documents.get(&document_id) {
            if matches!(document.disk.save_state, SaveState::Conflict { .. }) {
                self.app.status_message =
                    Some("Resolve the disk conflict before closing this tab".into());
                cx.notify();
                return;
            }
            if !matches!(document.disk.save_state, SaveState::Clean) {
                let tabs = self.pending_tab_close.entry(document_id).or_default();
                if !tabs.contains(&tab_id) {
                    tabs.push(tab_id);
                }
                if self.editor.save_in_flight.contains_key(&document_id) {
                    self.app.status_message =
                        Some("Close requested; waiting for the current save".into());
                } else if self.queue_save(document_id, SaveIntent::CloseFlush, None) {
                    self.app.status_message =
                        Some("Close requested; waiting for durable save".into());
                } else {
                    self.pending_tab_close.remove(&document_id);
                    self.app.status_message =
                        Some("Could not queue durable save; tab remains open".into());
                }
                cx.notify();
                return;
            }
        }
        self.close_tab(tab_id);
        cx.notify();
    }

    fn close_pending_tabs_for_document(&mut self, document_id: DocumentId) {
        let Some(tabs) = self.pending_tab_close.remove(&document_id) else {
            return;
        };
        let file_id = self
            .vault
            .documents
            .get(&document_id)
            .map(|document| document.file_id);
        for tab_id in tabs {
            let still_points_to_document = file_id.is_some_and(|file_id| {
                self.vault
                    .tabs
                    .iter()
                    .find(|tab| tab.id == tab_id)
                    .is_some_and(|tab| tab.current_file == Some(file_id))
            });
            if still_points_to_document {
                self.close_tab(tab_id);
            }
        }
    }

    fn on_close_tab(&mut self, _: &CloseTab, _: &mut Window, cx: &mut Context<Self>) {
        let Some(tab_id) = self.vault.active_tab else {
            return;
        };
        self.request_close_tab(tab_id, cx);
    }

    fn on_new_note(&mut self, _: &NewNote, _: &mut Window, cx: &mut Context<Self>) {
        self.spawn_create(false);
        self.show_notice("Creating note…");
        cx.notify();
    }
    fn on_new_folder(&mut self, _: &NewFolder, _: &mut Window, cx: &mut Context<Self>) {
        self.spawn_create(true);
        self.show_notice("Creating folder…");
        cx.notify();
    }
    fn spawn_create(&self, folder: bool) {
        self.spawn_create_with_parent(folder, self.vault.create_parent());
    }

    fn spawn_create_with_parent(&self, folder: bool, parent: Option<VaultRelativePath>) {
        let tx = self.events_tx.clone();
        let root = self.vault.root.clone();
        let baseline = self.vault.tree.clone();
        let external_session = self.external_workspace.clone();
        thread::spawn(move || {
            let result: Result<(std::path::PathBuf, Option<ExternalEntry>), String> =
                if let Some(session) = external_session {
                    if folder {
                        create_folder(&root, parent.as_ref())
                            .map(|path| (path, None))
                            .map_err(|error| error.to_string())
                    } else {
                        create_unsourced_mirror_entry(&root.native, &session, parent.as_ref())
                            .map(|entry| {
                                let path = root.resolve(&entry.cache_relative_path);
                                (path, Some(entry))
                            })
                            .map_err(|error| error.to_string())
                    }
                } else if folder {
                    create_folder(&root, parent.as_ref())
                        .map(|path| (path, None))
                        .map_err(|error| error.to_string())
                } else {
                    create_note(&root, parent.as_ref())
                        .map(|path| (path, None))
                        .map_err(|error| error.to_string())
                };

            match result {
                Ok((path, created_external_entry)) => {
                    let display_name = if created_external_entry.is_some() {
                        "Untitled".to_owned()
                    } else {
                        path.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("item")
                            .to_owned()
                    };
                    match (root.relative_utf8(&path), full_reconcile(&root, &baseline)) {
                        (Ok(relative_path), Ok((tree, deltas))) => {
                            let _ = tx.send_blocking(AppEvent::VaultReconciled { tree, deltas });
                            if let Some(entry) = created_external_entry {
                                let _ = tx.send_blocking(AppEvent::ExternalWorkspaceEntryCreated {
                                    entry,
                                });
                            }
                            let _ = tx.send_blocking(AppEvent::ItemCreated {
                                relative_path,
                                open_note: !folder,
                                display_name,
                            });
                        }
                        (Err(error), _) | (_, Err(error)) => {
                            let _ = tx.send_blocking(AppEvent::OperationFailed {
                                message: format!(
                                    "Created {display_name}, but refresh failed: {error}"
                                ),
                            });
                        }
                    }
                }
                Err(message) => {
                    let _ = tx.send_blocking(AppEvent::OperationFailed { message });
                }
            }
        });
    }

    fn keep_mine(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.vault.active_document else {
            return;
        };
        let base =
            self.vault
                .documents
                .get(&id)
                .and_then(|document| match &document.disk.save_state {
                    SaveState::Conflict { observed_disk, .. } => Some(
                        observed_disk
                            .fingerprint
                            .map_or(SaveBase::Missing, |observed| SaveBase::ConflictConfirmed {
                                observed,
                            }),
                    ),
                    _ => None,
                });
        if let Some(base) = base {
            let intent = match base {
                SaveBase::ConflictConfirmed { observed } => SaveIntent::ConflictKeepMine {
                    confirmed_against: ConflictToken { observed },
                },
                _ => SaveIntent::Explicit,
            };
            self.queue_save(id, intent, Some(base));
            cx.notify();
        }
    }

    fn on_keep_mine(&mut self, _: &KeepMine, _: &mut Window, cx: &mut Context<Self>) {
        self.keep_mine(cx);
    }

    fn reload_disk(&mut self) {
        let Some(id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&id) else {
            return;
        };
        let path = document.native_path.clone();
        let tx = self.events_tx.clone();
        thread::spawn(move || match load_note_file(&path) {
            Ok(loaded) => {
                let _ = tx.send_blocking(AppEvent::DiskReloaded {
                    document_id: id,
                    decoded: loaded.decoded,
                    fingerprint: loaded.fingerprint,
                });
            }
            Err(error) => {
                let _ = tx.send_blocking(AppEvent::OperationFailed {
                    message: error.to_string(),
                });
            }
        });
    }

    fn on_reload_disk(&mut self, _: &ReloadDisk, _: &mut Window, _: &mut Context<Self>) {
        self.reload_disk();
    }

    fn save_copy(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&id) else {
            return;
        };
        let suggested = format!(
            "{}-local-copy.md",
            document.relative_path.0.file_stem().unwrap_or("note")
        );
        let receiver = cx.prompt_for_new_path(&self.vault.root.native, Some(&suggested));
        let raw = encode_utf8(
            &document.editor.source(),
            document.disk.line_ending,
            document.disk.had_utf8_bom,
        );
        let tx = self.events_tx.clone();
        cx.spawn(async move |_, _cx| {
            if let Ok(Ok(Some(path))) = receiver.await {
                thread::spawn(move || {
                    let event = match write_copy_atomic(&path, &raw) {
                        Ok(()) => AppEvent::OperationSucceeded {
                            message: format!("Saved copy to {}", path.display()),
                        },
                        Err(message) => AppEvent::OperationFailed { message },
                    };
                    let _ = tx.send_blocking(event);
                });
            }
        })
        .detach();
    }

    fn on_save_copy(&mut self, _: &SaveCopy, _: &mut Window, cx: &mut Context<Self>) {
        self.save_copy(cx);
    }

    fn close_tab(&mut self, tab_id: TabId) {
        if self.vault.active_tab == Some(tab_id) {
            self.capture_active_view_state();
        }
        if !self.vault.close_tab(tab_id) {
            return;
        }
        if self.vault.active_file().is_none() {
            self.app
                .workspace_block_focus
                .clear_if_active(WorkspaceBlockTarget::Editor);
        }
        self.vault.selected_node = self.vault.active_file();
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        if let Some(file_id) = self.vault.active_file() {
            self.ensure_note_loaded(file_id);
        }
        self.restore_active_view_state();
        self.prune_unreferenced_clean_documents();
        self.mark_session_dirty();
    }

    fn prune_unreferenced_clean_documents(&mut self) {
        for document_id in self.vault.prune_unreferenced_clean_documents() {
            self.editor.dirty_since.remove(&document_id);
            self.editor.save_in_flight.remove(&document_id);
            self.pending_external_exports.remove(&document_id);
            self.pending_external_save_targets.remove(&document_id);
            self.pending_tab_close.remove(&document_id);
        }
    }

    fn sync_session_model(&mut self) {
        self.vault.session.schema = 1;
        self.vault.sync_session_navigation();
        let mut expanded = self
            .vault
            .expanded
            .iter()
            .filter_map(|path| {
                self.vault
                    .tree
                    .nodes
                    .iter()
                    .find(|node| node.relative_path.0.as_str() == path)
                    .map(|node| node.relative_path.clone())
            })
            .collect::<Vec<_>>();
        expanded.sort_by(|a, b| a.0.cmp(&b.0));
        self.vault.session.expanded_folders = expanded;
        self.vault.session.tree_sort = self.vault.tree_sort;
    }

    fn schedule_session_write(&mut self) {
        if !self.vault.session.persistence_writable() {
            return;
        }
        if self.vault.session != self.last_persisted_session && self.session_dirty_since.is_none() {
            self.session_dirty_since = Some(Instant::now());
        }
    }

    fn mark_session_dirty(&mut self) {
        self.sync_session_model();
        self.schedule_session_write();
    }

    fn maybe_persist_session(&mut self) -> bool {
        let mut changed = false;
        if self
            .session_write_thread
            .as_ref()
            .is_some_and(thread::JoinHandle::is_finished)
        {
            let handle = self
                .session_write_thread
                .take()
                .expect("finished session writer checked above");
            match handle.join() {
                Ok((snapshot, Ok(()))) => {
                    self.last_persisted_session = snapshot;
                    if self.vault.session == self.last_persisted_session {
                        self.session_dirty_since = None;
                    } else if self.session_dirty_since.is_none() {
                        self.session_dirty_since = Some(Instant::now());
                    }
                }
                Ok((_snapshot, Err(message))) => {
                    tracing::warn!(%message, "failed to persist vault session");
                    self.app.status_message =
                        Some(format!("Session state could not be saved: {message}"));
                    if self.session_dirty_since.is_none() {
                        self.session_dirty_since = Some(Instant::now());
                    }
                    changed = true;
                }
                Err(_) => {
                    tracing::warn!("vault session writer panicked");
                    self.app.status_message = Some("Session state writer failed".into());
                    if self.session_dirty_since.is_none() {
                        self.session_dirty_since = Some(Instant::now());
                    }
                    changed = true;
                }
            }
        }

        let due = self
            .session_dirty_since
            .is_some_and(|since| since.elapsed() >= SESSION_WRITE_DELAY);
        if due && self.session_write_thread.is_none() {
            self.sync_session_model();
            if self.vault.session == self.last_persisted_session {
                self.session_dirty_since = None;
                return changed;
            }
            let cache_dir = self.vault._instance_lock.cache_dir.clone();
            let snapshot = self.vault.session.clone();
            self.session_dirty_since = None;
            self.session_write_thread = Some(thread::spawn(move || {
                let result =
                    save_vault_session(&cache_dir, &snapshot).map_err(|error| error.to_string());
                (snapshot, result)
            }));
        }
        changed
    }

    fn schedule_decorations_write(&mut self) {
        if !self.vault.decorations.persistence_writable() {
            return;
        }
        if self.vault.decorations != self.last_persisted_decorations
            && self.decorations_dirty_since.is_none()
        {
            self.decorations_dirty_since = Some(Instant::now());
        }
    }

    fn mark_decorations_dirty(&mut self) {
        self.schedule_decorations_write();
    }

    fn maybe_persist_decorations(&mut self) -> bool {
        let mut changed = false;
        if self
            .decorations_write_thread
            .as_ref()
            .is_some_and(thread::JoinHandle::is_finished)
        {
            let handle = self
                .decorations_write_thread
                .take()
                .expect("finished decorations writer checked above");
            match handle.join() {
                Ok((snapshot, Ok(()))) => {
                    self.last_persisted_decorations = snapshot;
                    if self.vault.decorations == self.last_persisted_decorations {
                        self.decorations_dirty_since = None;
                    } else if self.decorations_dirty_since.is_none() {
                        self.decorations_dirty_since = Some(Instant::now());
                    }
                }
                Ok((_snapshot, Err(message))) => {
                    tracing::warn!(%message, "failed to persist vault decorations");
                    self.app.status_message =
                        Some(format!("File/folder labels could not be saved: {message}"));
                    if self.decorations_dirty_since.is_none() {
                        self.decorations_dirty_since = Some(Instant::now());
                    }
                    changed = true;
                }
                Err(_) => {
                    tracing::warn!("vault decorations writer panicked");
                    self.app.status_message = Some("File/folder label writer failed".into());
                    if self.decorations_dirty_since.is_none() {
                        self.decorations_dirty_since = Some(Instant::now());
                    }
                    changed = true;
                }
            }
        }

        let due = self
            .decorations_dirty_since
            .is_some_and(|since| since.elapsed() >= SESSION_WRITE_DELAY);
        if due && self.decorations_write_thread.is_none() {
            if self.vault.decorations == self.last_persisted_decorations {
                self.decorations_dirty_since = None;
                return changed;
            }
            let root = self.vault.root.native.clone();
            let snapshot = self.vault.decorations.clone();
            self.decorations_dirty_since = None;
            self.decorations_write_thread = Some(thread::spawn(move || {
                let result =
                    save_vault_decorations(&root, &snapshot).map_err(|error| error.to_string());
                (snapshot, result)
            }));
        }
        changed
    }

    fn set_tree_label(&mut self, file_id: FileId, color: Option<TreeLabelColor>) {
        let Some(path) = self
            .vault
            .tree
            .node(file_id)
            .map(|node| node.relative_path.clone())
        else {
            return;
        };
        if self.vault.decorations.set_tree_label(&path, color) {
            self.mark_decorations_dirty();
        }
        self.context_menu = None;
    }

    fn sync_tree_list_rows(&mut self, rows: &[VisibleTreeRow]) {
        let next_ids = rows.iter().map(|row| row.node.id).collect::<Vec<_>>();
        if self.tree_list_ids == next_ids {
            return;
        }
        if self.tree_list_ids.is_empty() {
            self.tree_list.reset(next_ids.len());
            self.tree_list_ids = next_ids;
            return;
        }

        let old_len = self.tree_list_ids.len();
        let new_len = next_ids.len();
        let prefix = self
            .tree_list_ids
            .iter()
            .zip(next_ids.iter())
            .take_while(|(old, new)| old == new)
            .count();
        let max_suffix = old_len.min(new_len).saturating_sub(prefix);
        let suffix = self
            .tree_list_ids
            .iter()
            .rev()
            .zip(next_ids.iter().rev())
            .take(max_suffix)
            .take_while(|(old, new)| old == new)
            .count();
        self.tree_list.splice(
            prefix..old_len.saturating_sub(suffix),
            new_len.saturating_sub(prefix).saturating_sub(suffix),
        );
        self.tree_list_ids = next_ids;
    }

    fn document_id_for_relative_path(&self, relative: &VaultRelativePath) -> Option<DocumentId> {
        self.vault
            .documents
            .iter()
            .find_map(|(document_id, document)| {
                (&document.relative_path == relative).then_some(*document_id)
            })
    }

    fn spawn_external_reconcile(&self) {
        let root = self.vault.root.clone();
        let baseline = self.vault.tree.clone();
        let tx = self.events_tx.clone();
        thread::spawn(move || match full_reconcile(&root, &baseline) {
            Ok((tree, deltas)) => {
                let _ = tx.send_blocking(AppEvent::VaultReconciled { tree, deltas });
            }
            Err(error) => {
                let _ = tx.send_blocking(AppEvent::OperationFailed {
                    message: format!("Temporary files refreshed incompletely: {error}"),
                });
            }
        });
    }

    fn detach_removed_external_document(&mut self, relative: &VaultRelativePath) {
        let file_id = self
            .vault
            .tree
            .by_path(relative)
            .map(|node| node.id)
            .or_else(|| {
                self.vault
                    .documents
                    .values()
                    .find(|document| &document.relative_path == relative)
                    .map(|document| document.file_id)
            });
        let document_id = self.document_id_for_relative_path(relative);

        if let Some(file_id) = file_id {
            self.vault
                .remove_files_from_navigation(&HashSet::from([file_id]));
            self.vault.loading_files.remove(&file_id);
            self.vault.file_to_document.remove(&file_id);
        }
        if let Some(document_id) = document_id {
            self.editor.dirty_since.remove(&document_id);
            self.editor.save_in_flight.remove(&document_id);
            self.pending_tab_close.remove(&document_id);
            self.pending_external_exports.remove(&document_id);
            self.pending_external_save_targets.remove(&document_id);
            self.pending_external_remove_after_save.remove(&document_id);
            self.pending_external_discard_after_save
                .remove(&document_id);
            self.vault.documents.remove(&document_id);
        }
        self.vault.selected_node = self.vault.active_file();
        self.editor.invalidate_projection();
        self.editor_list_document = None;
        self.mark_session_dirty();
    }

    fn remove_external_entry_now(&mut self, relative: &VaultRelativePath, discard: bool) -> bool {
        let root = self.vault.root.native.clone();
        let Some(session) = self.external_workspace.as_mut() else {
            return false;
        };
        let result = if discard {
            discard_external_entry(&root, session, relative)
        } else {
            remove_external_entry_if_safe(&root, session, relative)
        };
        match result {
            Ok(()) => {
                let _ = self
                    .index_writer
                    .commands
                    .try_send(IndexCommand::DeleteByPath(relative.0.to_string()));
                self.detach_removed_external_document(relative);
                self.refresh_external_quick_open_items();
                self.external_close_prompt = None;
                self.pending_external_remove_after_export = None;
                self.pending_external_remove_after_save
                    .retain(|_, pending| pending != relative);
                self.pending_external_discard_after_save
                    .retain(|_, pending| pending != relative);
                self.context_menu = None;
                self.spawn_external_reconcile();
                self.show_notice("Removed from Temporary files mirror");
                true
            }
            Err(error) => {
                if let Some(prompt) = self.external_close_prompt.as_mut()
                    && prompt.relative_path == *relative
                {
                    prompt.waiting = false;
                }
                self.show_notice(format!("Temporary mirror could not be removed: {error}"));
                false
            }
        }
    }

    fn request_remove_external_entry(
        &mut self,
        relative: VaultRelativePath,
        status: ExternalFileStatus,
        cx: &mut Context<Self>,
    ) {
        self.context_menu = None;
        let has_live_unsaved_edits = self
            .document_id_for_relative_path(&relative)
            .and_then(|document_id| self.vault.documents.get(&document_id))
            .is_some_and(|document| !matches!(document.disk.save_state, SaveState::Clean));
        let status = effective_external_status(status, has_live_unsaved_edits);
        if status == ExternalFileStatus::Synced {
            self.remove_external_entry_now(&relative, false);
        } else {
            self.external_close_prompt = Some(ExternalClosePrompt {
                relative_path: relative,
                waiting: false,
            });
        }
        cx.notify();
    }

    fn cancel_external_close_prompt(&mut self, cx: &mut Context<Self>) {
        if self
            .external_close_prompt
            .as_ref()
            .is_some_and(|prompt| !prompt.waiting)
        {
            self.external_close_prompt = None;
        }
        cx.notify();
    }

    fn discard_external_close_prompt(&mut self, cx: &mut Context<Self>) {
        let Some(prompt) = self.external_close_prompt.clone() else {
            return;
        };
        if prompt.waiting {
            return;
        }
        if let Some(document_id) = self.document_id_for_relative_path(&prompt.relative_path)
            && self.editor.save_in_flight.contains_key(&document_id)
        {
            self.pending_external_discard_after_save
                .insert(document_id, prompt.relative_path);
            if let Some(active) = self.external_close_prompt.as_mut() {
                active.waiting = true;
            }
            self.app.status_message =
                Some("Waiting for the current Temporary mirror write before discarding…".into());
            cx.notify();
            return;
        }
        self.remove_external_entry_now(&prompt.relative_path, true);
        cx.notify();
    }

    fn managed_mirror_forced_base(&self, document_id: DocumentId) -> Option<SaveBase> {
        let document = self.vault.documents.get(&document_id)?;
        match &document.disk.save_state {
            SaveState::Conflict { observed_disk, .. } => Some(
                observed_disk
                    .fingerprint
                    .map_or(SaveBase::Missing, |observed| SaveBase::ConflictConfirmed {
                        observed,
                    }),
            ),
            SaveState::Missing { .. } => Some(SaveBase::Missing),
            SaveState::Clean
            | SaveState::Dirty { .. }
            | SaveState::Saving { .. }
            | SaveState::Error { .. } => None,
        }
    }

    fn queue_managed_mirror_flush(&mut self, document_id: DocumentId) -> bool {
        let forced = self.managed_mirror_forced_base(document_id);
        self.queue_save(document_id, SaveIntent::CloseFlush, forced)
    }

    fn begin_external_remove_export(
        &mut self,
        relative: VaultRelativePath,
        target: Option<std::path::PathBuf>,
    ) {
        if let Some(prompt) = self.external_close_prompt.as_mut() {
            prompt.waiting = true;
        }
        self.pending_external_remove_after_export = Some(relative.clone());
        self.spawn_external_export_target(relative, target);
    }

    fn confirm_external_close_save(&mut self, cx: &mut Context<Self>) {
        let Some(prompt) = self.external_close_prompt.clone() else {
            return;
        };
        if prompt.waiting {
            return;
        }
        let Some(entry) = self
            .external_workspace
            .as_ref()
            .and_then(|session| session.entry_for_cache(&prompt.relative_path))
            .cloned()
        else {
            self.external_close_prompt = None;
            cx.notify();
            return;
        };

        if let Some(document_id) = self.document_id_for_relative_path(&prompt.relative_path) {
            let clean = self
                .vault
                .documents
                .get(&document_id)
                .is_some_and(|document| matches!(document.disk.save_state, SaveState::Clean));
            if !clean {
                self.pending_external_remove_after_save
                    .insert(document_id, prompt.relative_path.clone());
                if let Some(state) = self
                    .vault
                    .documents
                    .get(&document_id)
                    .map(|document| &document.disk.save_state)
                    && matches!(state, SaveState::Saving { .. })
                {
                    if let Some(active) = self.external_close_prompt.as_mut() {
                        active.waiting = true;
                    }
                    cx.notify();
                    return;
                }
                if !self.queue_managed_mirror_flush(document_id) {
                    self.pending_external_remove_after_save.remove(&document_id);
                    self.show_notice("Could not save the Temporary mirror before closing");
                } else if let Some(active) = self.external_close_prompt.as_mut() {
                    active.waiting = true;
                }
                cx.notify();
                return;
            }
        }

        if entry.original_path.is_some() {
            self.begin_external_remove_export(prompt.relative_path, None);
            cx.notify();
            return;
        }

        let suggested = format!("{}.md", sanitize_save_suggestion(&entry.display_name));
        let base = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let receiver = cx.prompt_for_new_path(&base, Some(&suggested));
        if let Some(active) = self.external_close_prompt.as_mut() {
            active.waiting = true;
        }
        cx.spawn(async move |this, cx| match receiver.await {
            Ok(Ok(Some(path))) => {
                let _ = this.update(cx, |workspace, cx| {
                    let still_same = workspace
                        .external_close_prompt
                        .as_ref()
                        .is_some_and(|active| active.relative_path == prompt.relative_path);
                    if still_same {
                        workspace
                            .begin_external_remove_export(prompt.relative_path.clone(), Some(path));
                    }
                    cx.notify();
                });
            }
            _ => {
                let _ = this.update(cx, |workspace, cx| {
                    if let Some(active) = workspace.external_close_prompt.as_mut()
                        && active.relative_path == prompt.relative_path
                    {
                        active.waiting = false;
                    }
                    cx.notify();
                });
            }
        })
        .detach();
        cx.notify();
    }

    fn render_tree(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let tree_version = self.vault.tree.version;
        let sort_mode = self.vault.tree_sort;
        let expanded_epoch = self.tree_expanded_epoch;
        let manual_epoch = self.tree_manual_epoch;
        let cache_matches = self.tree_projection_cache.as_ref().is_some_and(|cache| {
            tree_projection_cache_matches(
                cache,
                &self.vault.tree,
                sort_mode,
                expanded_epoch,
                manual_epoch,
            )
        });
        if !cache_matches {
            let rows: Arc<[VisibleTreeRow]> = visible_rows_with_manual_order(
                &self.vault.tree,
                &self.vault.expanded,
                sort_mode,
                &self.vault_metadata.manual_tree_order,
            )
            .into();
            self.sync_tree_list_rows(&rows);
            self.tree_projection_cache = Some(TreeProjectionCache {
                tree_version,
                tree_nodes: self.vault.tree.nodes.clone(),
                sort_mode,
                expanded_epoch,
                manual_epoch,
                rows,
            });
        }
        let rows = self
            .tree_projection_cache
            .as_ref()
            .map(|cache| cache.rows.clone())
            .unwrap_or_else(|| Arc::from([]));
        if self.tree_list.item_count() != rows.len() {
            self.sync_tree_list_rows(&rows);
        }

        let weak = cx.weak_entity();
        let selected_node = self.vault.selected_node;
        let rename_edit = self.rename_edit.clone();
        let caret_visible = self.caret_visible;
        let tree_font_family = self.app.settings.tree_font_family.clone();
        let tree_font_size = self.app.settings.tree_font_size;
        let tree_ui_zoom = self.app.settings.ui_zoom;
        let sidebar_width = self.app.settings.sidebar_width;
        let decorations = self.vault.decorations.clone();
        let live_external_edits = self
            .vault
            .documents
            .values()
            .filter_map(|document| {
                (!matches!(document.disk.save_state, SaveState::Clean))
                    .then_some(document.relative_path.clone())
            })
            .collect::<HashSet<_>>();
        let external_entries = self
            .external_workspace
            .as_ref()
            .map(|session| {
                session
                    .entries
                    .iter()
                    .map(|entry| {
                        let status = effective_external_status(
                            entry.status(),
                            live_external_edits.contains(&entry.cache_relative_path),
                        );
                        (
                            entry.cache_relative_path.clone(),
                            (status, entry.display_name.clone()),
                        )
                    })
                    .collect::<HashMap<_, _>>()
            })
            .unwrap_or_default();
        let rows_for_list = rows.clone();
        let tree = list(self.tree_list.clone(), move |index, window, _app| {
            let row = &rows_for_list[index];
            let id = row.node.id;
            let selected = selected_node == Some(id);
            let is_folder = matches!(&row.node.kind, VaultNodeKind::Folder);
            let expanded = row.expanded;
            let external_entry = external_entries.get(&row.node.relative_path);
            let display_name = external_entry
                .map(|(_, name)| name.clone())
                .unwrap_or_else(|| match &row.node.kind {
                    VaultNodeKind::Markdown => row
                        .node
                        .relative_path
                        .0
                        .file_stem()
                        .unwrap_or(row.node.name.as_str())
                        .to_owned(),
                    _ => row.node.name.clone(),
                });

            let tree_label = decorations.tree_label(&row.node.relative_path);
            let external_status = external_entry.map(|(status, _)| *status);

            let disclosure = if is_folder {
                let disclosure_weak = weak.clone();
                div()
                    .id(SharedString::from(format!("tree-disclosure-{}", id.0)))
                    .size(rems(18.0 / 16.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_sm()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .child(icons::icon(
                        if expanded {
                            icons::CHEVRON_DOWN
                        } else {
                            icons::CHEVRON_RIGHT
                        },
                        14.0,
                        TEXT_MUTED,
                    ))
                    .on_click(move |_, _, app| {
                        app.stop_propagation();
                        let _ = disclosure_weak.update(app, |this, cx| {
                            this.vault.selected_node = Some(id);
                            this.toggle_tree_folder(id);
                            cx.notify();
                        });
                    })
            } else {
                div()
                    .size(rems(18.0 / 16.0))
                    .flex_none()
                    .id(SharedString::from(format!(
                        "tree-disclosure-placeholder-{}",
                        id.0
                    )))
            };

            let mut label = div()
                .id(SharedString::from(format!("tree-label-{}", id.0)))
                // Keep the Finder-style dot immediately after a short name. The default flex
                // shrink still clips an overlong name before the fixed-size dot reaches the edge.
                .min_w(rems(0.0 / 16.0))
                .overflow_hidden()
                .whitespace_nowrap();
            if let Some(edit) = rename_edit.as_ref().filter(|edit| edit.file_id == id) {
                if edit.surface == RenameSurface::Tree {
                    let cursor = clamp_char_boundary(&edit.value, edit.cursor);
                    let highlights = rename_selection_range(edit)
                        .map(|range| {
                            vec![(
                                range,
                                HighlightStyle {
                                    color: Some(Hsla::from(TEXT)),
                                    background_color: Some(Hsla::from(ACCENT.with_alpha(0.30))),
                                    ..Default::default()
                                },
                            )]
                        })
                        .unwrap_or_default();
                    let text = StyledText::new(edit.value.clone()).with_highlights(highlights);
                    let layout = text.layout().clone();
                    let caret_layout = layout.clone();
                    let click_layout = layout;
                    let fixed_width = 4.0
                        + row.depth as f32 * 18.0
                        + 8.0
                        + 18.0
                        + 18.0
                        + 16.0
                        + if external_status.is_some() { 22.0 } else { 0.0 }
                        + if tree_label.is_some() { 13.0 } else { 0.0 };
                    let rename_viewport_width = (sidebar_width - fixed_width).max(48.0);
                    let shape_font = font(tree_font_family.clone());
                    let shape_runs = [TextRun {
                        len: edit.value.len(),
                        font: shape_font,
                        color: Hsla::from(TEXT),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    }];
                    let shaped = window.text_system().shape_line(
                        edit.value.clone().into(),
                        px(tree_font_size * tree_ui_zoom),
                        &shape_runs,
                        None,
                    );
                    let caret_x = f32::from(shaped.x_for_index(cursor));
                    let text_width = f32::from(shaped.width);
                    let rename_scroll =
                        rename_scroll_offset(caret_x, text_width, rename_viewport_width);
                    let rename_weak = weak.clone();
                    let rename_out_weak = weak.clone();
                    let caret = caret_visible.then(|| {
                        canvas(
                            |_, _, _| (),
                            move |_, _, window, _| {
                                if let Some(position) = caret_layout.position_for_index(cursor) {
                                    window.paint_quad(fill(
                                        Bounds::new(
                                            position,
                                            size(px(1.0), caret_layout.line_height()),
                                        ),
                                        TEXT.rgba(),
                                    ));
                                }
                            },
                        )
                        .absolute()
                        .top(rems(0.0 / 16.0))
                        .right(rems(0.0 / 16.0))
                        .bottom(rems(0.0 / 16.0))
                        .left(rems(0.0 / 16.0))
                    });
                    label = label
                        .relative()
                        .flex()
                        .items_center()
                        .text_color(TEXT)
                        .cursor(CursorStyle::IBeam)
                        .on_mouse_down(
                            MouseButton::Left,
                            move |event: &MouseDownEvent, window, app| {
                                app.stop_propagation();
                                let cursor = click_layout
                                    .index_for_position(event.position)
                                    .unwrap_or_else(|nearest| nearest)
                                    .min(click_layout.len());
                                let _ = rename_weak.update(app, |this, cx| {
                                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                                        edit.file_id == id && edit.surface == RenameSurface::Tree
                                    }) {
                                        if event.modifiers.shift && edit.selection_anchor.is_none()
                                        {
                                            edit.selection_anchor = Some(edit.cursor);
                                        } else if !event.modifiers.shift {
                                            edit.selection_anchor = None;
                                        }
                                        edit.cursor = clamp_char_boundary(&edit.value, cursor);
                                        rename_finish_selection(edit, event.modifiers.shift);
                                        this.reset_caret_blink();
                                    }
                                    window.focus(&this.focus_handle);
                                    cx.notify();
                                });
                            },
                        )
                        .on_mouse_down_out(move |_, _, app| {
                            let _ = rename_out_weak.update(app, |this, cx| {
                                let _ = this.commit_rename();
                                cx.notify();
                            });
                        })
                        .child(
                            div()
                                .relative()
                                .left(px(-rename_scroll))
                                .w(px(text_width.max(rename_viewport_width) + 2.0))
                                .flex_none()
                                .child(text)
                                .when_some(caret, |content, caret| content.child(caret)),
                        );
                } else {
                    label = label.child(edit.value.clone());
                }
            } else {
                label = label.child(display_name);
            }

            let external_status_control = external_status.map(|status| {
                let color = match status {
                    ExternalFileStatus::Synced => ICON_MUTED,
                    ExternalFileStatus::Dirty | ExternalFileStatus::Unsourced => SUCCESS,
                    ExternalFileStatus::MissingOriginal
                    | ExternalFileStatus::MissingCache
                    | ExternalFileStatus::Conflict => ERROR,
                };
                let remove_weak = weak.clone();
                let relative_path = row.node.relative_path.clone();
                div()
                    .id(SharedString::from(format!("external-status-dot-{}", id.0)))
                    .relative()
                    .size(rems(18.0 / 16.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_size(rems(18.0 / 16.0))
                    .line_height(rems(18.0 / 16.0))
                    .text_color(ICON_MUTED.with_alpha(0.0))
                    .hover(|style| style.text_color(ICON_MUTED))
                    .on_click(move |_, _, app| {
                        app.stop_propagation();
                        let _ = remove_weak.update(app, |this, cx| {
                            this.request_remove_external_entry(relative_path.clone(), status, cx);
                        });
                    })
                    .child(
                        div()
                            .absolute()
                            .top(rems(6.0 / 16.0))
                            .left(rems(6.0 / 16.0))
                            .size(rems(6.0 / 16.0))
                            .rounded_full()
                            .bg(color),
                    )
                    .child(div().relative().child("×"))
            });

            let menu_weak = weak.clone();
            let hover_group = SharedString::from(format!("tree-row-hover-{}", id.0));
            let tree_more = div()
                .id(SharedString::from(format!("tree-more-{}", id.0)))
                .size(rems(18.0 / 16.0))
                .flex_none()
                .rounded_sm()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .invisible()
                .group_hover(hover_group.clone(), |style| style.visible())
                .hover(|style| style.bg(BG_HOVER))
                .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, app| {
                    app.stop_propagation();
                    let _ = menu_weak.update(app, |this, cx| {
                        this.open_tree_context_menu(id, event.position, cx);
                    });
                })
                .child(icons::icon(icons::MORE, 13.0, ICON_MUTED));

            let left = 4.0 + row.depth as f32 * 18.0;
            let mut indent_guides = div()
                .absolute()
                .top(rems(0.0 / 16.0))
                .right(rems(0.0 / 16.0))
                .bottom(rems(0.0 / 16.0))
                .left(rems(0.0 / 16.0));
            for level in 0..row.depth {
                indent_guides = indent_guides.child(
                    div()
                        .absolute()
                        .left(rems((13.0 + level as f32 * 18.0) / 16.0))
                        .top(rems(0.0 / 16.0))
                        .bottom(rems(0.0 / 16.0))
                        .w(px(1.0))
                        .bg(BORDER),
                );
            }

            let mut line = div()
                .id(SharedString::from(format!("tree-{}", id.0)))
                .group(hover_group)
                .relative()
                .w_full()
                .h(rems(TREE_ROW_HEIGHT / 16.0))
                .flex()
                .items_center()
                .gap_1()
                .pl(rems(left / 16.0))
                .pr_2()
                .font_family(tree_font_family.clone())
                .text_size(rems(tree_font_size / 16.0))
                .text_color(TEXT_CHROME)
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                .child(indent_guides)
                .child(disclosure)
                .when_some(external_status_control, |line, control| line.child(control))
                .child(label.flex_1())
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap_1()
                        .when_some(tree_label, |actions, color| {
                            actions.child(
                                div()
                                    .id(SharedString::from(format!("tree-label-dot-{}", id.0)))
                                    .size(rems(9.0 / 16.0))
                                    .flex_none()
                                    .rounded_full()
                                    .bg(tree_label_color(color)),
                            )
                        })
                        .child(tree_more),
                );
            if selected {
                line = line.bg(BG_SELECTED);
            }
            let click_weak = weak.clone();
            let drop_weak = weak.clone();
            let context_weak = weak.clone();
            line.on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, app| {
                    app.stop_propagation();
                    let _ = click_weak.update(app, |this, cx| {
                        this.begin_tree_drag_candidate(id, event.position);
                        if event.click_count >= 2 {
                            this.on_tree_double_click(id, cx);
                        } else {
                            this.on_tree_click(id, window, cx);
                        }
                    });
                },
            )
            .on_mouse_up(MouseButton::Left, move |_, _, app| {
                let _ = drop_weak.update(app, |this, cx| this.finish_tree_drag(id, cx));
            })
            .on_mouse_down(
                MouseButton::Right,
                move |event: &MouseDownEvent, _window, app| {
                    app.stop_propagation();
                    let _ = context_weak.update(app, |this, cx| {
                        this.open_tree_context_menu(id, event.position, cx);
                    });
                },
            )
            .into_any_element()
        })
        .w_full()
        .h_full()
        .py_2();

        let scrollbar = self.render_scrollbar(ScrollbarKind::Tree, cx);
        div()
            .id("file-tree-empty-surface")
            .relative()
            .flex_1()
            .min_h(rems(0.0 / 16.0))
            .h_full()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if event.click_count >= 2 {
                        this.spawn_create_with_parent(false, None);
                        this.show_notice("Creating note…");
                        cx.notify();
                    }
                }),
            )
            .child(tree)
            .child(scrollbar)
    }

    fn render_git_sidebar_callout(&self, cx: &mut Context<Self>) -> Option<gpui::Div> {
        let (message, action) = match &self.git.repo_state {
            GitRepoState::NotRepository => (
                "Version history is available with Git. Initialize this vault?".to_owned(),
                true,
            ),
            GitRepoState::InheritedRepository { top_level } => (
                format!(
                    "This vault is inside another Git repository ({}). One-click Git is disabled for safety.",
                    top_level.display()
                ),
                false,
            ),
            GitRepoState::Unavailable(message) | GitRepoState::Error(message) => {
                (format!("Git unavailable: {message}"), false)
            }
            GitRepoState::Probing | GitRepoState::Ready => return None,
        };
        let mut row = div()
            .mx_2()
            .mb_2()
            .p_2()
            .rounded_md()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .flex()
            .flex_col()
            .gap_2()
            .text_size(ui_text_px(&self.app.settings, 10.5))
            .text_color(TEXT_MUTED)
            .child(message);
        if action {
            row = row.child(
                div()
                    .id("git-init-vault")
                    .h(rems(28.0 / 16.0))
                    .px_3()
                    .rounded_md()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(LINK)
                    .text_color(LINK)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(cx.listener(|this, _, _, cx| this.initialize_git_repo(cx)))
                    .child(if self.git.operation_in_flight {
                        "Initializing…"
                    } else {
                        "Initialize Git"
                    }),
            );
        }
        Some(row)
    }

    fn ordered_activity_rail_system_keys(&self) -> Vec<String> {
        ordered_visible_activity_rail_keys(
            ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER
                .iter()
                .map(|key| (*key).to_owned())
                .collect(),
            &self.app.settings.activity_rail_system_order,
        )
    }

    fn ordered_activity_rail_plugin_commands(&self) -> Vec<(String, String, String)> {
        let visible = self
            .plugin_catalog
            .rail_commands()
            .map(|(plugin, command)| {
                let plugin_id = plugin.manifest.id.clone();
                let command_id = command.id.clone();
                (
                    activity_rail_plugin_key(&plugin_id, &command_id),
                    plugin_id,
                    command_id,
                )
            })
            .collect::<Vec<_>>();
        let ordered_keys = ordered_visible_activity_rail_keys(
            visible.iter().map(|(key, _, _)| key.clone()).collect(),
            &self.app.settings.activity_rail_plugin_order,
        );
        let mut by_key = visible
            .into_iter()
            .map(|entry| (entry.0.clone(), entry))
            .collect::<HashMap<_, _>>();
        ordered_keys
            .into_iter()
            .filter_map(|key| by_key.remove(&key))
            .collect()
    }

    fn begin_activity_rail_drag(&mut self, item: ActivityRailItem, origin: Point<Pixels>) {
        self.activity_rail_drag = Some(ActivityRailDragState {
            item,
            origin,
            dragging: false,
        });
    }

    fn update_activity_rail_drag(&mut self, event: &MouseMoveEvent) {
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let Some(drag) = self.activity_rail_drag.as_mut() else {
            return;
        };
        if drag.dragging {
            return;
        }
        let dx = f32::from(event.position.x) - f32::from(drag.origin.x);
        let dy = f32::from(event.position.y) - f32::from(drag.origin.y);
        if dx.mul_add(dx, dy * dy).sqrt() >= ACTIVITY_RAIL_DRAG_THRESHOLD_PX {
            drag.dragging = true;
        }
    }

    /// Finish a rail pointer gesture over `target`. Returns true only for an ordinary click on
    /// the same item; drag gestures are consumed so releasing after a reorder never launches the
    /// dragged action.
    fn finish_activity_rail_gesture(
        &mut self,
        target: &ActivityRailItem,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(drag) = self.activity_rail_drag.take() else {
            return false;
        };
        if drag.item == *target {
            return !drag.dragging;
        }
        if !drag.dragging {
            return false;
        }
        if drag.item.section != target.section {
            self.show_notice("System and Community Plugin rail sections stay separate");
            cx.notify();
            return false;
        }
        self.reorder_activity_rail_item(&drag.item, target);
        self.persist_app_settings();
        cx.notify();
        false
    }

    fn reorder_activity_rail_item(&mut self, source: &ActivityRailItem, target: &ActivityRailItem) {
        let visible = match source.section {
            ActivityRailSection::System => ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER
                .iter()
                .map(|key| (*key).to_owned())
                .collect::<Vec<_>>(),
            ActivityRailSection::Community => self
                .plugin_catalog
                .rail_commands()
                .map(|(plugin, command)| activity_rail_plugin_key(&plugin.manifest.id, &command.id))
                .collect::<Vec<_>>(),
        };
        let preferred = match source.section {
            ActivityRailSection::System => self.app.settings.activity_rail_system_order.clone(),
            ActivityRailSection::Community => self.app.settings.activity_rail_plugin_order.clone(),
        };
        let reordered =
            reordered_activity_rail_preference(visible, &preferred, &source.key, &target.key);
        match source.section {
            ActivityRailSection::System => {
                self.app.settings.activity_rail_system_order = reordered;
            }
            ActivityRailSection::Community => {
                self.app.settings.activity_rail_plugin_order = reordered;
            }
        }
    }

    fn render_sidebar(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let system_rail_keys = self.ordered_activity_rail_system_keys();
        let plugin_rail_commands = self.ordered_activity_rail_plugin_commands();
        let mut rail = div()
            .w(rems(RAIL_WIDTH / 16.0))
            .h_full()
            .flex_none()
            .border_r_1()
            .border_color(BORDER)
            .bg(BG_RAIL)
            .flex()
            .flex_col()
            .items_center()
            .pt_2()
            .gap_2();
        for key in system_rail_keys {
            rail = match key.as_str() {
                "search" => rail.child(self.rail_search_button(cx)),
                "read-aloud" => rail.child(self.rail_read_aloud_button(cx)),
                "new-note" => rail.child(self.rail_new_note_button(cx)),
                "open-vault" => rail.child(self.rail_open_vault_button(cx)),
                _ => rail,
            };
        }
        rail = rail.child(
            div()
                .w(rems(22.0 / 16.0))
                .h(px(1.0))
                .flex_none()
                .bg(BORDER.with_alpha(0.35)),
        );
        for (_, plugin_id, command_id) in plugin_rail_commands {
            rail = rail.child(self.rail_plugin_button(plugin_id, command_id, cx));
        }

        let content = if !self.app.sidebar_visible {
            div().w(rems(0.0 / 16.0)).h_full()
        } else {
            let width = self.app.settings.sidebar_width;
            let body = if self.read_aloud_panel_open {
                self.render_read_aloud_sidebar(cx)
            } else if self.search.mode == SearchMode::Global {
                self.render_global_search(cx)
            } else {
                let vault_name = self
                    .vault
                    .root
                    .native
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("Vault")
                    .to_owned();
                let toolbar = div()
                    .h(rems(SIDEBAR_TOOLBAR_HEIGHT / 16.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_end()
                    .px_3()
                    .border_b_1()
                    .border_color(BORDER)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(self.new_note_button("sidebar-new-note", cx))
                            .child(self.new_folder_button("sidebar-new-folder", cx))
                            .child(self.tree_sort_button(cx))
                            .child(self.collapse_tree_button(cx)),
                    );
                let footer = div()
                    .h(rems(36.0 / 16.0))
                    .flex_none()
                    .border_t_1()
                    .border_color(BORDER)
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_size(ui_text_px(&self.app.settings, 11.5))
                    .text_color(TEXT_MUTED)
                    .child(
                        div()
                            .id("vault-switcher-trigger")
                            .min_w(rems(0.0 / 16.0))
                            .flex_1()
                            .h(rems(28.0 / 16.0))
                            .px_2()
                            .rounded_sm()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                            .flex()
                            .items_center()
                            .gap_2()
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_vault_switcher(cx)))
                            .child(
                                div()
                                    .min_w(rems(0.0 / 16.0))
                                    .flex_1()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(vault_name),
                            )
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.app.settings, 12.0))
                                    .child("⌃"),
                            ),
                    )
                    .child(
                        div()
                            .id("vault-settings-trigger")
                            .size(rems(28.0 / 16.0))
                            .rounded_sm()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click(
                                cx.listener(|this, _, window, cx| this.open_settings(window, cx)),
                            )
                            .child(icons::icon(icons::SETTINGS, 16.0, ICON_MUTED)),
                    );
                let git_callout = self.render_git_sidebar_callout(cx);
                div()
                    .size_full()
                    .bg(BG_SIDEBAR)
                    .flex()
                    .flex_col()
                    .child(toolbar)
                    .child(self.render_tree(cx))
                    .when_some(git_callout, |sidebar, callout| sidebar.child(callout))
                    .child(footer)
            };

            div()
                .relative()
                .w(rems(width / 16.0))
                .h_full()
                .flex_none()
                .child(body)
                .child(
                    div()
                        .id("sidebar-resize-handle")
                        .absolute()
                        .right(rems(-2.0 / 16.0))
                        .top(rems(0.0 / 16.0))
                        .bottom(rems(0.0 / 16.0))
                        .w(rems(5.0 / 16.0))
                        .cursor(CursorStyle::ResizeLeftRight)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| this.begin_sidebar_resize(cx)),
                        ),
                )
        };
        div().h_full().flex().child(rail).child(content)
    }

    fn tree_sort_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("sidebar-sort")
            .size(rems(26.0 / 16.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .on_click(cx.listener(|this, _, _, cx| {
                this.vault.tree_sort = this.vault.tree_sort.next();
                let label = this.vault.tree_sort.label();
                this.show_notice(format!("File tree sort: {label}"));
                this.mark_session_dirty();
                cx.notify();
            }))
            .child(icons::icon(icons::SORT, 16.0, ICON_MUTED))
    }

    fn collapse_tree_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("sidebar-collapse")
            .size(rems(26.0 / 16.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .on_click(cx.listener(|this, _, _, cx| {
                if !this.vault.expanded.is_empty() {
                    this.vault.expanded.clear();
                    this.tree_expanded_epoch = this.tree_expanded_epoch.wrapping_add(1);
                    this.mark_session_dirty();
                }
                cx.notify();
            }))
            .child(icons::icon(icons::COLLAPSE, 16.0, ICON_MUTED))
    }

    fn rail_search_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let item = ActivityRailItem {
            section: ActivityRailSection::System,
            key: "search".into(),
        };
        let down_item = item.clone();
        let up_item = item;
        div()
            .id("rail-search")
            .size(rems(32.0 / 16.0))
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(&self.app.settings, 15.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, _| {
                    this.begin_activity_rail_drag(down_item.clone(), event.position);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    if this.finish_activity_rail_gesture(&up_item, cx) {
                        this.activate_global_search(window, cx);
                    }
                }),
            )
            .child(icons::icon(icons::SEARCH, 17.0, ICON_MUTED))
    }

    fn rail_read_aloud_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let item = ActivityRailItem {
            section: ActivityRailSection::System,
            key: "read-aloud".into(),
        };
        let down_item = item.clone();
        let up_item = item;
        div()
            .id("rail-read-aloud")
            .size(rems(32.0 / 16.0))
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(&self.app.settings, 15.0))
            .text_color(if self.read_aloud_panel_open {
                ACCENT
            } else {
                TEXT_MUTED
            })
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, _| {
                    this.begin_activity_rail_drag(down_item.clone(), event.position);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    if this.finish_activity_rail_gesture(&up_item, cx) {
                        this.open_read_aloud_panel(cx);
                    }
                }),
            )
            .child(icons::icon(
                icons::TTS_SPEAKER,
                17.0,
                if self.read_aloud_panel_open {
                    ACCENT
                } else {
                    ICON_MUTED
                },
            ))
    }

    fn render_read_aloud_sidebar(&self, cx: &mut Context<Self>) -> gpui::Div {
        let backend = self
            .read_aloud_backend_from_settings()
            .unwrap_or(SpeechBackend::System);
        let backend_name = backend.display_name().to_owned();
        let plugin_backend = match &backend {
            SpeechBackend::Plugin(backend) => Some((**backend).clone()),
            SpeechBackend::System => None,
        };
        let voice = if self.app.settings.read_aloud.voice.is_empty() {
            plugin_backend
                .as_ref()
                .map(|backend| backend.provider.default_voice.as_str())
                .unwrap_or("OS default")
                .to_owned()
        } else {
            self.app.settings.read_aloud.voice.clone()
        };
        let model = if self.app.settings.read_aloud.model.is_empty() {
            plugin_backend
                .as_ref()
                .map(|backend| backend.provider.default_model.as_str())
                .unwrap_or("System")
                .to_owned()
        } else {
            self.app.settings.read_aloud.model.clone()
        };
        let runtime_status = self.read_aloud_status_label();
        let control = |id: &'static str, label: String| {
            div()
                .id(id)
                .h(rems(30.0 / 16.0))
                .px_3()
                .rounded_md()
                .border_1()
                .border_color(BORDER)
                .bg(BG_TAB)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .text_size(ui_text_px(&self.app.settings, 10.5))
                .text_color(TEXT)
                .child(label)
        };
        let setting = |title: &'static str, description: String, value: String| {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(ui_text_px(&self.app.settings, 10.0))
                        .text_color(TEXT_MUTED)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(ui_text_px(&self.app.settings, 11.5))
                        .text_color(TEXT)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(value),
                )
                .child(
                    div()
                        .text_size(ui_text_px(&self.app.settings, 9.5))
                        .line_height(rems(1.0))
                        .text_color(TEXT_MUTED)
                        .child(description),
                )
        };
        let provider_origin = plugin_backend
            .as_ref()
            .and_then(|backend| backend.origin.as_ref())
            .map(|origin| origin.origin.clone())
            .unwrap_or_else(|| "No remote origin".into());
        let mut settings = div()
            .px_3()
            .py_3()
            .flex()
            .flex_col()
            .gap_4()
            .child(setting(
                "STATUS",
                concat!(
                    "Provider synthesis runs off the UI thread. One following chunk is prefetched ",
                    "normally; a third buffer slot is activated when measured synthesis throughput ",
                    "falls to real-time or slower."
                )
                .into(),
                runtime_status,
            ))
            .child(
                setting(
                    "SOURCE",
                    "Click to cycle System and enabled TTS providers.".into(),
                    backend_name,
                )
                .id("read-aloud-provider-setting")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.cycle_read_aloud_provider(cx))),
            );
        if plugin_backend.is_some() {
            settings = settings
                .child(
                    setting(
                        "VOICE",
                        "Click to cycle voices declared by the selected provider.".into(),
                        voice,
                    )
                    .id("read-aloud-voice-setting")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.cycle_read_aloud_voice(cx))),
                )
                .child(
                    setting(
                        "MODEL",
                        "Click to cycle models declared by the selected provider.".into(),
                        model,
                    )
                    .id("read-aloud-model-setting")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.cycle_read_aloud_model(cx))),
                )
                .child(setting(
                    "NETWORK",
                    "The host enforces the plugin manifest origin; consent is requested before first \
                     transmission."
                        .into(),
                    provider_origin,
                ));
        }
        settings = settings
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(setting(
                        "SPEED",
                        "Provider capability is applied when supported.".into(),
                        format!("{:.2}×", self.app.settings.read_aloud.speed),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(control("read-aloud-speed-down", "−".into()).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.adjust_read_aloud_speed(-0.10, cx)
                                }),
                            ))
                            .child(control("read-aloud-speed-up", "+".into()).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.adjust_read_aloud_speed(0.10, cx)
                                }),
                            )),
                    ),
            )
            .child(
                setting(
                    "FOLLOW",
                    "Manual editor scrolling disables follow while playback is active.".into(),
                    if self.read_aloud.follow {
                        "On".into()
                    } else {
                        "Off".into()
                    },
                )
                .id("read-aloud-follow-setting")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set_read_aloud_follow(!this.read_aloud.follow, cx)
                })),
            );

        let mut buffer_debug = div()
            .w_full()
            .border_t_1()
            .border_color(BORDER)
            .pt_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(ui_text_px(&self.app.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child("BUFFER DEBUG"),
            );
        for offset in 0..3 {
            buffer_debug = buffer_debug.child(
                div()
                    .flex()
                    .items_start()
                    .gap_2()
                    .child(
                        div()
                            .mt(rems(5.0 / 16.0))
                            .size(rems(7.0 / 16.0))
                            .rounded_full()
                            .flex_none()
                            .bg(self.read_aloud_buffer_state_color(offset)),
                    )
                    .child(
                        div()
                            .min_w(rems(0.0 / 16.0))
                            .text_size(ui_text_px(&self.app.settings, 9.5))
                            .line_height(rems(1.0))
                            .text_color(TEXT_MUTED)
                            .child(self.read_aloud_buffer_debug_line(offset)),
                    ),
            );
        }
        buffer_debug = buffer_debug.child(
            div()
                .mt_2()
                .pt_3()
                .border_t_1()
                .border_color(BORDER.with_alpha(0.55))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(ui_text_px(&self.app.settings, 10.0))
                        .text_color(TEXT_MUTED)
                        .child("BACKGROUND RECORD"),
                )
                .child(
                    div()
                        .text_size(ui_text_px(&self.app.settings, 9.5))
                        .line_height(rems(1.0))
                        .text_color(match self.read_aloud_recording.status {
                            RecordingStatus::Error => ERROR,
                            RecordingStatus::Finished => SUCCESS,
                            RecordingStatus::Rendering => ACCENT,
                            RecordingStatus::Idle => TEXT_MUTED,
                        })
                        .child(self.read_aloud_recording_debug_line()),
                ),
        );
        settings = settings.child(buffer_debug);

        div()
            .size_full()
            .bg(BG_SIDEBAR)
            .flex()
            .flex_col()
            .child(
                div()
                    .h(rems(SIDEBAR_TOOLBAR_HEIGHT / 16.0))
                    .flex_none()
                    .px_3()
                    .border_b_1()
                    .border_color(BORDER)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 12.5))
                            .text_color(TEXT)
                            .child("Read Aloud"),
                    )
                    .child(
                        div()
                            .id("read-aloud-sidebar-close")
                            .size(rems(26.0 / 16.0))
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .on_click(cx.listener(|this, _, _, cx| this.show_file_tree(cx)))
                            .child("×"),
                    ),
            )
            .child(
                div()
                    .id("read-aloud-settings-scroll")
                    .flex_1()
                    .min_h(rems(0.0 / 16.0))
                    .overflow_y_scroll()
                    .child(settings),
            )
            .child(
                div()
                    .border_t_1()
                    .border_color(BORDER)
                    .px_3()
                    .py_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        control(
                            "read-aloud-sidebar-toggle",
                            if self.read_aloud.status == PlaybackStatus::Paused {
                                "Resume".into()
                            } else if matches!(
                                self.read_aloud.status,
                                PlaybackStatus::Preparing | PlaybackStatus::Playing
                            ) {
                                "Pause".into()
                            } else {
                                "Start".into()
                            },
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_read_aloud(cx))),
                    )
                    .child(
                        control(
                            "read-aloud-sidebar-record",
                            if self.read_aloud_recording.status == RecordingStatus::Rendering {
                                "Cancel record".into()
                            } else {
                                "Record".into()
                            },
                        )
                        .on_click(
                            cx.listener(|this, _, _, cx| this.toggle_read_aloud_recording(cx)),
                        ),
                    )
                    .child(
                        control("read-aloud-sidebar-stop", "Stop".into())
                            .on_click(cx.listener(|this, _, _, cx| this.stop_read_aloud(cx))),
                    ),
            )
    }

    fn rail_open_vault_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let item = ActivityRailItem {
            section: ActivityRailSection::System,
            key: "open-vault".into(),
        };
        let down_item = item.clone();
        let up_item = item;
        div()
            .id("rail-open-vault")
            .size(rems(32.0 / 16.0))
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(&self.app.settings, 15.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, _| {
                    this.begin_activity_rail_drag(down_item.clone(), event.position);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    if this.finish_activity_rail_gesture(&up_item, cx) {
                        this.show_file_tree(cx);
                    }
                }),
            )
            .child(icons::icon(icons::FOLDER, 17.0, ICON_MUTED))
    }

    fn rail_plugin_button(
        &self,
        plugin_id: String,
        command_id: String,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let element_id = SharedString::from(format!("rail-plugin-{plugin_id}-{command_id}"));
        let item = ActivityRailItem {
            section: ActivityRailSection::Community,
            key: activity_rail_plugin_key(&plugin_id, &command_id),
        };
        let down_item = item.clone();
        let up_item = item;
        let run_plugin_id = plugin_id.clone();
        let run_command_id = command_id.clone();
        let plugin = self
            .plugin_catalog
            .plugins
            .iter()
            .find(|plugin| plugin.manifest.id == plugin_id);
        let visual_color =
            plugin_manifest_color(plugin.and_then(|plugin| plugin.manifest.color.as_deref()));
        let visual_icon = if plugin.is_some_and(|plugin| plugin.manifest.icon.is_some()) {
            icons::plugin_icon(&plugin_id, 17.0, visual_color)
        } else {
            icons::icon(icons::PLAY, 17.0, visual_color)
        };
        div()
            .id(element_id)
            .size(rems(32.0 / 16.0))
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(&self.app.settings, 15.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, _| {
                    this.begin_activity_rail_drag(down_item.clone(), event.position);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    if this.finish_activity_rail_gesture(&up_item, cx) {
                        this.open_plugin_command_picker_or_run(
                            run_plugin_id.clone(),
                            run_command_id.clone(),
                            cx,
                        );
                    }
                }),
            )
            .child(visual_icon)
    }

    fn rail_new_note_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let item = ActivityRailItem {
            section: ActivityRailSection::System,
            key: "new-note".into(),
        };
        let down_item = item.clone();
        let up_item = item;
        div()
            .id("rail-new-note")
            .size(rems(32.0 / 16.0))
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(&self.app.settings, 15.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, _| {
                    this.begin_activity_rail_drag(down_item.clone(), event.position);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    if this.finish_activity_rail_gesture(&up_item, cx) {
                        this.spawn_create(false);
                        this.show_notice("Creating note…");
                        cx.notify();
                    }
                }),
            )
            .child(icons::icon(icons::EDIT, 17.0, ICON_MUTED))
    }

    fn new_note_button(
        &self,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .size(rems(26.0 / 16.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(&self.app.settings, 14.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_click(cx.listener(|this, _, _, cx| {
                this.spawn_create(false);
                this.show_notice("Creating note…");
                cx.notify();
            }))
            .child(icons::icon(icons::EDIT, 16.0, ICON_MUTED))
    }

    fn new_folder_button(
        &self,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .size(rems(26.0 / 16.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(&self.app.settings, 14.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_click(cx.listener(|this, _, _, cx| {
                this.spawn_create(true);
                this.show_notice("Creating folder…");
                cx.notify();
            }))
            .child(icons::icon(icons::FOLDER_PLUS, 16.0, ICON_MUTED))
    }

    fn top_open_vault_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("top-open-vault")
            .size(rems(26.0 / 16.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(&self.app.settings, 14.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_click(cx.listener(|this, _, _, cx| this.show_file_tree(cx)))
            .child(icons::icon(icons::FOLDER, 17.0, ICON_MUTED))
    }

    fn top_toggle_sidebar_button(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("top-toggle-sidebar")
            .size(rems(26.0 / 16.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(&self.app.settings, 14.0))
            .text_color(TEXT_MUTED)
            .cursor_pointer()
            .hover(|s| s.bg(BG_HOVER).text_color(TEXT))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
            .child(icons::icon(icons::PANEL_LEFT, 16.0, ICON_MUTED))
    }

    fn render_search_correction_strip(&self, cx: &mut Context<Self>) -> Option<gpui::Div> {
        if self.search.query.trim().is_empty()
            || self.search.forced_raw
            || !self.search.loose_search
        {
            return None;
        }
        let mut action_suggestion = None;
        let (message, action_label) =
            if let Some(interpretation) = self.search.interpretation.as_ref() {
                match interpretation.kind {
                    QueryInterpretationKind::LayoutCorrection => (
                        format!(
                            "Searching as “{}” · keyboard layout corrected",
                            interpretation.effective_query
                        ),
                        "Search as typed",
                    ),
                    QueryInterpretationKind::TypoSuggestion => {
                        let suggestion = interpretation.suggestion.clone()?;
                        action_suggestion = Some(suggestion.clone());
                        (format!("Did you mean “{suggestion}”?"), "Search")
                    }
                    QueryInterpretationKind::TypoFallback => (
                        format!("Showing results for “{}”", interpretation.effective_query),
                        "Search as typed",
                    ),
                    QueryInterpretationKind::Raw => {
                        let remapped = self.search.spotlight_navigation_layout.clone()?;
                        (
                            format!("File matches use keyboard layout “{remapped}”"),
                            "Search as typed",
                        )
                    }
                }
            } else {
                let remapped = self.search.spotlight_navigation_layout.clone()?;
                (
                    format!("File matches use keyboard layout “{remapped}”"),
                    "Search as typed",
                )
            };
        let weak_action = action_suggestion.clone();
        Some(
            div()
                .min_h(rems(30.0 / 16.0))
                .px_3()
                .py_1()
                .border_b_1()
                .border_color(BORDER)
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .text_size(ui_text_px(&self.app.settings, 10.5))
                .text_color(TEXT_MUTED)
                .child(
                    div()
                        .min_w(rems(0.0 / 16.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(message),
                )
                .child(
                    div()
                        .id("search-correction-action")
                        .flex_none()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .text_color(LINK)
                        .cursor_pointer()
                        .hover(|style| style.bg(BG_HOVER))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(suggestion) = weak_action.clone() {
                                this.accept_search_suggestion(suggestion);
                            } else {
                                this.search_as_typed();
                            }
                            cx.notify();
                        }))
                        .child(action_label),
                ),
        )
    }

    fn render_global_search(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let mut results = div()
            .id("global-search-scroll")
            .flex_1()
            .overflow_y_scroll();
        for (index, item) in self.search.global_paths.iter().enumerate() {
            let selected = index == self.search.selected;
            let detail = self.display_path_item_detail(item);
            let mut row = div()
                .id(SharedString::from(format!("search-fast-{index}")))
                .h(rems(SEARCH_RESULT_HEIGHT / 16.0))
                .px_3()
                .py_1()
                .border_b_1()
                .border_color(BORDER)
                .flex()
                .flex_col()
                .justify_center()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .child(
                    div()
                        .h(rems(20.0 / 16.0))
                        .min_w(rems(0.0 / 16.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(ui_text_px(&self.app.settings, 13.5))
                        .text_color(TEXT)
                        .child(self.display_name_for_path(&item.relative_path, &item.file_name)),
                )
                .child(
                    div()
                        .h(rems(20.0 / 16.0))
                        .min_w(rems(0.0 / 16.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(ui_text_px(&self.app.settings, 12.0))
                        .text_color(TEXT_MUTED)
                        .child(detail),
                );
            if selected {
                row = row.bg(BG_SELECTED);
            }
            let file_id = item.file_id;
            row = row.on_click(cx.listener(move |this, _, _, cx| {
                this.search.pending_jump = None;
                this.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
                this.search.input_focused = false;
                cx.notify();
            }));
            results = results.child(row);
        }
        let fast_count = self.search.global_paths.len();
        for (index, hit) in self.search.global_results.iter().enumerate() {
            let row_index = fast_count.saturating_add(index);
            let selected = row_index == self.search.selected;
            let snippet_text = single_line_snippet(&hit.snippet);
            let highlights = snippet_highlights(&snippet_text, &hit.terms)
                .into_iter()
                .map(|range| {
                    (
                        range,
                        HighlightStyle {
                            color: Some(Hsla::from(TEXT)),
                            background_color: Some(Hsla::from(SEARCH_MATCH_BG)),
                            ..Default::default()
                        },
                    )
                })
                .collect::<Vec<_>>();
            let snippet = StyledText::new(snippet_text).with_highlights(highlights);
            let mut row = div()
                .id(SharedString::from(format!("search-{row_index}")))
                .h(rems(SEARCH_RESULT_HEIGHT / 16.0))
                .px_3()
                .py_1()
                .border_b_1()
                .border_color(BORDER)
                .flex()
                .flex_col()
                .justify_center()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .child(
                    div()
                        .h(rems(20.0 / 16.0))
                        .min_w(rems(0.0 / 16.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(ui_text_px(&self.app.settings, 13.5))
                        .text_color(TEXT)
                        .child(self.display_name_for_search_path(&hit.relative_path)),
                )
                .child(
                    div()
                        .h(rems(20.0 / 16.0))
                        .min_w(rems(0.0 / 16.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(ui_text_px(&self.app.settings, 12.0))
                        .text_color(TEXT_MUTED)
                        .child(snippet),
                );
            if selected {
                row = row.bg(BG_SELECTED);
            }
            let file_id = self
                .vault
                .tree
                .nodes
                .iter()
                .find(|node| node.relative_path.0.as_str() == hit.relative_path)
                .map(|node| node.id);
            let pending = PendingSearchJump {
                relative_path: hit.relative_path.clone(),
                terms: hit.terms.clone(),
                range_hint: hit.match_range.clone(),
            };
            row = row.on_click(cx.listener(move |this, _, _, cx| {
                if let Some(file_id) = file_id {
                    this.search.pending_jump = Some(pending.clone());
                    this.navigate_to_file(file_id, NavigationDisposition::CurrentTab);
                    this.search.input_focused = false;
                    cx.notify();
                }
            }));
            results = results.child(row);
        }
        let query = self.search.query.clone();
        let caret_utf16 = self.search_input_caret_utf16();
        let caret_byte = utf8_offset_for_utf16_in_str(&query, caret_utf16, false);
        let selection = self
            .normalized_search_input_utf16_range(&self.search.input_selection_utf16)
            .unwrap_or(caret_utf16..caret_utf16);
        let selection_start_byte = utf8_offset_for_utf16_in_str(&query, selection.start, false);
        let selection_end_byte = utf8_offset_for_utf16_in_str(&query, selection.end, true);
        let selection_style = HighlightStyle {
            color: Some(Hsla::from(TEXT)),
            background_color: Some(Hsla::from(EDITOR_SELECTION_BG)),
            ..Default::default()
        };
        let before_text = query[..caret_byte].to_owned();
        let mut before_highlights = Vec::new();
        if !selection.is_empty() && !self.search.input_selection_reversed {
            before_highlights.push((selection_start_byte..selection_end_byte, selection_style));
        }
        let prompt_before = StyledText::new(before_text).with_highlights(before_highlights);
        let after_text = if query.is_empty() {
            "Search notes…".to_owned()
        } else {
            query[caret_byte..].to_owned()
        };
        let mut after_highlights = Vec::new();
        if !selection.is_empty() && self.search.input_selection_reversed {
            after_highlights.push((
                0..selection_end_byte.saturating_sub(selection_start_byte),
                selection_style,
            ));
        }
        let prompt_after = StyledText::new(after_text).with_highlights(after_highlights);
        let prompt_color = if query.is_empty() { TEXT_MUTED } else { TEXT };
        let caret_text = if self.search.input_focused && self.caret_visible {
            "▏"
        } else {
            ""
        };
        let input_entity = cx.entity();
        let input_focus = self.focus_handle.clone();
        let input_bounds = self.search_input_bounds.clone();

        div()
            .w_full()
            .h_full()
            .bg(BG_SIDEBAR)
            .flex()
            .flex_col()
            .child(
                div()
                    .h(rems(SEARCH_INPUT_HEIGHT / 16.0))
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_1()
                    .border_b_1()
                    .border_color(BORDER)
                    .text_size(ui_text_px(&self.app.settings, 13.0))
                    .text_color(TEXT)
                    .child(
                        div()
                            .id("search-back-to-tree")
                            .size(rems(28.0 / 16.0))
                            .flex_none()
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.search.mode = SearchMode::None;
                                this.search.input_focused = false;
                                this.search.pending_jump = None;
                                this.reset_caret_blink();
                                window.focus(&this.focus_handle);
                                cx.notify();
                            }))
                            .child(icons::icon(icons::ARROW_LEFT, 15.0, ICON_MUTED)),
                    )
                    .child(
                        div()
                            .id("global-search-input")
                            .relative()
                            .flex_1()
                            .min_w(rems(0.0 / 16.0))
                            .h(rems(30.0 / 16.0))
                            .px_2()
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .cursor(CursorStyle::IBeam)
                            .text_size(ui_text_px(&self.app.settings, 14.0))
                            .text_color(prompt_color)
                            .when(self.search.input_focused, |input| input.bg(BG_TAB))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                                    this.begin_search_input_pointer(event, window, cx);
                                }),
                            )
                            .child(prompt_before)
                            .child(
                                div()
                                    .relative()
                                    .w(px(0.0))
                                    .h(rems(20.0 / 16.0))
                                    .flex_none()
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px(0.0))
                                            .top(px(0.0))
                                            .text_color(TEXT)
                                            .child(caret_text),
                                    ),
                            )
                            .child(prompt_after)
                            .child(
                                canvas(
                                    move |bounds, _, _| {
                                        *input_bounds.borrow_mut() = Some(bounds);
                                    },
                                    move |bounds, _, window, app| {
                                        window.handle_input(
                                            &input_focus,
                                            ElementInputHandler::new(bounds, input_entity.clone()),
                                            app,
                                        );
                                    },
                                )
                                .absolute()
                                .top(rems(0.0 / 16.0))
                                .right(rems(8.0 / 16.0))
                                .bottom(rems(0.0 / 16.0))
                                .left(rems(8.0 / 16.0)),
                            ),
                    )
                    .child(
                        div()
                            .id("global-search-loose-toggle")
                            .flex_none()
                            .h(rems(28.0 / 16.0))
                            .px_2()
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(ui_text_px(&self.app.settings, 10.5))
                            .text_color(if self.search.loose_search {
                                TEXT
                            } else {
                                TEXT_MUTED
                            })
                            .when(self.search.loose_search, |control| control.bg(BG_SELECTED))
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_loose_search();
                                cx.notify();
                            }))
                            .child("Loose"),
                    ),
            )
            .when_some(self.render_search_correction_strip(cx), |root, strip| {
                root.child(strip)
            })
            .child(results)
    }

    fn render_topbar(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let editor_focus_active = self.editor_focus_mode_active();
        let left_width = if self.app.sidebar_visible {
            RAIL_WIDTH + self.app.settings.sidebar_width
        } else {
            144.0
        };
        let left_chrome = (!editor_focus_active).then(|| {
            div()
                .w(rems(left_width / 16.0))
                .h_full()
                .flex_none()
                .border_r_1()
                .border_color(BORDER)
                .bg(BG_TAB)
                .pl(rems(76.0 / 16.0))
                .pr_2()
                .flex()
                .items_center()
                .gap_1()
                .child(self.top_open_vault_button(cx))
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .window_control_area(WindowControlArea::Drag),
                )
                .child(self.top_toggle_sidebar_button(cx))
        });

        let mut controls = div()
            .flex_1()
            .min_w(rems(0.0 / 16.0))
            .h_full()
            .bg(BG_TAB)
            .flex()
            .items_center()
            .px_3()
            .gap_1();
        if editor_focus_active {
            controls = controls.pl(rems(76.0 / 16.0));
        }
        controls = controls
            .child(self.history_button(
                "editor-back",
                icons::ARROW_LEFT,
                self.vault.can_go_back(),
                true,
                cx,
            ))
            .child(self.history_button(
                "editor-forward",
                icons::ARROW_RIGHT,
                self.vault.can_go_forward(),
                false,
                cx,
            ))
            .child(self.render_git_navigation_controls(cx))
            .child(
                div()
                    .flex_1()
                    .min_w(rems(24.0 / 16.0))
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .when(self.editor.scrolled_from_top, |controls| {
                controls.child(self.render_scroll_to_top_control(cx))
            })
            .child(self.render_reading_mode_control(cx))
            .child(self.render_document_more_control(cx))
            .child(self.render_editor_focus_control(cx));

        div()
            .h(rems(NORMAL_TOPBAR_HEIGHT / 16.0))
            .w_full()
            .flex_none()
            .bg(BG_TAB_BAR)
            .border_b_1()
            .border_color(BORDER)
            .flex()
            .items_center()
            .when_some(left_chrome, |topbar, chrome| topbar.child(chrome))
            .child(controls)
    }

    fn render_tabbar(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let left_width = if self.app.sidebar_visible {
            RAIL_WIDTH + self.app.settings.sidebar_width
        } else {
            0.0
        };
        let mut tabs = div()
            .h_full()
            .flex_1()
            .min_w(rems(0.0 / 16.0))
            .overflow_hidden()
            .bg(BG_TAB)
            .flex()
            .items_center();

        if self.vault.tabs.is_empty() {
            tabs = tabs.child(
                div()
                    .h_full()
                    .min_w(rems(0.0 / 16.0))
                    .max_w(rems(220.0 / 16.0))
                    .px_3()
                    .flex()
                    .items_center()
                    .text_size(ui_text_px(&self.app.settings, 12.5))
                    .text_color(TEXT_MUTED)
                    .child("No open flow"),
            );
        } else {
            for tab in self.vault.tabs.clone() {
                let tab_id = tab.id;
                let file_id = tab.current_file;
                let active = self.vault.active_tab == Some(tab_id);
                let label = file_id
                    .and_then(|file_id| {
                        self.vault
                            .file_to_document
                            .get(&file_id)
                            .and_then(|document_id| self.vault.documents.get(document_id))
                            .map(|document| {
                                if let Some(entry) =
                                    self.external_workspace.as_ref().and_then(|session| {
                                        session.entry_for_cache(&document.relative_path)
                                    })
                                {
                                    let mark = match document.disk.save_state {
                                        SaveState::Dirty { .. } | SaveState::Saving { .. } => " •",
                                        SaveState::Conflict { .. } | SaveState::Error { .. } => {
                                            " !"
                                        }
                                        _ => "",
                                    };
                                    format!("{}{mark}", entry.display_name)
                                } else {
                                    tab_label(document)
                                }
                            })
                            .or_else(|| {
                                self.vault.tree.node(file_id).map(|node| {
                                    let fallback = node
                                        .relative_path
                                        .0
                                        .file_stem()
                                        .unwrap_or(node.name.as_str());
                                    self.display_name_for_path(&node.relative_path, fallback)
                                })
                            })
                    })
                    .unwrap_or_else(|| "New tab".into());
                let select = div()
                    .id(SharedString::from(format!("tab-select-{}", tab_id.0)))
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .h_full()
                    .pl_3()
                    .pr_1()
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.rename_edit.is_some() && !this.commit_rename() {
                            cx.notify();
                            return;
                        }
                        this.context_menu = None;
                        this.activate_tab_flow(tab_id);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .min_w(rems(0.0 / 16.0))
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(label),
                    );
                let close = div()
                    .id(SharedString::from(format!("tab-close-{}", tab_id.0)))
                    .size(rems(26.0 / 16.0))
                    .mr_1()
                    .rounded_sm()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(TEXT_MUTED)
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                    .on_click(cx.listener(move |this, _, _, cx| this.request_close_tab(tab_id, cx)))
                    .child(icons::icon(icons::CLOSE, 13.0, ICON_MUTED));
                tabs = tabs.child(
                    div()
                        .id(SharedString::from(format!("tab-{}", tab_id.0)))
                        .h_full()
                        .flex_1()
                        .min_w(rems(92.0 / 16.0))
                        .max_w(rems(250.0 / 16.0))
                        .overflow_hidden()
                        .flex()
                        .items_center()
                        .border_r_1()
                        .border_color(BORDER)
                        .text_size(ui_text_px(&self.app.settings, 12.5))
                        .text_color(if active { TEXT } else { TEXT_MUTED })
                        .bg(if active {
                            BG_TAB_ACTIVE
                        } else {
                            BG_TAB_INACTIVE
                        })
                        .child(select)
                        .child(close),
                );
            }
        }
        tabs = tabs.child(
            div()
                .id("tab-strip-empty-area")
                .flex_1()
                .min_w(rems(28.0 / 16.0))
                .h_full()
                // This part of the strip is an interactive double-click target, not a native
                // titlebar drag region. Keeping WindowControlArea::Drag here lets macOS consume
                // the double click as a window zoom before InkVault can open the empty flow.
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        if event.click_count >= 2 {
                            this.open_empty_tab();
                            cx.notify();
                        }
                    }),
                ),
        );

        div()
            .h(rems(TABBAR_HEIGHT / 16.0))
            .w_full()
            .flex_none()
            .bg(BG_TAB_BAR)
            .border_b_1()
            .border_color(BORDER)
            .flex()
            .when(left_width > 0.0, |bar| {
                bar.child(
                    div()
                        .w(rems(left_width / 16.0))
                        .h_full()
                        .flex_none()
                        .bg(BG_SIDEBAR)
                        .border_r_1()
                        .border_color(BORDER),
                )
            })
            .child(tabs)
    }

    fn render_document_more_control(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let enabled = self.vault.active_file().is_some();
        div()
            .id("document-more-control")
            .w(rems(36.0 / 16.0))
            .h(rems(30.0 / 16.0))
            .flex_none()
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .when(enabled, |button| {
                button
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                            this.open_context_menu(ContextMenuTarget::Document, event.position);
                            cx.notify();
                        }),
                    )
            })
            .child(icons::icon(
                icons::MORE,
                17.0,
                if enabled { TEXT_MUTED } else { ICON_MUTED },
            ))
    }

    fn render_git_navigation_controls(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut controls = div().flex_none().flex().items_center().gap_1();
        if !matches!(self.git.repo_state, GitRepoState::Ready)
            || self.vault.active_document.is_none()
        {
            return controls;
        }

        let changed = self.active_git_file_changed();
        let preview = self.editor_is_historical_preview();
        let history_color = if preview {
            WARNING
        } else if changed {
            LINK
        } else {
            TEXT_MUTED
        };
        let history_active = self.git.history_open;
        controls = controls.child(
            div()
                .id("git-history-toggle")
                .size(rems(EDITOR_TOOLBAR_CONTROL_SIZE / 16.0))
                .rounded_sm()
                .bg(if history_active { BG_SELECTED } else { BG_ROOT })
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(|this, _, _, cx| this.toggle_git_history(cx)))
                .child(icons::icon(icons::GIT_HISTORY, 16.0, history_color)),
        );

        if preview {
            let preview_label = self
                .git
                .preview
                .as_ref()
                .and_then(|preview| preview.committed_at.as_deref())
                .map(git_history_date_label)
                .map_or_else(|| "PREVIEW".to_owned(), |date| format!("PREVIEW · {date}"));
            controls = controls.child(
                div()
                    .h(rems(24.0 / 16.0))
                    .px_2()
                    .rounded_sm()
                    .bg(BG_SELECTED)
                    .flex()
                    .items_center()
                    .text_size(ui_text_px(&self.app.settings, 9.5))
                    .text_color(WARNING)
                    .child(preview_label),
            );
        }
        controls
    }

    fn active_git_file_changed(&self) -> bool {
        self.git.active_status.as_ref().is_some_and(|active| {
            self.vault.active_document == Some(active.document_id)
                && self
                    .vault
                    .documents
                    .get(&active.document_id)
                    .is_some_and(|document| {
                        document.relative_path.0.as_str() == active.path
                            && document.editor.revision() == active.document_revision
                    })
                && active.status.changed
        })
    }

    fn editor_focus_mode_active(&self) -> bool {
        self.app
            .workspace_block_focus
            .is_active(WorkspaceBlockTarget::Editor)
    }

    fn toggle_editor_focus_mode(&mut self, cx: &mut Context<Self>) {
        let already_active = self.editor_focus_mode_active();
        if !already_active && self.vault.active_file().is_none() {
            return;
        }
        if !already_active && self.rename_edit.is_some() && !self.commit_rename() {
            cx.notify();
            return;
        }
        if self
            .app
            .workspace_block_focus
            .toggle(WorkspaceBlockTarget::Editor)
        {
            // Focus mode changes only transient workspace composition. Persisted sidebar/status
            // preferences remain untouched so the exact shell returns on the second toggle.
            self.context_menu = None;
            self.git.history_open = false;
            self.sidebar_resize_active = false;
            self.scrollbar_drag = None;
            self.minimap_drag_active = false;
            self.persist_vault_presentation();
            cx.notify();
        }
    }

    fn render_scroll_to_top_control(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("editor-scroll-top")
            .w(rems(36.0 / 16.0))
            .h(rems(30.0 / 16.0))
            .flex_none()
            .rounded_sm()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| {
                this.scroll_editor_to_top(cx);
            }))
            .child(icons::icon(icons::ARROW_UP, 16.0, ICON))
    }

    fn render_editor_focus_control(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let active = self.editor_focus_mode_active();
        let enabled = active || self.vault.active_file().is_some();
        div()
            .id("editor-focus-control")
            .w(rems(36.0 / 16.0))
            .h(rems(30.0 / 16.0))
            .flex_none()
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .when(enabled, |button| {
                button
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_editor_focus_mode(cx)))
            })
            .child(icons::icon(
                icons::FOCUS_EXPAND,
                16.0,
                if active { ACCENT } else { TEXT_MUTED },
            ))
    }

    fn render_reading_mode_control(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let active = self.app.settings.reading_mode;
        div()
            .w(rems(36.0 / 16.0))
            .h(rems(30.0 / 16.0))
            .flex_none()
            .rounded_sm()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .justify_center()
            .id("reading-mode-control")
            .on_click(cx.listener(|this, _, _, cx| this.toggle_reading_mode(cx)))
            .child(icons::icon(
                icons::BOOK_OPEN,
                16.0,
                if active { ACCENT } else { TEXT_MUTED },
            ))
    }

    fn render_git_history_popup(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        if !self.git.history_open || !matches!(self.git.repo_state, GitRepoState::Ready) {
            return div().id("git-history-popup-empty");
        }

        let active_history_path = self.vault.active_document.and_then(|document_id| {
            self.vault
                .documents
                .get(&document_id)
                .map(|document| (document_id, document.relative_path.0.as_str()))
        });
        let history_scope_matches = active_history_path.is_some_and(|(document_id, path)| {
            self.git.history_for_document == Some(document_id)
                && self.git.history_for_path.as_deref() == Some(path)
        });
        let max_visible_rows = 5usize;
        let row_height = 38.0;
        let visible_rows = self.git.history_entries.len().clamp(1, max_visible_rows);
        let list_height = row_height * visible_rows as f32;

        let rows = if !history_scope_matches {
            div()
                .h(px(list_height))
                .px_3()
                .flex()
                .items_center()
                .text_size(ui_text_px(&self.app.settings, 11.5))
                .text_color(TEXT_MUTED)
                .child("History scope changed; reopen Git history for this note.")
                .into_any_element()
        } else if self.git.history_entries.is_empty() {
            div()
                .h(px(list_height))
                .px_3()
                .flex()
                .items_center()
                .text_size(ui_text_px(&self.app.settings, 11.5))
                .text_color(TEXT_MUTED)
                .child(if self.git.history_loading {
                    "Loading Git history…"
                } else {
                    "No commits for this note yet."
                })
                .into_any_element()
        } else {
            if self.git_history_list.item_count() != self.git.history_entries.len() {
                self.git_history_list.reset(self.git.history_entries.len());
            }
            let entries = self.git.history_entries.clone();
            let selected_oid = self
                .git
                .preview
                .as_ref()
                .map(|preview| preview.commit_oid.clone());
            let loading_oid = self.git.preview_loading_oid.clone();
            let settings = self.app.settings.clone();
            let weak = cx.weak_entity();
            list(
                self.git_history_list.clone(),
                move |index, _window, _app| {
                    let entry = entries[index].clone();
                    let oid_for_preview = entry.oid.clone();
                    let oid_for_restore = entry.oid.clone();
                    let selected = selected_oid.as_deref() == Some(entry.oid.as_str());
                    let loading = loading_oid.as_deref() == Some(entry.oid.as_str());
                    let active = selected || loading;
                    let stats = if entry.binary {
                        "binary".to_owned()
                    } else {
                        format!("+{}  -{}", entry.added, entry.deleted)
                    };
                    let preview_weak = weak.clone();
                    let restore_weak = weak.clone();
                    div()
                        .id(SharedString::from(format!("git-history-row-{index}")))
                        .w_full()
                        .h(px(row_height))
                        .px_2()
                        .rounded_md()
                        .bg(if active { BG_SELECTED } else { BG_TAB })
                        .cursor_pointer()
                        .hover(|style| style.bg(BG_HOVER))
                        .flex()
                        .items_center()
                        .gap_2()
                        .on_click(move |_, _, app| {
                            let _ = preview_weak.update(app, |this, cx| {
                                this.request_git_preview(oid_for_preview.clone(), false, cx);
                            });
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w(rems(0.0 / 16.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(ui_text_px(&settings, 10.5))
                                .text_color(if active { TEXT } else { TEXT_CHROME })
                                .child(if loading {
                                    "Loading…".to_owned()
                                } else {
                                    git_history_date_label(&entry.committed_at)
                                }),
                        )
                        .child(
                            div()
                                .ml_auto()
                                .flex_none()
                                .min_w(rems(112.0 / 16.0))
                                .flex()
                                .items_center()
                                .justify_end()
                                .gap_2()
                                .text_size(ui_text_px(&settings, 9.5))
                                .text_color(TEXT_MUTED)
                                .child(stats)
                                .child(
                                    div()
                                        .id(SharedString::from(format!(
                                            "git-history-restore-{index}"
                                        )))
                                        .size(rems(26.0 / 16.0))
                                        .flex_none()
                                        .rounded_sm()
                                        .cursor_pointer()
                                        .hover(|style| style.bg(BG_SELECTED))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_click(move |_, _, app| {
                                            app.stop_propagation();
                                            let _ = restore_weak.update(app, |this, cx| {
                                                this.request_git_preview(
                                                    oid_for_restore.clone(),
                                                    true,
                                                    cx,
                                                );
                                            });
                                        })
                                        .child(icons::icon(icons::PLAY, 14.0, LINK)),
                                ),
                        )
                        .into_any_element()
                },
            )
            .h(px(list_height))
            .w_full()
            .into_any_element()
        };

        let history_range = if history_scope_matches && !self.git.history_entries.is_empty() {
            let newest = self
                .git
                .history_entries
                .first()
                .map(|entry| git_history_day_label(&entry.committed_at));
            let oldest = self
                .git
                .history_entries
                .last()
                .map(|entry| git_history_day_label(&entry.committed_at));
            oldest.zip(newest).map(|(oldest, newest)| {
                if oldest == newest {
                    oldest
                } else {
                    format!("{oldest} — {newest}")
                }
            })
        } else {
            None
        };
        let read_only = self.editor_is_read_only();
        let editor_focus_active = self.editor_focus_mode_active();
        let editor_left = if editor_focus_active {
            0.0
        } else if self.app.sidebar_visible {
            RAIL_WIDTH + self.app.settings.sidebar_width
        } else {
            144.0
        };
        // Keep this anchor derived from the same toolbar geometry as the Git button. In focus
        // mode the editor starts at the window's left edge; in the normal workspace it starts
        // after the activity rail and (when visible) the sidebar. The button itself follows the
        // two 28px history controls inside the toolbar's 12px leading padding.
        let git_button_left = editor_left
            + EDITOR_TOOLBAR_HORIZONTAL_PADDING
            + 2.0 * (EDITOR_TOOLBAR_CONTROL_SIZE + EDITOR_TOOLBAR_CONTROL_GAP);
        let popup_top = NORMAL_TOPBAR_HEIGHT
            + if !editor_focus_active && self.app.settings.show_tabs {
                TABBAR_HEIGHT
            } else {
                0.0
            }
            + GIT_HISTORY_POPUP_GAP;

        let mut header_actions = div().flex().items_center().gap_1();
        if read_only {
            header_actions = header_actions.child(
                div()
                    .id("git-history-cancel-preview")
                    .h(rems(28.0 / 16.0))
                    .px_2()
                    .rounded_md()
                    .border_1()
                    .border_color(WARNING)
                    .text_color(WARNING)
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .flex()
                    .items_center()
                    .text_size(ui_text_px(&self.app.settings, 10.5))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.editor_is_historical_preview() {
                            this.close_git_preview();
                        }
                        if this.app.settings.reading_mode {
                            this.toggle_reading_mode(cx);
                        } else {
                            cx.notify();
                        }
                    }))
                    .child("Cancel"),
            );
        } else if self.active_git_file_changed() {
            header_actions = header_actions.child(
                div()
                    .id("git-history-commit-now")
                    .h(rems(28.0 / 16.0))
                    .px_2()
                    .rounded_md()
                    .border_1()
                    .border_color(LINK)
                    .text_color(LINK)
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .flex()
                    .items_center()
                    .text_size(ui_text_px(&self.app.settings, 10.5))
                    .on_click(cx.listener(|this, _, _, cx| this.request_git_commit(cx)))
                    .child(if self.git.operation_in_flight {
                        "Committing…"
                    } else {
                        "Commit now"
                    }),
            );
        }
        header_actions = header_actions.child(
            div()
                .id("git-history-close")
                .size(rems(28.0 / 16.0))
                .rounded_sm()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.git.history_open = false;
                    this.close_git_preview();
                    cx.notify();
                }))
                .child(icons::icon(icons::CLOSE, 13.0, ICON_MUTED)),
        );

        div()
            .id("git-history-popup")
            .absolute()
            .top(rems(popup_top / 16.0))
            .left(rems(git_button_left / 16.0))
            .w(rems(390.0 / 16.0))
            .rounded_xl()
            .overflow_hidden()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .shadow_lg()
            .occlude()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(rems(44.0 / 16.0))
                    .flex_none()
                    .px_3()
                    .border_b_1()
                    .border_color(BORDER)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .min_w(rems(0.0 / 16.0))
                            .flex_1()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_none()
                                    .text_size(ui_text_px(&self.app.settings, 12.5))
                                    .text_color(TEXT)
                                    .child("Git history"),
                            )
                            .when_some(history_range, |title, range| {
                                title.child(
                                    div()
                                        .min_w(rems(0.0 / 16.0))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_size(ui_text_px(&self.app.settings, 9.0))
                                        .text_color(TEXT_MUTED)
                                        .child(range),
                                )
                            }),
                    )
                    .child(header_actions),
            )
            .child(rows)
            .child(
                div()
                    .h(rems(32.0 / 16.0))
                    .flex_none()
                    .px_3()
                    .border_t_1()
                    .border_color(BORDER)
                    .flex()
                    .items_center()
                    .text_size(ui_text_px(&self.app.settings, 9.0))
                    .text_color(TEXT_MUTED)
                    .child("↑/↓ previews revisions · ▶ restores locally"),
            )
    }

    fn history_button(
        &self,
        id: &'static str,
        icon_path: &'static str,
        enabled: bool,
        back: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let color = if enabled { TEXT_CHROME } else { TEXT_MUTED };
        let mut button = div()
            .id(id)
            .size(rems(EDITOR_TOOLBAR_CONTROL_SIZE / 16.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .child(icons::icon(icon_path, 15.0, color));
        if enabled {
            button = button
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.navigate_history(back);
                    cx.notify();
                }));
        }
        button
    }

    fn sync_editor_list(
        &mut self,
        document_id: DocumentId,
        revision: Revision,
        block_count: usize,
        reveal_spans: &[Range<SourceOffset>],
    ) {
        let old_count = self.editor_list.item_count();
        let document_changed = self.editor_list_document != Some(document_id);
        let preserve_scroll = !document_changed
            && self.editor.pending_scroll_line.is_none()
            && self.editor.pending_scroll_source_line.is_none();
        let mut anchor = preserve_scroll.then(|| self.editor_list.logical_scroll_top());

        if document_changed {
            self.editor_list.reset(block_count);
        } else if old_count != block_count {
            if block_count == 0 {
                self.editor_list.reset(0);
                anchor = None;
            } else if old_count.abs_diff(block_count) > 8 {
                // A wholesale content replacement (for example restoring a Git revision) is not
                // a line-local edit. Reset once, then restore the logical top anchor below.
                self.editor_list.reset(block_count);
            } else {
                // Do not replace the whole virtual list for a single newline edit. A full splice
                // invalidates every measured row and GPUI has to reconstruct the scroll offset,
                // which is visible as the document jumping. Markdown display blocks are line based,
                // so the smallest coherent invalidation is around the old/new reveal line.
                let start = self
                    .editor_list_reveal_line
                    .min(self.editor.reveal_line)
                    .min(old_count.saturating_sub(1));
                if block_count > old_count {
                    let inserted = block_count - old_count;
                    let old_replace = usize::from(old_count > 0);
                    self.editor_list.splice(
                        start..start.saturating_add(old_replace),
                        old_replace + inserted,
                    );
                    if let Some(anchor) = anchor.as_mut()
                        && start < anchor.item_ix
                    {
                        anchor.item_ix = anchor.item_ix.saturating_add(inserted);
                    }
                } else {
                    let removed = old_count - block_count;
                    let old_replace = (removed + usize::from(block_count > 0))
                        .min(old_count.saturating_sub(start));
                    let new_replace = usize::from(block_count > 0);
                    self.editor_list
                        .splice(start..start.saturating_add(old_replace), new_replace);
                    if let Some(anchor) = anchor.as_mut()
                        && start < anchor.item_ix
                    {
                        anchor.item_ix = anchor.item_ix.saturating_sub(removed);
                    }
                }
            }
        } else if block_count > 0 {
            let current = self.editor.reveal_line.min(block_count - 1);
            let mut current_invalidated = false;
            if self.editor_list_revision != Some(revision) {
                self.editor_list.splice(current..current + 1, 1);
                current_invalidated = true;
            }
            if self.editor_list_reveal_line != self.editor.reveal_line {
                let old = self.editor_list_reveal_line.min(block_count - 1);
                if old != current {
                    self.editor_list.splice(old..old + 1, 1);
                    self.editor_list.splice(current..current + 1, 1);
                    current_invalidated = true;
                }
            }
            if self.editor_list_reveal_spans != reveal_spans && !current_invalidated {
                // Same source line, different inline construct under the caret. Invalidating only
                // this row is what lets links/images reveal exactly under the caret without an
                // O(document) list rebuild.
                self.editor_list.splice(current..current + 1, 1);
            }
        }

        if let Some(mut anchor) = anchor
            && block_count > 0
        {
            anchor.item_ix = anchor.item_ix.min(block_count - 1);
            self.editor_list.scroll_to(anchor);
        }
        self.editor_list_document = Some(document_id);
        self.editor_list_revision = Some(revision);
        self.editor_list_reveal_line = self.editor.reveal_line;
        self.editor_list_reveal_spans = reveal_spans.to_vec();
    }

    fn scroll_editor_to_top(&mut self, cx: &mut Context<Self>) {
        if self.editor_list.item_count() == 0 {
            self.finish_scroll_editor_to_top();
            cx.notify();
            return;
        }

        let start = self.editor_list.logical_scroll_top();
        if start.item_ix == 0 && f32::from(start.offset_in_item).abs() <= 0.5 {
            self.finish_scroll_editor_to_top();
            cx.notify();
            return;
        }

        self.scroll_to_top_generation = self.scroll_to_top_generation.wrapping_add(1);
        let generation = self.scroll_to_top_generation;
        let start_item_ix = start.item_ix;
        let start_source_line = self.editor.source_line_for_block_index(start_item_ix);
        let start_offset_px = f32::from(start.offset_in_item).abs();
        cx.spawn(async move |this, cx| {
            for step in 1..=SCROLL_TO_TOP_FRAMES {
                Timer::after(SCROLL_TO_TOP_FRAME).await;
                let _ = this.update(cx, move |workspace, cx| {
                    if workspace.scroll_to_top_generation != generation {
                        return;
                    }
                    let t = f32::from(step) / f32::from(SCROLL_TO_TOP_FRAMES);
                    let remaining_factor = (1.0 - t).powi(3);
                    let source_line =
                        (start_source_line as f32 * remaining_factor).round() as usize;
                    let item_count = workspace.editor_list.item_count();
                    if item_count == 0 || step == SCROLL_TO_TOP_FRAMES {
                        workspace.finish_scroll_editor_to_top();
                        cx.notify();
                        return;
                    }
                    if start_source_line == 0 && start_item_ix == 0 {
                        workspace.editor_list.scroll_to(ListOffset {
                            item_ix: 0,
                            offset_in_item: px(-start_offset_px * remaining_factor),
                        });
                        workspace.editor.top_visible_line = 0;
                        workspace.editor.scrolled_from_top = true;
                        cx.notify();
                        return;
                    }
                    let item_ix = workspace
                        .editor
                        .current_projection()
                        .filter(|map| map.blocks.len() == item_count)
                        .and_then(|map| map.block_index_for_source_line(source_line))
                        .unwrap_or(source_line)
                        .min(item_count - 1);
                    workspace.editor_list.scroll_to(ListOffset {
                        item_ix,
                        offset_in_item: px(0.0),
                    });
                    workspace.editor.top_visible_line = item_ix;
                    workspace.editor.scrolled_from_top = item_ix > 0;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn finish_scroll_editor_to_top(&mut self) {
        if self.editor_list.item_count() > 0 {
            self.editor_list.scroll_to(ListOffset {
                item_ix: 0,
                offset_in_item: px(0.0),
            });
        }
        self.editor.top_visible_line = 0;
        self.editor.scrolled_from_top = false;
        if let Some(document_id) = self.vault.active_document
            && let Some(document) = self.vault.documents.get(&document_id)
            && self.vault.session.upsert_file_view_state(
                document.relative_path.clone(),
                document.editor.cursor_offset().0,
                editor_selection_anchor_offset(document),
                0,
            )
        {
            self.schedule_session_write();
        }
    }

    fn prepare_editor_surface(&mut self, cx: &mut Context<Self>) {
        let _telemetry_scope = render_telemetry::scope(Stage::EditorPrepareSurface);
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let historical = self.git.preview.as_ref().filter(|preview| {
            preview.document_id == document_id && document.relative_path.0.as_str() == preview.path
        });
        let (source, revision, caret, reveal_line): (
            Arc<str>,
            Revision,
            Option<SourceOffset>,
            usize,
        ) = if let Some(preview) = historical {
            (preview.source.clone(), Revision(u64::MAX), None, usize::MAX)
        } else {
            let revision = document.editor.revision();
            let source = self
                .editor
                .source_snapshot(document_id, revision, || document.editor.source());
            let caret = (!self.app.settings.reading_mode).then(|| document.editor.cursor_offset());
            let reveal_line = if self.app.settings.reading_mode {
                usize::MAX
            } else {
                self.editor.reveal_line
            };
            (source, revision, caret, reveal_line)
        };
        let language = self.document_language_for_path(&document.relative_path);
        let reveal_spans = if language.is_markdown() {
            caret
                .map(|cursor| inline_reveal_spans_at(&source, reveal_line, cursor))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let map = self.editor.projection_for_language(
            document_id,
            revision,
            &source,
            reveal_line,
            caret,
            self.app.settings.reading_mode,
            self.app.settings.show_markdown_source,
            &language,
        );
        render_telemetry::add(Counter::EditorSourceBytes, source.len() as u64);
        render_telemetry::add(Counter::EditorProjectionBlocks, map.blocks.len() as u64);
        self.sync_editor_list(document_id, revision, map.blocks.len(), &reveal_spans);
        if let Some(source_line) = self.editor.pending_scroll_source_line.take() {
            let item_count = self.editor_list.item_count();
            if item_count == 0 {
                self.editor.top_visible_line = 0;
                self.editor.scrolled_from_top = false;
            } else {
                let item_ix = map
                    .block_index_for_source_line(source_line)
                    .unwrap_or(0)
                    .min(item_count - 1);
                self.editor_list.scroll_to(ListOffset {
                    item_ix,
                    offset_in_item: px(0.0),
                });
                self.editor.top_visible_line = item_ix;
                self.editor.scrolled_from_top = source_line > 0;
            }
        } else if let Some(line) = self.editor.pending_scroll_line.take() {
            let item_count = self.editor_list.item_count();
            if item_count == 0 {
                self.editor.top_visible_line = 0;
                self.editor.scrolled_from_top = false;
            } else {
                let line = line.min(item_count - 1);
                self.editor_list.scroll_to(ListOffset {
                    item_ix: line,
                    offset_in_item: px(0.0),
                });
                self.editor.top_visible_line = line;
                self.editor.scrolled_from_top = line > 0;
            }
        } else if let Some(source_line) = self.editor.pending_caret_reveal_source_line.take() {
            let item_count = self.editor_list.item_count();
            if item_count > 0 {
                let item_ix = map
                    .block_index_for_source_line(source_line)
                    .unwrap_or(0)
                    .min(item_count - 1);
                // The virtual list measures with the row heights it already knows, and the block
                // created by this very edit is still unmeasured, so this pass only bottom-aligns the
                // *previous* row. The shaped-cache pass below finishes the reveal once the new block
                // has been laid out.
                self.editor_list.scroll_to_reveal_item(item_ix);
                let top = self.editor_list.logical_scroll_top();
                self.editor.top_visible_line = top.item_ix;
                self.editor.scrolled_from_top =
                    top.item_ix > 0 || f32::from(top.offset_in_item).abs() > 0.5;
            }
        }

        if self.editor.pending_caret_reveal_precise > 0 {
            if self.ensure_active_caret_visible_after_edit() {
                self.editor.pending_caret_reveal_precise = 0;
            } else {
                self.editor.pending_caret_reveal_precise -= 1;
                if self.editor.pending_caret_reveal_precise > 0 {
                    // Guarantee the follow-up frame in which the new block has been laid out.
                    cx.notify();
                }
            }
        }
    }

    fn render_editor(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let _telemetry_scope = render_telemetry::scope(Stage::EditorHostBuild);
        let Some(document_id) = self.vault.active_document else {
            return div()
                .flex_1()
                .h_full()
                .bg(BG_EDITOR)
                .flex()
                .items_center()
                .justify_center()
                .text_size(ui_text_px(&self.app.settings, 14.0))
                .text_color(TEXT_MUTED)
                .child("Open a Markdown note from the file tree or press Cmd/Ctrl+P");
        };

        self.prepare_editor_surface(cx);
        let conflict = self
            .vault
            .documents
            .get(&document_id)
            .is_some_and(|document| matches!(document.disk.save_state, SaveState::Conflict { .. }));
        let minimap_visible = self.minimap_should_reserve();
        let editor_read_only = self.editor_is_read_only();
        let editor_surface = self.editor_surface.clone();
        let mut body = div()
            .relative()
            .flex_1()
            .min_h(rems(0.0 / 16.0))
            .w_full()
            .bg(BG_EDITOR)
            .when(!editor_read_only, |body| body.cursor(CursorStyle::IBeam))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    let mut changed = false;
                    if this.search.mode == SearchMode::Global && this.search.input_focused {
                        this.search.input_focused = false;
                        changed = true;
                    }
                    if this.find.open && this.find.input_focused {
                        this.find.input_focused = false;
                        changed = true;
                    }
                    if changed {
                        this.reset_caret_blink();
                        window.focus(&this.focus_handle);
                        cx.notify();
                    }
                }),
            )
            .child(editor_surface);
        if self.find.open {
            let base_right = if minimap_visible {
                self.app.settings.minimap_width * self.app.settings.ui_zoom
                    + (SCROLLBAR_WIDTH + SCROLLBAR_INSET + 12.0) * self.app.settings.ui_zoom
            } else {
                16.0 * self.app.settings.ui_zoom
            };
            body = body.child(self.render_find_in_file(base_right, cx));
        }
        let mut root = div()
            .flex_1()
            .h_full()
            .min_w(rems(0.0 / 16.0))
            .flex()
            .flex_col();
        if conflict {
            root = root.child(self.render_conflict_banner(cx));
        }
        root.child(body)
    }

    fn render_find_in_file(
        &mut self,
        right: f32,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let zoom = self.app.settings.ui_zoom;
        let input_focused = self.find.input_focused;
        let query = self.find.query.clone();
        let total = self.find.ranges.len();
        let count_label = if let Some(error) = self.find.error.as_ref() {
            format!("Regex: {}", single_line_snippet(error))
        } else if query.is_empty() || total == 0 {
            "0/0".to_owned()
        } else {
            format!("{}/{}", self.find.active_index.min(total - 1) + 1, total)
        };

        let input = div()
            .id("find-in-file-input")
            .h(px(30.0 * zoom))
            .w(px(188.0 * zoom))
            .px_2()
            .rounded_sm()
            .bg(BG_ROOT)
            .border_1()
            .border_color(if input_focused { LINK } else { BORDER })
            .flex()
            .items_center()
            .gap_1()
            .cursor(CursorStyle::IBeam)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.find.input_focused = true;
                    this.search.input_focused = false;
                    window.focus(&this.focus_handle);
                    this.reset_caret_blink();
                    cx.notify();
                }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(ui_text_px(&self.app.settings, 11.5))
                    .text_color(if query.is_empty() { TEXT_MUTED } else { TEXT })
                    .child(if query.is_empty() {
                        "Find".to_owned()
                    } else {
                        query
                    }),
            )
            .when(input_focused && self.caret_visible, |input| {
                input.child(div().w(rems(1.0 / 16.0)).h(px(16.0 * zoom)).bg(TEXT))
            });

        let case_active = self.find.options.case_sensitive;
        let word_active = self.find.options.whole_word;
        let regex_active = self.find.options.regex;
        let option_button = |id: &'static str, label: &'static str, active: bool| {
            div()
                .id(id)
                .size(px(28.0 * zoom))
                .rounded_sm()
                .bg(if active { BG_SELECTED } else { BG_TAB })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .text_size(ui_text_px(&self.app.settings, 10.0))
                .text_color(if active { LINK } else { TEXT_MUTED })
                .child(label)
        };

        div()
            .id("find-in-file")
            .absolute()
            .top(px(10.0 * zoom))
            .right(px(right))
            .h(px(38.0 * zoom))
            .px_1()
            .rounded_md()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .shadow_lg()
            .flex()
            .items_center()
            .gap_1()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
            .child(input)
            .child(
                option_button("find-case", "Aa", case_active).on_click(cx.listener(
                    |this, _, _, cx| {
                        let mut options = this.find.options;
                        options.case_sensitive = !options.case_sensitive;
                        this.set_find_options(options, cx);
                    },
                )),
            )
            .child(
                option_button("find-word", "W", word_active).on_click(cx.listener(
                    |this, _, _, cx| {
                        let mut options = this.find.options;
                        options.whole_word = !options.whole_word;
                        this.set_find_options(options, cx);
                    },
                )),
            )
            .child(
                option_button("find-regex", ".*", regex_active).on_click(cx.listener(
                    |this, _, _, cx| {
                        let mut options = this.find.options;
                        options.regex = !options.regex;
                        this.set_find_options(options, cx);
                    },
                )),
            )
            .child(
                div()
                    .min_w(px(46.0 * zoom))
                    .px_1()
                    .text_size(ui_text_px(&self.app.settings, 9.5))
                    .text_color(if self.find.error.is_some() {
                        ACCENT
                    } else {
                        TEXT_MUTED
                    })
                    .child(count_label),
            )
            .child(
                div()
                    .id("find-previous")
                    .size(px(28.0 * zoom))
                    .rounded_sm()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.navigate_find_match(false);
                        cx.notify();
                    }))
                    .child(icons::icon(icons::CHEVRON_UP, 14.0, ICON_MUTED)),
            )
            .child(
                div()
                    .id("find-next")
                    .size(px(28.0 * zoom))
                    .rounded_sm()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.navigate_find_match(true);
                        cx.notify();
                    }))
                    .child(icons::icon(icons::CHEVRON_DOWN, 14.0, ICON_MUTED)),
            )
            .child(
                div()
                    .id("find-close")
                    .size(px(28.0 * zoom))
                    .rounded_sm()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(cx.listener(|this, _, _, cx| this.close_find_in_file(cx)))
                    .child(icons::icon(icons::CLOSE, 13.0, ICON_MUTED)),
            )
    }

    fn render_conflict_banner(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .w_full()
            .min_h(rems(62.0 / 16.0))
            .px_4()
            .py_2()
            .bg(ERROR.with_alpha(0.26))
            .border_b_1()
            .border_color(ERROR)
            .flex()
            .items_center()
            .gap_3()
            .text_size(ui_text_px(&self.app.settings, 13.0))
            .text_color(ERROR)
            .child(div().flex_1().child(CONFLICT_COPY))
            .child(
                div()
                    .id("conflict-keep-mine")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(BG_SELECTED)
                    .border_1()
                    .border_color(BORDER)
                    .cursor_pointer()
                    .hover(|s| s.bg(BG_HOVER))
                    .child("Keep Mine")
                    .on_click(cx.listener(|this, _, _, cx| this.keep_mine(cx))),
            )
            .child(
                div()
                    .id("conflict-reload-disk")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(BG_SELECTED)
                    .border_1()
                    .border_color(BORDER)
                    .cursor_pointer()
                    .hover(|s| s.bg(BG_HOVER))
                    .child("Reload Disk")
                    .on_click(cx.listener(|this, _, _, _| this.reload_disk())),
            )
            .child(
                div()
                    .id("conflict-save-copy")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(BG_SELECTED)
                    .border_1()
                    .border_color(BORDER)
                    .cursor_pointer()
                    .hover(|s| s.bg(BG_HOVER))
                    .child("Save Copy")
                    .on_click(cx.listener(|this, _, _, cx| this.save_copy(cx))),
            )
    }

    fn render_read_aloud_overlay(&self, cx: &mut Context<Self>) -> gpui::Div {
        if matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished
        ) {
            return div();
        }
        let status = self.read_aloud_status_label();
        let rendering = self.read_aloud.status == PlaybackStatus::Preparing;
        let text = compact_single_line_preview(
            &if self.read_aloud.status == PlaybackStatus::Error {
                self.read_aloud
                    .error
                    .clone()
                    .unwrap_or_else(|| "Read Aloud failed".into())
            } else {
                self.read_aloud
                    .current()
                    .map(|segment| segment.text.clone())
                    .unwrap_or_default()
            },
            180,
        );
        let count = self
            .read_aloud
            .plan
            .as_ref()
            .map_or(0, |plan| plan.segments.len());
        let index = self.read_aloud.index.saturating_add(1).min(count);
        let button =
            |id: &'static str, icon_path: &'static str, icon_color: Hsla, tooltip: &'static str| {
                div()
                    .id(id)
                    .size(rems(30.0 / 16.0))
                    .rounded_sm()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .tooltip(move |_, app| {
                        app.new(|_| TtsControlTooltip {
                            text: SharedString::from(tooltip),
                        })
                        .into()
                    })
                    .child(icons::icon(icon_path, 18.0, icon_color))
            };
        let mut buffer_health = div().flex().items_center().gap(rems(5.0 / 16.0));
        for offset in 0..3 {
            buffer_health = buffer_health.child(
                div()
                    .size(rems(7.0 / 16.0))
                    .rounded_full()
                    .bg(self.read_aloud_buffer_state_color(offset)),
            );
        }
        div()
            .absolute()
            .left(rems(24.0 / 16.0))
            .right(rems(24.0 / 16.0))
            .bottom(rems(38.0 / 16.0))
            .flex()
            .justify_center()
            .child(
                div()
                    .w(rems(650.0 / 16.0))
                    .max_w_full()
                    .h(rems(64.0 / 16.0))
                    .overflow_hidden()
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .min_w(rems(0.0 / 16.0))
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(ui_text_px(&self.app.settings, 10.0))
                                    .text_color(TEXT_MUTED)
                                    .when(rendering, |row| {
                                        row.child(
                                            div()
                                                .w(rems(10.0 / 16.0))
                                                .flex_none()
                                                .text_color(WARNING)
                                                .child("◌"),
                                        )
                                    })
                                    .when(!rendering, |row| row.child(status))
                                    .child(format!(
                                        "{index}/{count} · {}",
                                        self.read_aloud_backend.display_name(),
                                    ))
                                    .child(buffer_health)
                                    .child(if self.read_aloud.follow {
                                        "Follow on"
                                    } else {
                                        "Follow off"
                                    }),
                            )
                            .child(
                                div()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_size(ui_text_px(&self.app.settings, 12.0))
                                    .text_color(TEXT)
                                    .child(text),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                button(
                                    "read-aloud-previous-paragraph",
                                    icons::TTS_PREVIOUS_PARAGRAPH,
                                    ICON_MUTED.into(),
                                    "Previous paragraph",
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.move_read_aloud(-1, true, cx)
                                    }),
                                ),
                            )
                            .child(
                                button(
                                    "read-aloud-previous",
                                    icons::TTS_PREVIOUS,
                                    ICON_MUTED.into(),
                                    "Previous chunk",
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.move_read_aloud(-1, false, cx)
                                    }),
                                ),
                            )
                            .child(
                                button(
                                    "read-aloud-toggle",
                                    if self.read_aloud.status == PlaybackStatus::Paused {
                                        icons::TTS_PLAY
                                    } else if self.read_aloud.status == PlaybackStatus::Error {
                                        icons::TTS_RETRY
                                    } else {
                                        icons::TTS_PAUSE
                                    },
                                    TEXT_CHROME.into(),
                                    if self.read_aloud.status == PlaybackStatus::Paused {
                                        "Resume"
                                    } else if self.read_aloud.status == PlaybackStatus::Error {
                                        "Retry current chunk"
                                    } else {
                                        "Pause"
                                    },
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_read_aloud(cx))),
                            )
                            .child(
                                button(
                                    "read-aloud-next",
                                    icons::TTS_NEXT,
                                    ICON_MUTED.into(),
                                    "Next chunk",
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.move_read_aloud(1, false, cx)
                                    }),
                                ),
                            )
                            .child(
                                button(
                                    "read-aloud-next-paragraph",
                                    icons::TTS_NEXT_PARAGRAPH,
                                    ICON_MUTED.into(),
                                    "Next paragraph",
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.move_read_aloud(1, true, cx)),
                                ),
                            )
                            .child(
                                button(
                                    "read-aloud-follow",
                                    icons::TTS_FOLLOW,
                                    if self.read_aloud.follow {
                                        ACCENT.into()
                                    } else {
                                        ICON_MUTED.into()
                                    },
                                    "Toggle follow current chunk",
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.set_read_aloud_follow(!this.read_aloud.follow, cx);
                                    },
                                )),
                            )
                            .child(
                                button(
                                    "read-aloud-record",
                                    icons::TTS_RECORD,
                                    if self.read_aloud_recording.status
                                        == RecordingStatus::Rendering
                                    {
                                        WARNING.into()
                                    } else {
                                        ICON_MUTED.into()
                                    },
                                    if self.read_aloud_recording.status
                                        == RecordingStatus::Rendering
                                    {
                                        "Stop recording"
                                    } else {
                                        "Record speech to file"
                                    },
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| this.toggle_read_aloud_recording(cx),
                                )),
                            )
                            .child(
                                button(
                                    "read-aloud-stop",
                                    icons::TTS_STOP,
                                    ICON_MUTED.into(),
                                    "Stop playback",
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.stop_read_aloud(cx))),
                            ),
                    ),
            )
    }

    fn render_tts_consent_overlay(&self, cx: &mut Context<Self>) -> gpui::Div {
        let Some(pending) = self.pending_tts_consent.as_ref() else {
            return div();
        };
        let origin = pending
            .backend
            .origin
            .as_ref()
            .map(|origin| origin.origin.clone())
            .unwrap_or_else(|| "the configured provider".into());
        let disclosure = match &pending.action {
            PendingTtsAction::Playback(_) => "the queued speech chunks for playback",
            PendingTtsAction::Recording(_) => "the complete readable note for background recording",
        };
        div()
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            .bg(BG_ROOT.with_alpha(0.56))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(rems(500.0 / 16.0))
                    .max_w_full()
                    .rounded_lg()
                    .border_1()
                    .border_color(BORDER)
                    .bg(BG_TAB)
                    .shadow_lg()
                    .px_5()
                    .py_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 13.5))
                            .text_color(TEXT)
                            .child("Allow Read Aloud network access?"),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 11.0))
                            .line_height(rems(1.15))
                            .text_color(TEXT_MUTED)
                            .child(format!(
                                "{} wants to send {disclosure} to {origin}. The host enforces this manifest origin and keeps configured credentials in the OS credential store.",
                                pending.backend.display_name()
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(
                                div()
                                    .id("tts-consent-cancel")
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(BORDER)
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .text_size(ui_text_px(&self.app.settings, 10.5))
                                    .child("Cancel")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cancel_pending_tts_consent(cx)
                                    })),
                            )
                            .child(
                                div()
                                    .id("tts-consent-allow")
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(ACCENT.with_alpha(0.22))
                                    .border_1()
                                    .border_color(ACCENT)
                                    .cursor_pointer()
                                    .hover(|style| style.bg(ACCENT.with_alpha(0.30)))
                                    .text_size(ui_text_px(&self.app.settings, 10.5))
                                    .text_color(TEXT)
                                    .child("Allow for this provider")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.approve_pending_tts_consent(cx)
                                    })),
                            ),
                    ),
            )
    }

    fn render_status(&mut self) -> gpui::Div {
        if !self.app.settings.show_status_bar {
            return div();
        }
        let save = self
            .vault
            .active_document
            .and_then(|id| self.vault.documents.get(&id))
            .map_or("Ready", |doc| save_label(&doc.disk.save_state));
        let index = self
            .search
            .indexing
            .map(|(done, total)| {
                format!("Indexing {done}/{total} — search results may be incomplete")
            })
            .unwrap_or_default();
        let (document_stats, selection_stats) = if let Some(document_id) =
            self.vault.active_document
            && let Some(document) = self.vault.documents.get(&document_id)
        {
            let revision = document.editor.revision();
            let selection = document.editor.selection();
            let source = self
                .editor
                .source_snapshot(document_id, revision, || document.editor.source());
            let document_stats = self
                .editor
                .document_stats_label(document_id, revision, &source);
            let selection_stats = selected_character_count(&source, selection)
                .map(|count| format!("Selected: {count}"));
            (document_stats, selection_stats)
        } else {
            (String::new(), None)
        };
        div()
            .h(rems(24.0 / 16.0))
            .w_full()
            .flex_none()
            .bg(BG_TAB)
            .border_t_1()
            .border_color(BORDER)
            .px_3()
            .flex()
            .items_center()
            .justify_between()
            .text_size(ui_text_px(&self.app.settings, 10.5))
            .text_color(TEXT_MUTED)
            .child(
                self.app
                    .status_message
                    .clone()
                    .unwrap_or_else(|| save.to_owned()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(index)
                    .child(document_stats)
                    .when_some(selection_stats, |stats, selection| stats.child(selection)),
            )
    }

    fn render_spotlight_row(
        &self,
        index: usize,
        title: String,
        detail: String,
        trailing: String,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let selected = index == self.search.selected;
        let mut row = div()
            .id(("spotlight-row", index))
            .min_h(rems(46.0 / 16.0))
            .px_3()
            .py_2()
            .rounded_md()
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .hover(|style| style.bg(BG_HOVER))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.search.selected = index;
                this.activate_search_selection(window, cx);
                cx.notify();
            }))
            .child(
                div()
                    .min_w(rems(0.0 / 16.0))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_size(ui_text_px(&self.app.settings, 12.5))
                            .text_color(TEXT)
                            .child(title),
                    )
                    .when(!detail.is_empty(), |column| {
                        column.child(
                            div()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(ui_text_px(&self.app.settings, 10.5))
                                .text_color(TEXT_MUTED)
                                .child(detail),
                        )
                    }),
            )
            .when(!trailing.is_empty(), |row| {
                row.child(
                    div()
                        .flex_none()
                        .text_size(ui_text_px(&self.app.settings, 10.0))
                        .text_color(TEXT_MUTED)
                        .child(trailing),
                )
            });
        if selected {
            row = row.bg(BG_SELECTED);
        }
        row
    }

    fn render_spotlight_content_row(
        &self,
        index: usize,
        hit: &inkvault_search_index::SearchHit,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let selected = index == self.search.selected;
        let snippet_text = single_line_snippet(&hit.snippet);
        let highlights = snippet_highlights(&snippet_text, &hit.terms)
            .into_iter()
            .map(|range| {
                (
                    range,
                    HighlightStyle {
                        color: Some(Hsla::from(TEXT)),
                        background_color: Some(Hsla::from(SEARCH_MATCH_BG)),
                        ..Default::default()
                    },
                )
            })
            .collect::<Vec<_>>();
        let snippet = StyledText::new(snippet_text).with_highlights(highlights);
        let occurrence_badge = match (hit.match_index, hit.match_count) {
            (Some(current), Some(total)) => Some(format!("{current} / {total}")),
            (None, Some(total)) => Some(total.to_string()),
            _ => None,
        };
        let mut row = div()
            .id(("spotlight-content-row", index))
            .min_h(rems(50.0 / 16.0))
            .px_3()
            .py_2()
            .rounded_md()
            .cursor_pointer()
            .flex()
            .flex_col()
            .gap_1()
            .hover(|style| style.bg(BG_HOVER))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.search.selected = index;
                this.activate_search_selection(window, cx);
                cx.notify();
            }))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .min_w(rems(0.0 / 16.0))
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_size(ui_text_px(&self.app.settings, 12.5))
                            .text_color(TEXT)
                            .child(self.display_name_for_search_path(&hit.relative_path)),
                    )
                    .when_some(occurrence_badge, |top, badge| {
                        top.child(
                            div()
                                .flex_none()
                                .rounded_sm()
                                .bg(BG_SELECTED)
                                .px_2()
                                .pt(px(1.0))
                                .pb(px(1.0))
                                .text_size(ui_text_px(&self.app.settings, 9.5))
                                .text_color(TEXT_MUTED)
                                .child(badge),
                        )
                    }),
            )
            .child(
                div()
                    .w_full()
                    .min_w(rems(0.0 / 16.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(ui_text_px(&self.app.settings, 10.5))
                    .text_color(TEXT_MUTED)
                    .child(snippet),
            );
        if selected {
            row = row.bg(BG_SELECTED);
        }
        row
    }

    fn render_spotlight_section_header(&self, label: String) -> gpui::Div {
        div()
            .h(rems(26.0 / 16.0))
            .px_3()
            .pt_2()
            .text_size(ui_text_px(&self.app.settings, 9.5))
            .text_color(TEXT_MUTED)
            .child(label)
    }

    fn render_spotlight(&mut self, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        if self.search.mode != SearchMode::Spotlight {
            return div();
        }

        let scope = self.search.spotlight_scope.clone();
        let query = self.search.query.clone();
        let commands = self.search.spotlight_commands.clone();
        let paths = self.search.spotlight_paths.clone();
        let content = self.search.spotlight_content.clone();
        let recent_files = self.search.spotlight_recent_files.clone();
        let recent_queries = self.search.spotlight_recent_queries.clone();
        let mut flat_index = 0usize;
        let measured_results_height = self.spotlight_results_content_height.clone();
        let mut results = div()
            .on_children_prepainted(move |bounds, _window, _cx| {
                // `overflow_y_scroll` lays the rows out at their intrinsic height, so this is the
                // true content height even while the surface itself is mid-transition. Measuring it
                // lets the height tween target the exact size instead of guessing at row metrics.
                let height = bounds
                    .iter()
                    .map(|bounds| f32::from(bounds.size.height))
                    .sum::<f32>();
                measured_results_height.set(height);
            })
            .id("spotlight-results")
            .w_full()
            .overflow_y_scroll()
            .p_2();
        if let Some(strip) = self.render_search_correction_strip(cx) {
            results = results.child(strip);
        }

        if let Some(scope) = scope.as_ref() {
            if scope.kind == SpotlightScopeKind::CurrentFile {
                results = results.child(self.render_spotlight_section_header(format!(
                    "HIGHLIGHT IN {}",
                    scope.display_name
                )));
                let match_count = self.search.highlight_ranges.len();
                let message = if query.trim().is_empty() {
                    "Type text to highlight matches in yellow. Enter does not navigate.".to_owned()
                } else if match_count == 1 {
                    "1 match highlighted in the current file".to_owned()
                } else {
                    format!("{match_count} matches highlighted in the current file")
                };
                results = results.child(
                    div()
                        .px_3()
                        .py_4()
                        .text_size(ui_text_px(&self.app.settings, 11.0))
                        .text_color(TEXT_MUTED)
                        .child(message),
                );
            } else {
                results =
                    results.child(self.render_spotlight_section_header(format!(
                        "CONTENT IN {}",
                        scope.display_name
                    )));
                for hit in &content {
                    results = results.child(self.render_spotlight_content_row(flat_index, hit, cx));
                    flat_index += 1;
                }
                if content.is_empty() && !query.trim().is_empty() {
                    results = results.child(
                        div()
                            .px_3()
                            .py_4()
                            .text_size(ui_text_px(&self.app.settings, 11.0))
                            .text_color(TEXT_MUTED)
                            .child("Searching indexed content…"),
                    );
                }
            }
        } else if query.trim().is_empty() {
            if !commands.is_empty() {
                results =
                    results.child(self.render_spotlight_section_header("CURRENT FILE".into()));
                for command in commands.iter() {
                    results = results.child(self.render_spotlight_row(
                        flat_index,
                        command.spec.title.into(),
                        "Tab or Enter: highlight matches without navigation".into(),
                        command.spec.shortcut.into(),
                        cx,
                    ));
                    flat_index += 1;
                }
            }
            if !recent_files.is_empty() {
                results =
                    results.child(self.render_spotlight_section_header("RECENT FILES".into()));
                for item in recent_files.iter().take(5) {
                    results = results.child(self.render_spotlight_row(
                        flat_index,
                        item.file_name.clone(),
                        self.display_path_item_detail(item),
                        "Tab: search in file".into(),
                        cx,
                    ));
                    flat_index += 1;
                }
            }
            if !recent_queries.is_empty() {
                results =
                    results.child(self.render_spotlight_section_header("RECENT SEARCHES".into()));
                for recent in recent_queries.iter().take(5) {
                    results = results.child(self.render_spotlight_row(
                        flat_index,
                        recent.clone(),
                        "Repeat indexed search".into(),
                        String::new(),
                        cx,
                    ));
                    flat_index += 1;
                }
            }
            if commands.is_empty() && recent_files.is_empty() && recent_queries.is_empty() {
                results = results.child(
                    div()
                        .px_3()
                        .py_5()
                        .text_size(ui_text_px(&self.app.settings, 11.5))
                        .text_color(TEXT_MUTED)
                        .child("Type to search commands, files, folders, and note content"),
                );
            }
        } else {
            if !commands.is_empty() {
                results = results.child(self.render_spotlight_section_header("COMMANDS".into()));
                for (command_index, command) in commands.iter().take(5).enumerate() {
                    let numeric = format!("Cmd/Ctrl+{}", command_index + 1);
                    let trailing = if command.spec.shortcut.is_empty() {
                        numeric
                    } else {
                        format!("{}  ·  {}", numeric, command.spec.shortcut)
                    };
                    results = results.child(self.render_spotlight_row(
                        flat_index,
                        command.spec.title.into(),
                        command.spec.keywords.into(),
                        trailing,
                        cx,
                    ));
                    flat_index += 1;
                }
            }
            if !paths.is_empty() {
                results =
                    results.child(self.render_spotlight_section_header("FILES & FOLDERS".into()));
                for item in paths.iter().take(12) {
                    let scope_hint = match item.kind {
                        PathItemKind::Markdown => "Tab: search in file",
                        PathItemKind::Folder => "Tab: search in folder",
                    };
                    results = results.child(self.render_spotlight_row(
                        flat_index,
                        item.file_name.clone(),
                        self.display_path_item_detail(item),
                        scope_hint.into(),
                        cx,
                    ));
                    flat_index += 1;
                }
            }
            results = results.child(self.render_spotlight_section_header("CONTENT".into()));
            if content.is_empty() {
                results = results.child(
                    div()
                        .px_3()
                        .py_3()
                        .text_size(ui_text_px(&self.app.settings, 10.5))
                        .text_color(TEXT_MUTED)
                        .child("Indexed content results stream in after the fast matches"),
                );
            } else {
                for hit in content.iter().take(12) {
                    results = results.child(self.render_spotlight_content_row(flat_index, hit, cx));
                    flat_index += 1;
                }
            }
        }

        // Spotlight keeps the search field anchored while only the result surface changes size. The
        // target height comes from the rows measured during the previous prepaint, and the tween
        // eases from the height currently on screen, so a burst of asynchronous FTS rows grows the
        // background smoothly instead of snapping between sizes.
        let target_results_height = spotlight_results_surface_height(
            self.spotlight_results_content_height.get(),
            flat_index,
        );
        if self
            .search
            .spotlight_results_height
            .advance(target_results_height)
        {
            // GPUI has no framework animation for a height that depends on freshly measured
            // children, so the view drives its own frames while the surface is easing.
            //
            // `request_animation_frame` is the only call that works here, and it is what GPUI's own
            // `AnimationElement` and `examples/opacity.rs` use. A plain `cx.notify()` from inside
            // `render` is a silent no-op: `Window::draw` sets a draw phase before rendering views and
            // `WindowInvalidator::invalidate_view` refuses to mark the window dirty while a draw
            // phase is active, so the notification is dropped and no follow-up frame is scheduled.
            // The tween then only advances when some unrelated event happens to redraw the window —
            // by which point the 180 ms budget has elapsed, which shows up as a delayed snap rather
            // than an animation. `request_animation_frame` defers the notification to
            // `Window::on_next_frame`, which runs before the next draw *outside* any draw phase, so
            // the window is marked dirty and the tween gets its next frame.
            //
            // This is safe from a view's `render` because the window root is an `AnyView`, which
            // renders inside `with_rendered_view`; the entity the request resolves to is this
            // workspace, so the next frame re-renders it and the tween continues.
            window.request_animation_frame();
        }
        let results = results.h(rems(self.search.spotlight_results_height.current() / 16.0));

        let scope_badge = scope.as_ref().map(|scope| {
            let kind = match scope.kind {
                SpotlightScopeKind::File => "FILE",
                SpotlightScopeKind::Folder => "FOLDER",
                SpotlightScopeKind::CurrentFile => "CURRENT FILE",
            };
            format!("{kind} {} ›", scope.display_name)
        });
        let placeholder = match scope.as_ref().map(|scope| scope.kind) {
            Some(SpotlightScopeKind::CurrentFile) => "Highlight text in current file…",
            Some(_) => "Search indexed content…",
            None => "Search commands, files, folders, and content…",
        };
        let caret_utf16 = self.search_input_caret_utf16();
        let caret_byte = utf8_offset_for_utf16_in_str(&query, caret_utf16, false);
        let selection = self
            .normalized_search_input_utf16_range(&self.search.input_selection_utf16)
            .unwrap_or(caret_utf16..caret_utf16);
        let selection_start_byte = utf8_offset_for_utf16_in_str(&query, selection.start, false);
        let selection_end_byte = utf8_offset_for_utf16_in_str(&query, selection.end, true);
        let selection_style = HighlightStyle {
            color: Some(Hsla::from(TEXT)),
            background_color: Some(Hsla::from(EDITOR_SELECTION_BG)),
            ..Default::default()
        };
        let before_text = query[..caret_byte].to_owned();
        let mut before_highlights = Vec::new();
        if !selection.is_empty() && !self.search.input_selection_reversed {
            before_highlights.push((selection_start_byte..selection_end_byte, selection_style));
        }
        let prompt_before = StyledText::new(before_text).with_highlights(before_highlights);
        let after_text = if query.is_empty() {
            // Placeholder is presentation only; it never contributes to query/caret geometry.
            placeholder.to_owned()
        } else {
            query[caret_byte..].to_owned()
        };
        let mut after_highlights = Vec::new();
        if !selection.is_empty() && self.search.input_selection_reversed {
            after_highlights.push((
                0..selection_end_byte.saturating_sub(selection_start_byte),
                selection_style,
            ));
        }
        let prompt_after = StyledText::new(after_text).with_highlights(after_highlights);
        let prompt_color = if query.is_empty() { TEXT_MUTED } else { TEXT };
        let caret_text = if self.caret_visible { "▏" } else { "" };
        let input_entity = cx.entity();
        let input_focus = self.focus_handle.clone();
        let input_bounds = self.search_input_bounds.clone();

        div()
            .absolute()
            .top(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(if self.app.settings.show_status_bar {
                24.0 / 16.0
            } else {
                0.0
            }))
            .flex()
            .flex_col()
            .justify_start()
            .items_center()
            .child(
                // macOS Spotlight pins the query field at roughly a third of the window height and
                // grows the result surface downwards. A fractional spacer does that here: percentage
                // padding would resolve against the container's *width*, so the field would drift
                // sideways-relative instead of staying put vertically.
                div()
                    .flex_none()
                    .h(DefiniteLength::Fraction(SPOTLIGHT_FIELD_ANCHOR)),
            )
            .child(
                div()
                    .w(rems(MODAL_WIDTH / 16.0))
                    .flex_none()
                    .rounded_lg()
                    .bg(BG_TAB)
                    .occlude()
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .overflow_hidden()
                    .child(
                        div()
                            .min_h(rems(54.0 / 16.0))
                            .px_4()
                            .flex()
                            .items_center()
                            .gap_2()
                            .border_b_1()
                            .border_color(BORDER)
                            .when_some(scope_badge, |row, badge| {
                                row.child(
                                    div()
                                        .flex_none()
                                        .rounded_md()
                                        .bg(BG_SELECTED)
                                        .px_2()
                                        .py_1()
                                        .text_size(ui_text_px(&self.app.settings, 9.5))
                                        .text_color(TEXT_MUTED)
                                        .child(badge),
                                )
                            })
                            .child(
                                div()
                                    .relative()
                                    .min_w(rems(0.0 / 16.0))
                                    .flex_1()
                                    .flex()
                                    .items_center()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .cursor(CursorStyle::IBeam)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, event: &MouseDownEvent, window, cx| {
                                            this.begin_search_input_pointer(event, window, cx);
                                        }),
                                    )
                                    .text_size(ui_text_px(&self.app.settings, 14.0))
                                    .text_color(prompt_color)
                                    .child(prompt_before)
                                    .child(
                                        div()
                                            .relative()
                                            .w(px(0.0))
                                            .h(rems(20.0 / 16.0))
                                            .flex_none()
                                            .child(
                                                div()
                                                    .absolute()
                                                    .left(px(0.0))
                                                    .top(px(0.0))
                                                    .text_color(TEXT)
                                                    .child(caret_text),
                                            ),
                                    )
                                    .child(prompt_after)
                                    .child(
                                        canvas(
                                            move |bounds, _, _| {
                                                *input_bounds.borrow_mut() = Some(bounds);
                                            },
                                            move |bounds, _, window, app| {
                                                window.handle_input(
                                                    &input_focus,
                                                    ElementInputHandler::new(
                                                        bounds,
                                                        input_entity.clone(),
                                                    ),
                                                    app,
                                                );
                                            },
                                        )
                                        .absolute()
                                        .top(rems(0.0 / 16.0))
                                        .right(rems(0.0 / 16.0))
                                        .bottom(rems(0.0 / 16.0))
                                        .left(rems(0.0 / 16.0)),
                                    ),
                            )
                            .child(
                                div()
                                    .id("spotlight-loose-toggle")
                                    .flex_none()
                                    .h(rems(28.0 / 16.0))
                                    .px_2()
                                    .rounded_sm()
                                    .bg(if self.search.loose_search {
                                        BG_SELECTED
                                    } else {
                                        BG_TAB
                                    })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .text_size(ui_text_px(&self.app.settings, 10.0))
                                    .text_color(if self.search.loose_search {
                                        TEXT
                                    } else {
                                        TEXT_MUTED
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_loose_search();
                                        cx.notify();
                                    }))
                                    .child("Loose"),
                            ),
                    )
                    .child(results)
                    .child(
                        div()
                            .h(rems(28.0 / 16.0))
                            .px_3()
                            .border_t_1()
                            .border_color(BORDER)
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_size(ui_text_px(&self.app.settings, 9.5))
                            .text_color(TEXT_MUTED)
                            .child("↑↓ select   Enter open   Tab narrow")
                            .child("Esc back / close"),
                    ),
            )
    }

    fn render_vault_switcher(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        if !self.vault_switcher_open {
            return div().id("vault-switcher-empty");
        }
        let current = self.vault.root.native.clone();
        let width = self
            .app
            .settings
            .sidebar_width
            .clamp(240.0, SIDEBAR_MAX_WIDTH);
        let mut entries = div().flex().flex_col().gap_1();
        if let Ok(path) = external_workspace_root() {
            let active = path == current;
            let path_text = path.to_string_lossy().to_string();
            let mut row = div()
                .id("vault-switcher-system-temporary")
                .w_full()
                .px_3()
                .py_2()
                .rounded_sm()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .w(rems(1.0))
                        .flex_none()
                        .text_size(ui_text_px(&self.app.settings, 11.0))
                        .text_color(TEXT_MUTED)
                        .child(if active { "✓" } else { "" }),
                )
                .child(
                    div()
                        .min_w(rems(0.0 / 16.0))
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(ui_text_px(&self.app.settings, 12.5))
                                .text_color(if active { TEXT } else { TEXT_CHROME })
                                .child("Temporary files"),
                        )
                        .child(
                            div()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(ui_text_px(&self.app.settings, 9.5))
                                .text_color(TEXT_MUTED)
                                .child(path_text),
                        ),
                );
            if !active {
                row = row.on_click(cx.listener(move |this, _, window, cx| {
                    this.open_known_vault(path.clone(), window, cx)
                }));
            }
            entries = entries.child(row);
        }
        for (index, path) in self.app.settings.recent_vaults.iter().cloned().enumerate() {
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("Vault")
                .to_owned();
            let path_text = path.to_string_lossy().to_string();
            let active = path == current;
            let mut row = div()
                .id(SharedString::from(format!("vault-switcher-item-{index}")))
                .w_full()
                .px_3()
                .py_2()
                .rounded_sm()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .w(rems(1.0))
                        .flex_none()
                        .text_size(ui_text_px(&self.app.settings, 11.0))
                        .text_color(TEXT_MUTED)
                        .child(if active { "✓" } else { "" }),
                )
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
                                .text_size(ui_text_px(&self.app.settings, 12.5))
                                .text_color(if active { TEXT } else { TEXT_CHROME })
                                .whitespace_nowrap()
                                .child(name),
                        )
                        .child(
                            div()
                                .w_full()
                                .min_w(rems(0.0 / 16.0))
                                .overflow_hidden()
                                .text_size(ui_text_px(&self.app.settings, 9.5))
                                .text_color(TEXT_MUTED)
                                .whitespace_nowrap()
                                .child(path_text),
                        ),
                );
            if !active {
                row = row.on_click(cx.listener(move |this, _, window, cx| {
                    this.open_known_vault(path.clone(), window, cx)
                }));
            }
            entries = entries.child(row);
        }
        if self.app.settings.recent_vaults.is_empty() {
            entries = entries.child(
                div()
                    .px_3()
                    .py_3()
                    .text_size(ui_text_px(&self.app.settings, 11.0))
                    .text_color(TEXT_MUTED)
                    .child("No regular recent vaults yet"),
            );
        }

        div()
            .id("vault-switcher")
            .absolute()
            .left(rems((RAIL_WIDTH + 6.0) / 16.0))
            .bottom(rems(if self.app.settings.show_status_bar {
                64.0 / 16.0
            } else {
                40.0 / 16.0
            }))
            .w(rems(width / 16.0))
            .max_h(rems(430.0 / 16.0))
            .p_1()
            .rounded_lg()
            .bg(BG_TAB)
            .occlude()
            .border_1()
            .border_color(BORDER)
            .shadow_lg()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                if this.vault_switcher_open {
                    this.vault_switcher_open = false;
                    cx.notify();
                }
            }))
            .child(
                div()
                    .px_3()
                    .pt_2()
                    .pb_1()
                    .text_size(ui_text_px(&self.app.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child("VAULTS"),
            )
            .child(
                div()
                    .id("vault-switcher-scroll")
                    .max_h(rems(320.0 / 16.0))
                    .overflow_y_scroll()
                    .child(entries),
            )
            .child(div().my_1().h(rems(1.0 / 16.0)).bg(BORDER))
            .child(
                div()
                    .id("vault-manager-open")
                    .h(rems(34.0 / 16.0))
                    .px_3()
                    .rounded_sm()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(ui_text_px(&self.app.settings, 11.5))
                    .text_color(TEXT_CHROME)
                    .on_click(
                        cx.listener(|this, _, window, cx| this.open_vault_manager(window, cx)),
                    )
                    .child(icons::icon(icons::FOLDER, 15.0, ICON_MUTED))
                    .child("Управление хранилищем…"),
            )
    }

    fn font_family_for_target(&self, target: FontSettingTarget) -> &str {
        match target {
            FontSettingTarget::Interface => &self.app.settings.ui_font_family,
            FontSettingTarget::Tree => &self.app.settings.tree_font_family,
            FontSettingTarget::Editor => &self.app.settings.editor_font_family,
            FontSettingTarget::Code => &self.app.settings.code_font_family,
        }
    }

    fn adjust_font_size(&mut self, target: FontSettingTarget, delta: f32, cx: &mut Context<Self>) {
        match target {
            FontSettingTarget::Interface => {
                self.app.settings.ui_font_size =
                    (self.app.settings.ui_font_size + delta).clamp(10.0, 22.0);
            }
            FontSettingTarget::Tree => {
                self.app.settings.tree_font_size =
                    (self.app.settings.tree_font_size + delta).clamp(10.0, 22.0);
            }
            FontSettingTarget::Editor => {
                self.app.settings.font_size =
                    (self.app.settings.font_size + delta).clamp(12.0, 28.0);
            }
            FontSettingTarget::Code => {}
        }
        self.persist_app_settings();
        cx.notify();
    }

    fn set_font_family(
        &mut self,
        target: FontSettingTarget,
        family: String,
        cx: &mut Context<Self>,
    ) {
        match target {
            FontSettingTarget::Interface => self.app.settings.ui_font_family = family,
            FontSettingTarget::Tree => self.app.settings.tree_font_family = family,
            FontSettingTarget::Editor => self.app.settings.editor_font_family = family,
            FontSettingTarget::Code => self.app.settings.code_font_family = family,
        }
        self.font_picker = None;
        self.persist_app_settings();
        cx.notify();
    }

    fn apply_editor_font_preset(&mut self, code_like: bool, cx: &mut Context<Self>) {
        self.app.settings.editor_font_family = if code_like {
            "PT Mono".into()
        } else {
            "PT Sans".into()
        };
        self.app.settings.code_font_family = "PT Mono".into();
        self.font_picker = None;
        self.persist_app_settings();
        cx.notify();
    }

    fn settings_font_button(
        &self,
        target: FontSettingTarget,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let family = self.font_family_for_target(target).to_owned();
        div()
            .id(SharedString::from(format!(
                "settings-font-picker-{target:?}"
            )))
            .h(rems(34.0 / 16.0))
            .w(rems(210.0 / 16.0))
            .min_w(rems(0.0 / 16.0))
            .px_3()
            .rounded_md()
            .bg(BG_SELECTED)
            .border_1()
            .border_color(BORDER)
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .text_size(ui_text_px(&self.app.settings, 11.5))
            .text_color(TEXT)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.font_picker = Some(target);
                cx.notify();
            }))
            .child(
                div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .font_family(family.clone())
                    .child(family),
            )
            .child("⌄")
    }

    fn render_font_picker(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let Some(target) = self.font_picker else {
            return div().id("font-picker-empty");
        };
        let selected = self.font_family_for_target(target).to_owned();
        if self.font_picker_list.item_count() != self.available_fonts.len() {
            self.font_picker_list.reset(self.available_fonts.len());
        }
        let fonts = Arc::new(self.available_fonts.clone());
        let weak = cx.weak_entity();
        let ui_font_size = self.app.settings.ui_font_size * self.app.settings.ui_zoom;
        let rows = list(
            self.font_picker_list.clone(),
            move |index, _window, _app| {
                let family = fonts[index].clone();
                let active = family == selected;
                let choice = family.clone();
                let row_weak = weak.clone();
                let mut row = div()
                    .id(SharedString::from(format!("font-choice-{index}")))
                    .h(rems(36.0 / 16.0))
                    .mx_1()
                    .px_3()
                    .rounded_md()
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .on_click(move |_, _, app| {
                        let _ = row_weak.update(app, |this, cx| {
                            this.set_font_family(target, choice.clone(), cx);
                        });
                    })
                    .child(
                        div()
                            .w(rems(18.0 / 16.0))
                            .flex_none()
                            .text_size(scaled_ui_text_px(ui_font_size, 11.0))
                            .text_color(TEXT_MUTED)
                            .child(if active { "✓" } else { "" }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(rems(0.0 / 16.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            // Do not preview every installed family in-place: asking GPUI to shape
                            // each list row with a different family forces synchronous font loading
                            // while scrolling the picker. The selected family is previewed by the
                            // setting control itself; catalog rows stay on the already-loaded UI font.
                            .text_size(scaled_ui_text_px(ui_font_size, 12.5))
                            .text_color(TEXT_CHROME)
                            .child(family),
                    );
                if active {
                    row = row.bg(BG_SELECTED);
                }
                row.into_any_element()
            },
        )
        .h(rems(440.0 / 16.0))
        .w_full();

        div()
            .id("font-picker-overlay")
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            .bg(gpui::rgba(0x00000055))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(rems(430.0 / 16.0))
                    .max_h(rems(540.0 / 16.0))
                    .rounded_xl()
                    .overflow_hidden()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .occlude()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(rems(48.0 / 16.0))
                            .flex_none()
                            .px_4()
                            .border_b_1()
                            .border_color(BORDER)
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.app.settings, 13.0))
                                    .text_color(TEXT)
                                    .child(target.title()),
                            )
                            .child(
                                div()
                                    .id("font-picker-close")
                                    .size(rems(28.0 / 16.0))
                                    .rounded_sm()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.font_picker = None;
                                        cx.notify();
                                    }))
                                    .child(icons::icon(icons::CLOSE, 14.0, ICON_MUTED)),
                            ),
                    )
                    .child(rows)
                    .when(self.font_catalog_loading, |panel| {
                        panel.child(
                            div()
                                .h(rems(32.0 / 16.0))
                                .flex_none()
                                .px_3()
                                .border_t_1()
                                .border_color(BORDER)
                                .flex()
                                .items_center()
                                .text_size(ui_text_px(&self.app.settings, 11.0))
                                .text_color(TEXT_MUTED)
                                .child("Loading installed fonts in the background…"),
                        )
                    }),
            )
    }

    fn settings_button(
        settings: &AppSettings,
        label: &'static str,
        id: &'static str,
        listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .h(rems(34.0 / 16.0))
            .px_3()
            .rounded_md()
            .bg(BG_SELECTED)
            .border_1()
            .border_color(BORDER)
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(settings, 11.5))
            .text_color(TEXT)
            .on_click(listener)
            .child(label)
    }

    fn settings_nav_item(
        &self,
        section: SettingsSection,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let active = self.settings_section == section;
        let mut row = div()
            .id(SharedString::from(format!("settings-nav-{:?}", section)))
            .h(rems(34.0 / 16.0))
            .px_3()
            .rounded_md()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .flex()
            .items_center()
            .text_size(ui_text_px(&self.app.settings, 12.5))
            .text_color(if active { TEXT } else { TEXT_CHROME })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.font_picker = None;
                this.settings_section = section;
                this.app.settings.last_settings_section = section.preference();
                this.persist_app_settings();
                cx.notify();
            }));
        if active {
            row = row.bg(BG_SELECTED);
        }
        row.child(section.title())
    }

    fn settings_row(
        settings: &AppSettings,
        label: &'static str,
        description: &'static str,
    ) -> gpui::Div {
        div()
            .min_h(rems(78.0 / 16.0))
            .py_3()
            .flex()
            .items_center()
            .gap_4()
            .child(
                div()
                    .min_w(rems(0.0 / 16.0))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(ui_text_px(settings, 12.5))
                            .text_color(TEXT)
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(settings, 10.5))
                            .line_height(ui_text_px(settings, 15.0))
                            .text_color(TEXT_MUTED)
                            .child(description),
                    ),
            )
    }

    fn render_settings_content(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let section = self.settings_section;
        let mut content = div().w_full().flex().flex_col().gap_4().child(
            div()
                .text_size(ui_text_px(&self.app.settings, 20.0))
                .text_color(TEXT)
                .child(section.title()),
        );

        match section {
            SettingsSection::General => {
                let version = env!("CARGO_PKG_VERSION");
                let card = div()
                    .w_full()
                    .rounded_lg()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(BORDER)
                    .px_5()
                    .child(
                        Self::settings_row(&self.app.settings, "Version", "InkVault desktop application build.")
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(ui_text_px(&self.app.settings, 11.5))
                                            .text_color(TEXT_MUTED)
                                            .child(version),
                                    )
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "Check for updates",
                                        "settings-check-updates",
                                        cx.listener(|this, _, _, cx| {
                                            this.show_notice("Update service is not connected yet");
                                            cx.notify();
                                        }),
                                    )),
                            ),
                    )
                    .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                    .child(
                        Self::settings_row(
                                &self.app.settings,
                            "Automatic updates",
                            "The updater is a planned integration. This control is intentionally a mock for now.",
                        )
                        .child(
                            div()
                                .w(rems(46.0 / 16.0))
                                .h(rems(24.0 / 16.0))
                                .rounded_full()
                                .bg(BG_SELECTED)
                                .border_1()
                                .border_color(BORDER)
                                .flex()
                                .items_center()
                                .justify_end()
                                .px_1()
                                .child(div().size(rems(1.0)).rounded_full().bg(TEXT_MUTED)),
                        ),
                    )
                    .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                    .child(
                        Self::settings_row(&self.app.settings, "Language", "Interface language selection will be connected later.")
                            .child(
                                div()
                                    .id("settings-language-mock")
                                    .h(rems(34.0 / 16.0))
                                    .w(rems(132.0 / 16.0))
                                    .px_3()
                                    .rounded_md()
                                    .bg(BG_SELECTED)
                                    .border_1()
                                    .border_color(BORDER)
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_notice("Language switching is not connected yet");
                                        cx.notify();
                                    }))
                                    .child("System")
                                    .child("⌄"),
                            ),
                    )
                    .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                    .child(
                        Self::settings_row(
                            &self.app.settings,
                            "Loose search",
                            "Allow typo correction and RU/EN keyboard-layout recovery. Turn off for strictly literal search.",
                        )
                        .child(Self::settings_button(
                            &self.app.settings,
                            if self.app.settings.loose_search { "On" } else { "Off" },
                            "settings-loose-search",
                            cx.listener(|this, _, _, cx| {
                                this.toggle_loose_search();
                                cx.notify();
                            }),
                        )),
                    );
                content = content.child(card).child(
                    div()
                        .text_size(ui_text_px(&self.app.settings, 15.0))
                        .text_color(TEXT)
                        .mt_2()
                        .child("Account"),
                ).child(
                    div()
                        .w_full()
                        .rounded_lg()
                        .bg(BG_TAB)
                        .border_1()
                        .border_color(BORDER)
                        .px_5()
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Your account",
                                "Sync and account services are not connected in this local-first milestone.",
                            )
                            .child(Self::settings_button(
                                        &self.app.settings,
                                "Sign in",
                                "settings-sign-in",
                                cx.listener(|this, _, _, cx| {
                                    this.show_notice("Account service is not connected yet");
                                    cx.notify();
                                }),
                            )),
                        ),
                );
            }
            SettingsSection::Appearance => {
                content = content.child(
                    div()
                        .w_full()
                        .rounded_lg()
                        .bg(BG_TAB)
                        .border_1()
                        .border_color(BORDER)
                        .px_5()
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Color scheme",
                                "Theme selection, live preview, local JSON install and reload are available in the standalone Settings window.",
                            )
                            .child(
                                div()
                                    .h(rems(34.0 / 16.0))
                                    .px_3()
                                    .rounded_md()
                                    .bg(BG_SELECTED)
                                    .border_1()
                                    .border_color(BORDER)
                                    .flex()
                                    .items_center()
                                    .child(theme::active_name_for_selection(
                                        cx,
                                        &self.app.settings.theme,
                                    )),
                            ),
                        ),
                );
            }
            SettingsSection::Interface => {
                let sidebar_on = self.app.sidebar_visible;
                let status_on = self.app.settings.show_status_bar;
                let width_label = format!("{:.0} px", self.app.settings.sidebar_width);
                let ui_size_label = format!("{:.0} px", self.app.settings.ui_font_size);
                let tree_size_label = format!("{:.1} px", self.app.settings.tree_font_size);
                let tabs_on = self.app.settings.show_tabs;
                let ui_font_button = self.settings_font_button(FontSettingTarget::Interface, cx);
                let tree_font_button = self.settings_font_button(FontSettingTarget::Tree, cx);
                content = content.child(
                    div()
                        .w_full()
                        .rounded_lg()
                        .bg(BG_TAB)
                        .border_1()
                        .border_color(BORDER)
                        .px_5()
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Interface font",
                                "Uses fonts installed on this system for application chrome and controls.",
                            )
                            .child(ui_font_button),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Interface font size",
                                "Changes the base size used by workspace chrome independently from the editor and file tree.",
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "−",
                                        "settings-ui-font-smaller",
                                        cx.listener(|this, _, _, cx| {
                                            this.adjust_font_size(FontSettingTarget::Interface, -1.0, cx);
                                        }),
                                    ))
                                    .child(
                                        div()
                                            .w(rems(58.0 / 16.0))
                                            .text_center()
                                            .text_size(ui_text_px(&self.app.settings, 11.5))
                                            .text_color(TEXT_MUTED)
                                            .child(ui_size_label),
                                    )
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "+",
                                        "settings-ui-font-larger",
                                        cx.listener(|this, _, _, cx| {
                                            this.adjust_font_size(FontSettingTarget::Interface, 1.0, cx);
                                        }),
                                    )),
                            ),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "File tree font",
                                "Uses an installed font independently from the rest of the interface.",
                            )
                            .child(tree_font_button),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "File tree font size",
                                "Changes only file and folder rows, preserving editor typography.",
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "−",
                                        "settings-tree-font-smaller",
                                        cx.listener(|this, _, _, cx| {
                                            this.adjust_font_size(FontSettingTarget::Tree, -0.5, cx);
                                        }),
                                    ))
                                    .child(
                                        div()
                                            .w(rems(58.0 / 16.0))
                                            .text_center()
                                            .text_size(ui_text_px(&self.app.settings, 11.5))
                                            .text_color(TEXT_MUTED)
                                            .child(tree_size_label),
                                    )
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "+",
                                        "settings-tree-font-larger",
                                        cx.listener(|this, _, _, cx| {
                                            this.adjust_font_size(FontSettingTarget::Tree, 0.5, cx);
                                        }),
                                    )),
                            ),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Show file sidebar",
                                "Keeps the file rail and tree available in the workspace.",
                            )
                            .child(Self::settings_button(
                                        &self.app.settings,
                                if sidebar_on { "Hide" } else { "Show" },
                                "settings-sidebar-visible",
                                cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)),
                            )),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Tabs",
                                "Show the navigation-flow tab strip below the top command bar.",
                            )
                            .child(Self::settings_button(
                                &self.app.settings,
                                if tabs_on { "Hide" } else { "Show" },
                                "settings-tabs-visible",
                                cx.listener(|this, _, _, cx| {
                                    this.app.settings.show_tabs = !this.app.settings.show_tabs;
                                    this.persist_app_settings();
                                    cx.notify();
                                }),
                            )),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Sidebar width",
                                "Drag the divider in the workspace, or reset to the handbook default.",
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(ui_text_px(&self.app.settings, 11.5))
                                            .text_color(TEXT_MUTED)
                                            .child(width_label),
                                    )
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "Reset",
                                        "settings-sidebar-reset",
                                        cx.listener(|this, _, _, cx| {
                                            this.app.settings.sidebar_width = SIDEBAR_DEFAULT_WIDTH;
                                            this.persist_app_settings();
                                            cx.notify();
                                        }),
                                    )),
                            ),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Status bar",
                                "Show save/index state and document statistics at the bottom of the editor.",
                            )
                            .child(Self::settings_button(
                                        &self.app.settings,
                                if status_on { "Hide" } else { "Show" },
                                "settings-status-visible",
                                cx.listener(|this, _, _, cx| {
                                    this.app.settings.show_status_bar = !this.app.settings.show_status_bar;
                                    this.persist_app_settings();
                                    cx.notify();
                                }),
                            )),
                        ),
                );
            }
            SettingsSection::Editor => {
                let font_label = format!("{:.0} px", self.app.settings.font_size);
                let minimap_width_label = format!("{:.0} px", self.app.settings.minimap_width);
                let minimap_mode_label = self.app.settings.minimap_mode.label();
                let reading_label = if self.app.settings.reading_mode {
                    "On"
                } else {
                    "Off"
                };
                let line_numbers_label = if self.app.settings.show_line_numbers {
                    "On"
                } else {
                    "Off"
                };
                let source_label = if self.app.settings.show_markdown_source {
                    "On"
                } else {
                    "Off"
                };
                let width_label = if self.app.settings.limit_editor_width {
                    "83 columns"
                } else {
                    "Full width"
                };
                let editor_font_button = self.settings_font_button(FontSettingTarget::Editor, cx);
                let code_font_button = self.settings_font_button(FontSettingTarget::Code, cx);
                content = content.child(
                    div()
                        .w_full()
                        .rounded_lg()
                        .bg(BG_TAB)
                        .border_1()
                        .border_color(BORDER)
                        .px_5()
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Font presets",
                                "Default: PT Sans notes + PT Mono code. Code-like: PT Mono for both.",
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "Default",
                                        "settings-font-preset-default",
                                        cx.listener(|this, _, _, cx| {
                                            this.apply_editor_font_preset(false, cx);
                                        }),
                                    ))
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "Code-like",
                                        "settings-font-preset-code-like",
                                        cx.listener(|this, _, _, cx| {
                                            this.apply_editor_font_preset(true, cx);
                                        }),
                                    )),
                            ),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Editor font",
                                "Choose the font family used by rendered Markdown outside fenced code blocks.",
                            )
                            .child(editor_font_button),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Code font",
                                "Choose the font family used by fenced blocks and whole-document code languages.",
                            )
                            .child(code_font_button),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Editor font size",
                                "Applies to rendered Markdown text and code without restarting the app.",
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "−",
                                        "settings-font-smaller",
                                        cx.listener(|this, _, _, cx| {
                                            this.adjust_font_size(FontSettingTarget::Editor, -1.0, cx);
                                        }),
                                    ))
                                    .child(
                                        div()
                                            .w(rems(56.0 / 16.0))
                                            .text_center()
                                            .text_size(ui_text_px(&self.app.settings, 11.5))
                                            .text_color(TEXT_MUTED)
                                            .child(font_label),
                                    )
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "+",
                                        "settings-font-larger",
                                        cx.listener(|this, _, _, cx| {
                                            this.adjust_font_size(FontSettingTarget::Editor, 1.0, cx);
                                        }),
                                    )),
                            ),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Reading mode",
                                "Global rendered-reading mode. The toolbar book button toggles the same persisted setting for every note.",
                            )
                            .child(Self::settings_button(
                                &self.app.settings,
                                reading_label,
                                "settings-reading-mode",
                                cx.listener(|this, _, _, cx| this.toggle_reading_mode(cx)),
                            )),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Editor width",
                                "Keep the readable 83-column cap or use the full editor viewport after gutters and minimap.",
                            )
                            .child(Self::settings_button(
                                &self.app.settings,
                                width_label,
                                "settings-editor-width",
                                cx.listener(|this, _, _, cx| this.toggle_editor_width_mode(cx)),
                            )),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Show source",
                                "Always show Markdown syntax markers instead of revealing them only around the caret.",
                            )
                            .child(Self::settings_button(
                                &self.app.settings,
                                source_label,
                                "settings-show-source",
                                cx.listener(|this, _, _, cx| this.toggle_show_markdown_source(cx)),
                            )),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Line numbers",
                                "Keep physical file numbers continuous in the outer gutter; fenced code gets its own local numbers inside the code surface.",
                            )
                            .child(Self::settings_button(
                                &self.app.settings,
                                line_numbers_label,
                                "settings-line-numbers",
                                cx.listener(|this, _, _, cx| {
                                    this.app.settings.show_line_numbers = !this.app.settings.show_line_numbers;
                                    this.persist_app_settings();
                                    cx.notify();
                                }),
                            )),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Minimap",
                                "Off, automatic for longer notes, or always visible. Snapshots are prepared asynchronously and typing never waits for them.",
                            )
                            .child(Self::settings_button(
                                &self.app.settings,
                                minimap_mode_label,
                                "settings-minimap-mode",
                                cx.listener(|this, _, _, cx| {
                                    this.app.settings.minimap_mode = this.app.settings.minimap_mode.next();
                                    this.reset_minimap_for_navigation();
                                    this.persist_app_settings();
                                    cx.notify();
                                }),
                            )),
                        )
                        .child(div().h(rems(1.0 / 16.0)).bg(BORDER))
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "Minimap width",
                                "Reserve a narrow right-hand strip for the document overview when the minimap is visible.",
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "−",
                                        "settings-minimap-narrower",
                                        cx.listener(|this, _, _, cx| {
                                            this.app.settings.minimap_width =
                                                (this.app.settings.minimap_width - MINIMAP_WIDTH_STEP).clamp(MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_MAX);
                                            this.persist_app_settings();
                                            cx.notify();
                                        }),
                                    ))
                                    .child(
                                        div()
                                            .w(rems(56.0 / 16.0))
                                            .text_center()
                                            .text_size(ui_text_px(&self.app.settings, 11.5))
                                            .text_color(TEXT_MUTED)
                                            .child(minimap_width_label),
                                    )
                                    .child(Self::settings_button(
                                        &self.app.settings,
                                        "+",
                                        "settings-minimap-wider",
                                        cx.listener(|this, _, _, cx| {
                                            this.app.settings.minimap_width =
                                                (this.app.settings.minimap_width + MINIMAP_WIDTH_STEP).clamp(MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_MAX);
                                            this.persist_app_settings();
                                            cx.notify();
                                        }),
                                    )),
                            ),
                        ),
                );
            }
            SettingsSection::FilesAndLinks => {
                let sort_label = self.vault.tree_sort.label();
                content = content.child(
                    div()
                        .w_full()
                        .rounded_lg()
                        .bg(BG_TAB)
                        .border_1()
                        .border_color(BORDER)
                        .px_5()
                        .child(
                            Self::settings_row(
                                &self.app.settings,
                                "File tree sort",
                                "This is the same persisted per-vault sorting mode used by the tree toolbar.",
                            )
                            .child(Self::settings_button(
                                        &self.app.settings,
                                sort_label,
                                "settings-tree-sort",
                                cx.listener(|this, _, _, cx| {
                                    this.vault.tree_sort = this.vault.tree_sort.next();
                                    this.mark_session_dirty();
                                    cx.notify();
                                }),
                            )),
                        ),
                );
            }
            SettingsSection::Hotkeys
            | SettingsSection::CorePlugins
            | SettingsSection::CommunityPlugins => {
                content = content.child(
                    div()
                        .w_full()
                        .rounded_lg()
                        .bg(BG_TAB)
                        .border_1()
                        .border_color(BORDER)
                        .p_5()
                        .text_size(ui_text_px(&self.app.settings, 11.5))
                        .line_height(rems(17.0 / 16.0))
                        .text_color(TEXT_MUTED)
                        .child("This section is intentionally present as product-shell scaffolding. Its backing subsystem is not part of this iteration and the controls are not presented as functional."),
                );
            }
        }
        content
    }

    fn render_plugin_command_picker(
        &mut self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(picker) = self.plugin_command_picker.clone() else {
            return div().id("plugin-command-picker-empty");
        };
        let command_count = picker.commands.len();
        let mut commands = div()
            .id("plugin-command-picker-scroll")
            .w_full()
            .flex()
            .flex_col()
            .gap_2()
            // A two-command plugin such as Markdown Cleanup must size to its two complete cards.
            // Only genuinely long command catalogs become a scroll viewport.
            .when(command_count > 4, |commands| {
                commands.max_h(rems(360.0 / 16.0)).overflow_y_scroll()
            });
        for command in picker.commands {
            let plugin_id = picker.plugin_id.clone();
            let command_id = command.id.clone();
            let element_id = SharedString::from(format!(
                "plugin-command-picker-{}-{}",
                picker.plugin_id, command.id
            ));
            commands = commands.child(
                div()
                    .id(element_id)
                    .w_full()
                    .px_3()
                    .py_3()
                    .rounded_lg()
                    .border_1()
                    .border_color(BORDER)
                    .bg(BG_CODE)
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER).border_color(ACCENT))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.plugin_command_picker = None;
                        this.run_plugin_command(plugin_id.clone(), command_id.clone(), cx);
                    }))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 12.0))
                            .text_color(TEXT_CHROME)
                            .child(command.title),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 9.5))
                            .text_color(TEXT_MUTED)
                            .child(command.id),
                    ),
            );
        }

        div()
            .id("plugin-command-picker")
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            .bg(gpui::rgba(0x00000088))
            .occlude()
            .flex()
            .justify_center()
            .items_center()
            .child(
                div()
                    .w_full()
                    .max_w(rems(560.0 / 16.0))
                    .mx(px(28.0))
                    .rounded_xl()
                    .bg(BG_ROOT)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .occlude()
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .min_w(rems(0.0 / 16.0))
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(ui_text_px(&self.app.settings, 14.0))
                                            .text_color(TEXT_CHROME)
                                            .child(format!("Run {}", picker.plugin_name)),
                                    )
                                    .child(
                                        div()
                                            .text_size(ui_text_px(&self.app.settings, 10.0))
                                            .text_color(TEXT_MUTED)
                                            .child(
                                                "Choose a transform mode. The note stays unchanged until you review the diff and press Apply.",
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("plugin-command-picker-cancel")
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(BORDER)
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.plugin_command_picker = None;
                                        cx.notify();
                                    }))
                                    .child("Cancel"),
                            ),
                    )
                    .child(commands),
            )
    }

    fn render_transform_preview(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let Some(preview) = self.pending_transform_preview.as_ref() else {
            return div().id("plugin-transform-preview-empty");
        };
        let summary = if preview.plan.summary.is_empty() {
            "Plugin transform".to_owned()
        } else {
            preview.plan.summary.clone()
        };
        let before_lines = preview.before_lines.clone();
        let after_lines = preview.after_lines.clone();
        let preview_font_family = self.app.settings.editor_font_family.clone();
        let preview_font_size = ui_text_px(&self.app.settings, 10.5);
        let diff = list(
            self.transform_diff_list.clone(),
            move |index, _window, _cx| {
                let before = before_lines.get(index);
                let after = after_lines.get(index);

                let before_highlights = before
                    .into_iter()
                    .flat_map(|line| line.highlights.iter().cloned())
                    .map(|range| {
                        (
                            range,
                            HighlightStyle {
                                color: Some(Hsla::from(TEXT)),
                                background_color: Some(Hsla::from(ERROR.with_alpha(0.28))),
                                ..Default::default()
                            },
                        )
                    })
                    .collect::<Vec<_>>();
                let before_text =
                    StyledText::new(before.map_or_else(String::new, |line| line.text.clone()))
                        .with_highlights(before_highlights);
                let before_changed = before.is_some_and(|line| line.changed);
                let before_cell = div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .min_h(rems(17.0 / 16.0))
                    .border_r_1()
                    .border_color(BORDER)
                    .flex()
                    .items_start()
                    .when(before_changed, |row| row.bg(ERROR.with_alpha(0.11)))
                    .child(
                        div()
                            .w(rems(18.0 / 16.0))
                            .flex_none()
                            .text_center()
                            .text_color(ERROR)
                            .child(if before_changed { "−" } else { "" }),
                    )
                    .child(div().flex_1().min_w(rems(0.0 / 16.0)).child(before_text));

                let after_highlights = after
                    .into_iter()
                    .flat_map(|line| line.highlights.iter().cloned())
                    .map(|range| {
                        (
                            range,
                            HighlightStyle {
                                color: Some(Hsla::from(TEXT)),
                                background_color: Some(Hsla::from(SUCCESS.with_alpha(0.28))),
                                ..Default::default()
                            },
                        )
                    })
                    .collect::<Vec<_>>();
                let after_text =
                    StyledText::new(after.map_or_else(String::new, |line| line.text.clone()))
                        .with_highlights(after_highlights);
                let after_changed = after.is_some_and(|line| line.changed);
                let after_cell = div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .min_h(rems(17.0 / 16.0))
                    .flex()
                    .items_start()
                    .when(after_changed, |row| row.bg(SUCCESS.with_alpha(0.11)))
                    .child(
                        div()
                            .w(rems(18.0 / 16.0))
                            .flex_none()
                            .text_center()
                            .text_color(SUCCESS)
                            .child(if after_changed { "+" } else { "" }),
                    )
                    .child(div().flex_1().min_w(rems(0.0 / 16.0)).child(after_text));

                div()
                    .w_full()
                    .flex()
                    .items_start()
                    .child(before_cell)
                    .child(after_cell)
                    .into_any_element()
            },
        )
        .w_full()
        .h_full()
        .p_3()
        .text_size(preview_font_size)
        .line_height(rems(1.0))
        .font_family(preview_font_family);
        let source_label = format!(
            "{} · {} · {} edit{}",
            preview.plan.source.plugin_id,
            preview.plan.source.command_id,
            preview.plan.edits.len(),
            if preview.plan.edits.len() == 1 {
                ""
            } else {
                "s"
            }
        );
        let warnings = preview
            .plan
            .warnings
            .iter()
            .take(4)
            .map(|warning| format!("{}: {}", warning.code, warning.message))
            .collect::<Vec<_>>()
            .join(" · ");

        div()
            .id("plugin-transform-preview")
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            .bg(gpui::rgba(0x00000088))
            .occlude()
            .flex()
            .justify_center()
            .items_center()
            .child(
                div()
                    .w_full()
                    .h_full()
                    .max_w(rems(1050.0 / 16.0))
                    .max_h(rems(760.0 / 16.0))
                    .mx(px(34.0))
                    .my(px(32.0))
                    .rounded_xl()
                    .overflow_hidden()
                    .bg(BG_ROOT)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .occlude()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex_none()
                            .px_5()
                            .py_4()
                            .border_b_1()
                            .border_color(BORDER)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_4()
                            .child(
                                div()
                                    .min_w(rems(0.0 / 16.0))
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(ui_text_px(&self.app.settings, 14.0))
                                            .text_color(TEXT_CHROME)
                                            .child(summary),
                                    )
                                    .child(
                                        div()
                                            .text_size(ui_text_px(&self.app.settings, 10.0))
                                            .text_color(TEXT_MUTED)
                                            .child(source_label),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id("plugin-transform-cancel")
                                            .px_3()
                                            .py_2()
                                            .rounded_md()
                                            .border_1()
                                            .border_color(BORDER)
                                            .cursor_pointer()
                                            .hover(|style| style.bg(BG_HOVER))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.cancel_transform_preview(cx)
                                            }))
                                            .child("Cancel"),
                                    )
                                    .child(
                                        div()
                                            .id("plugin-transform-apply")
                                            .px_3()
                                            .py_2()
                                            .rounded_md()
                                            .bg(ACCENT)
                                            .text_color(BG_ROOT)
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.apply_transform_preview(cx)
                                            }))
                                            .child("Apply"),
                                    ),
                            ),
                    )
                    .when(!warnings.is_empty(), |panel| {
                        panel.child(
                            div()
                                .flex_none()
                                .px_5()
                                .py_2()
                                .border_b_1()
                                .border_color(BORDER)
                                .text_size(ui_text_px(&self.app.settings, 10.0))
                                .text_color(WARNING)
                                .child(warnings),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_h(rems(0.0 / 16.0))
                            .p_4()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex_none()
                                    .w_full()
                                    .flex()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(rems(0.0 / 16.0))
                                            .text_size(ui_text_px(&self.app.settings, 10.0))
                                            .text_color(TEXT_MUTED)
                                            .child("BEFORE"),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(rems(0.0 / 16.0))
                                            .pl_3()
                                            .text_size(ui_text_px(&self.app.settings, 10.0))
                                            .text_color(TEXT_MUTED)
                                            .child("AFTER"),
                                    ),
                            )
                            .child(
                                div()
                                    .id("plugin-transform-diff-scroll")
                                    .flex_1()
                                    .min_h(rems(0.0 / 16.0))
                                    .overflow_hidden()
                                    .rounded_lg()
                                    .bg(BG_CODE)
                                    .child(diff),
                            ),
                    ),
            )
    }

    fn render_settings_overlay(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        if !self.settings_open {
            return div().id("settings-overlay-empty");
        }
        let content = self.render_settings_content(cx);
        let font_picker = self.render_font_picker(cx);
        let nav = div()
            .w(rems(300.0 / 16.0))
            .h_full()
            .flex_none()
            .bg(BG_SIDEBAR)
            .border_r_1()
            .border_color(BORDER)
            .p_3()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .id("settings-search-mock")
                    .h(rems(38.0 / 16.0))
                    .mb_3()
                    .px_3()
                    .rounded_lg()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(BORDER)
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(ui_text_px(&self.app.settings, 11.5))
                    .text_color(TEXT_MUTED)
                    .child(icons::icon(icons::SEARCH, 15.0, ICON_MUTED))
                    .child("Search settings…"),
            )
            .child(
                div()
                    .px_2()
                    .py_1()
                    .text_size(ui_text_px(&self.app.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child("SETTINGS"),
            )
            .child(self.settings_nav_item(SettingsSection::General, cx))
            .child(self.settings_nav_item(SettingsSection::Appearance, cx))
            .child(self.settings_nav_item(SettingsSection::Interface, cx))
            .child(self.settings_nav_item(SettingsSection::Editor, cx))
            .child(self.settings_nav_item(SettingsSection::FilesAndLinks, cx))
            .child(self.settings_nav_item(SettingsSection::Hotkeys, cx))
            .child(
                div()
                    .px_2()
                    .pt_4()
                    .pb_1()
                    .text_size(ui_text_px(&self.app.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child("PLUGINS"),
            )
            .child(self.settings_nav_item(SettingsSection::CorePlugins, cx))
            .child(self.settings_nav_item(SettingsSection::CommunityPlugins, cx));

        div()
            .id("settings-overlay")
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            .bg(gpui::rgba(0x00000066))
            .occlude()
            .flex()
            .justify_center()
            .items_center()
            .child(
                div()
                    .w_full()
                    .h_full()
                    .max_w(rems(1180.0 / 16.0))
                    .max_h(rems(780.0 / 16.0))
                    .mx(px(36.0))
                    .my(px(34.0))
                    .rounded_xl()
                    .overflow_hidden()
                    .bg(BG_ROOT)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .occlude()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(rems(44.0 / 16.0))
                            .flex_none()
                            .bg(BG_TAB)
                            .border_b_1()
                            .border_color(BORDER)
                            .px_4()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.app.settings, 13.0))
                                    .text_color(TEXT_CHROME)
                                    .child(format!("Settings — {}", self.settings_section.title())),
                            )
                            .child(
                                div()
                                    .id("settings-close")
                                    .size(rems(28.0 / 16.0))
                                    .rounded_sm()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx)))
                                    .child(icons::icon(icons::CLOSE, 15.0, ICON_MUTED)),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h(rems(0.0 / 16.0))
                            .flex()
                            .child(nav)
                            .child(
                                div()
                                    .id("settings-content-scroll")
                                    .flex_1()
                                    .min_w(rems(0.0 / 16.0))
                                    .h_full()
                                    .overflow_y_scroll()
                                    .px(rems(46.0 / 16.0))
                                    .py(rems(38.0 / 16.0))
                                    .child(content),
                            ),
                    ),
            )
            .child(font_picker)
    }

    fn render_context_menu(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(menu) = self.context_menu.clone() else {
            return div().id("context-menu-empty");
        };
        let ui_font_size = self.app.settings.ui_font_size * self.app.settings.ui_zoom;
        let item_base = |id: &'static str| {
            div()
                .id(id)
                .h(rems(30.0 / 16.0))
                .w_full()
                .px_3()
                .rounded_sm()
                .flex()
                .items_center()
                .text_size(scaled_ui_text_px(ui_font_size, 12.5))
                .text_color(TEXT_CHROME)
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                .active(|style| style.bg(BG_SELECTED).text_color(TEXT))
        };

        let mut panel = div()
            .id("context-menu")
            .absolute()
            .w(rems(232.0 / 16.0))
            .p_1()
            .rounded_md()
            .bg(BG_TAB)
            .occlude()
            .border_1()
            .border_color(BORDER)
            .shadow_lg();
        // Context-menu click positions are window-local. Clamp the popup against the drawable
        // viewport instead of anchoring the document menu to a fixed right offset; the latter
        // pushed most of the menu outside narrow/restored windows.
        let viewport = window.viewport_size();
        let zoom = self.app.settings.ui_zoom;
        let edge = 8.0 * zoom;
        let menu_width = 232.0 * zoom;
        let estimated_height = match &menu.target {
            ContextMenuTarget::Editor => 142.0 * zoom,
            ContextMenuTarget::Document => 148.0 * zoom,
            ContextMenuTarget::Tree(_) => 332.0 * zoom,
        };
        let desired_left = if matches!(&menu.target, ContextMenuTarget::Document) {
            f32::from(menu.position.x) - menu_width + 30.0 * zoom
        } else {
            f32::from(menu.position.x)
        };
        let max_left = (f32::from(viewport.width) - menu_width - edge).max(edge);
        let left = desired_left.clamp(edge, max_left);
        let max_top = (f32::from(viewport.height) - estimated_height - edge).max(edge);
        let desired_top = if matches!(&menu.target, ContextMenuTarget::Document) {
            // The document ellipsis lives inside the fixed top command bar. Anchor its menu below
            // that bar so the first menu row never covers the button that opened it.
            (NORMAL_TOPBAR_HEIGHT + EDITOR_TOOLBAR_CONTROL_GAP) * zoom
        } else {
            f32::from(menu.position.y)
        };
        let top = desired_top.clamp(edge, max_top);
        panel = panel.left(px(left)).top(px(top));

        match menu.target {
            ContextMenuTarget::Editor => {
                panel = panel
                    .child(item_base("context-cut").child("Cut").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.context_menu = None;
                            this.cut_editor_selection(cx);
                            cx.notify();
                        },
                    )))
                    .child(
                        item_base("context-copy")
                            .child("Copy")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.copy_editor_selection(cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        item_base("context-paste")
                            .child("Paste")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.paste_editor_clipboard(cx);
                                cx.notify();
                            })),
                    )
                    .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                    .child(
                        item_base("context-select-all")
                            .child("Select All")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.select_all_editor();
                                cx.notify();
                            })),
                    );
            }
            ContextMenuTarget::Document => {
                let reading_checked = self.app.settings.reading_mode;
                let source_checked = self.app.settings.show_markdown_source;
                let checked_row = |id: &'static str, label: &'static str, checked: bool| {
                    item_base(id)
                        .gap_2()
                        .child(
                            div()
                                .w(rems(1.0))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(checked, |slot| {
                                    slot.child(icons::icon(icons::CHECK, 14.0, TEXT_CHROME))
                                }),
                        )
                        .child(label)
                };
                panel = panel
                    .child(
                        checked_row("context-document-reading", "Reading mode", reading_checked)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.toggle_reading_mode(cx);
                            })),
                    )
                    .child(
                        checked_row("context-document-source", "Show source", source_checked)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.toggle_show_markdown_source(cx);
                            })),
                    )
                    .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                    .child(
                        item_base("context-document-find")
                            .gap_2()
                            .child(div().w(rems(1.0)).flex_none())
                            .child("Find…")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.open_find_in_file(cx);
                                cx.notify();
                            })),
                    );
                if let Some(file_id) = self.vault.active_file() {
                    panel = panel
                        .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                        .child(
                            item_base("context-document-delete")
                                .gap_2()
                                .text_color(ERROR)
                                .child(div().w(rems(1.0)).flex_none())
                                .child("Delete file")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    let external =
                                        this.vault.path_for_file(file_id).and_then(|path| {
                                            this.external_workspace
                                                .as_ref()
                                                .and_then(|session| session.entry_for_cache(&path))
                                                .map(|entry| (path, entry.status()))
                                        });
                                    if let Some((path, status)) = external {
                                        this.request_remove_external_entry(path, status, cx);
                                    } else {
                                        this.begin_trash(file_id);
                                        cx.notify();
                                    }
                                })),
                        );
                }
            }
            ContextMenuTarget::Tree(file_id) => {
                let current_label = self
                    .vault
                    .tree
                    .node(file_id)
                    .and_then(|node| self.vault.decorations.tree_label(&node.relative_path));
                let mut label_picker = div()
                    .id("context-tree-label-picker")
                    .h(rems(32.0 / 16.0))
                    .w_full()
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .w(rems(42.0 / 16.0))
                            .flex_none()
                            .text_size(scaled_ui_text_px(ui_font_size, 11.0))
                            .text_color(TEXT_MUTED)
                            .child("Label"),
                    )
                    .child(
                        div()
                            .id("context-tree-label-clear")
                            .size(rems(18.0 / 16.0))
                            .flex_none()
                            .rounded_full()
                            .border_1()
                            .border_color(if current_label.is_none() {
                                ACCENT
                            } else {
                                BORDER
                            })
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_tree_label(file_id, None);
                                cx.notify();
                            }))
                            .child(div().w(rems(8.0 / 16.0)).h(rems(1.0 / 16.0)).bg(TEXT_MUTED)),
                    );
                for color in TREE_LABEL_OPTIONS {
                    let selected = current_label == Some(color);
                    label_picker = label_picker.child(
                        div()
                            .id(SharedString::from(format!(
                                "context-tree-label-{}-{color:?}",
                                file_id.0
                            )))
                            .size(rems(18.0 / 16.0))
                            .flex_none()
                            .rounded_full()
                            .bg(tree_label_color(color))
                            .border_1()
                            .border_color(if selected { ACCENT } else { BORDER })
                            .cursor_pointer()
                            .hover(|style| style.border_color(TEXT))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_tree_label(file_id, Some(color));
                                cx.notify();
                            })),
                    );
                }
                panel = panel
                    .child(label_picker)
                    .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER));

                let is_markdown = self
                    .vault
                    .tree
                    .node(file_id)
                    .is_some_and(|node| matches!(&node.kind, VaultNodeKind::Markdown));
                if is_markdown && self.app.settings.show_tabs {
                    panel = panel
                        .child(
                            item_base("context-open-new-tab")
                                .child("Open in New Tab")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.search.pending_jump = None;
                                    this.navigate_to_file(file_id, NavigationDisposition::NewTab);
                                    cx.notify();
                                })),
                        )
                        .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER));
                }
                panel =
                    panel
                        .child(item_base("context-new-note").child("New Note").on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.context_menu = None;
                                this.vault.selected_node = Some(file_id);
                                this.spawn_create(false);
                                this.show_notice("Creating note…");
                                cx.notify();
                            }),
                        ))
                        .child(
                            item_base("context-new-folder")
                                .child("New Folder")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.vault.selected_node = Some(file_id);
                                    this.spawn_create(true);
                                    this.show_notice("Creating folder…");
                                    cx.notify();
                                })),
                        )
                        .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                        .child(
                            item_base("context-rename")
                                .child("Rename")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.context_menu = None;
                                    this.begin_rename_on(file_id, RenameSurface::Tree);
                                    window.focus(&this.focus_handle);
                                    cx.notify();
                                })),
                        )
                        .child(
                            item_base("context-move")
                                .child("Move…")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.begin_move(file_id, cx);
                                    cx.notify();
                                })),
                        )
                        .child(item_base("context-trash").child("Move to Trash").on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.context_menu = None;
                                this.begin_trash(file_id);
                                cx.notify();
                            }),
                        ))
                        .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                        .child(
                            item_base("context-reveal")
                                .child("Reveal in File Manager")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.reveal_in_file_manager(file_id, cx);
                                    cx.notify();
                                })),
                        );
            }
        }
        let close_left = cx.listener(|this, _: &MouseDownEvent, _, cx| {
            if this.context_menu.take().is_some() {
                cx.notify();
            }
        });
        let close_right = cx.listener(|this, _: &MouseDownEvent, _, cx| {
            if this.context_menu.take().is_some() {
                cx.notify();
            }
        });
        div()
            .id("context-menu-layer")
            .absolute()
            .top(rems(0.0))
            .right(rems(0.0))
            .bottom(rems(0.0))
            .left(rems(0.0))
            .child(
                div()
                    .id("context-menu-backdrop")
                    .absolute()
                    .top(rems(0.0))
                    .right(rems(0.0))
                    .bottom(rems(0.0))
                    .left(rems(0.0))
                    .occlude()
                    .on_mouse_down(MouseButton::Left, close_left)
                    .on_mouse_down(MouseButton::Right, close_right),
            )
            .child(panel)
    }

    fn render_external_close_prompt(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let Some(prompt) = self.external_close_prompt.as_ref() else {
            return div().id("external-close-prompt-empty");
        };
        let display_name = self
            .external_workspace
            .as_ref()
            .and_then(|session| session.entry_for_cache(&prompt.relative_path))
            .map(|entry| entry.display_name.clone())
            .unwrap_or_else(|| prompt.relative_path.file_name().to_owned());
        let waiting = prompt.waiting;
        let button = |id: &'static str| {
            div()
                .id(id)
                .h(rems(34.0 / 16.0))
                .px_4()
                .rounded_md()
                .border_1()
                .border_color(BORDER)
                .flex()
                .items_center()
                .justify_center()
                .text_size(ui_text_px(&self.app.settings, 12.0))
                .text_color(if waiting { TEXT_MUTED } else { TEXT })
        };

        div()
            .id("external-close-prompt")
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            .bg(gpui::rgba(0x00000088))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(rems(520.0 / 16.0))
                    .max_w(rems(520.0 / 16.0))
                    .p_5()
                    .rounded_xl()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 16.0))
                            .text_color(TEXT)
                            .child(format!("Save changes to {display_name}?")),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 12.0))
                            .line_height(ui_text_px(&self.app.settings, 18.0))
                            .text_color(TEXT_MUTED)
                            .child(
                                "Save writes the current Temporary mirror to its external source. If no source exists yet, InkVault will ask where to save it. Don’t Save removes only the managed mirror; Cancel keeps everything open.",
                            ),
                    )
                    .when(waiting, |dialog| {
                        dialog.child(
                            div()
                                .text_size(ui_text_px(&self.app.settings, 11.0))
                                .text_color(TEXT_MUTED)
                                .child("Finishing the local mirror/save operation…"),
                        )
                    })
                    .child(
                        div()
                            .mt_2()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(
                                button("external-close-cancel")
                                    .bg(BG_SELECTED)
                                    .when(!waiting, |control| {
                                        control
                                            .cursor_pointer()
                                            .hover(|style| style.bg(BG_HOVER))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.cancel_external_close_prompt(cx);
                                            }))
                                    })
                                    .child("Cancel"),
                            )
                            .child(
                                button("external-close-discard")
                                    .bg(BG_SELECTED)
                                    .when(!waiting, |control| {
                                        control
                                            .cursor_pointer()
                                            .hover(|style| style.bg(BG_HOVER))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.discard_external_close_prompt(cx);
                                            }))
                                    })
                                    .child("Don’t Save"),
                            )
                            .child(
                                button("external-close-save")
                                    .bg(if waiting { BG_SELECTED } else { ACCENT })
                                    .border_color(if waiting { BORDER } else { ACCENT })
                                    .when(!waiting, |control| {
                                        control
                                            .cursor_pointer()
                                            .hover(|style| style.bg(BG_HOVER))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.confirm_external_close_save(cx);
                                            }))
                                    })
                                    .child("Save"),
                            ),
                    ),
            )
    }

    fn render_git_rename_prompt(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let Some(pending) = self.pending_git_rename.as_ref() else {
            return div().id("git-rename-prompt-empty");
        };
        if pending.checking {
            return div().id("git-rename-prompt-checking");
        }
        let from = pending.from.0.to_string();
        let to = pending.to.0.to_string();
        let button = |id: &'static str| {
            div()
                .id(id)
                .h(rems(34.0 / 16.0))
                .px_4()
                .rounded_md()
                .border_1()
                .border_color(BORDER)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(ui_text_px(&self.app.settings, 11.5))
                .text_color(TEXT)
                .hover(|style| style.bg(BG_HOVER))
        };

        div()
            .id("git-rename-prompt")
            .absolute()
            .top(rems(0.0))
            .right(rems(0.0))
            .bottom(rems(0.0))
            .left(rems(0.0))
            .bg(gpui::rgba(0x00000088))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(rems(590.0 / 16.0))
                    .max_w(rems(590.0 / 16.0))
                    .max_h(rems(520.0 / 16.0))
                    .p_5()
                    .rounded_xl()
                    .bg(BG_TAB)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex_none()
                            .text_size(ui_text_px(&self.app.settings, 16.0))
                            .text_color(TEXT)
                            .child("This file has Git history"),
                    )
                    .child(
                        div()
                            .id("git-rename-history-scroll")
                            .max_h(rems(260.0 / 16.0))
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.app.settings, 12.0))
                                    .line_height(ui_text_px(&self.app.settings, 18.0))
                                    .text_color(TEXT_MUTED)
                                    .child(
                                        "A plain filesystem rename can make the existing history harder to follow. InkVault can perform the move through Git and create a rename commit, or rename only on disk without touching Git.",
                                    ),
                            )
                            .child(
                                div()
                                    .p_2()
                                    .rounded_md()
                                    .bg(BG_SELECTED)
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_size(ui_text_px(&self.app.settings, 11.0))
                                    .text_color(TEXT_MUTED)
                                    .child(format!("{from}  →  {to}")),
                            ),
                    )
                    .child(
                        div()
                            .mt_2()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(
                                button("git-rename-cancel")
                                    .bg(BG_SELECTED)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.pending_git_rename = None;
                                        this.app.status_message = Some("Rename cancelled".into());
                                        cx.notify();
                                    }))
                                    .child("Cancel"),
                            )
                            .child(
                                button("git-rename-plain")
                                    .bg(BG_SELECTED)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let Some(pending) = this.pending_git_rename.take() else {
                                            return;
                                        };
                                        this.begin_file_operation(FileOperationKind::Rename {
                                            from: pending.from,
                                            new_stem: pending.new_stem,
                                        });
                                        cx.notify();
                                    }))
                                    .child("Rename without Git history"),
                            )
                            .child(
                                button("git-rename-preserve")
                                    .bg(ACCENT)
                                    .border_color(ACCENT)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let Some(pending) = this.pending_git_rename.take() else {
                                            return;
                                        };
                                        this.begin_file_operation(FileOperationKind::GitRename {
                                            from: pending.from,
                                            to: pending.to,
                                        });
                                        cx.notify();
                                    }))
                                    .child("Rename with Git"),
                            ),
                    ),
            )
    }

    fn render_notice(&self) -> gpui::Div {
        let Some(notice) = &self.app.notice else {
            return div();
        };
        div()
            .absolute()
            .right(rems(18.0 / 16.0))
            .bottom(rems(if self.app.settings.show_status_bar {
                42.0 / 16.0
            } else {
                18.0 / 16.0
            }))
            .max_w(rems(420.0 / 16.0))
            .px_3()
            .py_2()
            .rounded_md()
            .bg(BG_SELECTED)
            .border_1()
            .border_color(BORDER)
            .shadow_lg()
            .text_size(ui_text_px(&self.app.settings, 12.0))
            .text_color(TEXT)
            .child(notice.message.clone())
    }
}

impl Drop for WorkspaceWindow {
    fn drop(&mut self) {
        self.capture_active_view_state();
        self.sync_session_model();
        if let Some(handle) = self.session_write_thread.take()
            && let Ok((snapshot, Ok(()))) = handle.join()
        {
            self.last_persisted_session = snapshot;
        }
        if self.vault.session.persistence_writable()
            && self.vault.session != self.last_persisted_session
            && let Err(error) =
                save_vault_session(&self.vault._instance_lock.cache_dir, &self.vault.session)
        {
            tracing::warn!(%error, "failed final vault session flush");
        }
        if let Some(handle) = self.decorations_write_thread.take()
            && let Ok((snapshot, Ok(()))) = handle.join()
        {
            self.last_persisted_decorations = snapshot;
        }
        if self.vault.decorations.persistence_writable()
            && self.vault.decorations != self.last_persisted_decorations
            && let Err(error) =
                save_vault_decorations(&self.vault.root.native, &self.vault.decorations)
        {
            tracing::warn!(%error, "failed final vault decorations flush");
        }
    }
}

impl EntityInputHandler for WorkspaceWindow {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        if self.search_accepts_platform_input() {
            let range = self.normalized_search_input_utf16_range(&range_utf16)?;
            adjusted_range.replace(range.clone());
            let start = utf8_offset_for_utf16_in_str(&self.search.query, range.start, false);
            let end = utf8_offset_for_utf16_in_str(&self.search.query, range.end, true);
            return self.search.query.get(start..end).map(str::to_owned);
        }
        let document_id = self.vault.active_document?;
        let document = self.vault.documents.get(&document_id)?;
        let range = editor_source_range_from_utf16(&document.editor, &range_utf16)?;
        adjusted_range.replace(editor_utf16_range_from_source(
            &document.editor,
            SourceOffset(range.start)..SourceOffset(range.end),
        )?);
        let source = document.editor.source();
        source.get(range).map(str::to_owned)
    }

    fn selected_text_range(
        &mut self,
        ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        if self.search_accepts_platform_input() {
            let range =
                self.normalized_search_input_utf16_range(&self.search.input_selection_utf16)?;
            return Some(UTF16Selection {
                range,
                reversed: self.search.input_selection_reversed,
            });
        }
        if !ignore_disabled_input && !self.editor_accepts_platform_input() {
            return None;
        }
        let document_id = self.vault.active_document?;
        let document = self.vault.documents.get(&document_id)?;
        let cursor = document.editor.cursor_offset();
        let (range, reversed) = if let Some((a, b)) = document
            .editor
            .selection()
            .filter(|(start, end)| start != end)
        {
            let start = SourceOffset(a.0.min(b.0));
            let end = SourceOffset(a.0.max(b.0));
            (start..end, cursor == start)
        } else {
            (cursor..cursor, false)
        };
        Some(UTF16Selection {
            range: editor_utf16_range_from_source(&document.editor, range)?,
            reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        if self.search_accepts_platform_input() {
            return self
                .search
                .input_marked_range_utf16
                .as_ref()
                .and_then(|range| self.normalized_search_input_utf16_range(range));
        }
        let document_id = self.vault.active_document?;
        if self.ime_document != Some(document_id) {
            return None;
        }
        let document = self.vault.documents.get(&document_id)?;
        editor_utf16_range_from_source(&document.editor, self.ime_marked_range.clone()?)
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if self.search_accepts_platform_input() {
            self.search.input_marked_range_utf16 = None;
            cx.notify();
            return;
        }
        self.finish_ime_composition();
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.search_accepts_platform_input() {
            if self.replace_search_input_text(range_utf16, new_text, None) {
                cx.notify();
            }
            return;
        }
        if self.editor_is_read_only() {
            self.show_read_only_edit_notice();
            cx.notify();
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let range = {
            let Some(document) = self.vault.documents.get(&document_id) else {
                return;
            };
            range_utf16
                .as_ref()
                .and_then(|range| editor_source_range_from_utf16(&document.editor, range))
                .or_else(|| {
                    (self.ime_document == Some(document_id))
                        .then(|| self.ime_marked_range.clone())
                        .flatten()
                        .map(|range| range.start.0..range.end.0)
                })
                .unwrap_or_else(|| editor_current_selection_range(&document.editor))
        };
        let composing = self.ime_document == Some(document_id) && self.ime_marked_range.is_some();
        let edited = self
            .vault
            .documents
            .get_mut(&document_id)
            .is_some_and(|document| {
                let result = if composing {
                    document
                        .editor
                        .replace_and_finish_composition(range, new_text)
                } else {
                    document.editor.replace(range, new_text)
                };
                if result.is_ok() {
                    document.mark_edited();
                    true
                } else {
                    false
                }
            });
        self.ime_document = None;
        self.ime_marked_range = None;
        if edited {
            self.platform_edit_applied(document_id, cx);
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.search_accepts_platform_input() {
            let marked_selection = new_selected_range_utf16.or_else(|| {
                let end = new_text.encode_utf16().count();
                Some(end..end)
            });
            if self.replace_search_input_text(range_utf16, new_text, marked_selection) {
                cx.notify();
            }
            return;
        }
        if self.editor_is_read_only() {
            self.show_read_only_edit_notice();
            cx.notify();
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let range = {
            let Some(document) = self.vault.documents.get(&document_id) else {
                return;
            };
            range_utf16
                .as_ref()
                .and_then(|range| editor_source_range_from_utf16(&document.editor, range))
                .or_else(|| {
                    (self.ime_document == Some(document_id))
                        .then(|| self.ime_marked_range.clone())
                        .flatten()
                        .map(|range| range.start.0..range.end.0)
                })
                .unwrap_or_else(|| editor_current_selection_range(&document.editor))
        };

        let marked_range = {
            let Some(document) = self.vault.documents.get_mut(&document_id) else {
                return;
            };
            let Ok(outcome) = document.editor.replace_composing(range, new_text) else {
                return;
            };
            let marked = outcome.new_range;
            if let Some(relative) = new_selected_range_utf16.as_ref() {
                let start = utf8_offset_for_utf16_in_str(new_text, relative.start, false);
                let end = utf8_offset_for_utf16_in_str(new_text, relative.end, true);
                let selection_start = SourceOffset(marked.start.0.saturating_add(start));
                let selection_end = SourceOffset(marked.start.0.saturating_add(end));
                let _ = document.editor.select(selection_start, selection_end);
            }
            if new_text.is_empty() {
                document.editor.finish_composition();
            }
            document.mark_edited();
            marked
        };

        if new_text.is_empty() {
            self.ime_document = None;
            self.ime_marked_range = None;
        } else {
            self.ime_document = Some(document_id);
            self.ime_marked_range = Some(marked_range);
        }
        self.platform_edit_applied(document_id, cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        if self.search_accepts_platform_input() {
            let range = self.normalized_search_input_utf16_range(&range_utf16)?;
            let byte = utf8_offset_for_utf16_in_str(&self.search.query, range.start, false);
            let prefix = &self.search.query[..byte];
            let ui_font = font(self.app.settings.ui_font_family.clone());
            let font_id = window.text_system().resolve_font(&ui_font);
            let font_size = ui_text_px(&self.app.settings, 14.0);
            let prefix_width = prefix.chars().fold(0.0_f32, |width, ch| {
                width
                    + window
                        .text_system()
                        .advance(font_id, font_size, ch)
                        .map(|advance| f32::from(advance.width))
                        .unwrap_or(f32::from(font_size) * 0.5)
            });
            return Some(Bounds::new(
                Point::new(
                    px(f32::from(element_bounds.origin.x) + prefix_width),
                    element_bounds.origin.y,
                ),
                size(px(1.0), element_bounds.size.height),
            ));
        }
        let document_id = self.vault.active_document?;
        let document = self.vault.documents.get(&document_id)?;
        let source = editor_source_offset_from_utf16(&document.editor, range_utf16.start, false)?;
        let line_index = CoordinateMapper::new(&document.editor)
            .source_to_point(source)
            .ok()?
            .row;
        let layouts = self.editor_block_layouts.borrow();
        let layout = editor_block_layout_for_line(&layouts, line_index)?.clone();
        let visible = editor_block::source_to_visible_byte(layout.block(), source)?;
        if visible < layout.visible_offset {
            return None;
        }
        let local = visible
            .saturating_sub(layout.visible_offset)
            .min(layout.layout.len());
        let position = layout.layout.position_for_index(local)?;
        Some(Bounds::new(
            position,
            size(px(1.0), layout.layout.line_height()),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        if self.search_accepts_platform_input() {
            return Some(self.search_input_utf16_for_point(point, window));
        }
        let document_id = self.vault.active_document?;
        let layout = self
            .editor_block_layouts
            .borrow()
            .iter()
            .filter(|entry| {
                let bounds = entry.layout.bounds();
                f32::from(point.y) >= f32::from(bounds.top())
                    && f32::from(point.y) < f32::from(bounds.bottom())
            })
            .min_by_key(|entry| entry.block().line_index)
            .cloned()?;
        let local = layout
            .layout
            .index_for_position(point)
            .unwrap_or_else(|nearest| nearest)
            .min(layout.layout.len());
        let visible = layout
            .visible_offset
            .saturating_add(local)
            .min(layout.block().visible_text().len());
        let source = visible_byte_to_source(layout.block(), visible);
        let document = self.vault.documents.get(&document_id)?;
        CoordinateMapper::new(&document.editor)
            .source_to_utf16(source)
            .ok()
            .map(|offset| offset.0)
    }
}

impl Focusable for WorkspaceWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn editor_block_has_dynamic_decorations(
    block: &VisualBlock,
    caret: Option<SourceOffset>,
    selection: Option<&Range<SourceOffset>>,
    search_matches: &[Range<SourceOffset>],
) -> bool {
    let block_start = block.source.start.0;
    let block_end = block.source.end.0;
    caret.is_some_and(|caret| caret.0 >= block_start && caret.0 <= block_end)
        || selection.is_some_and(|range| range.start.0 < block_end && range.end.0 > block_start)
        || search_matches
            .iter()
            .any(|range| range.start.0 < block_end && range.end.0 > block_start)
}

fn editor_block_is_shaped_line_eligible(prepared: &editor_block::PreparedBlock) -> bool {
    !prepared.text.is_empty()
        && !prepared.text.contains('\n')
        && !prepared.is_rule
        && !prepared.is_code
        && !prepared.is_blank
        && !prepared.is_hidden_only
        && prepared.image.is_none()
        && prepared.hanging_prefix_byte.is_none()
        && prepared.primary_style != inkvault_core::display_map::TextStyleId::Quote
        && prepared
            .highlights
            .iter()
            .all(|(_, style)| style.fade_out.is_none())
}

fn editor_shaped_text_runs(
    prepared: &editor_block::PreparedBlock,
    font_family: &str,
) -> Vec<TextRun> {
    let base_color = Hsla::from(editor_block::color(prepared.primary_style));
    let base_font = font(font_family.to_owned());
    let mut runs = Vec::with_capacity(
        prepared
            .highlights
            .len()
            .saturating_mul(2)
            .saturating_add(1),
    );
    let mut cursor = 0usize;

    let push_base = |runs: &mut Vec<TextRun>, len: usize| {
        if len == 0 {
            return;
        }
        runs.push(TextRun {
            len,
            font: base_font.clone(),
            color: base_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        });
    };

    for (range, style) in &prepared.highlights {
        let start = range.start.min(prepared.text.len());
        let end = range.end.min(prepared.text.len());
        if start >= end || end <= cursor {
            continue;
        }
        let start = start.max(cursor);
        push_base(&mut runs, start.saturating_sub(cursor));

        let mut run_font = base_font.clone();
        if let Some(weight) = style.font_weight {
            run_font.weight = weight;
        }
        if let Some(font_style) = style.font_style {
            run_font.style = font_style;
        }
        runs.push(TextRun {
            len: end - start,
            font: run_font,
            color: style.color.unwrap_or(base_color),
            background_color: style.background_color,
            underline: style.underline,
            strikethrough: style.strikethrough,
        });
        cursor = end;
    }
    push_base(&mut runs, prepared.text.len().saturating_sub(cursor));
    if runs.is_empty() && !prepared.text.is_empty() {
        push_base(&mut runs, prepared.text.len());
    }
    runs
}

fn shape_editor_static_line(
    prepared: &editor_block::PreparedBlock,
    font_family: &str,
    editor_font_size: f32,
    ui_zoom: f32,
    reading_mode: bool,
    window: &mut Window,
) -> ShapedLine {
    let font_scale = (editor_font_size / 16.0).clamp(0.75, 1.75) * ui_zoom;
    let text: SharedString = prepared.text.clone().into();
    let runs = editor_shaped_text_runs(prepared, font_family);
    window.text_system().shape_line(
        text,
        px(editor_block::font_px_for_mode(prepared.primary_style, reading_mode) * font_scale),
        &runs,
        None,
    )
}

fn shape_editor_number(
    value: usize,
    font_family: &str,
    editor_font_size: f32,
    ui_zoom: f32,
    window: &mut Window,
) -> ShapedLine {
    let font_scale = (editor_font_size / 16.0).clamp(0.75, 1.75) * ui_zoom;
    let text = value.to_string();
    let shared: SharedString = text.clone().into();
    let runs = [TextRun {
        len: text.len(),
        font: font(font_family.to_owned()),
        color: Hsla::from(TEXT_MUTED),
        background_color: None,
        underline: None,
        strikethrough: None,
    }];
    window.text_system().shape_line(
        shared,
        px(editor_block::font_px(inkvault_core::display_map::TextStyleId::Body) * font_scale),
        &runs,
        None,
    )
}

/// Shape `text` as a single unwrapped line and return its width in pixels.
///
/// A table's column widths have to be exact for the typography that is actually on screen, so the
/// representative strings the projection selected are measured with the real text system instead of
/// estimated from character counts. `weight` matters: header cells render bold, and a bold run is
/// wider than the regular one it would otherwise be measured with.
fn measure_table_text(
    text: &str,
    font_family: &str,
    font_size: f32,
    weight: FontWeight,
    window: &mut Window,
) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let mut base = font(font_family.to_owned());
    base.weight = weight;
    let mut widest = 0.0f32;
    // A table cell is parsed from a single source line and therefore cannot contain a newline, but
    // `shape_line` panics on one, so split defensively and keep the widest line.
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let runs = [TextRun {
            len: line.len(),
            font: base.clone(),
            color: Hsla::from(TEXT),
            background_color: None,
            underline: None,
            strikethrough: None,
        }];
        let shaped =
            window
                .text_system()
                .shape_line(line.to_owned().into(), px(font_size), &runs, None);
        widest = widest.max(f32::from(shaped.width));
    }
    widest
}

/// Measure — or reuse — the min-content and max-content pixel width of every column of one table.
///
/// The result is cached on the table's shared `Arc<MarkdownTableColumns>` plus the typography
/// generation, so every row of the table resolves the same widths and only the first row of the
/// first frame pays for shaping.
fn table_column_metrics_px(
    columns: &Arc<MarkdownTableColumns>,
    cache: &Rc<RefCell<EditorTableMetricsCache>>,
    typography_generation: u64,
    font_family: &str,
    font_size: f32,
    window: &mut Window,
) -> Arc<EditorTableMetrics> {
    if let Some(metrics) = cache.borrow().get(columns, typography_generation) {
        return metrics;
    }
    let mut min = Vec::with_capacity(columns.columns.len());
    let mut max = Vec::with_capacity(columns.columns.len());
    for column in &columns.columns {
        // The header row renders bold and body rows render regular, and a representative string does
        // not record which row it came from, so measure both weights and keep the wider. A column
        // then never clips whichever of its rows happens to be the widest.
        let min_width = measure_table_text(
            &column.longest_token,
            font_family,
            font_size,
            FontWeight::NORMAL,
            window,
        )
        .max(measure_table_text(
            &column.longest_token,
            font_family,
            font_size,
            FontWeight::BOLD,
            window,
        ));
        let max_width = measure_table_text(
            &column.longest_cell,
            font_family,
            font_size,
            FontWeight::NORMAL,
            window,
        )
        .max(measure_table_text(
            &column.longest_cell,
            font_family,
            font_size,
            FontWeight::BOLD,
            window,
        ));
        min.push(min_width);
        max.push(max_width.max(min_width));
    }
    let metrics = Arc::new(EditorTableMetrics { min, max });
    cache
        .borrow_mut()
        .insert(columns.clone(), typography_generation, metrics.clone());
    metrics
}

/// Split the width a table row has to fill into one border-box width per cell.
///
/// `readable_width` is the row's own border-box width. The row spends its left and right edge on
/// chrome, every cell spends its horizontal padding, and every cell past the first also spends the
/// vertical rule that separates it from its neighbour. Only what remains of the row can hold text,
/// so the CSS automatic table layout runs on that remainder and each cell gets its own chrome added
/// back afterwards.
///
/// Whenever the content fits, the result sums to exactly `readable_width - 2 * TABLE_ROW_EDGE_WIDTH`.
/// That is what keeps the right edge of the last column flush with the rest of the text column
/// instead of drifting by a padding or a border per cell.
fn table_cell_box_widths(
    min: &[f32],
    max: &[f32],
    readable_width: f32,
    cell_padding: f32,
) -> Vec<f32> {
    let overhead = |cell_index: usize| {
        2.0 * cell_padding
            + if cell_index > 0 {
                TABLE_CELL_RULE_WIDTH
            } else {
                0.0
            }
    };
    let total_overhead: f32 = (0..min.len().max(max.len())).map(overhead).sum();
    let available_content = (readable_width - 2.0 * TABLE_ROW_EDGE_WIDTH - total_overhead).max(1.0);
    distribute_table_column_widths(min, max, available_content)
        .into_iter()
        .enumerate()
        .map(|(cell_index, content_width)| content_width + overhead(cell_index))
        .collect()
}

fn editor_shaped_number_canvas(
    line: Arc<ShapedLine>,
    line_height: Pixels,
    right_padding: Pixels,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let origin = Point::new(
                px(
                    (f32::from(bounds.right()) - f32::from(right_padding) - f32::from(line.width))
                        .max(f32::from(bounds.left())),
                ),
                bounds.origin.y,
            );
            let _ = line.paint_background(origin, line_height, window, cx);
            let _ = line.paint(origin, line_height, window, cx);
        },
    )
    .size_full()
}

fn editor_shaped_line_canvas(
    line: Arc<ShapedLine>,
    line_height: Pixels,
) -> (impl IntoElement, EditorTextLayout) {
    let bounds = Rc::new(RefCell::new(None));
    let prepaint_bounds = bounds.clone();
    let paint_line = line.clone();
    let layout = EditorTextLayout::Shaped(EditorShapedLineLayout {
        line,
        bounds,
        line_height,
    });
    let element = canvas(
        move |canvas_bounds, _, _| {
            *prepaint_bounds.borrow_mut() = Some(canvas_bounds);
        },
        move |canvas_bounds, _, window, cx| {
            let _ = paint_line.paint_background(canvas_bounds.origin, line_height, window, cx);
            let _ = paint_line.paint(canvas_bounds.origin, line_height, window, cx);
        },
    )
    .w_full()
    .h(line_height);
    (element, layout)
}

fn render_editor_surface_scrollbar(
    workspace: &WorkspaceWindow,
    weak: WeakEntity<WorkspaceWindow>,
) -> gpui::Stateful<gpui::Div> {
    let Some((_origin_y, viewport_height, visible_fraction, progress)) =
        workspace.scrollbar_metrics(ScrollbarKind::Editor)
    else {
        return div().id("editor-scrollbar-thumb");
    };
    let Some((thumb_top, thumb_height)) = vertical_scrollbar_geometry(
        viewport_height,
        visible_fraction,
        progress,
        SCROLLBAR_MIN_THUMB * workspace.app.settings.ui_zoom,
    ) else {
        return div().id("editor-scrollbar-thumb");
    };
    let zoom = workspace.app.settings.ui_zoom;
    let inset = SCROLLBAR_INSET * zoom;
    let width = SCROLLBAR_WIDTH * zoom;
    div()
        .id("editor-scrollbar-thumb")
        .absolute()
        .top(px(thumb_top + inset))
        .right(px(inset))
        .w(px(width))
        .h(px((thumb_height - inset * 2.0).max(width)))
        .rounded_full()
        .bg(SCROLLBAR_THUMB)
        .cursor(CursorStyle::ResizeUpDown)
        .hover(|style| style.bg(TEXT_MUTED))
        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, app| {
            app.stop_propagation();
            let pointer_y = f32::from(event.position.y);
            let _ = weak.update(app, |workspace, cx| {
                workspace.begin_scrollbar_drag(ScrollbarKind::Editor, pointer_y, cx);
            });
        })
}

impl Render for EditorSurface {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _telemetry_scope = render_telemetry::scope(Stage::EditorSurfaceBuild);
        render_telemetry::increment(Counter::EditorSurfaceFrames);
        let Some(workspace_entity) = self.workspace.upgrade() else {
            return div().size_full().bg(BG_EDITOR);
        };
        let workspace = workspace_entity.read(cx);
        let Some(document_id) = workspace.vault.active_document else {
            return div().size_full().bg(BG_EDITOR);
        };
        let Some(document) = workspace.vault.documents.get(&document_id) else {
            return div().size_full().bg(BG_EDITOR);
        };
        let historical = workspace.git.preview.as_ref().filter(|preview| {
            preview.document_id == document_id && document.relative_path.0.as_str() == preview.path
        });
        let historical_preview = historical.is_some();
        let (source, revision, caret, selection): (
            Arc<str>,
            Revision,
            Option<SourceOffset>,
            Option<Range<SourceOffset>>,
        ) = if let Some(preview) = historical {
            (preview.source.clone(), Revision(u64::MAX), None, None)
        } else {
            let revision = document.editor.revision();
            let source = workspace
                .editor
                .current_source_snapshot(document_id, revision)
                .unwrap_or_else(|| Arc::<str>::from(document.editor.source()));
            let caret =
                (!workspace.app.settings.reading_mode).then(|| document.editor.cursor_offset());
            let selection = document.editor.selection().and_then(|(a, b)| {
                (a != b).then_some(SourceOffset(a.0.min(b.0))..SourceOffset(a.0.max(b.0)))
            });
            (source, revision, caret, selection)
        };
        let Some(map) = workspace
            .editor
            .current_projection_snapshot(document_id, revision)
        else {
            return div().size_full().bg(BG_EDITOR);
        };

        let workspace_weak = self.workspace.clone();
        let focus_handle = workspace.focus_handle.clone();
        let minimap_visible = workspace.minimap_should_reserve();
        let minimap_snapshot = minimap_visible
            .then(|| workspace.minimap_snapshot.clone())
            .flatten();
        let minimap_texture_cache = workspace.minimap_texture_cache.clone();
        let inline_image_requests = workspace.inline_image_worker.requests.clone();
        let inline_image_cache = workspace.inline_image_cache.clone();
        let (minimap_viewport_start, minimap_viewport_end) = if minimap_visible {
            workspace.minimap_viewport_rows(&map)
        } else {
            (0.0, 1.0)
        };
        let map_for_list = map.clone();
        let source_for_list = source.clone();
        let block_count = map.blocks.len();
        let caret_visible = workspace.caret_visible && caret.is_some();
        let mut search_matches = if workspace.find.open
            && workspace.find.document == Some(document_id)
            && workspace.find.revision == Some(revision)
            && workspace.find.result_query == workspace.find.query
            && workspace.find.result_options == workspace.find.options
        {
            workspace.find.ranges.clone()
        } else if (workspace.search.mode == SearchMode::Global
            || (workspace.search.mode == SearchMode::Spotlight
                && workspace
                    .search
                    .spotlight_scope
                    .as_ref()
                    .is_some_and(|scope| scope.kind == SpotlightScopeKind::CurrentFile)))
            && workspace.search.highlight_document == Some(document_id)
            && workspace.search.highlight_revision == Some(revision)
            && workspace.search.highlight_query == workspace.search.query.trim()
        {
            workspace.search.highlight_ranges.clone()
        } else {
            Arc::from([])
        };
        if workspace.read_aloud.is_audible()
            && workspace
                .read_aloud
                .plan
                .as_ref()
                .is_some_and(|plan| plan.document_id == document_id && plan.revision == revision)
            && let Some(segment) = workspace.read_aloud.current()
        {
            let mut combined = search_matches.iter().cloned().collect::<Vec<_>>();
            combined.extend(segment.source_ranges.iter().cloned());
            search_matches = Arc::from(combined);
        }
        let document_language = workspace.document_language_for_path(&document.relative_path);
        let document_syntax_language = document_language.syntax_language().map(str::to_owned);
        let document_code_like = document_language.is_code();
        let editor_font_size = workspace.app.settings.font_size;
        let editor_font_family = workspace.app.settings.editor_font_family.clone();
        let code_font_family = workspace.app.settings.code_font_family.clone();
        let show_line_numbers = workspace.app.settings.show_line_numbers;
        let reading_mode = workspace.app.settings.reading_mode;
        let ui_zoom = workspace.app.settings.ui_zoom;
        let line_number_gutter_width = if show_line_numbers {
            // `source_line_count` is an O(1) upper bound for the outer ordinal's digit count.
            // Do not scan all projected blocks merely to size an off-layout decoration.
            let line_number_digits = map.source_line_count.max(1).to_string().len() as f32;
            let mono_cell = (editor_font_size * 0.58).max(7.0);
            (12.0 + line_number_digits * mono_cell) * ui_zoom
        } else {
            0.0
        };
        // Line numbers stay absolutely positioned outside the readable column. On narrow windows
        // reserve enough *row padding* to keep that decoration out of the tree/rail; the 83-column
        // max width and wide-window centering remain unchanged.
        let row_horizontal_padding = if show_line_numbers {
            EDITOR_HORIZONTAL_PADDING.max(line_number_gutter_width / ui_zoom + 24.0)
        } else {
            EDITOR_HORIZONTAL_PADDING
        };
        let (ch_advance, indent_space_advance) =
            self.editor_text_metrics(workspace, window, document_code_like);
        let readable_width_cap = readable_content_width(ch_advance);
        let viewport_width = f32::from(workspace.editor_list.viewport_bounds().size.width);
        let available_content_width = if viewport_width > 1.0 {
            (viewport_width - 2.0 * row_horizontal_padding * ui_zoom).max(1.0)
        } else {
            readable_width_cap
        };
        let readable_width = if workspace.app.settings.limit_editor_width {
            available_content_width.min(readable_width_cap)
        } else {
            available_content_width
        };
        let fast_path_width = if viewport_width > 1.0 {
            readable_width
        } else {
            0.0
        };
        workspace.editor_block_layouts.borrow_mut().clear();
        // Keep the previous prepaint rows alive until scrollbar geometry has been calculated for
        // this render. The first newly prepainted row below atomically starts the next snapshot.
        let editor_pointer_rows = workspace.editor_pointer_rows.clone();
        let editor_pointer_rows_reset = Rc::new(Cell::new(false));
        let editor_pointer_rows_offset = workspace.editor_pointer_rows_offset.clone();
        // Sample the scroll offset here, during render, while the list state is not borrowed.
        // `ListState` is an `Rc<RefCell<_>>`, and GPUI holds a *mutable* borrow of that cell for the
        // whole of `List::prepaint` — which is exactly when the row canvas prepaint closure below
        // runs. Calling `logical_scroll_top()` there would re-enter the borrowed cell and panic.
        // Reading it now is equivalent: prepaint only rewrites `logical_scroll_top` after
        // `prepaint_items` returns an autoscroll request, so both moments observe the same value.
        let capture_scroll_offset = workspace.editor_list.logical_scroll_top();
        let editor_block_layouts = workspace.editor_block_layouts.clone();
        let prepared_blocks = self.prepared_blocks.clone();
        let shaped_lines = self.shaped_lines.clone();
        let number_lines = self.number_lines.clone();
        let table_metrics = self.table_metrics.clone();
        let viewport_scene = self.viewport_scene.clone();
        viewport_scene.clear();
        let row_viewport_scene = viewport_scene.clone();
        let projection_generation = self.projection_generation(&map_for_list);
        let typography_generation = self.typography_generation(
            &editor_font_family,
            &code_font_family,
            editor_font_size,
            ui_zoom,
            reading_mode,
        );
        let theme_generation = theme::generation(cx);
        let row_workspace_weak = workspace_weak.clone();
        let row_workspace_entity = workspace_entity.clone();
        let editor_list = list(workspace.editor_list.clone(), move |index, window, app| {
            let _telemetry_scope = render_telemetry::scope(Stage::EditorRowMaterialize);
            render_telemetry::increment(Counter::EditorRowsMaterialized);
            let block = &map_for_list.blocks[index];
            let line_index = block.line_index;
            let dynamic_decorations = editor_block_has_dynamic_decorations(
                block,
                caret,
                selection.as_ref(),
                search_matches.as_ref(),
            );
            let (prepared, prepared_key) = if dynamic_decorations {
                render_telemetry::increment(Counter::EditorRowsDynamic);
                let decorations = editor_block::BlockDecorations {
                    selection: selection.clone(),
                    caret,
                    caret_visible,
                    search_matches: search_matches.clone(),
                };
                let prepared = {
                    let _prepare_scope = render_telemetry::scope(Stage::EditorDynamicPrepare);
                    editor_block::prepare_with_document_language(
                        block,
                        &decorations,
                        document_syntax_language.as_deref(),
                        document_code_like,
                    )
                };
                (Arc::new(prepared), None)
            } else {
                render_telemetry::increment(Counter::EditorRowsStatic);
                let key = EditorPreparedBlockKey {
                    document_id,
                    revision,
                    projection_generation,
                    block_index: index,
                    theme_generation,
                };
                render_telemetry::increment(Counter::EditorPreparedLookups);
                let prepared = prepared_blocks.borrow_mut().get_or_insert_with(key, || {
                    render_telemetry::increment(Counter::EditorPreparedMisses);
                    let _prepare_scope = render_telemetry::scope(Stage::EditorPreparedCacheMiss);
                    editor_block::prepare_with_document_language(
                        block,
                        &editor_block::BlockDecorations::default(),
                        document_syntax_language.as_deref(),
                        document_code_like,
                    )
                });
                (prepared, Some(key))
            };
            let shaped_line = prepared_key
                .filter(|_| {
                    fast_path_width > 1.0 && editor_block_is_shaped_line_eligible(&prepared)
                })
                .map(|prepared_key| {
                    let font_family = if prepared.use_code_font {
                        code_font_family.as_str()
                    } else {
                        editor_font_family.as_str()
                    };
                    render_telemetry::increment(Counter::EditorShapeLookups);
                    shaped_lines.borrow_mut().get_or_insert_with(
                        EditorShapedLineKey {
                            prepared: prepared_key,
                            typography_generation,
                        },
                        || {
                            render_telemetry::increment(Counter::EditorShapeMisses);
                            let _shape_scope = render_telemetry::scope(Stage::EditorShapeCacheMiss);
                            shape_editor_static_line(
                                &prepared,
                                font_family,
                                editor_font_size,
                                ui_zoom,
                                reading_mode,
                                window,
                            )
                        },
                    )
                });
            let outer_number_line = show_line_numbers.then(|| {
                let value = block.line_index.saturating_add(1);
                render_telemetry::increment(Counter::EditorNumberShapeLookups);
                number_lines.borrow_mut().get_or_insert_with(
                    EditorNumberShapeKey {
                        value,
                        typography_generation,
                        theme_generation,
                    },
                    || {
                        render_telemetry::increment(Counter::EditorNumberShapeMisses);
                        let _shape_scope =
                            render_telemetry::scope(Stage::EditorNumberShapeCacheMiss);
                        shape_editor_number(
                            value,
                            &code_font_family,
                            editor_font_size,
                            ui_zoom,
                            window,
                        )
                    },
                )
            });
            let code_number_line = if show_line_numbers {
                block.code_line_number.map(|value| {
                    render_telemetry::increment(Counter::EditorNumberShapeLookups);
                    number_lines.borrow_mut().get_or_insert_with(
                        EditorNumberShapeKey {
                            value,
                            typography_generation,
                            theme_generation,
                        },
                        || {
                            render_telemetry::increment(Counter::EditorNumberShapeMisses);
                            let _shape_scope =
                                render_telemetry::scope(Stage::EditorNumberShapeCacheMiss);
                            shape_editor_number(
                                value,
                                &code_font_family,
                                editor_font_size,
                                ui_zoom,
                                window,
                            )
                        },
                    )
                })
            } else {
                None
            };
            if shaped_line.is_some() {
                render_telemetry::increment(Counter::EditorRowsFastShaped);
            } else {
                render_telemetry::increment(Counter::EditorRowsRich);
            }
            let (round_top, round_bottom) = code_block_rounding(&map_for_list, index);
            let copy_range = code_block_copy_range(&map_for_list, &source_for_list, index);
            let inline_title = (index == 0).then(|| {
                render_inline_title_block(
                    row_workspace_entity.read(app),
                    row_workspace_weak.clone(),
                )
            });
            let (mut element, text_layout) = render_editor_block(
                block,
                &source_for_list,
                index,
                block_count,
                prepared,
                round_top,
                round_bottom,
                copy_range,
                &source_for_list,
                editor_font_size,
                &editor_font_family,
                &code_font_family,
                reading_mode,
                show_line_numbers,
                line_number_gutter_width,
                outer_number_line,
                code_number_line,
                row_horizontal_padding,
                shaped_line,
                fast_path_width,
                ui_zoom,
                indent_space_advance,
                readable_width,
                &table_metrics,
                typography_generation,
                inline_title,
                document_id,
                revision,
                &inline_image_requests,
                &inline_image_cache,
                &row_viewport_scene,
                &row_workspace_weak,
                window,
            );
            let pointer_layout = text_layout.as_ref().map(|pending| pending.layout.clone());
            let pointer_visible_offset = text_layout
                .as_ref()
                .map_or(0, |pending| pending.visible_offset);
            let pointer_capture_layout = pointer_layout.clone();
            let ready_layout = pointer_layout;
            let capture_map = map_for_list.clone();
            let capture_layouts = editor_block_layouts.clone();
            let capture_pointer_rows = editor_pointer_rows.clone();
            let capture_pointer_rows_reset = editor_pointer_rows_reset.clone();
            let capture_pointer_rows_offset = editor_pointer_rows_offset.clone();
            let row_capture_scroll_offset = capture_scroll_offset;
            element = element.child(
                canvas(
                    move |bounds, _, _| {
                        let _prepaint_scope = render_telemetry::scope(Stage::EditorPointerPrepaint);
                        render_telemetry::increment(Counter::EditorPointerRows);
                        let mut pointer_rows = capture_pointer_rows.borrow_mut();
                        if !capture_pointer_rows_reset.replace(true) {
                            pointer_rows.clear();
                            // Record which scroll position this row snapshot belongs to. The
                            // scrollbar reads the rows one render later, so it must be able to tell
                            // an observation of the current frame from a stale one.
                            *capture_pointer_rows_offset.borrow_mut() =
                                Some(row_capture_scroll_offset);
                        }
                        pointer_rows.push(EditorPointerRowLayout {
                            bounds,
                            block_index: index,
                            line_index,
                            layout: pointer_capture_layout.clone(),
                            visible_offset: pointer_visible_offset,
                        });
                        if let Some(layout) = ready_layout.as_ref() {
                            capture_layouts.borrow_mut().push(EditorBlockLayout {
                                map: capture_map.clone(),
                                block_index: index,
                                line_index,
                                layout: layout.clone(),
                                visible_offset: pointer_visible_offset,
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top(rems(0.0 / 16.0))
                .right(rems(0.0 / 16.0))
                .bottom(rems(0.0 / 16.0))
                .left(rems(0.0 / 16.0)),
            );

            element.into_any_element()
        });

        let editor_scrollbar = render_editor_surface_scrollbar(workspace, workspace_weak.clone());
        let minimap_panel = minimap_visible.then(|| {
            let scroll_weak = workspace_weak.clone();
            let drag_weak = workspace_weak.clone();
            let interaction = div()
                .id("editor-minimap-interaction")
                .absolute()
                .top(rems(0.0 / 16.0))
                .right(rems(0.0 / 16.0))
                .bottom(rems(0.0 / 16.0))
                .left(rems(0.0 / 16.0))
                .occlude()
                .cursor_pointer()
                .on_scroll_wheel(move |event: &ScrollWheelEvent, _, app| {
                    app.stop_propagation();
                    let _ = scroll_weak.update(app, |workspace, cx| {
                        workspace.scroll_editor_from_minimap_wheel(event, cx);
                    });
                })
                .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, app| {
                    let pointer_y = f32::from(event.position.y);
                    let _ = drag_weak.update(app, |workspace, cx| {
                        workspace.begin_minimap_drag(pointer_y, cx);
                    });
                });
            div()
                .id("editor-minimap")
                .relative()
                .w(rems(workspace.app.settings.minimap_width / 16.0))
                .h_full()
                .mr(rems((SCROLLBAR_WIDTH + SCROLLBAR_INSET + 2.0) / 16.0))
                .flex_none()
                .overflow_hidden()
                .bg(BG_EDITOR)
                .border_l_1()
                .border_color(BORDER)
                .when_some(minimap_snapshot, |panel, snapshot| {
                    panel.child(crate::ui::minimap::render(
                        snapshot,
                        minimap_viewport_start,
                        minimap_viewport_end,
                        theme_generation,
                        minimap_texture_cache.clone(),
                    ))
                })
                .child(interaction)
        });
        let editor_accepts_platform_input = workspace.editor_accepts_platform_input();
        let down_rows = workspace.editor_pointer_rows.clone();
        let down_map = map.clone();
        let down_weak = workspace_weak.clone();
        let down_focus = focus_handle.clone();
        let move_rows = workspace.editor_pointer_rows.clone();
        let move_map = map.clone();
        let move_weak = workspace_weak.clone();
        let up_weak = workspace_weak.clone();
        let out_weak = workspace_weak.clone();
        let context_weak = workspace_weak.clone();
        let context_focus = focus_handle.clone();
        let scroll_follow_weak = workspace_weak.clone();
        let mut editor_scroll_surface = div()
            .id("editor-scroll-surface")
            .relative()
            .flex_1()
            .min_w(rems(0.0 / 16.0))
            .h_full()
            .on_scroll_wheel(move |_: &ScrollWheelEvent, _, app| {
                let _ = scroll_follow_weak.update(app, |workspace, _| {
                    workspace.disable_read_aloud_follow_for_manual_scroll();
                });
            })
            // One viewport interaction surface replaces five mouse handlers allocated for every
            // materialized row. Visible row geometry is captured separately during prepaint.
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, app| {
                    window.focus(&down_focus);
                    let Some(row) =
                        editor_pointer_row_for_point(&down_rows.borrow(), event.position)
                    else {
                        return;
                    };
                    let Some(block) = down_map.blocks.get(row.block_index) else {
                        return;
                    };
                    let offset = source_offset_for_pointer(
                        block,
                        row.layout.as_ref(),
                        row.visible_offset,
                        event.position,
                    );
                    let open_link = event.click_count == 1
                        && (event.modifiers.platform || event.modifiers.control);
                    let task_marker = block.task_marker.clone();
                    let line_index = row.line_index;
                    let _ = down_weak.update(app, |workspace, cx| {
                        if historical_preview {
                            return;
                        }
                        if workspace.rename_edit.is_some() && !workspace.commit_rename() {
                            cx.notify();
                            return;
                        }
                        if open_link && workspace.open_internal_link_at(offset, cx) {
                            return;
                        }
                        let task_click = event.click_count == 1
                            && !event.modifiers.shift
                            && task_marker.as_ref().is_some_and(|marker| {
                                offset.0 >= marker.start.0 && offset.0 < marker.end.0
                            });
                        if task_click && workspace.toggle_task_checkbox_at(offset, cx) {
                            return;
                        }
                        workspace.begin_editor_click_selection(
                            line_index,
                            offset,
                            event.click_count,
                            event.modifiers.shift,
                        );
                        cx.notify();
                    });
                },
            )
            .on_mouse_move(move |event: &MouseMoveEvent, _window, app| {
                if event.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                let Some(row) = editor_pointer_row_for_point(&move_rows.borrow(), event.position)
                else {
                    return;
                };
                let Some(block) = move_map.blocks.get(row.block_index) else {
                    return;
                };
                let offset = source_offset_for_pointer(
                    block,
                    row.layout.as_ref(),
                    row.visible_offset,
                    event.position,
                );
                let line_index = row.line_index;
                let _ = move_weak.update(app, |workspace, cx| {
                    if historical_preview {
                        return;
                    }
                    workspace.extend_editor_selection(line_index, offset);
                    cx.notify();
                });
            })
            .on_mouse_up(MouseButton::Left, move |_, _, app| {
                let _ = up_weak.update(app, |workspace, _| workspace.end_editor_selection());
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, app| {
                let _ = out_weak.update(app, |workspace, _| workspace.end_editor_selection());
            })
            .on_mouse_down(
                MouseButton::Right,
                move |event: &MouseDownEvent, window, app| {
                    window.focus(&context_focus);
                    let _ = context_weak.update(app, |workspace, cx| {
                        if workspace.rename_edit.is_some() && !workspace.commit_rename() {
                            cx.notify();
                            return;
                        }
                        if workspace.search.mode == SearchMode::Global {
                            workspace.search.input_focused = false;
                        }
                        workspace.open_context_menu(ContextMenuTarget::Editor, event.position);
                        cx.notify();
                    });
                },
            )
            .child(editor_list.w_full().h_full())
            .child(crate::ui::editor_viewport_paint::overlay(viewport_scene));
        if editor_accepts_platform_input {
            let input_entity = workspace_entity.clone();
            let input_focus = workspace.focus_handle.clone();
            editor_scroll_surface = editor_scroll_surface.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, app| {
                        window.handle_input(
                            &input_focus,
                            ElementInputHandler::new(bounds, input_entity.clone()),
                            app,
                        );
                    },
                )
                .absolute()
                .top(rems(0.0 / 16.0))
                .right(rems(0.0 / 16.0))
                .bottom(rems(0.0 / 16.0))
                .left(rems(0.0 / 16.0)),
            );
        }

        div()
            .relative()
            .size_full()
            .bg(BG_EDITOR)
            .child(
                div()
                    .id("editor-content-row")
                    .size_full()
                    .flex()
                    .child(editor_scroll_surface)
                    .when_some(minimap_panel, |row, panel| row.child(panel)),
            )
            .child(editor_scrollbar)
    }
}

impl Render for WorkspaceWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _telemetry_scope = render_telemetry::scope(Stage::WorkspaceBuild);
        render_telemetry::increment(Counter::WorkspaceFrames);
        theme::sync_selection_color_tokens(cx, &self.app.settings.theme);
        for image in self.inline_image_cache.borrow_mut().take_evicted_images() {
            let _ = window.drop_image(image);
        }
        window.set_rem_size(px(BASE_REM_SIZE * self.app.settings.ui_zoom));
        window.set_window_title("InkVault");

        // Full-pane plugin surfaces occlude the workspace. Do not rebuild the hidden editor/tree
        // underneath them: preview scrolling and mode selection should stay independent from the
        // editor's shaping/layout cost.
        let transform_preview_open = self.pending_transform_preview.is_some();
        let plugin_command_picker_open = self.plugin_command_picker.is_some();
        let shell = if transform_preview_open || plugin_command_picker_open {
            None
        } else {
            let editor_focus_active = self.editor_focus_mode_active();
            let topbar = self.render_topbar(cx);
            let tabbar = (!editor_focus_active && self.app.settings.show_tabs)
                .then(|| self.render_tabbar(cx));
            let sidebar =
                (!editor_focus_active && self.app.sidebar_visible).then(|| self.render_sidebar(cx));
            let editor = self.render_editor(cx);
            let status = (!editor_focus_active).then(|| self.render_status());
            let quick_open = self.render_spotlight(window, cx);
            let notice = self.render_notice();
            let read_aloud_overlay = self.render_read_aloud_overlay(cx);
            let tts_consent_overlay = self.render_tts_consent_overlay(cx);
            let vault_switcher = self.render_vault_switcher(cx);
            let context_menu = self.render_context_menu(window, cx);
            let git_history_popup = self.render_git_history_popup(cx);
            let settings_overlay = self.render_settings_overlay(cx);
            let external_close_prompt = self.render_external_close_prompt(cx);
            let git_rename_prompt = self.render_git_rename_prompt(cx);

            Some(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(topbar)
                    .when_some(tabbar, |root, tabbar| root.child(tabbar))
                    .child(
                        div()
                            .flex_1()
                            .min_h(rems(0.0 / 16.0))
                            .w_full()
                            .flex()
                            .when_some(sidebar, |body, sidebar| body.child(sidebar))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(rems(0.0 / 16.0))
                                    .h_full()
                                    .flex()
                                    .flex_col()
                                    .child(editor)
                                    .when_some(status, |column, status| column.child(status)),
                            ),
                    )
                    .child(quick_open)
                    .child(notice)
                    .child(read_aloud_overlay)
                    .child(tts_consent_overlay)
                    .child(vault_switcher)
                    .child(git_history_popup)
                    .child(context_menu)
                    .child(settings_overlay)
                    .child(external_close_prompt)
                    .child(git_rename_prompt),
            )
        };
        let plugin_command_picker = self.render_plugin_command_picker(cx);
        let transform_preview = self.render_transform_preview(cx);
        let ui_font_family = self.app.settings.ui_font_family.clone();
        let ui_font_size = self.app.settings.ui_font_size * self.app.settings.ui_zoom;

        div()
            .size_full()
            .bg(BG_ROOT)
            .font_family(ui_font_family)
            .text_size(px(ui_font_size))
            .text_color(TEXT)
            .track_focus(&self.focus_handle)
            .key_context("Workspace")
            .when(self.sidebar_resize_active, |root| {
                root.cursor(CursorStyle::ResizeLeftRight)
            })
            .when(self.scrollbar_drag.is_some(), |root| {
                root.cursor(CursorStyle::ResizeUpDown)
            })
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.update_scrollbar_drag(event, cx);
                this.update_sidebar_resize(event, cx);
                this.update_minimap_drag(event, cx);
                this.update_tree_drag(event);
                this.update_activity_rail_drag(event);
                this.update_search_input_drag(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.end_scrollbar_drag(cx);
                    this.end_sidebar_resize(cx);
                    this.end_minimap_drag(cx);
                    // A release over tree whitespace has no row drop target. Do not keep a stale
                    // drag candidate alive into the next pointer gesture. Row mouse-up handlers
                    // consume successful sibling drops before this bubbled root handler runs.
                    this.tree_drag = None;
                    this.activity_rail_drag = None;
                    this.end_search_input_drag();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.end_scrollbar_drag(cx);
                    this.end_sidebar_resize(cx);
                    this.end_minimap_drag(cx);
                    this.tree_drag = None;
                    this.activity_rail_drag = None;
                    this.end_search_input_drag();
                }),
            )
            .on_key_down(cx.listener(Self::on_key_down))
            .on_action(cx.listener(Self::on_open_vault))
            .on_action(cx.listener(Self::on_toggle_sidebar))
            .on_action(cx.listener(Self::on_toggle_editor_focus))
            .on_action(cx.listener(Self::on_quick_open))
            .on_action(cx.listener(Self::on_search_all))
            .on_action(cx.listener(Self::on_find_in_file))
            .on_action(cx.listener(Self::on_open_link))
            .on_action(cx.listener(Self::on_open_settings))
            .on_action(cx.listener(Self::on_open_vault_manager))
            .on_action(cx.listener(Self::on_zoom_in))
            .on_action(cx.listener(Self::on_zoom_out))
            .on_action(cx.listener(Self::on_zoom_reset))
            .on_action(cx.listener(Self::on_save_note))
            .on_action(cx.listener(Self::on_new_note))
            .on_action(cx.listener(Self::on_new_folder))
            .on_action(cx.listener(Self::on_close_tab))
            .on_action(cx.listener(Self::on_rename_selected))
            .on_action(cx.listener(Self::on_undo))
            .on_action(cx.listener(Self::on_redo))
            .on_action(cx.listener(Self::on_toggle_bold))
            .on_action(cx.listener(Self::on_toggle_italic))
            .on_action(cx.listener(Self::on_toggle_strikethrough))
            .on_action(cx.listener(Self::on_toggle_inline_code))
            .on_action(cx.listener(Self::on_toggle_code_block))
            .on_action(cx.listener(Self::on_toggle_heading_1))
            .on_action(cx.listener(Self::on_toggle_heading_2))
            .on_action(cx.listener(Self::on_toggle_heading_3))
            .on_action(cx.listener(Self::on_toggle_read_aloud))
            .on_action(cx.listener(Self::on_read_aloud_previous))
            .on_action(cx.listener(Self::on_read_aloud_next))
            .on_action(cx.listener(Self::on_read_aloud_previous_paragraph))
            .on_action(cx.listener(Self::on_read_aloud_next_paragraph))
            .on_action(cx.listener(Self::on_stop_read_aloud))
            .on_action(cx.listener(Self::on_toggle_read_aloud_follow))
            .on_action(cx.listener(Self::on_cut))
            .on_action(cx.listener(Self::on_copy))
            .on_action(cx.listener(Self::on_paste))
            .on_action(cx.listener(Self::on_select_all))
            .on_action(cx.listener(Self::on_keep_mine))
            .on_action(cx.listener(Self::on_reload_disk))
            .on_action(cx.listener(Self::on_save_copy))
            .flex()
            .flex_col()
            .when_some(shell, |root, shell| root.child(shell))
            .child(plugin_command_picker)
            .child(transform_preview)
    }
}

fn compact_single_line_preview(value: &str, max_chars: usize) -> String {
    let normalized = single_line_snippet(value);
    if normalized.chars().count() <= max_chars {
        return normalized;
    }
    let mut preview = normalized
        .chars()
        .take(max_chars.saturating_sub(1))
        .collect::<String>();
    preview.push('…');
    preview
}

fn inline_title_styled_text(value: String, selection: Option<Range<usize>>) -> StyledText {
    let len = value.len();
    let mut highlights = Vec::new();
    let bold = HighlightStyle {
        font_weight: Some(FontWeight::BOLD),
        ..Default::default()
    };
    if let Some(selection) = selection.filter(|range| range.start < range.end && range.end <= len) {
        if selection.start > 0 {
            highlights.push((0..selection.start, bold));
        }
        highlights.push((
            selection.clone(),
            HighlightStyle {
                color: Some(Hsla::from(TEXT)),
                background_color: Some(Hsla::from(ACCENT.with_alpha(0.30))),
                font_weight: Some(FontWeight::BOLD),
                ..Default::default()
            },
        ));
        if selection.end < len {
            highlights.push((selection.end..len, bold));
        }
    } else if len > 0 {
        highlights.push((0..len, bold));
    }
    StyledText::new(value).with_highlights(highlights)
}

fn render_inline_title_block(
    workspace: &WorkspaceWindow,
    weak: gpui::WeakEntity<WorkspaceWindow>,
) -> gpui::Stateful<gpui::Div> {
    let Some(file_id) = workspace.vault.active_file() else {
        return div().id("editor-inline-title");
    };
    let Some(path) = workspace.vault.path_for_file(file_id) else {
        return div().id("editor-inline-title");
    };
    let external_entry = workspace
        .external_workspace
        .as_ref()
        .and_then(|session| session.entry_for_cache(&path));
    let filename = external_entry
        .map(|entry| entry.display_name.clone())
        .unwrap_or_else(|| {
            path.0
                .file_stem()
                .unwrap_or_else(|| path.file_name())
                .to_owned()
        });
    let zoom = workspace.app.settings.ui_zoom;
    let font_size = workspace.app.settings.font_size * INLINE_TITLE_FONT_SCALE * zoom;
    let mut title = div()
        .id("editor-inline-title")
        .relative()
        .w_full()
        .h(px(INLINE_TITLE_ROW_HEIGHT * zoom))
        .flex_none()
        .pb(px(4.0 * zoom))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(font_size))
        .line_height(px((INLINE_TITLE_ROW_HEIGHT - 4.0) * zoom))
        .text_color(TEXT)
        .font_family(workspace.app.settings.editor_font_family.clone());

    if workspace.editor_is_historical_preview() || external_entry.is_some() {
        return title.child(inline_title_styled_text(filename, None));
    }

    if let Some(edit) = workspace
        .rename_edit
        .as_ref()
        .filter(|edit| edit.file_id == file_id && edit.surface == RenameSurface::Header)
    {
        let cursor = clamp_char_boundary(&edit.value, edit.cursor);
        let text = inline_title_styled_text(edit.value.clone(), rename_selection_range(edit));
        let layout = text.layout().clone();
        let caret_layout = layout.clone();
        let click_layout = layout.clone();
        let drag_layout = layout;
        let rename_weak = weak.clone();
        let drag_weak = weak.clone();
        let release_weak = weak.clone();
        let release_out_weak = weak.clone();
        let outside_weak = weak;
        let caret = workspace.caret_visible.then(|| {
            canvas(
                |_, _, _| (),
                move |_, _, window, _| {
                    if let Some(position) = caret_layout.position_for_index(cursor) {
                        window.paint_quad(fill(
                            Bounds::new(position, size(px(1.0), caret_layout.line_height())),
                            TEXT.rgba(),
                        ));
                    }
                },
            )
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
        });
        title = title
            .cursor(CursorStyle::IBeam)
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, app| {
                    app.stop_propagation();
                    let cursor = click_layout
                        .index_for_position(event.position)
                        .unwrap_or_else(|nearest| nearest)
                        .min(click_layout.len());
                    let _ = rename_weak.update(app, |this, cx| {
                        if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                            edit.file_id == file_id && edit.surface == RenameSurface::Header
                        }) {
                            let previous_cursor = clamp_char_boundary(&edit.value, edit.cursor);
                            if event.modifiers.shift {
                                if edit.selection_anchor.is_none() {
                                    edit.selection_anchor = Some(previous_cursor);
                                }
                            } else {
                                // Keep an anchor for the duration of the pointer gesture. A plain
                                // click collapses it again on mouse-up, while a drag turns it into
                                // the same editable selection model used by keyboard Shift+Arrow.
                                edit.selection_anchor =
                                    Some(clamp_char_boundary(&edit.value, cursor));
                            }
                            edit.cursor = clamp_char_boundary(&edit.value, cursor);
                            this.reset_caret_blink();
                        }
                        window.focus(&this.focus_handle);
                        cx.notify();
                    });
                },
            )
            .on_mouse_move(move |event: &MouseMoveEvent, _window, app| {
                if event.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                let cursor = drag_layout
                    .index_for_position(event.position)
                    .unwrap_or_else(|nearest| nearest)
                    .min(drag_layout.len());
                let _ = drag_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        edit.cursor = clamp_char_boundary(&edit.value, cursor);
                        this.reset_caret_blink();
                        cx.notify();
                    }
                });
            })
            .on_mouse_up(MouseButton::Left, move |_, _, app| {
                let _ = release_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        rename_finish_pointer_selection(edit);
                        cx.notify();
                    }
                });
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, app| {
                let _ = release_out_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        rename_finish_pointer_selection(edit);
                        cx.notify();
                    }
                });
            })
            .on_mouse_down_out(move |_, _, app| {
                let _ = outside_weak.update(app, |this, cx| {
                    let _ = this.commit_rename();
                    cx.notify();
                });
            })
            .child(text)
            .when_some(caret, |title, caret| title.child(caret));
    } else {
        let click_text = inline_title_styled_text(filename.clone(), None);
        let click_layout = click_text.layout().clone();
        let drag_layout = click_layout.clone();
        let click_weak = weak.clone();
        let drag_weak = weak.clone();
        let release_weak = weak.clone();
        let release_out_weak = weak;
        title = title
            .cursor(CursorStyle::IBeam)
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, app| {
                    app.stop_propagation();
                    let cursor = click_layout
                        .index_for_position(event.position)
                        .unwrap_or_else(|nearest| nearest)
                        .min(click_layout.len());
                    let _ = click_weak.update(app, |this, cx| {
                        this.begin_rename_on(file_id, RenameSurface::Header);
                        if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                            edit.file_id == file_id && edit.surface == RenameSurface::Header
                        }) {
                            edit.cursor = clamp_char_boundary(&edit.value, cursor);
                            // Preserve the press point so this same pointer gesture can immediately
                            // extend the selection even before the active rename element repaints.
                            edit.selection_anchor = Some(edit.cursor);
                        }
                        this.reset_caret_blink();
                        window.focus(&this.focus_handle);
                        cx.notify();
                    });
                },
            )
            .on_mouse_move(move |event: &MouseMoveEvent, _window, app| {
                if event.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                let cursor = drag_layout
                    .index_for_position(event.position)
                    .unwrap_or_else(|nearest| nearest)
                    .min(drag_layout.len());
                let _ = drag_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        edit.cursor = clamp_char_boundary(&edit.value, cursor);
                        this.reset_caret_blink();
                        cx.notify();
                    }
                });
            })
            .on_mouse_up(MouseButton::Left, move |_, _, app| {
                let _ = release_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        rename_finish_pointer_selection(edit);
                        cx.notify();
                    }
                });
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, app| {
                let _ = release_out_weak.update(app, |this, cx| {
                    if let Some(edit) = this.rename_edit.as_mut().filter(|edit| {
                        edit.file_id == file_id && edit.surface == RenameSurface::Header
                    }) {
                        rename_finish_pointer_selection(edit);
                        cx.notify();
                    }
                });
            })
            .child(click_text);
    }

    title
}

#[allow(clippy::too_many_arguments)]
fn render_editor_block(
    block: &VisualBlock,
    source: &str,
    index: usize,
    block_count: usize,
    prepared: Arc<editor_block::PreparedBlock>,
    round_top: bool,
    round_bottom: bool,
    copy_range: Option<Range<usize>>,
    source_owner: &Arc<str>,
    editor_font_size: f32,
    editor_font_family: &str,
    code_font_family: &str,
    reading_mode: bool,
    show_line_numbers: bool,
    line_number_gutter_width: f32,
    outer_number_line: Option<Arc<ShapedLine>>,
    code_number_line: Option<Arc<ShapedLine>>,
    row_horizontal_padding: f32,
    shaped_line: Option<Arc<ShapedLine>>,
    fast_path_width: f32,
    ui_zoom: f32,
    indent_space_advance: f32,
    readable_width: f32,
    table_metrics: &Rc<RefCell<EditorTableMetricsCache>>,
    typography_generation: u64,
    inline_title: Option<gpui::Stateful<gpui::Div>>,
    document_id: DocumentId,
    revision: Revision,
    inline_image_requests: &Sender<InlineImageRequest>,
    inline_image_cache: &Rc<RefCell<InlineImageCache>>,
    viewport_scene: &crate::ui::editor_viewport_paint::ViewportScene,
    weak: &gpui::WeakEntity<WorkspaceWindow>,
    window: &mut Window,
) -> (gpui::Stateful<gpui::Div>, Option<PendingEditorBlockLayout>) {
    let prepared = prepared.as_ref();
    let style = prepared.primary_style;
    let is_code = prepared.is_code;
    let text_font_family = if prepared.use_code_font {
        code_font_family
    } else {
        editor_font_family
    };
    let code_local_gutter = if show_line_numbers && block.code_block.is_some() {
        28.0
    } else {
        0.0
    };
    let is_rule = prepared.is_rule;
    let is_blank = prepared.is_blank;
    let is_hidden_only = prepared.is_hidden_only;
    let caret_byte = prepared.caret_byte;
    let hanging_prefix_byte = prepared.hanging_prefix_byte;
    let font_scale = (editor_font_size / 16.0).clamp(0.75, 1.75) * ui_zoom;
    let mut text_layout = None;
    let standalone_image = prepared.image.clone();
    let inline_preview = standalone_image.as_ref().and_then(|image| {
        let target = source.get(image.target.start.0..image.target.end.0)?;
        if !supported_data_image_target(target) {
            return None;
        }
        let key = image.content_key?;
        let owner = InlineImageOwner {
            document_id,
            revision,
            line_index: block.line_index,
        };
        if let Some(state) = inline_image_cache.borrow_mut().get(key, owner) {
            return Some(state);
        }
        let request = InlineImageRequest {
            key,
            target: target.to_owned(),
        };
        if inline_image_requests.try_send(request).is_ok() {
            inline_image_cache.borrow_mut().mark_pending(key, owner);
        }
        Some(InlineImageState::Pending)
    });

    // Indentation guides represent source indentation, not presentation wrapping. Derive the
    // levels from the Markdown source line so hidden markers/replacements cannot invent guides.
    // The guide itself is clipped to the first shaped row below, so a soft-wrapped continuation
    // does not look like another source-level indent (matching Obsidian's source hierarchy cue).
    let source_line = source
        .get(block.source.start.0..block.source.end.0)
        .unwrap_or("");
    let indent_guides = if is_code {
        0
    } else {
        editor_block::indent_guide_count(source_line)
    };
    let inner = if let Some(table) = block.table_row.as_ref() {
        if table.kind == MarkdownTableRowKind::Separator {
            // The Markdown delimiter row is structural syntax. Keep it represented by a compact
            // rule so source-line mapping remains stable without displaying raw `---` markers.
            div()
                .w_full()
                .h(px(1.0 * ui_zoom))
                .bg(BORDER)
                .cursor(CursorStyle::IBeam)
        } else {
            let is_header = table.kind == MarkdownTableRowKind::Header;
            let mut row = div()
                .w_full()
                .min_w(rems(0.0 / 16.0))
                .min_h(px(editor_block::line_height_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    reading_mode,
                ) * font_scale))
                .flex()
                .border_l_1()
                .border_r_1()
                .border_b_1()
                .border_color(BORDER)
                .font_family(text_font_family.to_owned())
                .text_size(px(editor_block::font_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    reading_mode,
                ) * font_scale))
                .line_height(px(editor_block::line_height_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    reading_mode,
                ) * font_scale))
                .text_color(TEXT)
                .cursor(CursorStyle::IBeam);
            if is_header {
                row = row.border_t_1().bg(BG_SELECTED.with_alpha(0.35));
            }
            // Column widths belong to the whole table, not to this row: the projection measured the
            // widest cell and the longest unbreakable word of every column, and every row of a table
            // carries the same shared metrics, so a table scrolled to its body still lines up with
            // the same table rendered with its header on screen.
            let metrics = table_column_metrics_px(
                &table.columns,
                table_metrics,
                typography_generation,
                text_font_family,
                editor_block::font_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    reading_mode,
                ) * font_scale,
                window,
            );
            let cell_padding = TABLE_CELL_PADDING_X * ui_zoom;
            // Only what is left of the row after its own edge and every cell's chrome can hold text.
            let box_widths =
                table_cell_box_widths(&metrics.min, &metrics.max, readable_width, cell_padding);
            for (cell_index, cell) in table.cells.iter().enumerate() {
                // Text now wraps instead of being clipped, so alignment has to be expressed on the
                // text itself: `justify_*` can only place the whole text block, which would leave
                // every wrapped line left-aligned. A column stack with `justify_center` centres the
                // text vertically (the row stretches every cell to its full height, so the cell
                // borders still meet), and its default `align-items: stretch` gives the text the
                // cell's full width, which is what `text_align` needs to align individual lines.
                let mut cell_view = div()
                    .w(px(box_widths.get(cell_index).copied().unwrap_or(0.0)))
                    .flex_shrink_0()
                    .px(px(cell_padding))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .text_align(match cell.alignment {
                        MarkdownTableAlignment::Center => TextAlign::Center,
                        MarkdownTableAlignment::Right => TextAlign::Right,
                        MarkdownTableAlignment::Default | MarkdownTableAlignment::Left => {
                            TextAlign::Left
                        }
                    });
                if cell_index > 0 {
                    cell_view = cell_view.border_l_1().border_color(BORDER);
                }
                let content = if is_header && !cell.text.is_empty() {
                    StyledText::new(cell.text.clone()).with_highlights(vec![(
                        0..cell.text.len(),
                        HighlightStyle {
                            font_weight: Some(FontWeight::BOLD),
                            ..Default::default()
                        },
                    )])
                } else {
                    StyledText::new(cell.text.clone())
                };
                row = row.child(cell_view.child(content));
            }
            row
        }
    } else if is_code {
        let line_height =
            px(editor_block::line_height_px_for_mode(style, reading_mode) * font_scale);
        let code_available_width =
            (fast_path_width - (36.0 + code_local_gutter) * ui_zoom).max(1.0);
        let cached_line = shaped_line
            .as_ref()
            .filter(|line| f32::from(line.width) <= code_available_width)
            .cloned();
        let mut row = div()
            .relative()
            .w_full()
            .min_w(rems(0.0 / 16.0))
            .min_h(px(if reading_mode {
                31.0 * ui_zoom
            } else {
                editor_block::line_height_px_for_mode(style, false) * font_scale
            }))
            .bg(BG_CODE)
            .pl(px((18.0 + code_local_gutter) * ui_zoom))
            .pr(rems(18.0 / 16.0))
            .pt(px(if reading_mode {
                (if round_top { 10.0 } else { 3.0 }) * ui_zoom
            } else {
                0.0
            }))
            .pb(px(if reading_mode {
                (if round_bottom { 10.0 } else { 3.0 }) * ui_zoom
            } else {
                0.0
            }))
            .font_family(code_font_family.to_owned())
            .text_size(px(
                editor_block::font_px_for_mode(style, reading_mode) * font_scale
            ))
            .line_height(line_height)
            .text_color(CODE)
            .whitespace_normal()
            .cursor(CursorStyle::IBeam);
        if let Some(line) = cached_line {
            let (text, layout) = editor_shaped_line_canvas(line, line_height);
            text_layout = Some(PendingEditorBlockLayout {
                layout,
                visible_offset: 0,
            });
            row = row.child(text);
        } else {
            let text =
                StyledText::new(prepared.text.clone()).with_highlights(prepared.highlights.clone());
            let layout = text.layout().clone();
            text_layout = Some(PendingEditorBlockLayout {
                layout: EditorTextLayout::Rich(layout),
                visible_offset: 0,
            });
            row = row.child(text);
        }
        if let Some(number_line) = code_number_line {
            row = row.child(
                div()
                    .absolute()
                    .left(px(8.0 * ui_zoom))
                    .top(px(if reading_mode {
                        (if round_top { 10.0 } else { 3.0 }) * ui_zoom
                    } else {
                        0.0
                    }))
                    .w(px(code_local_gutter * ui_zoom))
                    .h(line_height)
                    .overflow_hidden()
                    .child(editor_shaped_number_canvas(
                        number_line,
                        line_height,
                        px(6.0 * ui_zoom),
                    )),
            );
        }
        if round_top {
            row = row.rounded_t_md();
        }
        if round_bottom {
            row = row.rounded_b_md();
        }
        if let Some(caret_byte) = caret_byte {
            if prepared.text.is_empty() {
                row = row.child(
                    div()
                        .absolute()
                        .left(px((18.0 + code_local_gutter) * ui_zoom))
                        .top(px((if round_top { 11.0 } else { 4.0 }) * ui_zoom))
                        .w(rems(1.0 / 16.0))
                        .h(rems(20.0 / 16.0))
                        .bg(TEXT),
                );
            } else if let Some(caret_layout) =
                text_layout.as_ref().map(|pending| pending.layout.clone())
            {
                row = row.child(
                    canvas(
                        |_, _, _| (),
                        move |_, _, window, _| {
                            if let Some(position) = caret_layout.position_for_index(caret_byte) {
                                window.paint_quad(fill(
                                    gpui::Bounds::new(
                                        position,
                                        size(px(1.0), caret_layout.line_height()),
                                    ),
                                    TEXT.rgba(),
                                ));
                            }
                        },
                    )
                    .absolute()
                    .top(rems(0.0 / 16.0))
                    .right(rems(0.0 / 16.0))
                    .bottom(rems(0.0 / 16.0))
                    .left(rems(0.0 / 16.0)),
                );
            }
        }
        if let Some(copy_range) = copy_range {
            let language = crate::ui::syntax::normalize_language(block.code_language.as_deref())
                .map(str::to_ascii_uppercase);
            let copy_source = Arc::clone(source_owner);
            let copy_weak = (*weak).clone();
            row = row.child(
                div()
                    .absolute()
                    .top(rems(7.0 / 16.0))
                    .right(rems(10.0 / 16.0))
                    .flex()
                    .items_center()
                    .gap_1()
                    .when_some(language, |controls, language| {
                        controls.child(
                            div()
                                .h(rems(22.0 / 16.0))
                                .px_2()
                                .rounded_sm()
                                .flex()
                                .items_center()
                                .text_size(rems(9.5 / 16.0))
                                .text_color(TEXT_MUTED)
                                .child(language),
                        )
                    })
                    .child(
                        div()
                            .id(SharedString::from(format!("code-copy-{index}")))
                            .h(rems(22.0 / 16.0))
                            .px_2()
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(rems(10.0 / 16.0))
                            .text_color(TEXT_MUTED)
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER).text_color(TEXT))
                            .on_click(move |_, _, app| {
                                app.stop_propagation();
                                let copy_text = copy_source
                                    .get(copy_range.clone())
                                    .map(|body| body.strip_suffix('\n').unwrap_or(body))
                                    .unwrap_or("")
                                    .to_owned();
                                app.write_to_clipboard(ClipboardItem::new_string(copy_text));
                                let _ = copy_weak.update(app, |this, cx| {
                                    this.show_notice("Code copied");
                                    cx.notify();
                                });
                            })
                            .child("COPY"),
                    ),
            );
        }
        row
    } else if let (Some(image_meta), Some(preview)) = (standalone_image.as_ref(), inline_preview) {
        let indent = editor_block::indent_guide_step(indent_space_advance) * indent_guides as f32;
        match preview {
            InlineImageState::Ready {
                image,
                width,
                height,
            } => {
                let natural_width = width.max(1) as f32;
                let natural_height = height.max(1) as f32;
                let max_width = (readable_width - indent).max(32.0);
                let max_height = 420.0 * ui_zoom;
                let image_scale = (max_width / natural_width)
                    .min(max_height / natural_height)
                    .min(1.0)
                    .clamp(0.01, 1.0);
                let display_width = (natural_width * image_scale).max(1.0);
                let display_height = (natural_height * image_scale).max(1.0);
                let render_image = image.clone();
                div()
                    .relative()
                    .w_full()
                    .min_h(px(display_height))
                    .pl(px(indent))
                    .cursor(CursorStyle::IBeam)
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                let _ = window.paint_image(
                                    bounds,
                                    Default::default(),
                                    render_image.clone(),
                                    0,
                                    false,
                                );
                            },
                        )
                        .w(px(display_width))
                        .h(px(display_height)),
                    )
            }
            InlineImageState::Pending => div()
                .w_full()
                .pl(px(indent))
                .font_family(text_font_family.to_owned())
                .text_size(px(
                    editor_block::font_px_for_mode(style, reading_mode) * font_scale
                ))
                .line_height(px(editor_block::line_height_px_for_mode(
                    style,
                    reading_mode,
                ) * font_scale))
                .text_color(TEXT_MUTED)
                .cursor(CursorStyle::IBeam)
                .child(image_meta.label.clone()),
            InlineImageState::Failed => div()
                .w_full()
                .pl(px(indent))
                .font_family(text_font_family.to_owned())
                .text_size(px(
                    editor_block::font_px_for_mode(style, reading_mode) * font_scale
                ))
                .line_height(px(editor_block::line_height_px_for_mode(
                    style,
                    reading_mode,
                ) * font_scale))
                .text_color(TEXT_MUTED)
                .cursor(CursorStyle::IBeam)
                .child("IMAGE · preview unavailable"),
        }
    } else if is_hidden_only {
        div().w_full().h(px(if reading_mode {
            EDITOR_HIDDEN_LINE_HEIGHT * ui_zoom
        } else {
            editor_block::line_height_px_for_mode(
                inkvault_core::display_map::TextStyleId::Body,
                false,
            ) * font_scale
        }))
    } else if is_rule {
        div()
            .w_full()
            .h(px(if reading_mode {
                38.0 * ui_zoom
            } else {
                editor_block::line_height_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    false,
                ) * font_scale
            }))
            .flex()
            .items_center()
            .child(div().w_full().border_t_1().border_color(BORDER))
    } else if is_blank {
        let mut blank = div()
            .relative()
            .w_full()
            .h(px(if reading_mode {
                EDITOR_BLANK_LINE_HEIGHT * ui_zoom
            } else {
                editor_block::line_height_px_for_mode(
                    inkvault_core::display_map::TextStyleId::Body,
                    false,
                ) * font_scale
            }))
            .cursor(CursorStyle::IBeam);
        if caret_byte == Some(0) {
            blank = blank.child(
                div()
                    .absolute()
                    .left(rems(0.0 / 16.0))
                    .top(rems(4.0 / 16.0))
                    .w(rems(1.0 / 16.0))
                    .h(rems(20.0 / 16.0))
                    .bg(TEXT),
            );
        }
        blank
    } else {
        let split_prefix = hanging_prefix_byte
            .map(|prefix| clamp_char_boundary(&prepared.text, prefix))
            .filter(|prefix| *prefix > 0 && *prefix < prepared.text.len());

        if let Some(prefix_byte) = split_prefix {
            let prefix = StyledText::new(prepared.text[..prefix_byte].to_owned())
                .with_highlights(clip_highlights(&prepared.highlights, 0..prefix_byte));
            let prefix_layout = prefix.layout().clone();
            let body_text =
                StyledText::new(prepared.text[prefix_byte..].to_owned()).with_highlights(
                    clip_highlights(&prepared.highlights, prefix_byte..prepared.text.len()),
                );
            let layout = body_text.layout().clone();
            text_layout = Some(PendingEditorBlockLayout {
                layout: EditorTextLayout::Rich(layout.clone()),
                visible_offset: prefix_byte,
            });
            let mut row = div()
                .relative()
                .w_full()
                .min_w(rems(0.0 / 16.0))
                .flex()
                .items_start()
                .font_family(text_font_family.to_owned())
                .text_size(px(
                    editor_block::font_px_for_mode(style, reading_mode) * font_scale
                ))
                .line_height(px(editor_block::line_height_px_for_mode(
                    style,
                    reading_mode,
                ) * font_scale))
                .text_color(editor_block::color(style))
                .cursor(CursorStyle::IBeam)
                .child(div().flex_none().whitespace_nowrap().child(prefix))
                .child(
                    div()
                        .flex_1()
                        .min_w(rems(0.0 / 16.0))
                        .whitespace_normal()
                        .child(body_text),
                );
            if let Some(caret_byte) = caret_byte {
                let (caret_layout, caret_index) = if caret_byte < prefix_byte {
                    (prefix_layout, caret_byte)
                } else {
                    (layout, caret_byte.saturating_sub(prefix_byte))
                };
                row = row.child(
                    canvas(
                        |_, _, _| (),
                        move |_, _, window, _| {
                            if let Some(position) = caret_layout.position_for_index(caret_index) {
                                window.paint_quad(fill(
                                    gpui::Bounds::new(
                                        position,
                                        size(px(1.0), caret_layout.line_height()),
                                    ),
                                    TEXT.rgba(),
                                ));
                            }
                        },
                    )
                    .absolute()
                    .top(rems(0.0 / 16.0))
                    .right(rems(0.0 / 16.0))
                    .bottom(rems(0.0 / 16.0))
                    .left(rems(0.0 / 16.0)),
                );
            }
            row
        } else {
            let line_height =
                px(editor_block::line_height_px_for_mode(style, reading_mode) * font_scale);
            let cached_line = shaped_line
                .as_ref()
                .filter(|line| f32::from(line.width) <= fast_path_width)
                .cloned();
            let mut row = div()
                .relative()
                .w_full()
                .min_w(rems(0.0 / 16.0))
                .font_family(text_font_family.to_owned())
                .text_size(px(
                    editor_block::font_px_for_mode(style, reading_mode) * font_scale
                ))
                .line_height(line_height)
                .text_color(editor_block::color(style))
                .cursor(CursorStyle::IBeam)
                .whitespace_normal();
            if let Some(line) = cached_line {
                let (text, bounds) = crate::ui::editor_viewport_paint::line_placeholder(
                    line.clone(),
                    line_height,
                    (*viewport_scene).clone(),
                );
                text_layout = Some(PendingEditorBlockLayout {
                    layout: EditorTextLayout::Shaped(EditorShapedLineLayout {
                        line,
                        bounds,
                        line_height,
                    }),
                    visible_offset: 0,
                });
                row = row.child(text);
            } else {
                let text = StyledText::new(prepared.text.clone())
                    .with_highlights(prepared.highlights.clone());
                let layout = text.layout().clone();
                text_layout = Some(PendingEditorBlockLayout {
                    layout: EditorTextLayout::Rich(layout),
                    visible_offset: 0,
                });
                row = row.child(text);
            }
            if let Some(caret_byte) = caret_byte
                && let Some(caret_layout) =
                    text_layout.as_ref().map(|pending| pending.layout.clone())
            {
                row = row.child(
                    canvas(
                        |_, _, _| (),
                        move |_, _, window, _| {
                            if let Some(position) = caret_layout.position_for_index(caret_byte) {
                                window.paint_quad(fill(
                                    gpui::Bounds::new(
                                        position,
                                        size(px(1.0), caret_layout.line_height()),
                                    ),
                                    TEXT.rgba(),
                                ));
                            }
                        },
                    )
                    .absolute()
                    .top(rems(0.0 / 16.0))
                    .right(rems(0.0 / 16.0))
                    .bottom(rems(0.0 / 16.0))
                    .left(rems(0.0 / 16.0)),
                );
            }
            if style == inkvault_core::display_map::TextStyleId::Quote {
                row = row
                    .border_l_2()
                    .border_color(BORDER)
                    .pl_3()
                    .text_color(TEXT_MUTED);
            }
            row
        }
    };

    let heading_top = if reading_mode {
        match style {
            inkvault_core::display_map::TextStyleId::Heading1 => 18.0 * ui_zoom,
            inkvault_core::display_map::TextStyleId::Heading2 => 14.0 * ui_zoom,
            inkvault_core::display_map::TextStyleId::Heading3
            | inkvault_core::display_map::TextStyleId::Heading => 10.0 * ui_zoom,
            _ => 0.0,
        }
    } else {
        0.0
    };
    let heading_bottom = if reading_mode {
        match style {
            inkvault_core::display_map::TextStyleId::Heading1 => 8.0 * ui_zoom,
            inkvault_core::display_map::TextStyleId::Heading2 => 6.0 * ui_zoom,
            inkvault_core::display_map::TextStyleId::Heading3
            | inkvault_core::display_map::TextStyleId::Heading => 4.0 * ui_zoom,
            _ => 0.0,
        }
    } else {
        0.0
    };

    // Indent markers are source-column geometry: one level is exactly four literal source spaces.
    // Use GPUI's measured advance for the space glyph from the editor font. `ch` is the advance of
    // `0`, which is materially wider in proportional fonts and was the actual 2x offset bug.
    let inline_title_height = if inline_title.is_some() {
        INLINE_TITLE_ROW_HEIGHT * ui_zoom
    } else {
        0.0
    };
    let mut content = div().relative().w_full();
    if indent_guides > 0 {
        let guide_step = editor_block::indent_guide_step(indent_space_advance);
        let mut guide_layer = div()
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0));
        for level in 0..indent_guides {
            guide_layer = guide_layer.child(
                div()
                    .absolute()
                    .left(px(guide_step * (level + 1) as f32 - 1.0))
                    .top(px(inline_title_height + 2.0 * ui_zoom))
                    .h(px((editor_block::line_height_px_for_mode(
                        style,
                        reading_mode,
                    ) * font_scale
                        - 4.0)
                        .max(1.0)))
                    .w(px(1.0))
                    .bg(BORDER),
            );
        }
        content = content.child(guide_layer);
    }
    if let Some(title) = inline_title {
        content = content.child(title);
    }
    let mut content = content.child(inner);
    if reading_mode && is_code && round_top {
        content = content.mt_1();
    }
    if reading_mode && is_code && round_bottom {
        content = content.mb_1();
    }
    let top_padding = if index == 0 {
        EDITOR_TOP_PADDING * ui_zoom
    } else if is_code {
        0.0
    } else {
        heading_top
    };
    if top_padding > 0.0 {
        content = content.pt(px(top_padding));
    }
    let bottom_padding = if index + 1 == block_count {
        EDITOR_BOTTOM_PADDING * ui_zoom
    } else if is_code {
        0.0
    } else {
        heading_bottom
    };
    if bottom_padding > 0.0 {
        content = content.pb(px(bottom_padding));
    }

    let content = content.max_w(px(readable_width)).mx_auto();
    let mut row = div()
        .relative()
        .id(("editor-block", block.line_index))
        .w_full()
        .px(px(row_horizontal_padding * ui_zoom))
        .child(content);
    if let Some(number_line) = outer_number_line {
        let number_top = top_padding
            + if index == 0 {
                INLINE_TITLE_ROW_HEIGHT * ui_zoom
            } else {
                0.0
            }
            + if reading_mode && is_code {
                (if round_top { 10.0 } else { 3.0 }) * ui_zoom
            } else {
                0.0
            };
        let number_line_height =
            px(editor_block::line_height_px_for_mode(style, reading_mode) * font_scale);
        // This gutter is anchored to the editor viewport itself, not to the centered readable
        // column. With the tree visible it sits directly beside the tree; in editor-focus mode it
        // reaches the window's visible left edge. The thin bottom border separates source rows.
        row = row.child(
            div()
                .absolute()
                .left(px(0.0))
                .top(px(number_top))
                .w(px(line_number_gutter_width.max(1.0)))
                .h(number_line_height)
                .pr(px(8.0 * ui_zoom))
                .overflow_hidden()
                .border_b_1()
                .border_color(BORDER)
                .child(if is_code {
                    editor_shaped_number_canvas(number_line, number_line_height, px(0.0))
                        .into_any_element()
                } else {
                    crate::ui::editor_viewport_paint::number_placeholder(
                        number_line,
                        number_line_height,
                        px(0.0),
                        (*viewport_scene).clone(),
                    )
                    .into_any_element()
                }),
        );
    }

    (row, text_layout)
}

fn editor_pointer_row_for_point(
    rows: &[EditorPointerRowLayout],
    point: Point<Pixels>,
) -> Option<EditorPointerRowLayout> {
    rows.iter()
        .filter(|row| {
            f32::from(point.y) >= f32::from(row.bounds.top())
                && f32::from(point.y) < f32::from(row.bounds.bottom())
        })
        .min_by_key(|row| row.block_index)
        .cloned()
}

fn source_offset_for_pointer(
    block: &VisualBlock,
    layout: Option<&EditorTextLayout>,
    visible_offset: usize,
    position: Point<Pixels>,
) -> SourceOffset {
    let Some(layout) = layout else {
        return block
            .runs
            .iter()
            .find_map(|run| match run {
                inkvault_core::display_map::VisualRun::Image { source, .. } => Some(source.start),
                _ => None,
            })
            .unwrap_or(block.source.start);
    };
    let local = layout
        .index_for_position(position)
        .unwrap_or_else(|nearest| nearest)
        .min(layout.len());
    if visible_offset > 0
        && f32::from(position.x) < f32::from(layout.bounds().origin.x)
        && let Some(task_marker) = block.task_marker.as_ref()
    {
        return task_marker.start;
    }
    let visible = visible_offset
        .saturating_add(local)
        .min(block.visible_text().len());
    visible_byte_to_source(block, visible)
}

fn clip_highlights(
    highlights: &[(std::ops::Range<usize>, HighlightStyle)],
    slice: std::ops::Range<usize>,
) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    highlights
        .iter()
        .filter_map(|(range, style)| {
            let start = range.start.max(slice.start);
            let end = range.end.min(slice.end);
            (start < end).then(|| (start - slice.start..end - slice.start, *style))
        })
        .collect()
}

fn clamp_char_boundary(text: &str, cursor: usize) -> usize {
    if cursor >= text.len() {
        return text.len();
    }
    text.char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index <= cursor)
        .last()
        .unwrap_or(0)
}

fn rename_selection_range(edit: &RenameEdit) -> Option<Range<usize>> {
    let anchor = clamp_char_boundary(&edit.value, edit.selection_anchor?);
    let cursor = clamp_char_boundary(&edit.value, edit.cursor);
    (anchor != cursor).then(|| anchor.min(cursor)..anchor.max(cursor))
}

fn rename_prepare_selection(edit: &mut RenameEdit, extend: bool) {
    if extend && edit.selection_anchor.is_none() {
        edit.selection_anchor = Some(clamp_char_boundary(&edit.value, edit.cursor));
    } else if !extend {
        edit.selection_anchor = None;
    }
}

fn rename_finish_selection(edit: &mut RenameEdit, extend: bool) {
    if !extend
        || edit
            .selection_anchor
            .is_some_and(|anchor| anchor == edit.cursor)
    {
        edit.selection_anchor = None;
    }
}

fn rename_finish_pointer_selection(edit: &mut RenameEdit) {
    if edit.selection_anchor.is_some_and(|anchor| {
        clamp_char_boundary(&edit.value, anchor) == clamp_char_boundary(&edit.value, edit.cursor)
    }) {
        edit.selection_anchor = None;
    }
}

fn delete_rename_selection(edit: &mut RenameEdit) -> bool {
    let Some(range) = rename_selection_range(edit) else {
        return false;
    };
    edit.value.replace_range(range.clone(), "");
    edit.cursor = range.start;
    edit.selection_anchor = None;
    true
}

fn replace_rename_selection(edit: &mut RenameEdit, text: &str) {
    if let Some(range) = rename_selection_range(edit) {
        edit.value.replace_range(range.clone(), text);
        edit.cursor = range.start + text.len();
    } else {
        let cursor = clamp_char_boundary(&edit.value, edit.cursor);
        edit.value.insert_str(cursor, text);
        edit.cursor = cursor + text.len();
    }
    edit.selection_anchor = None;
}

fn sanitize_save_suggestion(value: &str) -> String {
    let sanitized = value
        .chars()
        .filter_map(|ch| {
            if ch.is_control() {
                None
            } else if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                Some('_')
            } else {
                Some(ch)
            }
        })
        .collect::<String>();
    let sanitized = sanitized.trim().trim_matches('.');
    if sanitized.is_empty() {
        "Untitled".into()
    } else {
        sanitized.chars().take(64).collect()
    }
}

fn previous_char_boundary(text: &str, cursor: usize) -> usize {
    let cursor = clamp_char_boundary(text, cursor);
    text.char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index < cursor)
        .last()
        .unwrap_or(0)
}

fn next_char_boundary(text: &str, cursor: usize) -> usize {
    let cursor = clamp_char_boundary(text, cursor);
    text.char_indices()
        .map(|(index, _)| index)
        .find(|index| *index > cursor)
        .unwrap_or(text.len())
}

fn caret_visibility_scroll_delta(
    caret_top: f32,
    caret_height: f32,
    viewport_top: f32,
    viewport_bottom: f32,
) -> f32 {
    let viewport_height = (viewport_bottom - viewport_top).max(0.0);
    if viewport_height <= 0.5 {
        return 0.0;
    }
    let caret_height = caret_height.max(1.0).min(viewport_height);
    let margin = (caret_height * 0.35)
        .min(8.0)
        .min(((viewport_height - caret_height) * 0.5).max(0.0));
    let safe_top = viewport_top + margin;
    let safe_bottom = viewport_bottom - margin;
    let caret_bottom = caret_top + caret_height;
    if caret_top < safe_top {
        caret_top - safe_top
    } else if caret_bottom > safe_bottom {
        caret_bottom - safe_bottom
    } else {
        0.0
    }
}

fn code_block_rounding(map: &DisplayMap, index: usize) -> (bool, bool) {
    let Some(block) = map.blocks.get(index) else {
        return (false, false);
    };
    let Some(part) = block.code_block else {
        return (false, false);
    };
    let previous = index.checked_sub(1).and_then(|i| map.blocks.get(i));
    let next = map.blocks.get(index + 1);

    // Fence marker visibility is an editing affordance, not block geometry. Keep the same
    // connected code surface and outer spacing whether the active code group reveals ```/~~~
    // source markers or hides them. This avoids the inactive state degenerating into three
    // detached background strips and keeps focus changes layout-stable.
    let round_top = match part {
        CodeBlockPart::OpeningFence => true,
        CodeBlockPart::Body => previous.is_none_or(|previous| previous.code_block.is_none()),
        CodeBlockPart::ClosingFence => false,
    };
    let round_bottom = match part {
        CodeBlockPart::ClosingFence => true,
        CodeBlockPart::Body => next.is_none_or(|next| next.code_block.is_none()),
        CodeBlockPart::OpeningFence => false,
    };
    (round_top, round_bottom)
}

fn code_block_copy_range(map: &DisplayMap, source: &str, index: usize) -> Option<Range<usize>> {
    let block = map.blocks.get(index)?;
    // The opening fence row always owns the code-block chrome, even while the literal fence
    // markers are hidden. Keeping language/COPY on one structural row prevents duplicate headers
    // when the first body row is visible underneath the persistent rounded opening surface.
    let opening_index = match block.code_block {
        Some(CodeBlockPart::OpeningFence) => index,
        _ => return None,
    };
    let opening = map.blocks.get(opening_index)?;
    let source_len = source.len();
    let body_start = if source.as_bytes().get(opening.source.end.0) == Some(&b'\n') {
        opening.source.end.0.saturating_add(1)
    } else {
        opening.source.end.0
    }
    .min(source_len);
    let body_end = map.blocks[opening_index + 1..]
        .iter()
        .find(|block| block.code_block == Some(CodeBlockPart::ClosingFence))
        .map_or(source_len, |block| block.source.start.0);
    if body_start > body_end || body_end > source_len {
        return None;
    }
    Some(body_start..body_end)
}

fn git_history_date_label(value: &str) -> String {
    let date = value.get(0..10).unwrap_or(value);
    let time = value.get(11..16).unwrap_or("");
    if time.is_empty() {
        date.to_owned()
    } else {
        format!("{date} {time}")
    }
}

fn git_history_day_label(value: &str) -> String {
    value.get(0..10).unwrap_or(value).to_owned()
}

fn editor_selection_anchor_offset(document: &Document) -> Option<usize> {
    let cursor = document.editor.cursor_offset();
    document
        .editor
        .selection()
        .filter(|(start, end)| start != end)
        .map(|(start, end)| if cursor == start { end.0 } else { start.0 })
}

fn editor_current_selection_range(editor: &EditorAdapter) -> Range<usize> {
    editor
        .selection()
        .filter(|(start, end)| start != end)
        .map(|(start, end)| start.0.min(end.0)..start.0.max(end.0))
        .unwrap_or_else(|| {
            let cursor = editor.cursor_offset().0;
            cursor..cursor
        })
}

fn editor_source_offset_from_utf16(
    editor: &EditorAdapter,
    utf16: usize,
    prefer_after: bool,
) -> Option<SourceOffset> {
    let mapper = CoordinateMapper::new(editor);
    let total = mapper.source_to_utf16(SourceOffset(editor.len())).ok()?.0;
    if utf16 > total {
        return None;
    }
    if let Ok(offset) = mapper.utf16_to_source(Utf16Offset(utf16)) {
        return Some(offset);
    }
    // The only in-range UTF-16 position that is not a valid scalar boundary is the code-unit
    // split inside a surrogate pair, so boundary affinity must move by at most one code unit.
    // Never walk arbitrarily across the document: a stale platform range must be rejected rather
    // than silently retargeted to unrelated text.
    let probe = if prefer_after {
        utf16.checked_add(1).filter(|probe| *probe <= total)?
    } else {
        utf16.checked_sub(1)?
    };
    mapper.utf16_to_source(Utf16Offset(probe)).ok()
}

fn editor_source_range_from_utf16(
    editor: &EditorAdapter,
    range: &Range<usize>,
) -> Option<Range<usize>> {
    let start = editor_source_offset_from_utf16(editor, range.start, false)?.0;
    let end = editor_source_offset_from_utf16(editor, range.end, true)?.0;
    Some(start.min(end)..start.max(end))
}

fn editor_utf16_range_from_source(
    editor: &EditorAdapter,
    range: Range<SourceOffset>,
) -> Option<Range<usize>> {
    let mapper = CoordinateMapper::new(editor);
    let start = mapper.source_to_utf16(range.start).ok()?.0;
    let end = mapper.source_to_utf16(range.end).ok()?.0;
    Some(start.min(end)..start.max(end))
}

fn utf8_offset_for_utf16_in_str(text: &str, utf16: usize, prefer_after: bool) -> usize {
    let total = text.encode_utf16().count();
    let target = utf16.min(total);
    let mut units = 0usize;
    for (byte, ch) in text.char_indices() {
        if units == target {
            return byte;
        }
        let next = units + ch.len_utf16();
        if target < next {
            return if prefer_after {
                byte + ch.len_utf8()
            } else {
                byte
            };
        }
        units = next;
    }
    text.len()
}

fn scaled_ui_text_px(ui_font_size: f32, base: f32) -> Pixels {
    let scale = (ui_font_size / 13.0).clamp(0.75, 1.7);
    px(base * scale)
}

fn ui_text_px(settings: &AppSettings, base: f32) -> Pixels {
    let scaled = scaled_ui_text_px(settings.ui_font_size, base);
    px(f32::from(scaled) * settings.ui_zoom)
}

fn scrollbar_progress_from_units(top_units: f32, total_units: f32, visible_units: f32) -> f32 {
    let max_top_units = (total_units - visible_units).max(0.0);
    if max_top_units <= f32::EPSILON {
        return 0.0;
    }
    (top_units / max_top_units).clamp(0.0, 1.0)
}

fn vertical_scrollbar_geometry(
    viewport_height: f32,
    visible_fraction: f32,
    progress: f32,
    min_thumb: f32,
) -> Option<(f32, f32)> {
    if viewport_height <= 0.5 || !(0.0..1.0).contains(&visible_fraction) {
        return None;
    }
    let thumb_height =
        (viewport_height * visible_fraction).clamp(min_thumb.min(viewport_height), viewport_height);
    let travel = viewport_height - thumb_height;
    if travel <= 0.5 {
        return None;
    }
    Some((travel * progress.clamp(0.0, 1.0), thumb_height))
}

fn start_watcher_service(
    root: inkvault_core::VaultRoot,
    mut tree: inkvault_core::vault::VaultTreeSnapshot,
    reconcile_immediately: bool,
    tx: Sender<AppEvent>,
) {
    thread::Builder::new()
        .name("inkvault-reconcile".into())
        .spawn(move || {
            let watcher = match VaultWatcher::start(&root.native) {
                Ok(watcher) => watcher,
                Err(error) => {
                    let _ = tx.send_blocking(AppEvent::WatcherFailed {
                        message: error.to_string(),
                    });
                    return;
                }
            };
            if watcher.using_polling {
                let _ = tx.try_send(AppEvent::WatcherUsingPolling);
            }
            if reconcile_immediately {
                match full_reconcile(&root, &tree) {
                    Ok((next, deltas)) => {
                        tree = next.clone();
                        let _ = tx.send_blocking(AppEvent::VaultReconciled { tree: next, deltas });
                    }
                    Err(error) => {
                        let _ = tx.try_send(AppEvent::OperationFailed {
                            message: format!("Warm vault reconcile failed: {error}"),
                        });
                    }
                }
            }
            while watcher.hints.recv_blocking().is_ok() {
                match full_reconcile(&root, &tree) {
                    Ok((next, deltas)) => {
                        tree = next.clone();
                        let _ = tx.send_blocking(AppEvent::VaultReconciled { tree: next, deltas });
                    }
                    Err(error) => {
                        let _ = tx.try_send(AppEvent::OperationFailed {
                            message: format!("Vault reconcile failed: {error}"),
                        });
                    }
                }
            }
        })
        .expect("failed to start reconcile thread");
}

fn start_initial_index(
    root: inkvault_core::VaultRoot,
    tree: inkvault_core::vault::VaultTreeSnapshot,
    external_display_names: Option<HashMap<VaultRelativePath, String>>,
    commands: Sender<IndexCommand>,
    tx: Sender<AppEvent>,
) {
    thread::Builder::new().name("inkvault-initial-index".into()).spawn(move || {
        let notes = tree
            .nodes
            .iter()
            .filter(|node| matches!(&node.kind, VaultNodeKind::Markdown))
            .filter(|node| {
                external_display_names
                    .as_ref()
                    .is_none_or(|names| names.contains_key(&node.relative_path))
            })
            .cloned()
            .collect::<Vec<_>>();
        let total = notes.len();
        let mut indexed = 0usize;
        let mut failed = 0usize;
        for (position, node) in notes.into_iter().enumerate() {
            let path = root.resolve(&node.relative_path);
            let loaded = match load_note_file(&path) {
                Ok(loaded) => loaded,
                Err(error) => {
                    failed += 1;
                    tracing::warn!(path = %path.display(), %error, "initial search indexing skipped unreadable note");
                    let processed = position + 1;
                    if processed % 32 == 0 || processed == total {
                        let _ = tx.try_send(AppEvent::IndexProgress { indexed: processed, total });
                    }
                    continue;
                }
            };
            let file_name = match external_display_names.as_ref() {
                Some(names) => {
                    let Some(name) = names.get(&node.relative_path) else {
                        continue;
                    };
                    name.clone()
                }
                None => node.name.clone(),
            };
            let title = title_from_source(&loaded.decoded.text, &file_name);
            let mtime_ns = loaded.modified.and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos().min(i64::MAX as u128) as i64);
            let document = IndexDocument {
                relative_path: node.relative_path.0.to_string(),
                file_name,
                title: Some(title),
                body: loaded.decoded.text,
                mtime_ns,
                size_bytes: loaded.raw_len.min(i64::MAX as u64) as i64,
                content_hash: Some(loaded.fingerprint.blake3.to_vec()),
            };
            if commands.send_blocking(IndexCommand::Upsert(document)).is_ok() {
                indexed += 1;
            } else {
                failed += 1;
            }
            let processed = position + 1;
            if processed % 32 == 0 || processed == total {
                let _ = tx.try_send(AppEvent::IndexProgress { indexed: processed, total });
            }
        }
        let _ = tx.send_blocking(AppEvent::IndexFinished { indexed, total, failed });
    }).expect("failed to start initial index thread");
}

fn index_document(
    document: &Document,
    fingerprint: ContentFingerprint,
    file_name_override: Option<&str>,
) -> IndexDocument {
    let body = document.editor.source();
    let file_name = file_name_override
        .unwrap_or_else(|| document.relative_path.file_name())
        .to_owned();
    let title = title_from_source(&body, &file_name);
    IndexDocument {
        relative_path: document.relative_path.0.to_string(),
        file_name,
        title: Some(title),
        body,
        mtime_ns: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
            .min(i64::MAX as u128) as i64,
        size_bytes: fingerprint.len.min(i64::MAX as u64) as i64,
        content_hash: Some(fingerprint.blake3.to_vec()),
    }
}

fn selected_character_count(
    source: &str,
    selection: Option<(SourceOffset, SourceOffset)>,
) -> Option<usize> {
    let (anchor, cursor) = selection?;
    let start = anchor.0.min(cursor.0);
    let end = anchor.0.max(cursor.0);
    if start == end {
        return None;
    }
    source
        .get(start..end)
        .map(|selected| selected.chars().count())
}

fn path_is_within(path: &VaultRelativePath, parent: &VaultRelativePath) -> bool {
    path.0.strip_prefix(&parent.0).is_ok()
}

fn rename_scroll_offset(caret_x: f32, text_width: f32, viewport_width: f32) -> f32 {
    let viewport_width = viewport_width.max(1.0);
    let max_scroll = (text_width - viewport_width).max(0.0);
    let right_guard = 8.0_f32.min(viewport_width * 0.25);
    (caret_x - (viewport_width - right_guard))
        .max(0.0)
        .min(max_scroll)
}

fn rename_target_relative_path(
    source: &VaultRelativePath,
    new_stem: &str,
    is_file: bool,
) -> VaultRelativePath {
    let target_name = if is_file {
        source.0.extension().map_or_else(
            || new_stem.to_owned(),
            |extension| format!("{new_stem}.{extension}"),
        )
    } else {
        new_stem.to_owned()
    };
    VaultRelativePath(source.0.with_file_name(target_name))
}

fn watcher_echo_matches_known_rename(
    deltas: &[VaultDelta],
    from: &VaultRelativePath,
    to: &VaultRelativePath,
) -> bool {
    let saw_deleted_root = deltas
        .iter()
        .any(|delta| matches!(delta, VaultDelta::Deleted { path, .. } if path == from));
    let saw_created_root = deltas
        .iter()
        .any(|delta| matches!(delta, VaultDelta::Created(observation) if &observation.path == to));
    saw_deleted_root && saw_created_root
}

fn rewritten_relative_path(
    path: &VaultRelativePath,
    from: &VaultRelativePath,
    to: &VaultRelativePath,
) -> Option<VaultRelativePath> {
    let suffix = path.0.strip_prefix(&from.0).ok()?;
    Some(if suffix.as_str().is_empty() {
        to.clone()
    } else {
        VaultRelativePath(to.0.join(suffix))
    })
}

fn is_markdown_path(path: &inkvault_core::VaultRelativePath) -> bool {
    path.0
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rename_edit(value: &str, cursor: usize) -> RenameEdit {
        RenameEdit {
            file_id: FileId(1),
            relative_path: VaultRelativePath("note.md".into()),
            original_value: value.to_owned(),
            value: value.to_owned(),
            cursor,
            selection_anchor: None,
            surface: RenameSurface::Header,
        }
    }

    #[test]
    fn rename_selection_replacement_is_utf8_safe_and_collapses_to_new_caret() {
        let value = "ab😀cd";
        let mut edit = rename_edit(value, "ab😀".len());
        edit.selection_anchor = Some("ab".len());
        assert_eq!(
            rename_selection_range(&edit),
            Some("ab".len().."ab😀".len())
        );

        replace_rename_selection(&mut edit, "Z");

        assert_eq!(edit.value, "abZcd");
        assert_eq!(edit.cursor, "abZ".len());
        assert_eq!(edit.selection_anchor, None);
    }

    #[test]
    fn external_save_suggestion_is_cross_platform_safe() {
        assert_eq!(sanitize_save_suggestion("draft: one/two"), "draft_ one_two");
        assert_eq!(sanitize_save_suggestion("..."), "Untitled");
    }

    #[test]
    fn rename_delete_selection_handles_reverse_selection() {
        let mut edit = rename_edit("alpha", 1);
        edit.selection_anchor = Some(4);
        assert!(delete_rename_selection(&mut edit));
        assert_eq!(edit.value, "aa");
        assert_eq!(edit.cursor, 1);
        assert_eq!(edit.selection_anchor, None);
    }

    #[test]
    fn platform_utf16_boundary_adapter_only_repairs_surrogate_split() {
        let editor = EditorAdapter::new("a😀b");

        assert_eq!(
            editor_source_offset_from_utf16(&editor, 2, false),
            Some(SourceOffset(1))
        );
        assert_eq!(
            editor_source_offset_from_utf16(&editor, 2, true),
            Some(SourceOffset(5))
        );
        assert_eq!(
            editor_source_offset_from_utf16(&editor, 5, false),
            None,
            "out-of-document UTF-16 offsets must not be retargeted to EOF"
        );
        assert_eq!(editor_source_range_from_utf16(&editor, &(5..5)), None);
    }

    #[test]
    fn selected_character_count_is_utf8_safe_and_normalizes_reverse_selection() {
        let source = "ab😀жz";
        let start = "ab".len();
        let end = "ab😀ж".len();
        assert_eq!(
            selected_character_count(source, Some((SourceOffset(start), SourceOffset(end)))),
            Some(2)
        );
        assert_eq!(
            selected_character_count(source, Some((SourceOffset(end), SourceOffset(start)))),
            Some(2)
        );
        assert_eq!(
            selected_character_count(source, Some((SourceOffset(start), SourceOffset(start)))),
            None
        );
    }

    #[test]
    fn activity_rail_order_keeps_sections_local_and_new_items_stable() {
        let visible = vec![
            "plugin-a::one".to_owned(),
            "plugin-b::one".to_owned(),
            "plugin-c::one".to_owned(),
            "plugin-d::one".to_owned(),
        ];
        let reordered = reordered_activity_rail_preference(
            visible.clone(),
            &[],
            "plugin-b::one",
            "plugin-c::one",
        );
        assert_eq!(
            reordered,
            vec![
                "plugin-a::one",
                "plugin-c::one",
                "plugin-b::one",
                "plugin-d::one",
            ]
        );
        assert_eq!(
            ordered_visible_activity_rail_keys(visible, &reordered),
            reordered
        );
    }

    #[test]
    fn activity_rail_order_retains_hidden_plugin_position_during_visible_reorder() {
        let visible = vec!["plugin-a::one".to_owned(), "plugin-b::one".to_owned()];
        let preferred = vec![
            "disabled::command".to_owned(),
            "plugin-b::one".to_owned(),
            "plugin-a::one".to_owned(),
        ];
        let reordered = reordered_activity_rail_preference(
            visible,
            &preferred,
            "plugin-b::one",
            "plugin-a::one",
        );
        assert_eq!(
            reordered,
            vec!["disabled::command", "plugin-a::one", "plugin-b::one",]
        );
        let reenabled = ordered_visible_activity_rail_keys(
            vec![
                "plugin-a::one".to_owned(),
                "plugin-b::one".to_owned(),
                "disabled::command".to_owned(),
            ],
            &reordered,
        );
        assert_eq!(reenabled, reordered);
    }

    #[test]
    fn minimap_wheel_accelerates_and_preserves_native_scroll_direction() {
        assert_eq!(minimap_wheel_scroll_distance(-12.0), 48.0);
        assert_eq!(minimap_wheel_scroll_distance(12.0), -48.0);
        assert_eq!(minimap_wheel_scroll_distance(0.0), 0.0);
    }

    #[test]
    fn live_temporary_edits_override_a_persisted_synced_status() {
        assert_eq!(
            effective_external_status(ExternalFileStatus::Synced, true),
            ExternalFileStatus::Dirty
        );
        assert_eq!(
            effective_external_status(ExternalFileStatus::Synced, false),
            ExternalFileStatus::Synced
        );
        assert_eq!(
            effective_external_status(ExternalFileStatus::Unsourced, true),
            ExternalFileStatus::Unsourced
        );
    }

    #[test]
    fn document_scrollbar_progress_uses_stable_whole_document_units() {
        assert_eq!(scrollbar_progress_from_units(970.0, 1_000.0, 30.0), 1.0);
        assert!((scrollbar_progress_from_units(485.0, 1_000.0, 30.0) - 0.5).abs() < 0.0001);
        assert_eq!(scrollbar_progress_from_units(0.0, 1_000.0, 30.0), 0.0);
        assert_eq!(scrollbar_progress_from_units(0.0, 12.0, 12.0), 0.0);
    }

    #[test]
    fn caret_visibility_scroll_delta_only_moves_after_crossing_viewport_edge() {
        assert_eq!(caret_visibility_scroll_delta(20.0, 20.0, 0.0, 100.0), 0.0);
        assert!(caret_visibility_scroll_delta(-2.0, 20.0, 0.0, 100.0) < 0.0);
        assert!(caret_visibility_scroll_delta(88.0, 20.0, 0.0, 100.0) > 0.0);
    }

    #[test]
    fn code_block_header_controls_are_owned_only_by_opening_fence() {
        let source = "```shell\ncommand\n```";
        let map = inkvault_core::display_map::build_display_map(source, Revision(1), usize::MAX);

        let range = code_block_copy_range(&map, source, 0).expect("opening fence owns copy");
        assert_eq!(source.get(range), Some("command\n"));
        assert_eq!(code_block_copy_range(&map, source, 1), None);
        assert_eq!(code_block_copy_range(&map, source, 2), None);
    }

    #[test]
    fn code_block_copy_range_does_not_skip_source_without_opening_newline() {
        let source = "```shell";
        let map = inkvault_core::display_map::build_display_map(source, Revision(1), usize::MAX);

        let range = code_block_copy_range(&map, source, 0).expect("opening fence owns copy");
        assert_eq!(range, source.len()..source.len());
    }

    #[test]
    fn code_block_rounding_is_stable_when_fence_markers_toggle() {
        let source = "```shell\ncommand\n```";
        let inactive =
            inkvault_core::display_map::build_display_map(source, Revision(1), usize::MAX);
        let focused = inkvault_core::display_map::build_display_map(source, Revision(1), 1);

        let inactive_rounding = (0..inactive.blocks.len())
            .map(|index| code_block_rounding(&inactive, index))
            .collect::<Vec<_>>();
        let focused_rounding = (0..focused.blocks.len())
            .map(|index| code_block_rounding(&focused, index))
            .collect::<Vec<_>>();

        assert_eq!(inactive_rounding, focused_rounding);
        assert_eq!(
            inactive_rounding,
            vec![(true, false), (false, false), (false, true)]
        );
    }
}

#[cfg(test)]
mod iteration33_table_layout_tests {
    use super::*;

    fn close(left: f32, right: f32) -> bool {
        (left - right).abs() < 0.01
    }

    /// The chrome a cell adds around its text, which is what the width arithmetic has to account
    /// for: padding on both sides, plus the vertical rule every cell past the first draws.
    fn chrome(cell_index: usize, padding: f32) -> f32 {
        2.0 * padding
            + if cell_index > 0 {
                TABLE_CELL_RULE_WIDTH
            } else {
                0.0
            }
    }

    #[test]
    fn table_row_box_widths_fill_the_readable_column_exactly() {
        // A row that fits must end flush with the readable column: the only width the row keeps for
        // itself is its own left/right border. An off-by-one in the padding or rule bookkeeping
        // shows up here as a table whose right edge drifts away from the rest of the text.
        for columns in 1..=6usize {
            let min = vec![20.0; columns];
            let max = vec![60.0; columns];
            let widths = table_cell_box_widths(&min, &max, 700.0, TABLE_CELL_PADDING_X);
            assert_eq!(widths.len(), columns);
            let expected = 700.0 - 2.0 * TABLE_ROW_EDGE_WIDTH;
            assert!(
                close(widths.iter().sum::<f32>(), expected),
                "columns={columns} sum={} expected={expected}",
                widths.iter().sum::<f32>()
            );
        }
    }

    #[test]
    fn table_row_box_widths_never_squeeze_text_below_min_content() {
        // Every cell must still hold its min-content text plus its own chrome, and a column may only
        // exceed max-content by the share of surplus the distribution handed it.
        let min = [48.0, 120.0, 16.0];
        let max = [90.0, 260.0, 16.0];
        for step in 0..=200 {
            let readable = 200.0 + step as f32 * 4.0;
            let widths = table_cell_box_widths(&min, &max, readable, TABLE_CELL_PADDING_X);
            for (index, width) in widths.iter().enumerate() {
                let floor = min[index] + chrome(index, TABLE_CELL_PADDING_X);
                assert!(
                    *width >= floor - 0.01,
                    "readable={readable} column={index} width={width} below its min-content floor {floor}"
                );
            }
        }
    }

    #[test]
    fn table_row_box_widths_keep_the_columns_in_proportion() {
        // Replacing equal-width `flex_1` cells with a real automatic table layout is the point of
        // this iteration: a column holding a sentence has to end up far wider than one holding a
        // number. Equal cells would both have received 300 px in the roomy case below.
        let min = [40.0, 40.0];
        let max = [300.0, 40.0];
        let widths = table_cell_box_widths(&min, &max, 600.0, TABLE_CELL_PADDING_X);
        assert!(widths[0] > widths[1] * 2.0, "{widths:?}");
        assert!(widths[0] > 300.0 + chrome(0, TABLE_CELL_PADDING_X));
        assert!(widths[1] >= 40.0 + chrome(1, TABLE_CELL_PADDING_X));
        // Squeezed, the CSS rule hands the narrow column exactly its max-content width and nothing
        // more, while the wide column absorbs every remaining pixel.
        let widths = table_cell_box_widths(&min, &max, 200.0, TABLE_CELL_PADDING_X);
        assert!(
            close(widths[1], 40.0 + chrome(1, TABLE_CELL_PADDING_X)),
            "{widths:?}"
        );
        assert!(widths[0] > widths[1], "{widths:?}");
        assert!(close(
            widths.iter().sum::<f32>(),
            200.0 - 2.0 * TABLE_ROW_EDGE_WIDTH
        ));
    }

    #[test]
    fn table_row_box_widths_degrade_honestly_when_nothing_fits() {
        // An unbreakable token wider than the whole column cannot be made to fit. The row is allowed
        // to overflow rather than clip the word, but every width must stay finite and at least the
        // min-content floor.
        let widths = table_cell_box_widths(
            &[400.0, 300.0],
            &[400.0, 300.0],
            120.0,
            TABLE_CELL_PADDING_X,
        );
        assert!(widths.iter().all(|width| width.is_finite()));
        assert!(widths[0] >= 400.0);
        assert!(widths[1] >= 300.0);
        // Degenerate inputs must not produce NaN or a negative width.
        let widths = table_cell_box_widths(&[], &[], 0.0, TABLE_CELL_PADDING_X);
        assert!(widths.is_empty());
        let widths = table_cell_box_widths(&[0.0], &[0.0], 0.0, TABLE_CELL_PADDING_X);
        assert_eq!(widths.len(), 1);
        assert!(widths[0] > 0.0 && widths[0].is_finite());
    }

    #[test]
    fn table_cells_wrap_and_align_on_the_text_instead_of_the_block() {
        // The rendering contract this iteration established. `whitespace_nowrap` is what clipped long
        // cells, and `justify_*` can only move the whole text block, which would leave every wrapped
        // line left-aligned — so alignment has to be expressed as `text_align`, and the cell must be
        // a column stack whose default `align-items: stretch` gives the text the full cell width.
        let source = include_str!("window.rs");
        let branch = source
            .split_once("if table.kind == MarkdownTableRowKind::Separator {")
            .expect("table renderer branch present")
            .1;
        let branch = branch
            .split_once("} else if is_code {")
            .expect("table branch ends before the code branch")
            .0;
        assert!(!branch.contains("whitespace_nowrap"));
        assert!(branch.contains("text_align(match cell.alignment"));
        assert!(branch.contains("flex_col()"));
        assert!(branch.contains("justify_center()"));
        assert!(branch.contains("distribute_table_column_widths") || branch.contains("box_widths"));
        // Every alignment the parser can produce maps to a distinct text alignment.
        assert!(branch.contains("TextAlign::Center"));
        assert!(branch.contains("TextAlign::Right"));
        assert!(branch.contains("TextAlign::Left"));
    }

    #[test]
    fn table_column_metrics_are_cached_per_table_and_typography() {
        // The cache is what keeps shaping off the frame budget, and its key has to distinguish both
        // a different table and a different typography — otherwise a font change would silently keep
        // the old widths.
        let mut cache = EditorTableMetricsCache::default();
        let first = Arc::new(MarkdownTableColumns {
            columns: vec![inkvault_core::display_map::MarkdownTableColumn {
                longest_token: "token".into(),
                longest_cell: "a much longer cell".into(),
            }],
        });
        let second = Arc::new(MarkdownTableColumns {
            columns: vec![inkvault_core::display_map::MarkdownTableColumn {
                longest_token: "other".into(),
                longest_cell: "another cell".into(),
            }],
        });
        assert!(cache.get(&first, 1).is_none());
        cache.insert(
            first.clone(),
            1,
            Arc::new(EditorTableMetrics {
                min: vec![10.0],
                max: vec![90.0],
            }),
        );
        let hit = cache.get(&first, 1).expect("same table, same typography");
        assert!(close(hit.min[0], 10.0) && close(hit.max[0], 90.0));
        // Same table, new typography: a miss, so the widths get re-measured for the new font.
        assert!(cache.get(&first, 2).is_none());
        // A different table is never served the first table's widths.
        assert!(cache.get(&second, 1).is_none());
    }
}

#[cfg(test)]
mod iteration27_rename_tests {
    use super::*;
    use inkvault_core::vault::model::FileObservation;

    #[test]
    fn long_tree_rename_scroll_keeps_caret_inside_viewport() {
        assert_eq!(rename_scroll_offset(20.0, 200.0, 100.0), 0.0);
        assert_eq!(rename_scroll_offset(180.0, 200.0, 100.0), 88.0);
        let scroll = rename_scroll_offset(130.0, 260.0, 100.0);
        assert!(130.0 - scroll <= 100.0);
        assert!(130.0 - scroll >= 0.0);
    }

    #[test]
    fn rename_target_preserves_file_extension_but_not_folder_suffixes() {
        assert_eq!(
            rename_target_relative_path(&VaultRelativePath("docs/old.md".into()), "new", true,),
            VaultRelativePath("docs/new.md".into())
        );
        assert_eq!(
            rename_target_relative_path(&VaultRelativePath("docs/old.folder".into()), "new", false,),
            VaultRelativePath("docs/new".into())
        );
    }

    #[test]
    fn watcher_echo_is_only_recognized_for_matching_delete_create_pair() {
        let from = VaultRelativePath("old.md".into());
        let to = VaultRelativePath("new.md".into());
        let deltas = vec![
            VaultDelta::Deleted {
                file_id: Some(FileId(7)),
                path: from.clone(),
            },
            VaultDelta::Created(FileObservation {
                path: to.clone(),
                modified: None,
                size: 1,
            }),
        ];
        assert!(watcher_echo_matches_known_rename(&deltas, &from, &to));
        assert!(!watcher_echo_matches_known_rename(
            &deltas,
            &from,
            &VaultRelativePath("other.md".into())
        ));
    }

    #[test]
    fn same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot() {
        let old_nodes = Arc::from([inkvault_core::vault::VaultNode {
            id: FileId(7),
            parent: None,
            name: "old.md".into(),
            relative_path: VaultRelativePath("old.md".into()),
            kind: VaultNodeKind::Markdown,
            flags: inkvault_core::vault::VaultNodeFlags::None,
            modified: None,
            size: 1,
        }]);
        let new_nodes = Arc::from([inkvault_core::vault::VaultNode {
            id: FileId(8),
            parent: None,
            name: "new.md".into(),
            relative_path: VaultRelativePath("new.md".into()),
            kind: VaultNodeKind::Markdown,
            flags: inkvault_core::vault::VaultNodeFlags::None,
            modified: None,
            size: 1,
        }]);
        let cache = TreeProjectionCache {
            tree_version: 42,
            tree_nodes: old_nodes,
            sort_mode: TreeSortMode::NameAscending,
            expanded_epoch: 0,
            manual_epoch: 0,
            rows: Arc::from([]),
        };
        let tree = VaultTreeSnapshot {
            version: 42,
            nodes: new_nodes,
            root_children: Arc::from([FileId(8)]),
            unsupported: Arc::from([]),
        };
        assert!(!tree_projection_cache_matches(
            &cache,
            &tree,
            TreeSortMode::NameAscending,
            0,
            0
        ));
    }
}
