//! Overlays moved out of `window.rs` in iteration 70 (plan phase 3, item 1).
//!
//! The context menu, the file and search-result tooltips, the external-close prompt and the
//! transient notice. Everything is moved verbatim: the types gain `pub(super)` and are globbed
//! back by `mod.rs`, and the methods resolve by type, so no call site moves.

use super::*;
use crate::i18n::{tr, tr_args};
use gpui::{Anchor, RenderImage, anchored, point};

/// The element id of one profile row in the document menu. Static per profile, so the id is a
/// constant the tests and the guards can name rather than a formatted string.
pub(super) fn profile_menu_row_id(profile: ShellProfile) -> &'static str {
    match profile {
        ShellProfile::Standard => "context-profile-standard",
        ShellProfile::Code => "context-profile-code",
        ShellProfile::Notes => "context-profile-notes",
    }
}

/// The label of one profile row. Spelled out per profile rather than formatted from `label()`,
/// because a row label has to be a `&'static str` and "Profile: …" is the sentence the reader
/// needs: a bare "Notes" beside "Show source" would read as another toggle.
pub(super) fn profile_menu_row_label(profile: ShellProfile) -> &'static str {
    match profile {
        ShellProfile::Standard => tr("Profile: Standard"),
        ShellProfile::Code => tr("Profile: Code"),
        ShellProfile::Notes => tr("Profile: Notes"),
    }
}

/// The chord that switches to one profile, spelled the way the platform spells chords.
///
/// The hint sits at the trailing edge of the profile row, so the keyboard route is readable where
/// the pointer route lives: a reader who never opens Settings still meets the chord every time
/// they open this menu. The chord carries all three modifiers -- `Cmd+Ctrl+Alt+<letter>` -- because
/// the two-modifier spelling was consumed by the OS on `N` and never reached the window; with
/// three modifiers no system binding competes. macOS names its modifiers with glyphs, everything
/// else with words; both spellings name the same three bindings in `keymap.rs`.
pub(super) fn profile_menu_row_hint(profile: ShellProfile) -> &'static str {
    if cfg!(target_os = "macos") {
        match profile {
            ShellProfile::Standard => "⌃⌥⌘S",
            ShellProfile::Code => "⌃⌥⌘C",
            ShellProfile::Notes => "⌃⌥⌘N",
        }
    } else {
        match profile {
            ShellProfile::Standard => "Ctrl+Alt+Win+S",
            ShellProfile::Code => "Ctrl+Alt+Win+C",
            ShellProfile::Notes => "Ctrl+Alt+Win+N",
        }
    }
}

#[derive(Clone, Debug)]
pub(super) enum ContextMenuTarget {
    Editor,
    Tree(FileId, SidebarFileView),
    SidebarSort(SidebarFileView),
    Document,
    /// The tab strip. The id is the tab the gesture started on, which is *not* necessarily the
    /// active tab: "Close to the Right" and "Lock" are about the tab under the pointer.
    Tab(TabId),
    /// A row of the sidebar's Git changes list. The string is the vault-relative path the row
    /// names, kept at open time so the menu still copies the right path if the list refreshes.
    GitChange(String),
    /// A row of the Git history popup; the string is the full commit object id.
    GitHistory(String),
}

impl ContextMenuTarget {
    /// Whether this menu belongs to one sidebar row. The owner keeps a hover-like ground while its
    /// menu is open, because the menu overlay takes the pointer and a transient `hover` would
    /// vanish at the exact moment the reader needs to see what the menu is about (iteration 117,
    /// item 5).
    pub(super) fn owns_tree_row(&self, file_id: FileId, view: SidebarFileView) -> bool {
        matches!(self, Self::Tree(owner, owner_view) if *owner == file_id && *owner_view == view)
    }

    pub(super) fn owns_tab(&self, tab_id: TabId) -> bool {
        matches!(self, Self::Tab(owner) if *owner == tab_id)
    }

    pub(super) fn owns_document_control(&self) -> bool {
        matches!(self, Self::Document)
    }

    pub(super) fn owns_sidebar_sort(&self, view: SidebarFileView) -> bool {
        matches!(self, Self::SidebarSort(owner_view) if *owner_view == view)
    }
}

#[derive(Clone, Debug)]
pub(super) struct ContextMenuState {
    position: Point<Pixels>,
    target: ContextMenuTarget,
    /// Set when the editor menu was opened over a misspelled word.
    pub(super) spelling: Option<ContextMenuSpelling>,
}

impl ContextMenuState {
    /// The surface this menu names, for the owner's persistent hover ground.
    pub(super) fn target(&self) -> &ContextMenuTarget {
        &self.target
    }
}

/// A spelling request raised by the editor's right-click menu.
///
/// The menu needs a lifetime of its own: it is anchored to the pointer and outlives the click that
/// opened it, so the request cannot live in the caret's own slot even if there were one.
///
/// Since iteration 73 this is the *only* spelling-suggestion surface. The caret-anchored `Alt+Enter`
/// popup is gone, and its slot with it: a list anchored to the caret can only ever fix the word the
/// reader is already on, while the pointer can reach any word the editor has painted.
#[derive(Clone, Debug)]
pub(super) struct ContextMenuSpelling {
    request: SpellSuggestionRequest,
    /// The corrections known for the word before the menu was built.
    ///
    /// An empty list means "none", and the menu then draws no block at all. It is deliberately not an
    /// `Option`: the menu is never allowed to be in a state where it does not know, because a row it
    /// cannot size is a row it may not draw.
    pub(super) suggestions: Arc<[String]>,
}

/// How many corrections the editor's right-click menu offers above Cut/Copy/Paste.
///
/// The backend computes up to `MAX_SUGGESTIONS`; a context menu is a quick-fix surface, and the top
/// one to three is what it shows. The tail is deliberately not shown anywhere: since iteration 73
/// there is no second surface to hand it to.
pub(super) const CONTEXT_MENU_SPELLING_ROWS: usize = 3;

/// The height of one context-menu row, in logical pixels.
///
/// `item_base` draws every row in this unit, and the panel is measured rather than estimated
/// (iteration 98, item 3): the menu used to carry a hand-written height per arm, and a constant
/// beside a row count is exactly what went stale when the tree menu grew two rows.
pub(super) const CONTEXT_MENU_ROW_HEIGHT: f32 = 30.0;

/// Stable element ids for the suggestion rows, indexed by row.
///
/// Element ids have to be `&'static str`, and a suggestion's own text is neither static nor
/// unique, so the row's position is what identifies it.
pub(super) const CONTEXT_MENU_SPELLING_ROW_IDS: [&str; CONTEXT_MENU_SPELLING_ROWS] = [
    "context-spelling-0",
    "context-spelling-1",
    "context-spelling-2",
];

/// The element id of the row that claims the word for the reader's own dictionary.
///
/// It is its own constant rather than a fourth entry in the row-id array because it is not one of
/// the correction rows: it is always there, it is not indexed by a suggestion, and it does the one
/// thing the corrections never do.
pub(super) const CONTEXT_MENU_ADD_TO_DICTIONARY_ID: &str = "context-spelling-add-to-dictionary";

#[derive(Clone, Debug)]
pub(super) struct ExternalClosePrompt {
    pub(super) relative_path: VaultRelativePath,
    pub(super) waiting: bool,
}

pub(super) struct ControlTooltip {
    pub(super) text: SharedString,
}

impl Render for ControlTooltip {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FileTooltipPlacement {
    Sidebar,
    Breadcrumb,
}

pub(super) struct FileTooltipOverlay {
    key: String,
    headline: SharedString,
    details: Vec<SharedString>,
    /// Optional wrapped, match-highlighted excerpt of the note, shown under the details.
    preview: Option<FileTooltipPreview>,
    anchor: Point<Pixels>,
    placement: FileTooltipPlacement,
}

/// The wrapped excerpt a file tooltip can carry, with the matched ranges inside `text`.
///
/// Kept as text plus ranges rather than a pre-built `StyledText` so the overlay stays plain data:
/// the element is assembled during the render that shows it, and the placement estimate can measure
/// the text without touching the text system.
#[derive(Clone)]
pub(super) struct FileTooltipPreview {
    text: SharedString,
    highlights: Vec<Range<usize>>,
}

pub(super) struct TtsRenderQueueTooltip {
    pub(super) lines: Vec<SharedString>,
}

impl Render for TtsRenderQueueTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut root = div()
            .max_w(rems(28.0))
            .px_3()
            .py_2()
            .rounded_sm()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .shadow_sm()
            .flex()
            .flex_col()
            .items_start()
            .gap_1()
            .text_size(px(11.0))
            .text_color(TEXT_CHROME);
        for line in self.lines.iter().cloned() {
            root = root.child(div().max_w(rems(26.0)).whitespace_nowrap().child(line));
        }
        root
    }
}

impl WorkspaceWindow {
    pub(super) fn open_context_menu(&mut self, target: ContextMenuTarget, position: Point<Pixels>) {
        self.context_menu = Some(ContextMenuState {
            position,
            target,
            spelling: None,
        });
    }

    pub(super) fn open_tree_context_menu(
        &mut self,
        file_id: FileId,
        view: SidebarFileView,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if self.rename_edit.is_some() && !self.commit_rename() {
            cx.notify();
            return;
        }
        self.vault.selected_node = Some(file_id);
        self.open_context_menu(ContextMenuTarget::Tree(file_id, view), position);
        cx.notify();
    }

    /// Copy the vault-relative path of a Git-changes row. The menu is anchored at the right-click
    /// position, so it appears under the pointer rather than at a stale or default location.
    fn copy_git_change_relative_path(&mut self, path: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(path));
        self.context_menu = None;
        self.show_notice(tr("Copied relative path"));
        cx.notify();
    }

    /// Copy the full object id of a commit from the Git history popup's context menu.
    fn copy_git_commit_hash(&mut self, oid: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(oid));
        self.context_menu = None;
        self.show_notice(tr("Copied commit hash"));
        cx.notify();
    }

    /// Attach the corrections for the misspelled word under the pointer to the open editor context
    /// menu, out of the cache the last spell-check pass warmed.
    ///
    /// Right-clicking must not move the caret, so the caller resolves the offset from the painted
    /// rows and hands it here; the caret is never consulted.
    ///
    /// The menu's height has to be final before it is painted, because a block that appears and is
    /// then taken away is exactly the jump this menu used to make. The pass that flagged the word
    /// also asked the platform for that word's corrections, and this function only ever answers about
    /// a word that pass flagged ([`Self::spell_suggestion_request_at`] refuses any other offset), so
    /// the lookup is a hit and the geometry is exact on the first paint. A word the pass could not
    /// answer for — the backend's own per-pass cap, or a backend that does not compute corrections in
    /// its document pass — contributes no block rather than a row that will vanish.
    pub(super) fn request_context_menu_spelling(
        &mut self,
        offset: SourceOffset,
        cx: &mut Context<Self>,
    ) {
        let Some(request) = self.spell_suggestion_request_at(offset.0) else {
            return;
        };
        let suggestions = self
            .spellcheck_suggestions
            .get(&request.word.to_lowercase())
            .cloned()
            .unwrap_or_default();
        if let Some(menu) = self.context_menu.as_mut() {
            menu.spelling = Some(ContextMenuSpelling {
                request,
                suggestions,
            });
        }
        cx.notify();
    }

    /// Apply one correction chosen from the editor's right-click menu.
    ///
    /// A second entry point into [`Self::replace_spelling`], not a second implementation: the
    /// menu's remembered range is validated exactly like the popup's, so a click can only ever fix
    /// the word it was offered for.
    fn apply_context_menu_spelling(&mut self, replacement: &str, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.context_menu.clone() else {
            return false;
        };
        let Some(spelling) = menu.spelling.as_ref() else {
            return false;
        };
        self.context_menu = None;
        self.replace_spelling(
            spelling.request.document_id,
            spelling.request.revision,
            &spelling.request.range,
            &spelling.request.word,
            replacement,
            cx,
        )
    }

    /// Claim the word the editor menu was opened over for the reader's own dictionary.
    ///
    /// It reads the word out of the request the menu already validated rather than re-resolving the
    /// offset: the range is the one the last pass flagged, and [`Self::apply_context_menu_spelling`]
    /// re-checks that the document still spells it. Nothing here rewrites the document — the word
    /// stays exactly as it was typed; what changes is that it is no longer reported as wrong.
    fn add_context_menu_word_to_dictionary(&mut self, cx: &mut Context<Self>) {
        let Some(menu) = self.context_menu.clone() else {
            return;
        };
        let Some(spelling) = menu.spelling.as_ref() else {
            return;
        };
        let word = spelling.request.word.clone();
        self.context_menu = None;
        self.add_word_to_dictionary(&word, cx);
    }

    /// Start the hover card for a file row.
    ///
    /// This is the **single** gate for the feature (iteration 79, item 10): the tree, the flat list,
    /// the Git list, the header and the tabs all funnel through here, so a profile that turns the
    /// card off cannot be bypassed by a surface that forgot to ask. The refusal is silent on
    /// purpose — the reader asked for no card, and a notice per hover would be the card in another
    /// shape.
    pub(super) fn begin_file_tooltip(
        &mut self,
        key: String,
        headline: SharedString,
        details: Vec<SharedString>,
        placement: FileTooltipPlacement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.effective_file_tooltips() {
            // Cancelling rather than returning alone: a hover that started while the row was on may
            // still be in flight, and the generation is what makes its timer a no-op.
            self.file_tooltip_generation = self.file_tooltip_generation.wrapping_add(1).max(1);
            self.file_tooltip_pending_key = None;
            self.file_tooltip_pending_preview = None;
            self.file_tooltip_pending_details = None;
            if self.file_tooltip_overlay.take().is_some() {
                cx.notify();
            }
            return;
        }
        self.file_tooltip_generation = self.file_tooltip_generation.wrapping_add(1).max(1);
        let generation = self.file_tooltip_generation;
        self.file_tooltip_pending_key = Some(key.clone());
        if self.file_tooltip_overlay.is_some() {
            self.file_tooltip_overlay = None;
            cx.notify();
        }
        // A preview read off the UI thread can beat the hover delay; see the field's comment.
        let preview = self
            .file_tooltip_pending_preview
            .take()
            .filter(|(requested, _)| *requested == generation)
            .map(|(_, preview)| preview);
        // Detail lines read off the UI thread follow the same rule (iteration 73, item 5).
        let mut details = details;
        if let Some((requested, extra)) = self.file_tooltip_pending_details.take()
            && requested == generation
        {
            details.extend(extra);
        }
        let tooltip = FileTooltipOverlay {
            key,
            headline,
            details,
            preview,
            anchor: window.mouse_position(),
            placement,
        };
        let pending_key = tooltip.key.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(450))
                .await;
            let _ = this.update(cx, move |workspace, cx| {
                if workspace.file_tooltip_generation != generation
                    || workspace.file_tooltip_pending_key.as_deref() != Some(pending_key.as_str())
                {
                    return;
                }
                workspace.file_tooltip_overlay = Some(tooltip);
                cx.notify();
            });
        })
        .detach();
    }

    /// Attach a hover preview to the tooltip `generation` belongs to.
    ///
    /// Called from the background read that produced it. The tooltip may already be on screen, in
    /// which case the preview is added in place and the card grows; if the hover delay has not
    /// elapsed yet it is parked for `begin_file_tooltip` to pick up. Either way the generation check
    /// is the whole safety property: a preview for a hover the pointer has already left is dropped.
    fn attach_file_tooltip_preview(
        &mut self,
        generation: u64,
        preview: FileTooltipPreview,
        cx: &mut Context<Self>,
    ) {
        if self.file_tooltip_generation != generation {
            return;
        }
        let Some(overlay) = self.file_tooltip_overlay.as_mut() else {
            self.file_tooltip_pending_preview = Some((generation, preview));
            return;
        };
        overlay.preview = Some(preview);
        cx.notify();
    }

    /// Attach extra detail lines to the tooltip `generation` belongs to.
    ///
    /// The counterpart of [`Self::attach_file_tooltip_preview`] for plain text: the git-row tooltip
    /// counts a file's lines and characters off the UI thread, and the answer may arrive before the
    /// hover delay has elapsed or after the card is already on screen. Either way the generation
    /// check is the whole safety property (iteration 73, item 5).
    pub(super) fn attach_file_tooltip_details(
        &mut self,
        generation: u64,
        details: Vec<SharedString>,
        cx: &mut Context<Self>,
    ) {
        if self.file_tooltip_generation != generation || details.is_empty() {
            return;
        }
        let Some(overlay) = self.file_tooltip_overlay.as_mut() else {
            self.file_tooltip_pending_details = Some((generation, details));
            return;
        };
        overlay.details.extend(details);
        cx.notify();
    }

    pub(super) fn end_file_tooltip(&mut self, key: &str, cx: &mut Context<Self>) {
        let owns_pending = self.file_tooltip_pending_key.as_deref() == Some(key);
        let owns_visible = self
            .file_tooltip_overlay
            .as_ref()
            .is_some_and(|tooltip| tooltip.key.as_str() == key);
        if !owns_pending && !owns_visible {
            return;
        }
        self.file_tooltip_generation = self.file_tooltip_generation.wrapping_add(1).max(1);
        self.file_tooltip_pending_key = None;
        self.file_tooltip_pending_preview = None;
        self.file_tooltip_pending_details = None;
        if self.file_tooltip_overlay.take().is_some() {
            cx.notify();
        }
    }

    /// Show the hover card for a sidebar search result.
    ///
    /// The card opens with the same name/path pair the file rows use, so the two lists read alike,
    /// and then adds the part a file row cannot have: an excerpt of the note around the match, with
    /// the match highlighted. That needs the note's text, which the search index deliberately does
    /// not keep, so it is read off the UI thread. The card therefore appears at the normal hover
    /// delay and grows by one wrapped paragraph when the read lands; a hover that ends first is
    /// dropped by the generation check in [`Self::attach_file_tooltip_preview`].
    pub(super) fn begin_search_result_tooltip(
        &mut self,
        row: &SearchResultRow,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.begin_file_tooltip(
            search_result_tooltip_key(index),
            SharedString::from(row.title.clone()),
            vec![SharedString::from(row.path.clone())],
            FileTooltipPlacement::Sidebar,
            window,
            cx,
        );
        let generation = self.file_tooltip_generation;
        let storage = self.vault.storage.clone();
        let relative = VaultRelativePath(row.path.clone().into());
        let terms = row.terms.to_vec();
        let range_hint = row.range_hint.clone();
        let read = cx.background_spawn(async move {
            let loaded =
                inkvault_core::document::load_note_from_storage(storage.as_ref(), &relative)
                    .ok()?;
            search_preview_excerpt(&loaded.decoded.text, &terms, range_hint)
        });
        cx.spawn(async move |this, cx| {
            let Some((text, highlights)) = read.await else {
                return;
            };
            let _ = this.update(cx, move |workspace, cx| {
                workspace.attach_file_tooltip_preview(
                    generation,
                    FileTooltipPreview {
                        text: SharedString::from(text),
                        highlights,
                    },
                    cx,
                );
            });
        })
        .detach();
    }

    pub(super) fn render_file_tooltip_overlay(&self, window: &mut Window) -> gpui::Div {
        let Some(tooltip) = self.file_tooltip_overlay.as_ref() else {
            return div();
        };

        // GPUI's stock tooltip is pointer-anchored and only edge-flips, so file rows use a
        // tiny workspace-owned overlay instead. Sidebar tooltips prefer the empty area immediately
        // to the right of the sidebar; breadcrumbs prefer the row below. Only when that placement
        // cannot fit do we fall back above/right, which keeps the hovered filename unobscured.
        let viewport = window.viewport_size();
        let viewport_width = f32::from(viewport.width);
        let viewport_height = f32::from(viewport.height);
        let zoom = self.app.settings.ui_zoom;
        let gap = 8.0 * zoom;
        let row_clearance = TREE_ROW_HEIGHT * zoom + gap;
        let tooltip_width = 26.0 * BASE_REM_SIZE * zoom;
        // This is deliberately a conservative placement estimate, not a clipping height. The card
        // itself remains content-sized, while bottom-edge rows choose the above/right fallback.
        let preview_lines = tooltip.preview.as_ref().map_or(0, |preview| {
            preview
                .text
                .split('\n')
                .map(|line| {
                    line.chars()
                        .count()
                        .div_ceil(TOOLTIP_PREVIEW_LINE_CHARS)
                        .max(1)
                })
                .sum::<usize>()
        });
        let estimated_height =
            ((104.0 + tooltip.details.len() as f32 * 34.0 + preview_lines as f32 * 18.0) * zoom)
                .min((viewport_height - gap * 2.0).max(40.0));
        let anchor_x = f32::from(tooltip.anchor.x);
        let anchor_y = f32::from(tooltip.anchor.y);
        let max_x = (viewport_width - tooltip_width - gap).max(gap);
        let max_y = (viewport_height - estimated_height - gap).max(gap);
        let clamp_x = |value: f32| value.clamp(gap, max_x);
        let clamp_y = |value: f32| value.clamp(gap, max_y);

        let (left, top) = match tooltip.placement {
            FileTooltipPlacement::Sidebar => {
                let sidebar_right = self.app.settings.sidebar_width * self.app.settings.ui_zoom;
                if sidebar_right + gap + tooltip_width <= viewport_width - gap {
                    (sidebar_right + gap, clamp_y(anchor_y - gap))
                } else if anchor_y + row_clearance + estimated_height <= viewport_height - gap {
                    (clamp_x(anchor_x + gap), anchor_y + row_clearance)
                } else {
                    (
                        clamp_x(anchor_x + gap),
                        clamp_y(anchor_y - row_clearance - estimated_height),
                    )
                }
            }
            FileTooltipPlacement::Breadcrumb => {
                if anchor_y + row_clearance + estimated_height <= viewport_height - gap {
                    (clamp_x(anchor_x), anchor_y + row_clearance)
                } else if anchor_x + gap + tooltip_width <= viewport_width - gap {
                    (anchor_x + gap, clamp_y(anchor_y - gap))
                } else {
                    (
                        clamp_x(anchor_x),
                        clamp_y(anchor_y - row_clearance - estimated_height),
                    )
                }
            }
        };

        let mut card = div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(rems(26.0))
            .max_w(rems(26.0))
            .px_3()
            .py_2()
            .rounded_sm()
            .bg(BG_TAB)
            .border_1()
            .border_color(BORDER)
            .shadow_sm()
            .flex()
            .flex_col()
            .items_start()
            .gap_1()
            .text_size(px(11.0 * zoom))
            .text_color(TEXT_CHROME)
            .child(
                div()
                    .max_w(rems(24.0))
                    .whitespace_normal()
                    .child(tooltip.headline.clone()),
            );
        for detail in tooltip.details.iter().cloned() {
            card = card.child(
                div()
                    .max_w(rems(24.0))
                    .whitespace_normal()
                    .text_color(TEXT_MUTED)
                    .child(detail),
            );
        }
        if let Some(preview) = tooltip.preview.as_ref() {
            // Wrapped, unlike the details above: a preview is a passage of prose, and the whole point
            // of the card is to show the reader the sentence the match lives in. The explicit
            // newlines the excerpt preserved become line breaks because the text is not collapsed.
            card = card.child(
                div()
                    .max_w(rems(24.0))
                    .whitespace_normal()
                    .text_color(TEXT_MUTED)
                    .child(StyledText::new(preview.text.clone()).with_highlights(
                        preview.highlights.iter().cloned().map(|range| {
                            (
                                range,
                                HighlightStyle {
                                    color: Some(Hsla::from(TEXT)),
                                    background_color: Some(Hsla::from(SEARCH_MATCH_BG)),
                                    ..Default::default()
                                },
                            )
                        }),
                    )),
            );
        }
        card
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
            self.show_notice(tr(
                "Waiting for the current Temporary mirror write before discarding…",
            ));
            cx.notify();
            return;
        }
        self.remove_external_entry_now(&prompt.relative_path, true);
        cx.notify();
    }

    pub(super) fn render_context_menu(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(menu) = self.context_menu.clone() else {
            return div().id("context-menu-empty");
        };
        let ui_font_size = self.app.settings.ui_font_size * self.app.settings.ui_zoom;
        let can_reveal_native_path =
            self.vault.storage.capabilities().can_reveal_path || self.external_workspace.is_some();
        let item_base = |id: &'static str| {
            div()
                .id(id)
                .h(rems(CONTEXT_MENU_ROW_HEIGHT / 16.0))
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
            .w(rems(232.0 / 16.0))
            .p_1()
            .rounded_md()
            .bg(BG_TAB)
            .occlude()
            .border_1()
            .border_color(BORDER)
            .shadow_lg();
        // The panel is placed by gpui's own **anchored** element, which measures it during prepaint and
        // keeps it inside the window — flipping it above the pointer when there is no room below, the
        // way a native menu does (iteration 98, item 3).
        //
        // It used to be placed by a `clamp` against a **height estimate written per menu arm**, and
        // that constant is the defect the reader photographed: the tree menu gained two rows in this
        // same iteration and the estimate did not, so the panel was clamped as if it were 68 px
        // shorter than it is and its last row was cut off by the window edge. A measured answer
        // cannot go stale; a number next to a row count can, and did.
        let zoom = self.app.settings.ui_zoom;
        let anchor_position = match &menu.target {
            // The document ellipsis lives inside the fixed top command bar, so its menu hangs from the
            // bar's bottom edge — with its *right* edge under the button, because the button is at the
            // end of the bar and a left-anchored menu would run off the window.
            ContextMenuTarget::Document => anchored().anchor(Anchor::TopRight).position(point(
                menu.position.x + px(30.0 * zoom),
                px((NORMAL_TOPBAR_HEIGHT + EDITOR_TOOLBAR_CONTROL_GAP) * zoom),
            )),
            _ => anchored().position(menu.position),
        };
        // The one case an anchor cannot fix: a panel taller than the window. Capping it at the viewport
        // keeps the last row reachable by scrolling instead of painting it outside the frame, which is
        // what the reader photographed — no placement rule can put a too-tall panel inside a too-short
        // window.
        let tallest = (f32::from(window.viewport_size().height) - 16.0 * zoom).max(120.0 * zoom);
        panel = panel.max_h(px(tallest)).overflow_y_scroll();

        // Shared by the Document arm and the Tab arm: a row whose leading slot either holds a check
        // glyph or stays empty, so the labels line up whether or not the row is the checked one.
        // Defined here rather than beside `item_base` so the menu's geometry stays one screenful.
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
        // The same row with its check on the *trailing* edge (iteration 73, item 8). The tab menu's
        // Lock row uses this so the label keeps the panel's left margin whether or not the row is
        // checked — with a leading slot the tick is a fixed-width box that pushes every other label
        // right, which the reader asked us to stop doing.
        let checked_row_trailing = |id: &'static str, label: &'static str, checked: bool| {
            item_base(id)
                .gap_2()
                .child(div().flex_1().min_w(rems(0.0 / 16.0)).child(label))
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
        };

        match menu.target {
            ContextMenuTarget::Editor => {
                // A misspelled word under the pointer puts its corrections at the very top: fixing
                // the word is why the menu was opened, and burying it under Cut/Copy/Paste would
                // make the shortest path the longest one.
                //
                // The block hangs on "this word was flagged", not on "there is a correction for it".
                // A word the platform flags but cannot correct is the one a reader most wants to
                // claim, and it is the case the "Add to dictionary" row exists for; gating the
                // block on a non-empty correction list is what used to leave that word with no
                // menu entry at all.
                //
                // Both the corrections and the flagged-ness are resolved when the menu opens, so
                // the block is exactly the rows below or nothing at all — there is no state in
                // which the menu has to paint a row and then take it away.
                if let Some(spelling) = menu.spelling.as_ref() {
                    for (slot, suggestion) in CONTEXT_MENU_SPELLING_ROW_IDS
                        .into_iter()
                        .zip(spelling.suggestions.iter())
                    {
                        let replacement = suggestion.clone();
                        panel = panel.child(item_base(slot).child(replacement.clone()).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.apply_context_menu_spelling(&replacement, cx);
                                cx.notify();
                            }),
                        ));
                    }
                    panel = panel
                        .child(
                            item_base(CONTEXT_MENU_ADD_TO_DICTIONARY_ID)
                                .child(tr("Add to Dictionary"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.add_context_menu_word_to_dictionary(cx);
                                    cx.notify();
                                })),
                        )
                        .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER));
                }
                panel = panel
                    .child(
                        item_base("context-cut")
                            .child(tr("Cut"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.cut_editor_selection(cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        item_base("context-copy")
                            .child(tr("Copy"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.copy_editor_selection(cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        item_base("context-paste")
                            .child(tr("Paste"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.paste_editor_clipboard(cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        item_base("context-paste-plain-text")
                            .child(tr("Paste as Plain Text"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.paste_editor_clipboard_literal(cx);
                                cx.notify();
                            })),
                    )
                    .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                    .child(
                        item_base("context-select-all")
                            .child(tr("Select All"))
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
                let read_only_checked = self.app.settings.read_only_mode;
                panel = panel
                    .child(
                        checked_row(
                            "context-document-reading",
                            tr("Reading mode"),
                            reading_checked,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.toggle_reading_mode(cx);
                        })),
                    )
                    .child(
                        checked_row("context-document-source", tr("Show source"), source_checked)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.toggle_show_markdown_source(cx);
                            })),
                    )
                    // Read-only sits with the two presentation toggles because it is offered in the same
                    // place and read the same way, not because it is one of them: it changes what the
                    // editor will accept, and leaves what it draws alone.
                    .child(
                        checked_row(
                            "context-document-read-only",
                            tr("Read-only"),
                            read_only_checked,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.context_menu = None;
                            this.toggle_read_only_mode(cx);
                        })),
                    )
                    .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                    .child(
                        item_base("context-document-find")
                            .gap_2()
                            .child(div().w(rems(1.0)).flex_none())
                            .child(tr("Find…"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                this.open_find_in_file(cx);
                                cx.notify();
                            })),
                    );
                // The shell-profile section (ADR-0094).
                //
                // It lives in this menu rather than in a menu of its own because this is the menu a
                // minimal shell *keeps*: with the vault selector and the sidebar action strip gone,
                // the `⋯` is the only pointer route to Settings and the only pointer route out of a
                // profile. That is why the control that opens this menu is enabled even with no
                // document and an empty vault — the rows below are global, and the way out must not
                // depend on having a file open.
                panel = panel.child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER));
                for profile in ShellProfile::ALL {
                    panel = panel.child(
                        item_base(profile_menu_row_id(profile))
                            .gap_2()
                            .child(
                                div()
                                    .w(rems(1.0))
                                    .flex_none()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .when(self.shell().profile == profile, |slot| {
                                        slot.child(icons::icon(icons::CHECK, 14.0, TEXT_CHROME))
                                    }),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(rems(0.0 / 16.0))
                                    .child(profile_menu_row_label(profile)),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .text_color(TEXT_MUTED)
                                    .text_size(scaled_ui_text_px(ui_font_size, 11.0))
                                    .child(profile_menu_row_hint(profile)),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.context_menu = None;
                                let _ = this.select_profile(profile, cx);
                            })),
                    );
                }
                panel = panel
                    .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                    // Lock is offered only where it means something (handbook §11.4). The row is
                    // drawn for an encrypted vault; a plain folder has no container to release, so
                    // the command is not part of that menu rather than being disabled in it. The
                    // action it dispatches is the same `LockVault` the application menu carries.
                    .when(self.is_encrypted(), |menu| {
                        menu.child(
                            item_base("context-document-lock-vault")
                                .gap_2()
                                .child(div().w(rems(1.0)).flex_none())
                                .child(tr("Lock Vault"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.context_menu = None;
                                    this.lock_vault(window, cx);
                                })),
                        )
                    })
                    .child(
                        item_base("context-document-settings")
                            .gap_2()
                            .child(div().w(rems(1.0)).flex_none())
                            .child(tr("Settings…"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.context_menu = None;
                                this.open_settings(window, cx);
                            })),
                    );
                if self.shell_is_profiled() {
                    panel = panel.child(
                        item_base("context-document-exit-profile")
                            .gap_2()
                            .child(div().w(rems(1.0)).flex_none())
                            .child(tr("Exit profile"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.context_menu = None;
                                let _ = this.exit_profile(cx);
                            })),
                    );
                }
                if let Some(file_id) = self.vault.active_file() {
                    panel = panel
                        .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                        .child(
                            item_base("context-document-delete")
                                .gap_2()
                                .text_color(ERROR)
                                .child(div().w(rems(1.0)).flex_none())
                                .child(tr("Delete file"))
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
            ContextMenuTarget::Tab(tab_id) => {
                let locked = self.vault.tab_is_locked(tab_id);
                // The colour label, in exactly the shape the file menu uses: a "Label" caption, a
                // cross that clears it, then the fixed swatch row. One shared swatch set and one
                // shared colour table, so a reader picks the same colour from the same place whether
                // they are labelling a file or a tab -- and a tab can wear a colour the file list
                // does not have to be involved in at all.
                let current_color = self.vault.tab_color(tab_id);
                let mut label_picker = div()
                    .id("context-tab-label-picker")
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
                            .child(tr("Label")),
                    )
                    .child(
                        div()
                            .id("context-tab-label-clear")
                            .size(rems(18.0 / 16.0))
                            .flex_none()
                            .rounded_full()
                            .border_1()
                            .border_color(if current_color.is_none() {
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
                                this.context_menu = None;
                                this.set_tab_color(tab_id, None, cx);
                            }))
                            .child(div().w(rems(8.0 / 16.0)).h(rems(1.0 / 16.0)).bg(TEXT_MUTED)),
                    );
                for color in TREE_LABEL_OPTIONS {
                    let selected = current_color == Some(color);
                    label_picker = label_picker.child(
                        div()
                            .id(SharedString::from(format!(
                                "context-tab-label-{}-{color:?}",
                                tab_id.0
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
                                this.context_menu = None;
                                this.set_tab_color(tab_id, Some(color), cx);
                            })),
                    );
                }
                panel = panel
                    .child(label_picker)
                    .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER));
                // The tab's file in the system file manager. A tab is a *view* of a file, so the one
                // verb that belongs to the file rather than to the tab belongs here too -- and it is
                // the same verb, through the same helper, as the file list's row and the vault
                // manager's row, so a managed mirror reveals its original path from all three.
                //
                // Iteration 73, item 8, fixed the order to labels → Reveal → Lock → Close, and
                // dropped the two Move rows entirely: reordering is now a drag on the strip, so a
                // pair of menu rows that nudged a tab one slot at a time was a second, worse way to
                // do the same thing. The row stays visible and dims when the tab shows no file, so
                // the menu keeps a stable shape.
                let tab_file = self
                    .vault
                    .tabs
                    .iter()
                    .find(|tab| tab.id == tab_id)
                    .and_then(|tab| tab.current_file());
                panel = panel
                    .child(
                        item_base("context-tab-reveal")
                            .child(tr("Reveal in File Manager"))
                            .when(tab_file.is_none() || !can_reveal_native_path, |row| {
                                row.opacity(0.4)
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if can_reveal_native_path && let Some(file_id) = tab_file {
                                    this.reveal_in_file_manager(file_id, cx);
                                }
                                this.context_menu = None;
                                cx.notify();
                            })),
                    )
                    // The tab's own path, for the same reason the tree row offers it: the note's
                    // location inside the vault is what another note, a terminal or a bug report
                    // needs. A tab that shows no file dims the row instead of hiding it (item 5).
                    .child(
                        item_base("context-tab-copy-relative-path")
                            .child(tr("Copy relative path"))
                            .when(tab_file.is_none(), |row| row.opacity(0.4))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(file_id) = tab_file {
                                    this.copy_tree_relative_path(file_id, cx);
                                }
                                this.context_menu = None;
                                cx.notify();
                            })),
                    )
                    .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                    .child(
                        checked_row_trailing(
                            "context-tab-lock",
                            // The row carries a checkmark, so the label names the *state* the tab is
                            // in rather than the action a click would take. "Unlock"/"Lock" read as
                            // commands next to a tick that already says which one is true.
                            if locked { tr("Locked") } else { tr("Unlocked") },
                            locked,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.context_menu = None;
                            this.toggle_tab_lock(tab_id, cx);
                        })),
                    )
                    .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                    .child(
                        item_base("context-tab-close")
                            .child(tr("Close"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.context_menu = None;
                                this.request_close_tab(tab_id, cx);
                            })),
                    )
                    .child(
                        item_base("context-tab-close-right")
                            .child(tr("Close to the Right"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.context_menu = None;
                                this.request_close_tabs_to_the_right(tab_id, cx);
                            })),
                    )
                    .child(
                        item_base("context-tab-close-others")
                            .child(tr("Close Others"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.context_menu = None;
                                this.request_close_other_tabs(tab_id, cx);
                            })),
                    );
            }
            ContextMenuTarget::GitChange(path) => {
                let path = path.clone();
                panel = panel.child(
                    item_base("context-git-change-copy-path")
                        .child(tr("Copy relative path"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.copy_git_change_relative_path(path.clone(), cx);
                            cx.notify();
                        })),
                );
            }
            ContextMenuTarget::GitHistory(oid) => {
                let oid = oid.clone();
                panel = panel.child(
                    item_base("context-git-history-copy-hash")
                        .child(tr("Copy commit hash"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.copy_git_commit_hash(oid.clone(), cx);
                            cx.notify();
                        })),
                );
            }
            ContextMenuTarget::SidebarSort(view) => {
                let current = match view {
                    SidebarFileView::Tree => self.vault.tree_sort,
                    SidebarFileView::Flat => self.vault.flat_file_sort,
                };
                let checked = |mode: TreeSortMode, label: &'static str| {
                    if current == mode {
                        format!("✓ {label}")
                    } else {
                        format!("  {label}")
                    }
                };
                panel = panel
                    .child(
                        item_base("context-sort-name-asc")
                            .child(checked(TreeSortMode::NameAscending, "Name · A → Z"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_sidebar_sort(view, TreeSortMode::NameAscending);
                                cx.notify();
                            })),
                    )
                    .child(
                        item_base("context-sort-name-desc")
                            .child(checked(TreeSortMode::NameDescending, "Name · Z → A"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_sidebar_sort(view, TreeSortMode::NameDescending);
                                cx.notify();
                            })),
                    )
                    .child(
                        item_base("context-sort-modified-newest")
                            .child(checked(
                                TreeSortMode::ModifiedNewest,
                                tr("Modified · newest"),
                            ))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_sidebar_sort(view, TreeSortMode::ModifiedNewest);
                                cx.notify();
                            })),
                    )
                    .child(
                        item_base("context-sort-modified-oldest")
                            .child(checked(
                                TreeSortMode::ModifiedOldest,
                                tr("Modified · oldest"),
                            ))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_sidebar_sort(view, TreeSortMode::ModifiedOldest);
                                cx.notify();
                            })),
                    )
                    .child(
                        item_base("context-sort-created-newest")
                            .child(checked(TreeSortMode::CreatedNewest, tr("Created · newest")))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_sidebar_sort(view, TreeSortMode::CreatedNewest);
                                cx.notify();
                            })),
                    )
                    .child(
                        item_base("context-sort-created-oldest")
                            .child(checked(TreeSortMode::CreatedOldest, tr("Created · oldest")))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_sidebar_sort(view, TreeSortMode::CreatedOldest);
                                cx.notify();
                            })),
                    )
                    .child(
                        item_base("context-sort-manual")
                            .child(checked(TreeSortMode::Manual, tr("Manual")))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_sidebar_sort(view, TreeSortMode::Manual);
                                cx.notify();
                            })),
                    );
            }
            ContextMenuTarget::Tree(file_id, view) => {
                let create_parent = self.context_create_parent(file_id);
                let note_parent = create_parent.clone();
                let folder_parent = create_parent;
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
                            .child(tr("Label")),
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
                if is_markdown && self.shell().tabs_visible {
                    panel = panel
                        .child(
                            item_base("context-open-new-tab")
                                .child(tr("Open in New Tab"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.search.pending_jump = None;
                                    this.navigate_to_file(file_id, NavigationDisposition::NewTab);
                                    cx.notify();
                                })),
                        )
                        .child(
                            item_base("context-open-in-split")
                                .child(tr("Open in Split"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_file_in_split(file_id, cx);
                                })),
                        )
                        .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER));
                }
                // The two rows a reader asks for while looking at a file and thinking about the note
                // they are writing (iteration 98, items 2 and 3): drop the file into the caret, or take
                // its path away. They sit together above the create/rename group because they are the
                // same kind of act — reaching from the tree into the note — and they are withheld for a
                // folder, which is neither insertable nor a link target.
                let is_file = self
                    .vault
                    .tree
                    .node(file_id)
                    .is_some_and(|node| !matches!(node.kind, VaultNodeKind::Folder));
                if is_file {
                    panel = panel.child(
                        item_base("context-insert-into-note")
                            .child(tr("Insert into current file"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.insert_tree_node_into_active_note(file_id, cx);
                                cx.notify();
                            })),
                    );
                }
                // The path belongs to a folder as much as to a file: the reader copies a folder's
                // relative path to paste it into a note, a terminal or another tool. The insert row
                // above stays file-only because a folder is not linkable (item 6).
                panel = panel
                    .child(
                        item_base("context-copy-relative-path")
                            .child(tr("Copy relative path"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.copy_tree_relative_path(file_id, cx);
                                cx.notify();
                            })),
                    )
                    .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER));
                // `.gitignore` is a repository rule, so the row exists only while the vault has a
                // repository. Exactly **one** row is offered, chosen from the invisible per-path
                // state loaded from `.gitignore`: Add when no rule names the path, Remove when one
                // does. Two rows left the reader unable to tell which state the file was in and
                // made one of them always a no-op.
                let ignore_path = if self.external_workspace.is_none()
                    && matches!(self.git.repo_state, GitRepoState::Ready)
                {
                    self.vault
                        .tree
                        .node(file_id)
                        .map(|node| node.relative_path.clone())
                } else {
                    None
                };
                if let Some(path) = ignore_path {
                    if self.tree_path_is_ignored(&path) {
                        panel = panel.child(
                            item_base("context-remove-gitignore")
                                .child(tr("Remove from .gitignore"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.set_tree_path_ignored(path.clone(), false, cx);
                                })),
                        );
                    } else {
                        panel = panel.child(
                            item_base("context-add-gitignore")
                                .child(tr("Add to .gitignore"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.set_tree_path_ignored(path.clone(), true, cx);
                                })),
                        );
                    }
                    panel = panel.child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER));
                }
                panel = panel.child(
                    item_base("context-new-note")
                        .child(tr("New Note"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.context_menu = None;
                            this.vault.selected_node = Some(file_id);
                            this.spawn_create_with_parent(false, note_parent.clone());
                            this.show_notice(tr("Creating note…"));
                            cx.notify();
                        })),
                );
                // A managed mirror is named by an opaque, identity-bearing path, so a folder it lives
                // in and its own name are not the reader's to change: New Folder, Rename, Move and
                // Trash would each rewrite that identity (ADR-0010). They are withheld in the
                // managed Temporary-files workspace; the mirror is closed through the row's own
                // status cross, which runs the export-or-discard transaction. New Note stays, because
                // a new unsourced mirror is deliberately allowed there.
                if self.external_workspace.is_none() {
                    panel =
                        panel
                            .child(
                                item_base("context-new-folder")
                                    .child(tr("New Folder"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.context_menu = None;
                                        this.vault.selected_node = Some(file_id);
                                        this.spawn_create_with_parent(true, folder_parent.clone());
                                        this.show_notice(tr("Creating folder…"));
                                        cx.notify();
                                    })),
                            )
                            .child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER))
                            .child(item_base("context-rename").child(tr("Rename")).on_click(
                                cx.listener(move |this, _, window, cx| {
                                    this.context_menu = None;
                                    let surface = match view {
                                        SidebarFileView::Tree => RenameSurface::Tree,
                                        SidebarFileView::Flat => RenameSurface::Flat,
                                    };
                                    this.begin_rename_on(file_id, surface);
                                    window.focus(&this.focus_handle, cx);
                                    cx.notify();
                                }),
                            ))
                            .child(item_base("context-move").child(tr("Move…")).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.context_menu = None;
                                    this.begin_move(file_id, cx);
                                    cx.notify();
                                }),
                            ))
                            .child(
                                item_base("context-trash")
                                    .child(tr("Move to Trash"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.context_menu = None;
                                        this.begin_trash(file_id);
                                        cx.notify();
                                    })),
                            );
                }
                panel = panel.child(div().h(rems(1.0 / 16.0)).my_1().bg(BORDER));
                if can_reveal_native_path {
                    panel = panel.child(
                        item_base("context-reveal")
                            .child(tr("Reveal in File Manager"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.reveal_in_file_manager(file_id, cx);
                                cx.notify();
                            })),
                    );
                }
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
            // The panel is the anchored element's child, so gpui measures it and decides the side —
            // below the pointer when it fits, above it when it does not, and never outside the window.
            .child(anchor_position.child(panel))
    }

    pub(super) fn render_external_close_prompt(
        &self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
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
            // The margin belongs to the overlay, so the card's `max_h_full` below is a height that
            // already leaves the window edges clear.
            .p_6()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(rems(520.0 / 16.0))
                    .max_w(rems(520.0 / 16.0))
                    // A short window used to push the three buttons past the card's bottom edge: the
                    // card had no height cap, so the layout squeezed it and the button row painted
                    // outside its own background. The card is now capped by the overlay and the
                    // *body* is the part that gives way, with the header and the buttons pinned; the
                    // clip is the backstop that makes an escape impossible even if a future child
                    // forgets its own sizing.
                    .max_h_full()
                    .overflow_hidden()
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
                            .child(tr_args(
                                "Save changes to {name}?",
                                &[("name", &display_name)],
                            )),
                    )
                    .child(
                        div()
                            .id("external-close-body")
                            .flex_1()
                            .min_h(rems(0.0 / 16.0))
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
                                        "Save writes the current Temporary mirror to its external source. If no source exists yet, InkVault will ask where to save it. Don’t Save removes only the managed mirror; Cancel keeps everything open.",
                                    ),
                            )
                            .when(waiting, |body| {
                                body.child(
                                    div()
                                        .text_size(ui_text_px(&self.app.settings, 11.0))
                                        .text_color(TEXT_MUTED)
                                        .child(tr("Finishing the local mirror/save operation…")),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex_none()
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
                                    .child(tr("Cancel")),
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
                                    .child(tr("Don’t Save")),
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
                                    .child(tr("Save")),
                            ),
                    ),
            )
    }

    pub(super) fn render_notice(&self) -> gpui::Div {
        let Some(notice) = &self.app.notice else {
            return div();
        };
        div()
            .absolute()
            .right(rems(18.0 / 16.0))
            .bottom(rems(self.status_bar_inset(18.0) / 16.0))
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

    /// Open the fullscreen viewer on one already-decoded picture (iteration 97, item 7c).
    ///
    /// The frame and its dimensions arrive together because both come from the same decode: a
    /// viewer that measured the picture again would be a second answer to "how big is it", and one
    /// that took only the frame could not fit it to the window without unwrapping the frame's own
    /// descriptor on the paint path.
    pub(super) fn open_image_viewer(
        &mut self,
        image: Arc<RenderImage>,
        width: u32,
        height: u32,
        label: String,
        cx: &mut Context<Self>,
    ) {
        self.image_viewer = Some(ImageViewer {
            image,
            width,
            height,
            label,
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            drag: None,
            backdrop_pressed: false,
        });
        cx.notify();
    }

    pub(super) fn close_image_viewer(&mut self, cx: &mut Context<Self>) {
        if self.image_viewer.take().is_some() {
            cx.notify();
        }
    }

    /// Multiply the lightbox zoom, clamped to a range that stays legible and useful.
    ///
    /// The zoom is relative to the fit-to-window scale: 1.0 is the whole picture fitted inside
    /// the frame, wheel-up enlarges it, wheel-down shrinks it, and the buttons in the corner
    /// repeat the same step for a reader without a wheel (iteration 128, item 9).
    pub(super) fn zoom_image_viewer(&mut self, factor: f32, cx: &mut Context<Self>) {
        let Some(viewer) = self.image_viewer.as_mut() else {
            return;
        };
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        viewer.zoom = next_image_viewer_zoom(viewer.zoom, factor);
        if viewer.zoom <= 1.0 {
            viewer.pan_x = 0.0;
            viewer.pan_y = 0.0;
        }
        cx.notify();
    }

    pub(super) fn reset_image_viewer_zoom(&mut self, cx: &mut Context<Self>) {
        let Some(viewer) = self.image_viewer.as_mut() else {
            return;
        };
        let changed = (viewer.zoom - 1.0).abs() > f32::EPSILON
            || viewer.pan_x != 0.0
            || viewer.pan_y != 0.0
            || viewer.drag.is_some();
        if changed {
            viewer.zoom = 1.0;
            viewer.pan_x = 0.0;
            viewer.pan_y = 0.0;
            viewer.drag = None;
            cx.notify();
        }
    }

    /// Start a pan gesture on the picture. `can_pan` is false while the whole picture fits in
    /// the viewport, so a press then stays a plain click instead of showing a closed hand.
    pub(super) fn begin_image_viewer_pan(
        &mut self,
        x: f32,
        y: f32,
        can_pan: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(viewer) = self.image_viewer.as_mut() else {
            return;
        };
        viewer.backdrop_pressed = false;
        if !can_pan || !x.is_finite() || !y.is_finite() {
            return;
        }
        viewer.drag = Some((x, y));
        cx.notify();
    }

    /// Move the zoomed picture with the pointer, keeping its edges inside the viewport margin.
    pub(super) fn update_image_viewer_pan(
        &mut self,
        x: f32,
        y: f32,
        max_pan_x: f32,
        max_pan_y: f32,
        cx: &mut Context<Self>,
    ) {
        let Some(viewer) = self.image_viewer.as_mut() else {
            return;
        };
        let Some((last_x, last_y)) = viewer.drag else {
            return;
        };
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        viewer.drag = Some((x, y));
        let dx = x - last_x;
        let dy = y - last_y;
        if dx == 0.0 && dy == 0.0 {
            return;
        }
        viewer.pan_x = clamp_image_viewer_pan(viewer.pan_x + dx, max_pan_x);
        viewer.pan_y = clamp_image_viewer_pan(viewer.pan_y + dy, max_pan_y);
        cx.notify();
    }

    pub(super) fn end_image_viewer_pan(&mut self, cx: &mut Context<Self>) {
        let Some(viewer) = self.image_viewer.as_mut() else {
            return;
        };
        if viewer.drag.take().is_some() {
            cx.notify();
        }
    }

    /// Pin or unpin the source strip of one image row.
    ///
    /// A toggle rather than a set: the reader asked for "temporarily show the source above this
    /// picture", and a second pinned row would answer a question nobody asked. Keyed by block
    /// because a block index is what the row renderer knows; the document is part of the key
    /// because the same index means a different line in another note.
    pub(super) fn toggle_image_source_pin(
        &mut self,
        document: DocumentId,
        block: usize,
        cx: &mut Context<Self>,
    ) {
        let key = (document, block);
        self.image_source_pin = (self.image_source_pin != Some(key)).then_some(key);
        cx.notify();
    }

    /// The fullscreen image viewer, or an empty element when none is open.
    ///
    /// The backdrop is the dismiss target: a press anywhere outside the picture closes the viewer,
    /// which is what every lightbox does and what makes `Escape` a convenience rather than the only
    /// way out. The picture itself stops the propagation, so a press on the picture is not a press
    /// outside it.
    pub(super) fn render_image_viewer(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(viewer) = self.image_viewer.as_ref() else {
            return div().id("image-viewer-empty");
        };
        let zoom = self.app.settings.ui_zoom;
        let viewport = window.viewport_size();
        // The margin is what makes the picture read as *inside* a frame rather than as a background
        // that happens to have edges: a picture touching the window edge looks like a wallpaper.
        let margin = 32.0 * zoom;
        let available_width = (f32::from(viewport.width) - 2.0 * margin).max(64.0);
        let available_height = (f32::from(viewport.height) - 2.0 * margin).max(64.0);
        let natural_width = viewer.width.max(1) as f32;
        let natural_height = viewer.height.max(1) as f32;
        // Fit, never enlarge. A 32 px icon blown up to fill a 4K window is a blur with a caption;
        // the reason to open the viewer is a picture the column's ceiling made too small, and that
        // picture is larger than the ceiling, not smaller than the window. The reader's own zoom
        // multiplies this fit scale, so wheel-up can enlarge past 1:1 and wheel-down can shrink
        // below the fit (iteration 128, item 9).
        let fit_scale = (available_width / natural_width)
            .min(available_height / natural_height)
            .min(1.0)
            .clamp(0.01, 1.0);
        let scale = (fit_scale * viewer.zoom).clamp(0.001, 64.0);
        let display_width = (natural_width * scale).max(1.0);
        let display_height = (natural_height * scale).max(1.0);
        let image = viewer.image.clone();
        let label = viewer.label.clone();
        let zoom_percent = viewer.zoom * 100.0;
        // The picture may pan only along axes that overflow the fitted viewport; the offset is the
        // distance from centre, bounded by half the overflow so an edge stops at the frame margin.
        let max_pan_x = ((display_width - available_width) * 0.5).max(0.0);
        let max_pan_y = ((display_height - available_height) * 0.5).max(0.0);
        let can_pan = max_pan_x > 0.0 || max_pan_y > 0.0;
        let pan_x = clamp_image_viewer_pan(viewer.pan_x, max_pan_x);
        let pan_y = clamp_image_viewer_pan(viewer.pan_y, max_pan_y);
        let dragging = viewer.drag.is_some();
        let picture_cursor = if dragging {
            CursorStyle::ClosedHand
        } else if can_pan {
            CursorStyle::OpenHand
        } else {
            CursorStyle::Arrow
        };
        if let Some(viewer) = self.image_viewer.as_mut() {
            viewer.pan_x = pan_x;
            viewer.pan_y = pan_y;
        }
        div()
            .id("image-viewer")
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            .cursor(if dragging {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::Arrow
            })
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .bg(Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.86,
            })
            .occlude()
            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                if this
                    .image_viewer
                    .as_ref()
                    .is_some_and(|viewer| viewer.backdrop_pressed)
                {
                    this.close_image_viewer(cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if let Some(viewer) = this.image_viewer.as_mut() {
                        viewer.backdrop_pressed = true;
                    }
                    cx.stop_propagation();
                }),
            )
            .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                if this
                    .image_viewer
                    .as_ref()
                    .is_some_and(|viewer| viewer.drag.is_some())
                {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.update_image_viewer_pan(
                            f32::from(event.position.x),
                            f32::from(event.position.y),
                            max_pan_x,
                            max_pan_y,
                            cx,
                        );
                        cx.stop_propagation();
                    } else {
                        this.end_image_viewer_pan(cx);
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.end_image_viewer_pan(cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.end_image_viewer_pan(cx)),
            )
            .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _, cx| {
                let delta = event.delta.pixel_delta(px(IMAGE_VIEWER_WHEEL_LINE_PX));
                let y = f32::from(delta.y);
                if y.abs() > 0.0 {
                    this.zoom_image_viewer((y * IMAGE_VIEWER_WHEEL_SENSITIVITY).exp(), cx);
                }
                // The editor below must not scroll while the reader is zooming the lightbox.
                cx.stop_propagation();
            }))
            .child(
                div()
                    .id("image-viewer-picture")
                    .relative()
                    .left(px(pan_x))
                    .top(px(pan_y))
                    .cursor(picture_cursor)
                    .rounded_md()
                    .overflow_hidden()
                    .shadow_lg()
                    // A press on the picture is not a press outside it. Without this the viewer
                    // would close on the one surface the reader opened it to look at.
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            this.begin_image_viewer_pan(
                                f32::from(event.position.x),
                                f32::from(event.position.y),
                                can_pan,
                                cx,
                            );
                            cx.stop_propagation();
                        }),
                    )
                    .on_click(|_, _, app| app.stop_propagation())
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                let _ = window.paint_image(
                                    bounds,
                                    bounds,
                                    Default::default(),
                                    image.clone(),
                                    0,
                                    false,
                                );
                            },
                        )
                        .w(px(display_width))
                        .h(px(display_height)),
                    ),
            )
            .when(!label.is_empty(), |viewer| {
                viewer.child(
                    div()
                        .max_w(px(available_width))
                        .text_size(ui_text_px(&self.app.settings, 12.0))
                        .text_color(TEXT_MUTED)
                        .child(label),
                )
            })
            .child(
                div()
                    .id("image-viewer-zoom-controls")
                    .absolute()
                    .top(px(margin / 2.0))
                    .left(px(margin / 2.0))
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_1()
                    .py_1()
                    .rounded_md()
                    .bg(Rgba {
                        r: 0.05,
                        g: 0.05,
                        b: 0.06,
                        a: 0.72,
                    })
                    .border_1()
                    .border_color(BORDER)
                    .occlude()
                    .on_click(|_, _, app| app.stop_propagation())
                    .child(
                        div()
                            .id("image-viewer-zoom-out")
                            .size(rems(24.0 / 16.0))
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .tooltip(|_, app| {
                                app.new(|_| ControlTooltip {
                                    text: SharedString::from(tr("Zoom out")),
                                })
                                .into()
                            })
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                this.zoom_image_viewer(IMAGE_VIEWER_BUTTON_STEP, cx);
                                cx.stop_propagation();
                            }))
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.app.settings, 14.0))
                                    .text_color(TEXT)
                                    .child("−"),
                            ),
                    )
                    .child(
                        div()
                            .id("image-viewer-zoom-reset")
                            .px_2()
                            .h(rems(24.0 / 16.0))
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .tooltip(|_, app| {
                                app.new(|_| ControlTooltip {
                                    text: SharedString::from(tr("Reset zoom")),
                                })
                                .into()
                            })
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                this.reset_image_viewer_zoom(cx);
                                cx.stop_propagation();
                            }))
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.app.settings, 10.5))
                                    .text_color(TEXT_CHROME)
                                    .child(format!("{zoom_percent:.0}%")),
                            ),
                    )
                    .child(
                        div()
                            .id("image-viewer-zoom-in")
                            .size(rems(24.0 / 16.0))
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .tooltip(|_, app| {
                                app.new(|_| ControlTooltip {
                                    text: SharedString::from(tr("Zoom in")),
                                })
                                .into()
                            })
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                                this.zoom_image_viewer(1.0 / IMAGE_VIEWER_BUTTON_STEP, cx);
                                cx.stop_propagation();
                            }))
                            .child(
                                div()
                                    .text_size(ui_text_px(&self.app.settings, 14.0))
                                    .text_color(TEXT)
                                    .child("+"),
                            ),
                    ),
            )
            .child(
                div()
                    .id("image-viewer-close")
                    .absolute()
                    .top(px(margin / 2.0))
                    .right(px(margin / 2.0))
                    .size(rems(26.0 / 16.0))
                    .rounded_sm()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .tooltip(|_, app| {
                        app.new(|_| ControlTooltip {
                            text: SharedString::from(tr("Close image viewer")),
                        })
                        .into()
                    })
                    .on_click(
                        cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                            this.close_image_viewer(cx)
                        }),
                    )
                    .child(icons::icon(icons::CLOSE, 14.0, TEXT_CHROME)),
            )
    }
}

/// One open fullscreen image viewer (iteration 97, item 7c).
///
/// It carries the decoded frame rather than the target string on purpose — see
/// `WorkspaceWindow::image_viewer` — and the dimensions beside it so the fit-to-window scale is
/// arithmetic over numbers the decode already produced.
pub(super) struct ImageViewer {
    pub(super) image: Arc<RenderImage>,
    pub(super) width: u32,
    pub(super) height: u32,
    /// The alt text, or the target when the note gave no alt text. The viewer's one line of type.
    pub(super) label: String,
    /// User zoom relative to the fit-to-window scale (iteration 128, item 9).
    pub(super) zoom: f32,
    /// Offset from centred position in CSS pixels while the zoomed picture is panned. Positive x
    /// moves the picture right, positive y moves it down; clamped to half the viewport overflow.
    pub(super) pan_x: f32,
    pub(super) pan_y: f32,
    /// Last pointer position while the left button drags the picture; `None` between pan gestures.
    pub(super) drag: Option<(f32, f32)>,
    /// Whether the current press started on the dark backdrop. A press on the picture clears it,
    /// so dragging out of the picture and releasing on the backdrop does not close the viewer.
    pub(super) backdrop_pressed: bool,
}

/// Lightbox zoom bounds and input steps. 1.0 is fit-to-window; 0.1 lets a large diagram shrink
/// to a thumbnail, 8.0 lets a small detail fill a 4K screen.
const IMAGE_VIEWER_MIN_ZOOM: f32 = 0.1;
const IMAGE_VIEWER_MAX_ZOOM: f32 = 8.0;
/// Wheel zoom uses `exp(delta * 0.003)`, so one 20 px line step is about ±6%.
const IMAGE_VIEWER_WHEEL_LINE_PX: f32 = 20.0;
const IMAGE_VIEWER_WHEEL_SENSITIVITY: f32 = 0.003;
/// Each `+`/`−` button click changes the zoom by 20%.
const IMAGE_VIEWER_BUTTON_STEP: f32 = 1.2;

fn next_image_viewer_zoom(current: f32, factor: f32) -> f32 {
    if !current.is_finite() || !factor.is_finite() || factor <= 0.0 {
        return current.clamp(IMAGE_VIEWER_MIN_ZOOM, IMAGE_VIEWER_MAX_ZOOM);
    }
    (current * factor).clamp(IMAGE_VIEWER_MIN_ZOOM, IMAGE_VIEWER_MAX_ZOOM)
}

/// Bound one pan axis to `[-limit, +limit]` pixels. A non-positive limit means the picture fits
/// that axis and must stay centred; a non-finite offset is discarded rather than carried.
fn clamp_image_viewer_pan(pan: f32, limit: f32) -> f32 {
    if !pan.is_finite() || !limit.is_finite() || limit <= 0.0 {
        return 0.0;
    }
    pan.clamp(-limit, limit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_viewer_zoom_clamps_and_follows_the_wheel_sign() {
        assert_eq!(next_image_viewer_zoom(1.0, 1.2), 1.2);
        assert_eq!(next_image_viewer_zoom(1.0, 0.5), 0.5);
        assert_eq!(next_image_viewer_zoom(1.0, 100.0), IMAGE_VIEWER_MAX_ZOOM);
        assert_eq!(next_image_viewer_zoom(1.0, 0.001), IMAGE_VIEWER_MIN_ZOOM);
        // Positive pixel delta is a wheel-up event, and the handler uses exp(positive) > 1.
        let up = (20.0_f32 * IMAGE_VIEWER_WHEEL_SENSITIVITY).exp();
        let down = (-20.0_f32 * IMAGE_VIEWER_WHEEL_SENSITIVITY).exp();
        assert!(up > 1.0 && down < 1.0);
        assert_eq!(next_image_viewer_zoom(1.0, f32::NAN), 1.0);
    }

    #[test]
    fn image_viewer_pan_clamps_to_the_overflow_bar_margin() {
        // A picture that fits stays centred, even if an old pan value survives a zoom-out.
        assert_eq!(clamp_image_viewer_pan(25.0, 0.0), 0.0);
        assert_eq!(clamp_image_viewer_pan(-25.0, -10.0), 0.0);
        // Overflowing axes move freely inside the margin and stop at both edges.
        assert_eq!(clamp_image_viewer_pan(40.0, 100.0), 40.0);
        assert_eq!(clamp_image_viewer_pan(500.0, 100.0), 100.0);
        assert_eq!(clamp_image_viewer_pan(-500.0, 100.0), -100.0);
        assert_eq!(clamp_image_viewer_pan(f32::NAN, 100.0), 0.0);
        assert_eq!(clamp_image_viewer_pan(10.0, f32::INFINITY), 0.0);
    }
}
