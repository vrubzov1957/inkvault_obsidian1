//! The InkVault trash panel (iteration 82, item 81.12).
//!
//! A flat list of deleted notes, reachable only by **Option+clicking** the file-tree or flat-list rail
//! entry, and left the same way. It is deliberately not a sidebar surface a shell profile can pin:
//! the trash is a place to visit when something was deleted by mistake, not a place to work, and a
//! profile that could pin it would be able to leave a reader looking at deleted notes with no file
//! list behind them.
//!
//! Every row is one file, because the trash folder *is* the list — a note deleted from `a/b/` and a
//! note deleted from `c/` sit side by side, each carrying the path it came from in its own name. Two
//! gestures per row: restore (puts it back where it was, and refuses if something is there now) and
//! purge (gone for good, one commit).

use super::*;
use crate::git::{GitRequest, TRASH_MAX_BYTES, TrashEntry, format_bytes};
use crate::i18n::{tr, tr_args};

const TRASH_ROW_HEIGHT: f32 = 40.0;

impl WorkspaceWindow {
    /// Enter the trash, or leave it for the file tree.
    ///
    /// Leaving restores the *file list* rather than the surface the profile pins, because the trash
    /// was entered from that list — an Option+click that dropped the reader into a different surface
    /// than the one they came from would be a mode change they did not ask for.
    pub(super) fn toggle_trash_mode(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            self.show_notice(tr("The InkVault trash needs a Git repository"));
            cx.notify();
            return;
        }
        if self.sidebar_panel_mode == SidebarPanelMode::Trash {
            self.sidebar_panel_mode = self.sidebar_file_panel_mode();
        } else {
            self.sidebar_panel_mode = SidebarPanelMode::Trash;
            self.load_trash(cx);
        }
        // The trash lives in the sidebar, so a request for it while the sidebar is hidden has to
        // reveal it — the same rule the Git panel follows.
        if !self.app.sidebar_visible {
            self.set_sidebar_visible(true, cx);
        }
        cx.notify();
    }

    pub(super) fn load_trash(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        let generation = self.git.next_generation();
        self.git.trash_generation = generation;
        self.git.trash_loading = true;
        if self
            .git_worker
            .requests
            .try_send(GitRequest::TrashList { generation })
            .is_err()
        {
            self.git.trash_loading = false;
            self.show_notice(tr("Git worker is busy; the trash could not be read"));
        }
        cx.notify();
    }

    fn restore_trash_entry(&mut self, entry: &TrashEntry, cx: &mut Context<Self>) {
        self.request_trash_change(entry, true, cx);
    }

    fn purge_trash_entry(&mut self, entry: &TrashEntry, cx: &mut Context<Self>) {
        self.request_trash_change(entry, false, cx);
    }

    fn request_trash_change(&mut self, entry: &TrashEntry, restore: bool, cx: &mut Context<Self>) {
        if !matches!(self.git.repo_state, GitRepoState::Ready) {
            return;
        }
        // The generation is bumped *before* the request, and the answer is checked against it: two
        // clicks in one frame must not let the older answer overwrite the newer list.
        let generation = self.git.next_generation();
        self.git.trash_generation = generation;
        self.git.trash_loading = true;
        let request = if restore {
            GitRequest::TrashRestore {
                generation,
                name: entry.name.clone(),
                original: entry.original.clone(),
            }
        } else {
            GitRequest::TrashPurge {
                generation,
                name: entry.name.clone(),
                original: entry.original.clone(),
            }
        };
        if self.git_worker.requests.try_send(request).is_err() {
            self.git.trash_loading = false;
            self.show_notice(tr("Git worker is busy; the trash was not changed"));
        }
        cx.notify();
    }

    pub(super) fn render_trash_sidebar(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let entries = self.git.trash_entries.clone();
        if self.git_trash_list.item_count() != entries.len() {
            let top = self.git_trash_list.logical_scroll_top();
            self.git_trash_list.reset(entries.len());
            if !entries.is_empty() {
                self.git_trash_list.scroll_to(ListOffset {
                    item_ix: top.item_ix.min(entries.len() - 1),
                    offset_in_item: top.offset_in_item,
                });
            }
        }
        let total: u64 = entries.iter().map(|entry| entry.bytes).sum();
        let weak = cx.weak_entity();
        let entries_for_list = entries.clone();
        let text_size = ui_text_px(&self.app.settings, 11.0);
        let meta_size = ui_text_px(&self.app.settings, 9.5);
        let list_view = list(self.git_trash_list.clone(), move |index, _window, _app| {
            let Some(entry) = entries_for_list.get(index) else {
                return div()
                    .h(rems(TRASH_ROW_HEIGHT / 16.0))
                    .w_full()
                    .into_any_element();
            };
            let restore_entry = entry.clone();
            let restore_weak = weak.clone();
            let purge_entry = entry.clone();
            let purge_weak = weak.clone();
            div()
                .id(("trash-row", index))
                .h(rems(TRASH_ROW_HEIGHT / 16.0))
                .w_full()
                .px_2()
                .flex()
                .items_center()
                .gap_2()
                .text_size(text_size)
                .child(
                    div()
                        .min_w(rems(0.0 / 16.0))
                        .flex_1()
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .w_full()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_color(TEXT_CHROME)
                                .child(entry.original.clone()),
                        )
                        .child(
                            div()
                                .w_full()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(meta_size)
                                .text_color(TEXT_MUTED)
                                .child(format!(
                                    "{} · {}",
                                    format_bytes(entry.bytes),
                                    format_trashed_at(entry.trashed_at_ms)
                                )),
                        ),
                )
                .child(
                    div()
                        .id(("trash-restore", index))
                        .flex_none()
                        .h(rems(22.0 / 16.0))
                        .px_2()
                        .rounded_sm()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(meta_size)
                        .text_color(TEXT)
                        .cursor_pointer()
                        .hover(|style| style.bg(BG_SELECTED))
                        .on_click(move |_, _, app| {
                            let _ = restore_weak.update(app, |this, cx| {
                                this.restore_trash_entry(&restore_entry, cx);
                            });
                        })
                        .child(tr("Restore")),
                )
                .child(
                    div()
                        .id(("trash-purge", index))
                        .size(rems(20.0 / 16.0))
                        .flex_none()
                        .rounded_sm()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_color(TEXT_MUTED)
                        .hover(|style| style.bg(BG_SELECTED).text_color(TEXT))
                        .on_click(move |_, _, app| {
                            let _ = purge_weak.update(app, |this, cx| {
                                this.purge_trash_entry(&purge_entry, cx);
                            });
                        })
                        .child("×"),
                )
                .into_any_element()
        })
        .w_full()
        .h_full();

        let header = div()
            .flex_none()
            .px_2()
            .py_2()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .border_b_1()
            .border_color(BORDER)
            .text_size(meta_size)
            .text_color(TEXT_MUTED)
            .child(tr_args(
                "{count} item(s) · {used} of {limit}",
                &[
                    ("count", &entries.len().to_string()),
                    ("used", &format_bytes(total)),
                    ("limit", &format_bytes(TRASH_MAX_BYTES)),
                ],
            ))
            .child(
                div()
                    .id("trash-leave")
                    .flex_none()
                    .h(rems(20.0 / 16.0))
                    .px_2()
                    .rounded_sm()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_SELECTED).text_color(TEXT))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.sidebar_panel_mode = this.sidebar_file_panel_mode();
                        cx.notify();
                    }))
                    .child(tr("Done")),
            );

        let empty = entries.is_empty().then(|| {
            div()
                .p_3()
                .text_size(text_size)
                .text_color(TEXT_MUTED)
                .child(tr("Nothing has been deleted from this vault."))
        });

        div()
            .size_full()
            .bg(BG_SIDEBAR)
            .flex()
            .flex_col()
            .child(header)
            .when_some(empty, |panel, empty| panel.child(empty))
            .child(div().flex_1().min_h(rems(0.0 / 16.0)).child(list_view))
    }
}

/// The stamp a trashed file carries, as a date and time. `0` means the name had no readable stamp,
/// which is what a file trashed by hand looks like.
fn format_trashed_at(ms: u128) -> String {
    if ms == 0 {
        return "unknown date".to_owned();
    }
    let seconds = (ms / 1000) as i64;
    // Civil date from a Unix timestamp, without a date-time dependency: the algorithm is Howard
    // Hinnant's `civil_from_days`, which is exact for every date this app can see.
    let days = seconds.div_euclid(86_400);
    let time_of_day = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}",
        time_of_day / 3600,
        (time_of_day % 3600) / 60
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trashed_stamp_reads_as_a_date_and_time() {
        // 2024-03-09T16:00:00Z, a date with no leap-day ambiguity and a time that is not midnight.
        assert_eq!(format_trashed_at(1_710_000_000_000), "2024-03-09 16:00");
        assert_eq!(format_trashed_at(0), "unknown date");
    }
}
