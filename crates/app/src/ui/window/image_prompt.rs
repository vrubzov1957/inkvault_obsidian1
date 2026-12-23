//! The per-note network-image prompt, and the rewrite that lands when the reader asks for local
//! copies (iteration 82, item H).
//!
//! The question exists because a plain `![](https://…)` in a Markdown file is the one construct that
//! tells a stranger "someone opened this note, from this address, now" just by being looked at. So a
//! note that contains one is *asked about* — once — and the answer is remembered per note in the
//! vault metadata, not globally: the right answer for a note full of documentation screenshots is
//! not the right answer for a note that quotes a tracking pixel.
//!
//! Three answers, and the third is an action rather than a setting:
//!
//! * **Ignore** — remote targets stay literal `IMAGE · …` rows. Nothing leaves the machine.
//! * **Load from network** — remote targets are fetched and drawn, as Obsidian does by default.
//! * **Save into `media/`** — every remote target is fetched once, written into `<vault>/media/`, and
//!   the note's links are rewritten to point at those files. After this the note has no remote
//!   targets, so the question cannot be asked again: the answer becomes part of the text.

use super::*;
use crate::i18n::{tr, tr_args};
use crate::image_media::{
    LocaliseOutcome, LocaliseRequest, MEDIA_DIRECTORY, media_directory_for, scan_network_images,
};
use inkvault_core::vault::NetworkImagePolicy;
use std::time::Instant;

/// The one localisation job in flight. Only one at a time: the rewrite replaces the whole document,
/// so a second job's ranges would describe text the first job has already replaced.
pub(super) struct ImageLocalisePending {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub total: usize,
    pub started_at: Instant,
}

impl WorkspaceWindow {
    /// This note's standing answer, seeded from the vault metadata the first time it is asked for.
    ///
    /// `&self` and interior mutability because the question is asked from the editor's render path,
    /// which holds the window by shared reference. Seeding is write-once: an answer set through
    /// [`Self::set_image_network_policy`] always wins over the metadata copy, because it is the same
    /// value written to both.
    pub(super) fn image_network_policy(&self, document_id: DocumentId) -> NetworkImagePolicy {
        if let Some(policy) = self.image_network_policy.borrow().get(&document_id) {
            return *policy;
        }
        let seeded = self
            .vault
            .documents
            .get(&document_id)
            .and_then(|document| {
                self.vault_metadata
                    .document_network_images(&document.relative_path)
            })
            .unwrap_or_default();
        self.image_network_policy
            .borrow_mut()
            .insert(document_id, seeded);
        seeded
    }

    fn set_image_network_policy(
        &mut self,
        document_id: DocumentId,
        policy: NetworkImagePolicy,
        cx: &mut Context<Self>,
    ) {
        self.image_network_policy
            .borrow_mut()
            .insert(document_id, policy);
        if let Some(path) = self
            .vault
            .documents
            .get(&document_id)
            .map(|document| document.relative_path.clone())
            && self
                .vault_metadata
                .set_document_network_images(path, policy)
        {
            self.persist_vault_metadata();
        }
        // The rows change from a label to a picture (or the other way round) on the next frame, and
        // the projection is what decides which: drop it so the rows are rebuilt with the new answer.
        //
        // **Only** the projection. Clearing `editor_list_document` here made the virtual list
        // rebuild from scratch (`sync_editor_list` treats an unknown document as a document change,
        // which drops its scroll anchor and resets to the top), so answering the prompt threw the
        // reader back to the beginning of the note (iteration 86, item 7). The row builder reads the
        // map every frame, so the content follows the projection without touching the list's
        // identity; the list only needs to hear about a changed block count, which it does by
        // itself.
        self.editor.invalidate_projection();
        cx.notify();
    }

    /// Fetch every remote image this note still names and rewrite the links to `media/`
    /// (iteration 82, item H). Reused by the row's download control (iteration 112, item 11).
    pub(super) fn start_image_localise(&mut self, document_id: DocumentId, cx: &mut Context<Self>) {
        if self.image_localise_pending.is_some() {
            self.show_notice(tr("An image download is already running"));
            cx.notify();
            return;
        }
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let source: Arc<str> = Arc::from(document.editor.source());
        let targets = scan_network_images(&source);
        if targets.is_empty() {
            self.show_notice(tr("This note has no network images left"));
            cx.notify();
            return;
        }
        let Some(native_path) = document.backing.native_path() else {
            self.show_notice(tr("Image localization is unavailable in encrypted vaults"));
            cx.notify();
            return;
        };
        let note_dir = native_path.parent().map_or_else(
            || self.vault.root.native.clone(),
            std::path::Path::to_path_buf,
        );
        let request = LocaliseRequest {
            document_id,
            revision: document.editor.revision(),
            source: source.clone(),
            targets: targets.clone(),
            // The folder is chosen from the note, not from the window: a link that cannot be
            // resolved from the note is a file written for nobody (iteration 97, item 3c).
            media_dir: media_directory_for(&self.vault.root.native, &note_dir),
            note_dir,
            format: self.image_ingest_format,
        };
        if self
            .image_localise_worker
            .requests
            .try_send(request)
            .is_err()
        {
            self.show_notice(tr("The image downloader is busy; try again in a moment"));
            cx.notify();
            return;
        }
        self.image_localise_pending = Some(ImageLocalisePending {
            document_id,
            revision: document.editor.revision(),
            total: targets.len(),
            started_at: Instant::now(),
        });
        self.show_notice(tr_args(
            "Downloading {count} image(s) into {media}/",
            &[
                ("count", &targets.len().to_string()),
                ("media", MEDIA_DIRECTORY),
            ],
        ));
        cx.notify();
    }

    /// Land a finished localisation. Returns whether anything changed on screen.
    pub(super) fn apply_image_localise_outcome(&mut self, outcome: LocaliseOutcome) -> bool {
        match outcome {
            LocaliseOutcome::Refused {
                document_id,
                message,
            } => {
                if self
                    .image_localise_pending
                    .as_ref()
                    .is_some_and(|pending| pending.document_id == document_id)
                {
                    self.image_localise_pending = None;
                }
                self.show_notice(message);
                true
            }
            LocaliseOutcome::Done(localised) => {
                if self
                    .image_localise_pending
                    .as_ref()
                    .is_some_and(|pending| pending.document_id == localised.document_id)
                {
                    self.image_localise_pending = None;
                }
                // The rewrite replaces the whole document with offsets computed against one
                // revision. If the note has moved since, those offsets describe text that is no
                // longer there — refusing is the only honest answer, and the reader's own typing is
                // what it protects.
                let current = self
                    .vault
                    .documents
                    .get(&localised.document_id)
                    .map(|document| document.editor.revision());
                if current != Some(localised.revision) {
                    self.show_notice(tr(
                        "The note changed while its images downloaded; nothing was rewritten",
                    ));
                    return true;
                }
                if localised.saved == 0 {
                    self.show_notice(match localised.first_error {
                        Some(error) => {
                            tr_args("No image could be saved: {error}", &[("error", &error)])
                        }
                        None => tr("No image could be saved").to_owned(),
                    });
                    return true;
                }
                let Some(document) = self.vault.documents.get_mut(&localised.document_id) else {
                    return true;
                };
                if document
                    .editor
                    .replace_all_as_transaction(&localised.source)
                    .is_err()
                {
                    self.show_notice(tr("The image links could not be rewritten"));
                    return true;
                }
                document.mark_edited();
                self.editor
                    .dirty_since
                    .insert(localised.document_id, Instant::now());
                // Same rule as `set_image_network_policy`: the projection is what changed, so only
                // the projection is dropped. The rewrite does change the note's text, and the list
                // re-splices itself from the new block count while keeping the reader's place.
                self.editor.invalidate_projection();
                // Nothing remote is left in this note, so its answer no longer describes anything.
                // Clearing it means a note that later gains a remote image is asked again.
                if let Some(path) = self
                    .vault
                    .documents
                    .get(&localised.document_id)
                    .map(|document| document.relative_path.clone())
                {
                    self.image_network_policy
                        .borrow_mut()
                        .remove(&localised.document_id);
                    if self
                        .vault_metadata
                        .set_document_network_images(path, NetworkImagePolicy::Unset)
                    {
                        self.persist_vault_metadata();
                    }
                }
                let mut notice = format!(
                    "Saved {} image{} into {MEDIA_DIRECTORY}/ and rewrote the links",
                    localised.saved,
                    if localised.saved == 1 { "" } else { "s" }
                );
                if localised.failed > 0 {
                    notice.push_str(&format!(
                        "; {} could not be fetched{}",
                        localised.failed,
                        localised
                            .first_error
                            .as_deref()
                            .map(|error| format!(" ({error})"))
                            .unwrap_or_default()
                    ));
                }
                self.show_notice(notice);
                true
            }
        }
    }

    /// The prompt row, or `None` when this note is not asking anything.
    ///
    /// A composition row of the editor column, like the find panel and the Read Aloud player: it
    /// takes height from the note and gives it back, and it is the editor's width because the
    /// sidebars are siblings of the column rather than of this row.
    pub(super) fn render_network_image_prompt(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        // A Git preview is a different document shown in the same editor; asking about the working
        // copy's images while it is open would be asking about text the reader cannot see.
        if self.git.preview.is_some() {
            return None;
        }
        let document_id = self.vault.active_document?;
        if let Some(pending) = self
            .image_localise_pending
            .as_ref()
            .filter(|pending| pending.document_id == document_id)
        {
            let elapsed = pending.started_at.elapsed().as_secs();
            // Said before the answer arrives, not after: a rewrite whose offsets no longer describe
            // the note will be refused, and the reader should learn that while it is still running
            // rather than wonder why the links did not change.
            let moved = self
                .vault
                .documents
                .get(&document_id)
                .is_some_and(|document| document.editor.revision() != pending.revision);
            return Some(
                self.image_prompt_row(cx)
                    .child(
                        div()
                            .flex_1()
                            .min_w(rems(0.0 / 16.0))
                            .text_size(rems(11.5 / 16.0))
                            .text_color(TEXT_MUTED)
                            .child(tr_args(
                                "Saving {count} image(s) into {media}/ … {elapsed}s{suffix}",
                                &[
                                    ("count", &pending.total.to_string()),
                                    ("media", MEDIA_DIRECTORY),
                                    ("elapsed", &elapsed.to_string()),
                                    (
                                        "suffix",
                                        if moved {
                                            tr(" · the note changed, so the links will not be rewritten")
                                        } else {
                                            ""
                                        },
                                    ),
                                ],
                            )),
                    )
                    .into_any_element(),
            );
        }
        if self.image_network_policy(document_id) != NetworkImagePolicy::Unset {
            return None;
        }
        let document = self.vault.documents.get(&document_id)?;
        let note_source = document.editor.source();
        let targets = scan_network_images(&note_source);
        if targets.is_empty() {
            return None;
        }
        let hosts = image_host_summary(&targets);
        let count = targets.len();
        let row = self
            .image_prompt_row(cx)
            .child(
                div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .text_size(rems(11.5 / 16.0))
                    .text_color(TEXT)
                    .child(tr_args(
                        "{count} network image(s) ({hosts})",
                        &[("count", &count.to_string()), ("hosts", &hosts)],
                    )),
            )
            // One chip that cycles, rather than three more buttons: the row is a sentence first,
            // and the format only qualifies the Save answer. The label always says the current
            // choice, so the next click is predictable (iteration 113).
            .child(image_prompt_button(
                "image-prompt-format",
                &format!(
                    "{}: {}",
                    tr("Save as"),
                    super::image_paste::image_ingest_label(self.image_ingest_format)
                ),
                false,
                cx.listener(|this, _, _, cx| {
                    this.image_ingest_format = match this.image_ingest_format {
                        crate::image_preview::ImageIngestFormat::Auto => {
                            crate::image_preview::ImageIngestFormat::Png
                        }
                        crate::image_preview::ImageIngestFormat::Png => {
                            crate::image_preview::ImageIngestFormat::Webp
                        }
                        crate::image_preview::ImageIngestFormat::Webp => {
                            crate::image_preview::ImageIngestFormat::Jpeg
                        }
                        crate::image_preview::ImageIngestFormat::Jpeg
                        | crate::image_preview::ImageIngestFormat::Svg => {
                            crate::image_preview::ImageIngestFormat::Auto
                        }
                    };
                    cx.notify();
                }),
            ))
            .child(image_prompt_button(
                "image-prompt-ignore",
                tr("Ignore"),
                false,
                cx.listener(move |this, _, _, cx| {
                    this.set_image_network_policy(document_id, NetworkImagePolicy::Ignore, cx);
                }),
            ))
            .child(image_prompt_button(
                "image-prompt-load",
                tr("Load from network"),
                true,
                cx.listener(move |this, _, _, cx| {
                    this.set_image_network_policy(document_id, NetworkImagePolicy::Load, cx);
                }),
            ))
            .child(image_prompt_button(
                "image-prompt-save",
                &tr_args("Save into {media}/", &[("media", MEDIA_DIRECTORY)]),
                false,
                cx.listener(move |this, _, _, cx| {
                    this.start_image_localise(document_id, cx);
                }),
            ));
        Some(row.into_any_element())
    }

    fn image_prompt_row(&self, _cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("network-image-prompt")
            .w_full()
            .flex_none()
            .px(rems(12.0 / 16.0))
            .py(rems(6.0 / 16.0))
            .bg(BG_TAB)
            .border_b_1()
            .border_color(BORDER)
            .flex()
            .items_center()
            .gap(rems(8.0 / 16.0))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
    }
}

fn image_prompt_button(
    id: &'static str,
    label: &str,
    primary: bool,
    listener: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let (fill, text, border) = if primary {
        (ACCENT, BG_ROOT, ACCENT)
    } else {
        (BG_SELECTED, TEXT, BORDER)
    };
    div()
        .id(id)
        .flex_none()
        .h(rems(24.0 / 16.0))
        .px(rems(9.0 / 16.0))
        .rounded_sm()
        .border_1()
        .border_color(border)
        .bg(fill)
        .flex()
        .items_center()
        .justify_center()
        .text_size(rems(11.0 / 16.0))
        .text_color(text)
        .cursor_pointer()
        .hover(|style| style.bg(BG_HOVER))
        .child(label.to_owned())
        .on_click(listener)
}

/// The host names behind the question, deduplicated, at most two of them.
///
/// "3 network images" is not a question a reader can answer — *whose* network is the whole point.
/// The count of distinct hosts is bounded so the row cannot grow without limit; the rest is `+N`.
fn image_host_summary(targets: &[crate::image_media::NetworkImageTarget]) -> String {
    let mut hosts: Vec<&str> = Vec::new();
    for target in targets {
        let host = target
            .url
            .split_once("://")
            .map(|(_, rest)| rest)
            .unwrap_or(&target.url)
            .split(['/', '?', '#'])
            .next()
            .unwrap_or_default();
        if !host.is_empty() && !hosts.contains(&host) {
            hosts.push(host);
        }
    }
    match hosts.len() {
        0 => "unknown host".to_owned(),
        1 => hosts[0].to_owned(),
        2 => format!("{}, {}", hosts[0], hosts[1]),
        _ => format!("{}, {} +{}", hosts[0], hosts[1], hosts.len() - 2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image_media::NetworkImageTarget;

    fn target(url: &str) -> NetworkImageTarget {
        NetworkImageTarget {
            range: 0..url.len(),
            url: url.to_owned(),
        }
    }

    #[test]
    fn the_host_summary_names_the_sites_and_bounds_itself() {
        assert_eq!(
            image_host_summary(&[target("https://a.example/x.png")]),
            "a.example"
        );
        assert_eq!(
            image_host_summary(&[
                target("https://a.example/x.png"),
                target("https://a.example/y.png"),
            ]),
            "a.example"
        );
        assert_eq!(
            image_host_summary(&[
                target("https://a.example/x.png"),
                target("https://b.example/y.png"),
            ]),
            "a.example, b.example"
        );
        assert_eq!(
            image_host_summary(&[
                target("https://a.example/x.png"),
                target("https://b.example/y.png"),
                target("https://c.example/z.png"),
            ]),
            "a.example, b.example +1"
        );
    }
}
