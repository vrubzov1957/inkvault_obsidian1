//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use external_flat::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

pub(super) fn effective_external_status(
    persisted: ExternalFileStatus,
    has_live_unsaved_edits: bool,
) -> ExternalFileStatus {
    if persisted == ExternalFileStatus::Synced && has_live_unsaved_edits {
        ExternalFileStatus::Dirty
    } else {
        persisted
    }
}

/// Whether "Save" has to ask for a path before it can write the mirror out.
///
/// True when there is no source yet, and true when the source is **gone**: in both cases the
/// recorded path is not a place to write, so the system Save As dialog is the only honest way to
/// learn where the file should go. The record is re-checked here rather than trusted — a source
/// deleted a moment ago is exactly the case this prompt is open for, and writing back to a path
/// nobody is looking at would silently recreate a file instead of asking. Cancelling that dialog
/// therefore costs nothing: no byte has been written and the mirror stays.
pub(super) fn external_entry_needs_save_as(entry: &ExternalEntry) -> bool {
    match entry.original_path.as_ref() {
        None => true,
        Some(path) => !path.is_file(),
    }
}

/// The colour that marks a mirror's status.
///
/// One legend, one function, for every surface that lists a mirror: two views of the same file must
/// not disagree about what is wrong with it. The four states the reader is told about:
///
/// * **green** — [`ExternalFileStatus::Unsourced`]: the mirror has no external source anywhere.
///   Nothing is wrong; there is simply nothing outside the vault to be in step with.
/// * **grey dot** — [`ExternalFileStatus::Dirty`]: the mirror holds changes the external file has
///   not seen yet. A state to notice, not a failure.
/// * **red** — [`ExternalFileStatus::MissingOriginal`], `MissingCache`, `Conflict`: something the
///   mirror names is gone, or both sides moved at once. These are the states that need a decision.
/// * **[`ExternalFileStatus::Synced`]** carries no dot at all — there is no news — and shows the
///   remove control alone.
pub(super) fn external_status_color(status: ExternalFileStatus) -> theme::ThemeColorToken {
    match status {
        ExternalFileStatus::Unsourced => SUCCESS,
        ExternalFileStatus::Dirty => ICON_MUTED,
        ExternalFileStatus::MissingOriginal
        | ExternalFileStatus::MissingCache
        | ExternalFileStatus::Conflict => ERROR,
        ExternalFileStatus::Synced => ICON_MUTED,
    }
}

/// Whether a mirror's status earns a dot, or only the remove control.
///
/// `Synced` is the absence of news, so its slot holds the affordance alone. This is Sublime's tab
/// shape: a modified tab shows a dot, an unmodified one shows the close cross.
pub(super) fn external_status_has_dot(status: ExternalFileStatus) -> bool {
    status != ExternalFileStatus::Synced
}

/// The mirror status control: a status dot that becomes the remove cross under the pointer.
///
/// One control for every surface that lists a mirror, and **always visible**: the status is the
/// reason the reader opens Temporary files at all, and a mark that only appears once the pointer is
/// already there answers nothing. It is also the reader's only way to close a mirror.
///
/// The shape is Sublime's tab. A dot while there is something to report; the cross alone when the
/// mirror is in step; and, under the pointer, the dot gives way to the cross **in the dot's own
/// colour**, so the mark the reader is looking at is the mark they are about to press. The click is
/// the existing export-or-discard transaction, which is where "save it, or drop the mirror?" is
/// asked; a `Synced` mirror needs no question and is removed outright.
pub(super) fn external_status_control(
    id: &str,
    status: ExternalFileStatus,
    relative_path: VaultRelativePath,
    weak: WeakEntity<WorkspaceWindow>,
) -> gpui::Stateful<gpui::Div> {
    let status_color = external_status_color(status);
    let has_dot = external_status_has_dot(status);
    // The hover region is the control's own 18 px slot, not the row: the pointer has to be on the
    // mark for the mark to change, which is what makes the cross feel like it grew out of the dot.
    let group = SharedString::from(format!("{id}-hover"));
    let remove_weak = weak;
    div()
        .id(SharedString::from(id.to_owned()))
        .group(group.clone())
        .relative()
        .size(rems(18.0 / 16.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_sm()
        .cursor_pointer()
        .hover(|style| style.bg(BG_HOVER))
        .on_mouse_down(MouseButton::Left, move |_, _, app| {
            app.stop_propagation();
            let _ = remove_weak.update(app, |this, cx| {
                this.request_remove_external_entry(relative_path.clone(), status, cx);
            });
        })
        .child(
            div()
                .size(rems(6.0 / 16.0))
                .rounded_full()
                .bg(status_color)
                .when(!has_dot, |dot| dot.invisible())
                .when(has_dot, |dot| {
                    dot.group_hover(group.clone(), |style| style.opacity(0.0))
                }),
        )
        .child(
            div()
                .absolute()
                .size(rems(18.0 / 16.0))
                .flex()
                .items_center()
                .justify_center()
                .text_size(rems(18.0 / 16.0))
                .line_height(rems(18.0 / 16.0))
                .text_color(status_color)
                .opacity(if has_dot { 0.0 } else { 1.0 })
                .when(has_dot, |cross| {
                    cross.group_hover(group.clone(), |style| style.opacity(1.0))
                })
                .child("×"),
        )
}

/// The name a flat file row shows and is matched on.
///
/// A managed external mirror's file on disk is named by an opaque, identity-bearing path, so its
/// *virtual* `display_name` is the reader's name for it; the tree already shows that name, and the
/// flat list must show and filter the same one or the two views would disagree about what a file is
/// called. Everything else keeps the existing rule: a Markdown file shows its stem, any other node
/// its own name.
pub(super) fn flat_node_display_name(
    external_entries: &HashMap<VaultRelativePath, (ExternalFileStatus, String)>,
    node: &VaultNode,
) -> String {
    external_entries
        .get(&node.relative_path)
        .map(|(_, name)| name.clone())
        .unwrap_or_else(|| match &node.kind {
            VaultNodeKind::Markdown => node
                .relative_path
                .0
                .file_stem()
                .unwrap_or(node.name.as_str())
                .to_owned(),
            _ => node.name.clone(),
        })
}

/// The single-line text preview a two-line flat row shows for a note body.
///
/// Line breaks become single spaces — the sidebar's own [`single_line_snippet`] rule, reused rather
/// than re-implemented — and the result is capped at [`FLAT_ROW_PREVIEW_MAX_CHARS`] *characters*
/// (not bytes: the cap must not split a UTF-8 sequence, and the reader's own notes are not ASCII).
/// A cut appends `…`, so a preview that ends without one is a preview of the whole file.
///
/// This does not clip to a pixel width; that is the row's job, because the width is a layout fact the
/// row owns. The cap here is only the safety ceiling described on the constant.
#[must_use]
pub(super) fn flat_row_preview(body: &str) -> String {
    let single_line = single_line_snippet(body);
    let mut preview = String::new();
    let mut chars = single_line.chars();
    for _ in 0..FLAT_ROW_PREVIEW_MAX_CHARS {
        let Some(ch) = chars.next() else {
            return preview;
        };
        preview.push(ch);
    }
    if chars.next().is_some() {
        preview.push('…');
    }
    preview
}

/// The row indices whose previews the two-line flat list keeps warm.
///
/// Anchored to the list's own `logical_scroll_top`, which is the only position the list publishes, and
/// extended forward by a fixed allowance because the list exposes no "last visible index" (see
/// [`FLAT_PREVIEW_WINDOW_AHEAD`]). Clamped to the row count at both ends, so the caller can index the
/// rows with the result unconditionally.
#[must_use]
pub(super) fn flat_preview_window(top_index: usize, row_count: usize) -> Range<usize> {
    let start = top_index
        .saturating_sub(FLAT_PREVIEW_WINDOW_BACK)
        .min(row_count);
    let end = top_index
        .saturating_add(FLAT_PREVIEW_WINDOW_AHEAD)
        .min(row_count);
    start..end.max(start)
}

pub(super) fn tree_projection_cache_matches(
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
