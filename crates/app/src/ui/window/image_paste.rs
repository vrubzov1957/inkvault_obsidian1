//! Images pasted from the OS clipboard (iteration 109, item 7).
//!
//! A paste that carries pixels is a question, not an insertion: the same bytes can become a file in
//! the vault, a `data:` URI inside the note, a `file://` link to where the picture already lives, or
//! just a name. The reader chooses once per paste, in a centred modal, and the choice applies to
//! every image on the clipboard.
//!
//! ## Why a modal, and why centred
//!
//! The network-image prompt above the editor is a **standing policy per note** — it stays until the
//! reader answers for that note. This is a one-shot decision about one gesture, and it must be
//! answered before the text is inserted. A row that pushed the note down would be a second kind of
//! thing that looks like the first; a centred, occluding card is unmistakably modal, and it is where
//! every other one-shot question in this window already lives (the external-file close prompt, the
//! Git rename prompt).
//!
//! ## `file://` is offered only when there is a file
//!
//! A bitmap on the pasteboard has no path. The option is therefore enabled only when the same
//! clipboard item also named an existing image file, and its sentence says that the link points
//! outside the vault. Images are decoded with the existing size ceilings and are never executed;
//! the one thing a `file://` link can do here is display a local picture, and the note keeps the
//! absolute path the reader pasted. See ADR-0241.

use super::*;
use crate::image_media::{MEDIA_DIRECTORY, relative_vault_link};
use crate::image_preview::{
    ImageIngestFormat, MEDIA_MAX_EDGE, PREVIEW_MAX_EDGE, convert_for_media, embed_preview,
    image_dimensions,
};
use gpui::ImageFormat;
use inkvault_core::vault::{
    VaultNodeKind,
    storage::{StorageError, StorageIoKind},
};
use std::{
    collections::HashSet,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

/// What the reader chose to do with the pasted image(s).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ImagePasteChoice {
    /// Write a compressed copy under `<vault>/media/` and link to it.
    Media,
    /// Write the source bytes unchanged under `<vault>/media/` and link to it.
    Original,
    /// Embed the bytes as a `data:` URI.
    Base64,
    /// Link to the source file on this machine.
    FileUrl,
    /// Insert the generated file name as text.
    NameOnly,
}

/// The size above which an uncompressed copy gets a warning alert: 4 MiB.
pub(super) const ORIGINAL_WARNING_BYTES: usize = 4 * 1024 * 1024;

/// The longest side above which an uncompressed copy gets a warning alert: 4096 px.
pub(super) const ORIGINAL_WARNING_EDGE: u32 = 4096;

/// Whether an original copy should be confirmed before it is inserted.
///
/// The reader asked for the source bytes, so this never refuses: it only decides whether the paste
/// stops at a warning first. Both thresholds come from the brief — more than 4 MB, or a resolution
/// above 4096×4096 — and "more than" is strict on both sides.
#[must_use]
pub(super) fn original_needs_warning(bytes: usize, width: u32, height: u32) -> bool {
    bytes > ORIGINAL_WARNING_BYTES
        || width > ORIGINAL_WARNING_EDGE
        || height > ORIGINAL_WARNING_EDGE
}

/// One image the clipboard carried, normalised to a format the editor can draw.
#[derive(Clone)]
pub(super) struct PastedImage {
    pub bytes: Vec<u8>,
    pub format: ImageFormat,
    /// The name the file had where it was copied from, when the pasteboard named one.
    ///
    /// A bitmap copied from a browser has no path and no meaningful name; a file copied in Finder
    /// has both. Keeping the name here is what lets the media copy be called `photo.jpg` instead of
    /// `pasted-171234-0.jpg` without making the two kinds of paste different code paths.
    pub source_name: Option<String>,
    /// The absolute source path, when the pasteboard carried a file rather than pixels.
    pub source_path: Option<PathBuf>,
}

/// The largest source file a paste will read. The storage layer's object ceiling is the same
/// number, so a file that fits here can always be written into the vault.
const MAX_PASTED_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// The largest payload the note may embed as a `data:` URI.
///
/// The editor's inline-image reader refuses an encoded URI above 32 MiB, but a note is text: a
/// multi-megabyte base64 line makes every editor frame and every save pay for bytes no reader asked
/// to see inline. Two megabytes is the ceiling the request names.
///
/// The ceiling applies to the bytes that actually go into the note, which is the **preview**, not
/// the source picture: a 12 MB photograph becomes a 40 KB preview and embeds perfectly well, and
/// refusing it because of the file it came from would be a rule about the wrong number. The
/// original file remains available through the `media/` copy.
const MAX_BASE64_EMBED_BYTES: usize = 2 * 1024 * 1024;

impl PastedImage {
    /// The image if the editor's decoder can draw it, or `None`.
    ///
    /// PNG, JPEG, WebP, GIF and validated SVG are accepted (iteration 125, item 10). An SVG is
    /// accepted only when `usvg` parses it; a malformed payload labelled SVG is refused here.
    pub(super) fn from_clipboard(image: &gpui::Image, source_name: Option<String>) -> Option<Self> {
        let format = image.format;
        let accepted = match format {
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Webp | ImageFormat::Gif => true,
            ImageFormat::Svg => crate::inline_image::svg_dimensions(&image.bytes).is_some(),
            _ => false,
        };
        accepted.then_some(Self {
            bytes: image.bytes.clone(),
            format,
            source_name,
            source_path: None,
        })
    }

    /// Decode a pasted `data:image/svg+xml;base64,...` URI into a validated SVG paste
    /// (iteration 125, item 10). `None` when the text is not an SVG data URI or does not parse.
    pub(super) fn from_svg_data_uri(text: &str) -> Option<Self> {
        let trimmed = text.trim();
        let header = trimmed.get(..24).unwrap_or(trimmed).to_ascii_lowercase();
        if !header.starts_with("data:image/svg+xml") {
            return None;
        }
        let bytes = crate::inline_image::decode_data_uri_image(trimmed).ok()?;
        if bytes.is_empty() || bytes.len() as u64 > MAX_PASTED_FILE_BYTES {
            return None;
        }
        crate::inline_image::svg_dimensions(&bytes)?;
        Some(Self {
            bytes,
            format: ImageFormat::Svg,
            source_name: None,
            source_path: None,
        })
    }

    /// Read an image file copied in the operating system's file manager.
    ///
    /// The bytes are sniffed rather than trusted from the extension: a `.png` that is really a JPEG
    /// would be written with the wrong MIME type and refused by the decoder on the next frame.
    /// Files whose bytes are not one of the four formats the editor draws are declined here, so the
    /// prompt never offers a link that can only paint "preview unavailable".
    pub(super) fn from_file(path: &Path) -> Result<Self, String> {
        let metadata = std::fs::metadata(path)
            .map_err(|error| format!("could not read {}: {error}", path.display()))?;
        if !metadata.is_file() {
            return Err(format!("{} is not a file", path.display()));
        }
        if metadata.len() > MAX_PASTED_FILE_BYTES {
            return Err(format!(
                "{} is larger than {MAX_PASTED_FILE_BYTES} bytes",
                path.display()
            ));
        }
        let bytes = std::fs::read(path)
            .map_err(|error| format!("could not read {}: {error}", path.display()))?;
        let format = detect_image_format(&bytes).ok_or_else(|| {
            format!(
                "{} is not a PNG, JPEG, WebP, GIF or SVG image",
                path.display()
            )
        })?;
        Ok(Self {
            bytes,
            format,
            source_name: path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned()),
            source_path: Some(path.to_path_buf()),
        })
    }

    fn extension(&self) -> &'static str {
        match self.format {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Webp => "webp",
            ImageFormat::Gif => "gif",
            ImageFormat::Svg => "svg",
            _ => "png",
        }
    }

    fn mime(&self) -> &'static str {
        match self.format {
            ImageFormat::Png => "image/png",
            ImageFormat::Jpeg => "image/jpeg",
            ImageFormat::Webp => "image/webp",
            ImageFormat::Gif => "image/gif",
            ImageFormat::Svg => "image/svg+xml",
            _ => "image/png",
        }
    }

    /// The stem a media copy should use, when the source named one.
    ///
    /// The original name is kept because it is what makes a vault navigable after a paste; a
    /// generated hash is correct but unreadable. Characters a path cannot carry become `-`, runs of
    /// separators collapse, and the result is capped so a pathological name cannot fill a tree row.
    fn stem(&self) -> Option<String> {
        let name = self.source_name.as_deref()?;
        let stem = Path::new(name).file_stem()?.to_string_lossy();
        let mut out = String::with_capacity(stem.len());
        let mut last_was_separator = false;
        for ch in stem.chars() {
            let separator = ch.is_control()
                || ch.is_whitespace()
                || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|');
            if separator {
                if !last_was_separator {
                    out.push('-');
                }
                last_was_separator = true;
            } else {
                out.push(ch);
                last_was_separator = false;
            }
            if out.len() >= 64 {
                break;
            }
        }
        let trimmed = out.trim_matches(['-', '.', ' ']);
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    }

    /// A stable name for a clipboard bitmap that had no file name.
    ///
    /// The stamp keeps two pastes of the same picture apart; the hash keeps the names meaningful
    /// enough that a reader can tell two pastes of different pictures apart without opening them.
    /// Only the first 16 hex characters are used, which is far more than a vault will ever need and
    /// short enough to read in a tree row.
    fn generated_stem(&self, stamp: u128, index: usize) -> String {
        let digest = blake3::hash(&self.bytes);
        let short = &digest.to_hex()[..16];
        format!("pasted-{stamp}-{index}-{short}")
    }

    /// The name the name-only row inserts: the source's own name when there is one.
    fn display_name(&self, stamp: u128, index: usize) -> String {
        self.source_name.clone().unwrap_or_else(|| {
            format!("{}.{}", self.generated_stem(stamp, index), self.extension())
        })
    }
}

/// The decision the modal is waiting for.
pub(super) struct ImagePastePrompt {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub images: Vec<PastedImage>,
    /// Set when the original was chosen for a picture over a warning threshold, so the card shows
    /// the confirmation instead of the choices until the reader answers. Cleared by Back.
    pub original_warning: bool,
}

impl WorkspaceWindow {
    /// Open the prompt for a clipboard that carried images.
    pub(super) fn begin_image_paste(&mut self, images: Vec<PastedImage>, cx: &mut Context<Self>) {
        if images.is_empty() {
            return;
        }
        let Some(document_id) = self.vault.active_document else {
            self.show_notice(tr("Open a note before pasting an image"));
            cx.notify();
            return;
        };
        let Some(revision) = self
            .vault
            .documents
            .get(&document_id)
            .map(|document| document.editor.revision())
        else {
            return;
        };
        self.image_paste_prompt = Some(ImagePastePrompt {
            document_id,
            revision,
            images,
            original_warning: false,
        });
        cx.notify();
    }

    /// The original row: validate the pictures, warn above the thresholds, then insert unchanged.
    ///
    /// Every image must have readable dimensions. A payload whose header cannot be read is refused
    /// here rather than written into `media/`, because the task's "insert if the picture is verified
    /// to be normal" is a statement about the file, not about its size.
    fn begin_original_image_paste(&mut self, cx: &mut Context<Self>) {
        let Some(prompt) = self.image_paste_prompt.as_ref() else {
            return;
        };
        let mut needs_warning = prompt.original_warning;
        for image in &prompt.images {
            let Some((width, height)) = image_dimensions(&image.bytes) else {
                self.show_notice(tr(
                    "The original image could not be read, so nothing was inserted",
                ));
                cx.notify();
                return;
            };
            needs_warning |= original_needs_warning(image.bytes.len(), width, height);
        }
        if needs_warning && !prompt.original_warning {
            if let Some(prompt) = self.image_paste_prompt.as_mut() {
                prompt.original_warning = true;
            }
            cx.notify();
            return;
        }
        self.apply_image_paste(ImagePasteChoice::Original, cx);
        cx.notify();
    }

    fn dismiss_original_warning(&mut self, cx: &mut Context<Self>) {
        if let Some(prompt) = self.image_paste_prompt.as_mut() {
            prompt.original_warning = false;
        }
        cx.notify();
    }

    pub(super) fn cancel_image_paste(&mut self, cx: &mut Context<Self>) {
        if self.image_paste_prompt.take().is_some() {
            self.show_notice(tr("Image paste cancelled"));
        }
        cx.notify();
    }

    /// Land the chosen action for every image in one editor transaction.
    pub(super) fn apply_image_paste(
        &mut self,
        choice: ImagePasteChoice,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(prompt) = self.image_paste_prompt.take() else {
            return false;
        };
        if self.editor_is_read_only() {
            self.show_read_only_edit_notice();
            cx.notify();
            return false;
        }
        let Some(document) = self.vault.documents.get(&prompt.document_id) else {
            return false;
        };
        if document.editor.revision() != prompt.revision {
            self.show_notice(tr(
                "The note changed while the image prompt was open; nothing was inserted",
            ));
            cx.notify();
            return false;
        }
        let note_path = document.relative_path.0.to_string();

        // The bytes a base64 embed would carry, resolved before the loop: the note receives the
        // **preview**, and the ceiling below applies to what really goes into the note.
        let embedded: Vec<(Vec<u8>, &'static str, bool, u32)> =
            if choice == ImagePasteChoice::Base64 {
                prompt
                    .images
                    .iter()
                    .map(|image| {
                        match embed_preview(&image.bytes, image.format, self.image_ingest_format) {
                            Some(preview) => {
                                let mime = preview.mime();
                                (preview.bytes, mime, preview.reencoded, preview.width)
                            }
                            None => (image.bytes.clone(), image.mime(), false, 0),
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            };
        if embedded
            .iter()
            .any(|(bytes, ..)| bytes.len() > MAX_BASE64_EMBED_BYTES)
        {
            // The row is disabled in this state; this is the same rule at the authority. Put the
            // prompt back so the reader can choose media/ instead of pasting again.
            self.image_paste_prompt = Some(prompt);
            self.show_notice(tr(
                "Images larger than 2 MB cannot be embedded as base64; copy them into media/ instead",
            ));
            cx.notify();
            return false;
        }

        if choice == ImagePasteChoice::FileUrl
            && prompt
                .images
                .iter()
                .any(|image| image.source_path.is_none())
        {
            // The modal disables the row in this state; this is the same rule at the authority.
            self.show_notice(tr("The clipboard holds pixels, not a file path"));
            cx.notify();
            return false;
        }

        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_millis())
            .unwrap_or(0);
        let mut inserted: Vec<String> = Vec::with_capacity(prompt.images.len());
        let mut used_names = HashSet::new();
        let mut deduplicated = Vec::new();
        for (index, image) in prompt.images.iter().enumerate() {
            match choice {
                ImagePasteChoice::Media | ImagePasteChoice::Original => {
                    if let Err(message) = self.ensure_media_folder() {
                        self.show_notice(message);
                        cx.notify();
                        return false;
                    }
                    let stem = image
                        .stem()
                        .unwrap_or_else(|| image.generated_stem(stamp, index));
                    let target = match self.store_pasted_image(
                        image,
                        &stem,
                        &mut used_names,
                        &mut deduplicated,
                        choice == ImagePasteChoice::Original,
                    ) {
                        Ok(target) => target,
                        Err(message) => {
                            self.show_notice(message);
                            cx.notify();
                            return false;
                        }
                    };
                    // A link is relative to the note, because Obsidian resolves it there.
                    let link =
                        relative_vault_link(&note_path, &target).unwrap_or_else(|| target.clone());
                    inserted.push(format!("![]({link})"));
                }
                ImagePasteChoice::Base64 => {
                    let (bytes, mime, ..) = &embedded[index];
                    let encoded = encode_base64(bytes);
                    inserted.push(format!("![](data:{mime};base64,{encoded})"));
                }
                ImagePasteChoice::FileUrl => {
                    let Some(path) = image.source_path.as_ref() else {
                        return false;
                    };
                    let url = file_url(path);
                    inserted.push(format!("![]({url})"));
                }
                ImagePasteChoice::NameOnly => inserted.push(image.display_name(stamp, index)),
            }
        }
        let text = inserted.join("\n");
        let insertion = self
            .vault
            .documents
            .get_mut(&prompt.document_id)
            .and_then(|document| {
                let outcome = document.editor.insert(&text).ok()?;
                document.mark_edited();
                Some(outcome)
            });
        let Some(outcome) = insertion else {
            self.show_notice(tr("The image could not be inserted"));
            cx.notify();
            return false;
        };
        self.platform_edit_applied(prompt.document_id, &outcome, cx);
        if let Some(name) = deduplicated.first() {
            self.show_notice(tr_args(
                "The identical image is already in media/; reused {name}",
                &[("name", name)],
            ));
        } else if let Some((bytes, _, true, width)) = embedded.first() {
            // Said out loud because the note does not hold the picture the reader copied: it holds
            // a preview of it, and the difference is the whole point of the feature (ADR-0245).
            let size = file_size_label_local(bytes.len());
            self.show_notice(tr_args(
                "Embedded a {width} px preview ({size})",
                &[("width", &width.to_string()), ("size", &size)],
            ));
        } else if choice == ImagePasteChoice::Original {
            self.show_notice(tr_args(
                "Inserted {count} original image(s) into media/ without compression",
                &[("count", &prompt.images.len().to_string())],
            ));
        }
        true
    }

    /// Create `<vault>/media/` unless it is already there.
    ///
    /// The folder is usually present — every note that has ever had a picture owns one — so its
    /// existence is the ordinary case, not an error. The tree is asked first because it is the one
    /// answer that is correct for every backend: an encrypted vault reports a collision from
    /// `create_folder` as a generic I/O failure, and the old code read that as "could not create the
    /// media folder" on a vault that already had one.
    fn ensure_media_folder(&mut self) -> Result<(), String> {
        let folder = VaultRelativePath(MEDIA_DIRECTORY.into());
        if let Some(node) = self.vault.tree.by_path(&folder) {
            return match node.kind {
                VaultNodeKind::Folder => Ok(()),
                _ => Err(tr_args(
                    "{name} exists but is not a folder",
                    &[("name", MEDIA_DIRECTORY)],
                )),
            };
        }
        match self.vault.storage.create_folder(&folder) {
            Ok(()) => Ok(()),
            // A folder created between the tree snapshot and this call is still a success.
            Err(StorageError::Collision)
            | Err(StorageError::Io {
                kind: StorageIoKind::AlreadyExists,
            }) => Ok(()),
            Err(error) => Err(tr_args(
                "Could not create the media folder: {error}",
                &[("error", &error.to_string())],
            )),
        }
    }

    /// Write one image under `media/`, or reuse an existing file with the same name and bytes.
    ///
    /// Deduplication is deliberately **name-first**, not a scan of the whole folder: a vault can
    /// hold thousands of pictures, and hashing all of them to answer one paste would make the paste
    /// slower every time the folder grows. The only collision worth resolving is the obvious one —
    /// the reader pastes the same `photo.jpg` twice — and that is exactly the case where the name
    /// is already taken and the bytes agree. A different picture under the same name gets `-2`,
    /// `-3`, and so on; nothing is overwritten.
    fn store_pasted_image(
        &mut self,
        image: &PastedImage,
        stem: &str,
        used_names: &mut HashSet<String>,
        deduplicated: &mut Vec<String>,
        original: bool,
    ) -> Result<String, String> {
        // Compress once, before the name loop: the media copy is capped at 1536 px on its long
        // side, transparent pictures become lossless WebP and the rest JPEG q82 (iteration 112,
        // item 11). A picture that already fits keeps its own bytes. The result is also what the
        // name's extension follows, so the file on disk and its MIME agree.
        //
        // The original choice skips that conversion entirely: the bytes the reader copied are the
        // bytes that land in `media/`, and the extension stays the source container's
        // (iteration 115, item 2).
        let stored = if original {
            None
        } else {
            convert_for_media(&image.bytes, image.format, self.image_ingest_format)
        };
        let bytes: &[u8] = stored
            .as_ref()
            .map_or(image.bytes.as_slice(), |copy| copy.bytes.as_slice());
        let extension = stored
            .as_ref()
            .map_or_else(|| image.extension(), |copy| copy.extension());
        for attempt in 1..=1000 {
            let name = if attempt == 1 {
                format!("{stem}.{extension}")
            } else {
                format!("{stem}-{attempt}.{extension}")
            };
            let target = format!("{MEDIA_DIRECTORY}/{name}");
            let path = VaultRelativePath(target.clone().into());
            // A file this same paste already wrote is not in the tree snapshot yet, so the batch
            // remembers its names. Reading it is still the right answer: a second identical file
            // under the same name is a reuse, not a reason to write `-2`.
            if used_names.contains(&name) {
                if self
                    .vault
                    .storage
                    .read(&path)
                    .is_ok_and(|loaded| loaded.bytes.as_ref() == bytes)
                {
                    deduplicated.push(name);
                    return Ok(target);
                }
                continue;
            }
            if let Some(node) = self.vault.tree.by_path(&path) {
                if matches!(node.kind, VaultNodeKind::Folder) {
                    continue;
                }
                if self
                    .vault
                    .storage
                    .read(&path)
                    .is_ok_and(|loaded| loaded.bytes.as_ref() == bytes)
                {
                    used_names.insert(name.clone());
                    deduplicated.push(name);
                    return Ok(target);
                }
                continue;
            }
            match self.vault.storage.create_file(&path, bytes) {
                Ok(_) => {
                    used_names.insert(name);
                    return Ok(target);
                }
                Err(StorageError::Collision) => continue,
                Err(error) => {
                    return Err(tr_args(
                        "Could not save the pasted image: {error}",
                        &[("error", &error.to_string())],
                    ));
                }
            }
        }
        Err(tr("Could not find a free name for the pasted image").to_owned())
    }

    /// The centred, occluding decision card. `None` when there is no paste waiting.
    /// The container the media copy is written as (iteration 113).
    ///
    /// A one-off choice for this gesture, kept for the rest of the window session so a reader who
    /// wants JPEG for every screenshot answers once. `Auto` is the default and the behaviour the
    /// paste had before the control existed, which is why it is first.
    fn render_image_format_row(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let has_svg = self.image_paste_prompt.as_ref().is_some_and(|prompt| {
            prompt
                .images
                .iter()
                .any(|image| image.format == ImageFormat::Svg)
        });
        let mut choices = div().flex().flex_wrap().items_center().gap_2().child(
            div()
                .text_size(ui_text_px(&self.app.settings, 11.0))
                .text_color(TEXT_MUTED)
                .child(tr("Save as")),
        );
        for format in ImageIngestFormat::ALL {
            if format == ImageIngestFormat::Svg && !has_svg {
                continue;
            }
            let selected = format == self.image_ingest_format;
            choices = choices.child(
                div()
                    .id(format_id(format))
                    .px_2()
                    .py_1()
                    .rounded_sm()
                    .border_1()
                    .border_color(if selected { ACCENT } else { BORDER })
                    .bg(if selected { BG_SELECTED } else { BG_TAB })
                    .text_color(if selected { ACCENT } else { TEXT })
                    .text_size(ui_text_px(&self.app.settings, 11.0))
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER))
                    .child(image_ingest_label(format))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.image_ingest_format = format;
                        cx.notify();
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(choices)
            .child(
                div()
                    .text_size(ui_text_px(&self.app.settings, 10.5))
                    .text_color(TEXT_MUTED)
                    .child(tr_args(
                        "Media copies are capped at {edge} px. Auto keeps SVG as vector, picks WebP for transparency and JPEG otherwise; PNG/WebP/JPEG rasterise an SVG.",
                        &[("edge", &MEDIA_MAX_EDGE.to_string())],
                    )),
            )
    }

    pub(super) fn render_image_paste_prompt(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let (count, bytes, has_file, warning) = {
            let prompt = self.image_paste_prompt.as_ref()?;
            (
                prompt.images.len(),
                prompt.images.iter().map(|image| image.bytes.len()).sum(),
                !prompt.images.is_empty()
                    && prompt
                        .images
                        .iter()
                        .all(|image| image.source_path.is_some()),
                prompt.original_warning,
            )
        };
        let has_svg = self.image_paste_prompt.as_ref().is_some_and(|prompt| {
            prompt
                .images
                .iter()
                .any(|image| image.format == ImageFormat::Svg)
        });
        if warning {
            return Some(self.render_original_warning_card(count, bytes, cx));
        }
        let size = file_size_label_local(bytes);
        let summary = if count == 1 {
            tr_args("One image ({size})", &[("size", &size)])
        } else {
            tr_args(
                "{count} images ({size})",
                &[("count", &count.to_string()), ("size", &size)],
            )
        };
        // `.id` comes last: on a GPUI element only the id-carrying state is clickable, and every
        // builder call after `child` hands back the stateless `Div`.
        let row_text_px = ui_text_px(&self.app.settings, 12.0);
        let row = |id: &'static str, label: &str, enabled: bool| {
            let mut element = div()
                .w_full()
                .px_3()
                .py_2()
                .rounded_md()
                .border_1()
                .border_color(BORDER)
                .flex()
                .flex_col()
                .gap_1()
                .text_size(row_text_px)
                .text_color(if enabled { TEXT } else { TEXT_MUTED });
            if enabled {
                element = element.cursor_pointer().hover(|style| style.bg(BG_HOVER));
            }
            element.id(id).child(label.to_owned())
        };
        Some(
            div()
                .id("image-paste-prompt")
                .absolute()
                .top(rems(0.0))
                .right(rems(0.0))
                .bottom(rems(0.0))
                .left(rems(0.0))
                .bg(gpui::rgba(0x00000088))
                .occlude()
                .p_6()
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
                .child(
                    div()
                        .w(rems(460.0 / 16.0))
                        .max_w(rems(460.0 / 16.0))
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
                                .text_size(ui_text_px(&self.app.settings, 15.0))
                                .text_color(TEXT)
                                .child(tr("Insert image")),
                        )
                        .child(
                            div()
                                .text_size(ui_text_px(&self.app.settings, 11.0))
                                .text_color(TEXT_MUTED)
                                .child(summary),
                        )
                        .child(self.render_image_format_row(cx))
                        .child(
                            row(
                                "image-paste-media",
                                tr("Copy into media/ and insert a link"),
                                true,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.apply_image_paste(ImagePasteChoice::Media, cx);
                                cx.notify();
                            })),
                        )
                        .child(
                            // A separate choice, not a setting: the compressed copy and the
                            // original are two different files, and the reader decides per paste
                            // which one this note should point at (iteration 115, item 2).
                            row(
                                "image-paste-original",
                                tr("Copy the original into media/ without compression"),
                                true,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.begin_original_image_paste(cx);
                                cx.notify();
                            })),
                        )
                        .child(
                            // Always offered. The note receives a **preview**, so the source's own
                            // size is not the number the ceiling applies to: a 12 MB photograph
                            // embeds as a 40 KB preview. The authority still refuses the one case
                            // that cannot work — a payload whose preview cannot be made and which
                            // is itself over the ceiling.
                            row(
                                "image-paste-base64",
                                &if has_svg
                                    && matches!(
                                        self.image_ingest_format,
                                        ImageIngestFormat::Auto | ImageIngestFormat::Svg
                                    )
                                {
                                    tr("Embed the SVG as base64 (vector)").to_owned()
                                } else {
                                    tr_args(
                                        "Embed a {edge} px preview as base64",
                                        &[("edge", &PREVIEW_MAX_EDGE.to_string())],
                                    )
                                },
                                true,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.apply_image_paste(ImagePasteChoice::Base64, cx);
                                cx.notify();
                            })),
                        )
                        .child(
                            row(
                                "image-paste-file-url",
                                if has_file {
                                    tr("Link to the original file (outside the vault)")
                                } else {
                                    tr("Link to the original file — the clipboard holds pixels, not a path")
                                },
                                has_file,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if has_file {
                                    this.apply_image_paste(ImagePasteChoice::FileUrl, cx);
                                    cx.notify();
                                }
                            })),
                        )
                        .child(
                            row(
                                "image-paste-name",
                                tr("Insert only the file name"),
                                true,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.apply_image_paste(ImagePasteChoice::NameOnly, cx);
                                cx.notify();
                            })),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .child(
                                    div()
                                        .id("image-paste-cancel")
                                        .px_3()
                                        .py_2()
                                        .rounded_md()
                                        .cursor_pointer()
                                        .hover(|style| style.bg(BG_HOVER))
                                        .text_size(ui_text_px(&self.app.settings, 12.0))
                                        .text_color(TEXT_MUTED)
                                        .child(tr("Cancel"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.cancel_image_paste(cx);
                                        })),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }
}

impl WorkspaceWindow {
    /// The confirmation shown before an oversized original is written unchanged into `media/`.
    ///
    /// This is the alert the brief asks for, not a refusal: the picture is still insertable once
    /// the reader has seen why a 20 MB phone photo is a different thing from a preview. Back
    /// returns to the choices with the paste still intact, so nothing has to be copied again.
    fn render_original_warning_card(
        &mut self,
        count: usize,
        bytes: usize,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let size = file_size_label_local(bytes);
        let summary = if count == 1 {
            tr_args("The original image is {size}.", &[("size", &size)])
        } else {
            tr_args(
                "The original images are {size} in total.",
                &[("size", &size)],
            )
        };
        div()
            .id("image-original-warning")
            .absolute()
            .top(rems(0.0))
            .right(rems(0.0))
            .bottom(rems(0.0))
            .left(rems(0.0))
            .bg(gpui::rgba(0x00000088))
            .occlude()
            .p_6()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
            .child(
                div()
                    .w(rems(460.0 / 16.0))
                    .max_w(rems(460.0 / 16.0))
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
                            .text_size(ui_text_px(&self.app.settings, 15.0))
                            .text_color(TEXT)
                            .child(tr("Insert the original image?")),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 11.0))
                            .text_color(TEXT_MUTED)
                            .child(summary),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 11.0))
                            .text_color(TEXT)
                            .child(tr(
                                "Images above 4 MB or 4096 × 4096 px are inserted without compression and may display slowly or use a lot of memory.",
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                div()
                                    .id("image-original-warning-back")
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .text_size(ui_text_px(&self.app.settings, 12.0))
                                    .text_color(TEXT_MUTED)
                                    .child(tr("Back"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.dismiss_original_warning(cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id("image-original-warning-insert")
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .cursor_pointer()
                                    .bg(ACCENT)
                                    .hover(|style| style.opacity(0.9))
                                    .text_size(ui_text_px(&self.app.settings, 12.0))
                                    .text_color(BG_ROOT)
                                    .child(tr("Insert anyway"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.apply_image_paste(ImagePasteChoice::Original, cx);
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }
}

/// The translated name of a container choice. A literal `tr` per branch is what the catalog
/// checker requires; the format names are product words, and a locale may keep `WebP` as it is.
pub(super) fn image_ingest_label(format: ImageIngestFormat) -> &'static str {
    match format {
        ImageIngestFormat::Auto => tr("Auto"),
        ImageIngestFormat::Png => tr("PNG"),
        ImageIngestFormat::Webp => tr("WebP"),
        ImageIngestFormat::Jpeg => tr("JPEG"),
        ImageIngestFormat::Svg => tr("SVG"),
    }
}

fn format_id(format: ImageIngestFormat) -> &'static str {
    match format {
        ImageIngestFormat::Auto => "image-paste-format-auto",
        ImageIngestFormat::Png => "image-paste-format-png",
        ImageIngestFormat::Webp => "image-paste-format-webp",
        ImageIngestFormat::Jpeg => "image-paste-format-jpeg",
        ImageIngestFormat::Svg => "image-paste-format-svg",
    }
}

/// The image format from the file's own magic bytes.
///
/// The extension is a hint, not the answer: a renamed `.png` that is really a JPEG must be written
/// with `image/jpeg` in a data URI, and the decoder chooses by bytes anyway. `None` is a file the
/// editor cannot draw, which is refused before the prompt opens.
fn detect_image_format(bytes: &[u8]) -> Option<ImageFormat> {
    if crate::inline_image::svg_dimensions(bytes).is_some() {
        return Some(ImageFormat::Svg);
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(ImageFormat::Png);
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some(ImageFormat::Jpeg);
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some(ImageFormat::Gif);
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(ImageFormat::Webp);
    }
    None
}

/// A `file://` URL for a local path.
///
/// `Path::display` is not a URL: a space would end it. Percent-encoding the characters a URL cannot
/// carry is enough here, and the path is kept absolute so the note says exactly what it reads.
fn file_url(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let mut encoded = String::with_capacity(raw.len() + 7);
    encoded.push_str("file://");
    for ch in raw.chars() {
        match ch {
            ' ' => encoded.push_str("%20"),
            '#' => encoded.push_str("%23"),
            '?' => encoded.push_str("%3F"),
            '%' => encoded.push_str("%25"),
            other => encoded.push(other),
        }
    }
    encoded
}

/// Standard base64, padded. A dozen lines beats a dependency edge for one call site; the decoder
/// on the reading side is already in `inline_image`.
fn encode_base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        let word = (u32::from(chunk[0]) << 16) | (u32::from(second) << 8) | u32::from(third);
        out.push(ALPHABET[(word >> 18) as usize & 63] as char);
        out.push(ALPHABET[(word >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[(word >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[word as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

fn file_size_label_local(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_path_becomes_a_url_that_survives_a_space() {
        assert_eq!(
            file_url(Path::new("/Users/me/My Pictures/a b.png")),
            "file:///Users/me/My%20Pictures/a%20b.png"
        );
    }

    #[test]
    fn base64_matches_the_standard_test_vectors() {
        assert_eq!(encode_base64(b""), "");
        assert_eq!(encode_base64(b"f"), "Zg==");
        assert_eq!(encode_base64(b"fo"), "Zm8=");
        assert_eq!(encode_base64(b"foo"), "Zm9v");
        assert_eq!(encode_base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(encode_base64(&[0x00, 0xff, 0x10, 0x80]), "AP8QgA==");
    }

    fn image(bytes: &[u8], format: ImageFormat) -> PastedImage {
        PastedImage {
            bytes: bytes.to_vec(),
            format,
            source_name: None,
            source_path: None,
        }
    }

    #[test]
    fn generated_names_are_unique_per_image_and_per_paste() {
        let image = image(b"png bytes", ImageFormat::Png);
        assert_ne!(image.generated_stem(7, 0), image.generated_stem(7, 1));
        assert_ne!(image.generated_stem(7, 0), image.generated_stem(8, 0));
        assert!(image.generated_stem(7, 0).starts_with("pasted-7-0-"));
    }

    #[test]
    fn an_original_name_is_kept_and_made_safe_for_a_path() {
        let mut image = image(b"png bytes", ImageFormat::Png);
        image.source_name = Some("My Photo: final?.PNG".to_owned());
        assert_eq!(image.stem().as_deref(), Some("My-Photo-final"));
        assert_eq!(image.display_name(7, 0), "My Photo: final?.PNG");
        image.source_name = None;
        assert!(image.display_name(7, 0).ends_with(".png"));
    }

    /// The warning is a strict "more than": exactly 4 MB or exactly 4096 px is still ordinary.
    #[test]
    fn the_original_warning_starts_above_four_megabytes_or_4096_pixels() {
        assert!(!original_needs_warning(
            ORIGINAL_WARNING_BYTES,
            ORIGINAL_WARNING_EDGE,
            ORIGINAL_WARNING_EDGE
        ));
        assert!(original_needs_warning(ORIGINAL_WARNING_BYTES + 1, 10, 10));
        assert!(original_needs_warning(10, ORIGINAL_WARNING_EDGE + 1, 10));
        assert!(original_needs_warning(10, 10, ORIGINAL_WARNING_EDGE + 1));
    }

    #[test]
    fn file_bytes_are_detected_by_their_magic_number() {
        assert_eq!(
            detect_image_format(b"\x89PNG\r\n\x1a\nrest"),
            Some(ImageFormat::Png)
        );
        assert_eq!(
            detect_image_format(&[0xff, 0xd8, 0xff, 0x00]),
            Some(ImageFormat::Jpeg)
        );
        assert_eq!(detect_image_format(b"GIF89a..."), Some(ImageFormat::Gif));
        assert_eq!(
            detect_image_format(b"RIFF\0\0\0\0WEBPVP8 "),
            Some(ImageFormat::Webp)
        );
        assert_eq!(detect_image_format(b"not an image"), None);
    }

    const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="8"><rect width="10" height="8" fill="#f00"/></svg>"##;

    #[test]
    fn a_valid_svg_is_detected_and_an_invalid_one_is_refused() {
        assert_eq!(detect_image_format(SVG.as_bytes()), Some(ImageFormat::Svg));
        assert_eq!(
            detect_image_format(b"<svg xmlns=\"http://www.w3.org/2000/svg\"><broken"),
            None
        );
        assert_eq!(
            detect_image_format(b"<html><body>not an svg document</body></html>"),
            None
        );
    }

    #[test]
    fn an_svg_data_uri_decodes_and_malformed_svg_is_rejected() {
        let uri = format!(
            "data:image/svg+xml;base64,{}",
            encode_base64(SVG.as_bytes())
        );
        let pasted = PastedImage::from_svg_data_uri(&uri).expect("valid svg data uri");
        assert_eq!(pasted.format, ImageFormat::Svg);
        assert_eq!(pasted.mime(), "image/svg+xml");
        assert_eq!(pasted.extension(), "svg");
        assert!(PastedImage::from_svg_data_uri("data:text/plain;base64,SGk=").is_none());
        let bad = format!(
            "data:image/svg+xml;base64,{}",
            encode_base64(b"<svg><broken")
        );
        assert!(PastedImage::from_svg_data_uri(&bad).is_none());
    }
}
