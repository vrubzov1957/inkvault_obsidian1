//! Network images: finding them in a note, and turning them into files beside it.
//!
//! Rendering a remote image is a decision the reader makes per note, because it is the one thing in
//! a plain Markdown file that silently tells a third party "someone opened this note, from this
//! address, now". So this module has two jobs and no third one:
//!
//! * [`scan_network_images`] answers "does this note reference anything remote, and exactly where in
//!   the source", which is what the prompt and the rewrite both need.
//! * [`LocaliseWorker`] fetches those targets off the UI thread, writes them into a vault `media/`
//!   directory, and returns the rewritten source. The caller applies it as one transaction.
//!
//! Fetching itself stays in `inline_image`: one HTTP path, one set of limits, one place to change.

use crate::image_preview::{ImageIngestFormat, convert_for_media, sniff_format};
use crate::inline_image::{InlineImageSource, fetch_remote_image};
use inkvault_core::{DocumentId, Revision};
use std::{
    collections::HashSet,
    path::{Component, Path, PathBuf},
    sync::Arc,
    thread,
};

/// The vault-relative directory localised images are written into.
pub const MEDIA_DIRECTORY: &str = "media";

/// One `![label](url)` whose target has to be fetched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetworkImageTarget {
    /// The bytes of the *target* in the source, trimmed of surrounding whitespace — the range the
    /// rewrite replaces, and only that range, so the label and the surrounding prose survive.
    pub range: std::ops::Range<usize>,
    pub url: String,
}

/// Find every remote image target in a note's source, in source order.
///
/// A fenced code block is skipped: an example of an image in documentation is not an image, and a
/// prompt that appears because a note *quotes* a URL would be a prompt the reader cannot satisfy.
/// Only the `![alt](target)` form is recognised — Obsidian embeds a URL with that syntax, never with
/// `![[…]]`, which names a vault file.
#[must_use]
pub fn scan_network_images(source: &str) -> Vec<NetworkImageTarget> {
    if !source.contains("![") {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut in_fence = false;
    let mut line_start = 0usize;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            line_start += line.len();
            continue;
        }
        if !in_fence {
            scan_line(line, line_start, &mut out);
        }
        line_start += line.len();
    }
    out
}

fn scan_line(line: &str, line_start: usize, out: &mut Vec<NetworkImageTarget>) {
    let mut cursor = 0usize;
    while let Some(offset) = line[cursor..].find("![") {
        let open = cursor + offset;
        let Some(label_rel) = line[open + 2..].find("](") else {
            return;
        };
        let target_start = open + 2 + label_rel + 2;
        let Some(target_rel) = line[target_start..].find(')') else {
            return;
        };
        let target_end = target_start + target_rel;
        let raw = &line[target_start..target_end];
        let url = raw.trim();
        if is_remote_url(url) {
            let lead = raw.len() - raw.trim_start().len();
            out.push(NetworkImageTarget {
                range: line_start + target_start + lead
                    ..line_start + target_start + lead + url.len(),
                url: url.to_owned(),
            });
        }
        cursor = target_end + 1;
    }
}

fn is_remote_url(target: &str) -> bool {
    let Some(rest) = target
        .strip_prefix("https://")
        .or_else(|| target.strip_prefix("http://"))
    else {
        return false;
    };
    !rest.is_empty() && !rest.starts_with('/')
}

/// Replace every target range with its local link, keeping everything else byte-identical.
///
/// `replacements` must be sorted by range start and non-overlapping; both hold by construction
/// because [`scan_network_images`] walks the source forward and never revisits a byte.
#[must_use]
pub fn rewrite_targets(source: &str, replacements: &[(std::ops::Range<usize>, String)]) -> String {
    let mut out = String::with_capacity(source.len());
    let mut cursor = 0usize;
    for (range, link) in replacements {
        if range.start < cursor || range.end > source.len() {
            continue;
        }
        out.push_str(&source[cursor..range.start]);
        out.push_str(link);
        cursor = range.end;
    }
    out.push_str(&source[cursor..]);
    out
}

/// The directory a localised image is written into, chosen so the link written back into the note can
/// always resolve.
///
/// The vault's own `media/` is the convention, and it is what the reader sees for a note that lives
/// inside the vault. But the *note* is what the link is written into, and `relative_link` refuses two
/// paths that share no directory — which is exactly what an external note looks like: its original
/// folder is outside the vault root, and the vault's `media/` is not on any path from it. Localising
/// such a note used to fetch every image, write every file, and then fail the *link* step for all of
/// them, so the note kept its `https://` targets and the reader saw "nothing was saved" while the
/// files sat in the vault's media folder (iteration 97, item 3c).
///
/// So the folder follows the note: the vault's `media/` when the note is inside the vault, and a
/// `media/` beside the note when it is not. Both answers are one `media/x.jpg` away from the note.
#[must_use]
pub fn media_directory_for(vault_root: &Path, note_dir: &Path) -> PathBuf {
    let inside = note_dir
        .canonicalize()
        .unwrap_or_else(|_| note_dir.to_path_buf())
        .starts_with(
            vault_root
                .canonicalize()
                .unwrap_or_else(|_| vault_root.to_path_buf()),
        );
    if inside {
        vault_root.join(MEDIA_DIRECTORY)
    } else {
        note_dir.join(MEDIA_DIRECTORY)
    }
}

/// Resolve a link between two paths already expressed in the vault's logical namespace.
/// Unlike `relative_link`, this does not require a native root path and is therefore suitable for
/// encrypted containers whose contents have no corresponding plaintext OS paths.
#[must_use]
pub fn relative_vault_link(note_path: &str, target_path: &str) -> Option<String> {
    fn components(path: &str) -> Option<Vec<&str>> {
        if path.is_empty() || path.starts_with('/') || path.contains('\\') || path.contains('\0') {
            return None;
        }
        let parts = path.split('/').collect::<Vec<_>>();
        if parts
            .iter()
            .any(|part| part.is_empty() || *part == "." || *part == ".." || part.contains(':'))
        {
            return None;
        }
        Some(parts)
    }
    let mut from = components(note_path)?;
    from.pop(); // the note file is not a directory
    let to = components(target_path)?;
    let shared = from
        .iter()
        .zip(to.iter())
        .take_while(|(a, b)| a == b)
        .count();
    let mut segments = Vec::new();
    segments.extend(std::iter::repeat_n("..", from.len().saturating_sub(shared)));
    segments.extend(to[shared..].iter().copied());
    if segments.is_empty() {
        return None;
    }
    Some(segments.join("/"))
}

/// A link from `note_dir` to `file`, as a POSIX-style path relative to the note.
///
/// Obsidian resolves a relative image link against the note, so a vault-level `media/` folder is
/// `media/x.png` only for a note at the vault root and `../media/x.png` for anything one level down.
/// Getting this wrong is invisible until the note is opened from a different folder.
#[must_use]
pub fn relative_link(note_dir: &Path, file: &Path) -> Option<String> {
    let from: Vec<Component<'_>> = note_dir.components().collect();
    let to: Vec<Component<'_>> = file.components().collect();
    let shared = from
        .iter()
        .zip(to.iter())
        .take_while(|(a, b)| a == b)
        .count();
    // Two absolute paths under different roots share exactly `/`. Climbing out of the vault and
    // back down into it would produce a link that leaves and re-enters the tree, so a shared
    // *directory* is what makes the walk meaningful — a shared root is not enough.
    if !from[..shared]
        .iter()
        .any(|component| matches!(component, Component::Normal(_)))
    {
        return None;
    }
    let mut segments: Vec<String> = Vec::new();
    for component in &from[shared..] {
        if matches!(component, Component::Normal(_)) {
            segments.push("..".to_owned());
        }
    }
    for component in &to[shared..] {
        match component {
            Component::Normal(value) => segments.push(value.to_string_lossy().into_owned()),
            _ => return None,
        }
    }
    Some(segments.join("/"))
}

/// A file name for a localised image: the URL's own stem when it is usable, plus a short hash of the
/// whole URL so two different images with the same name cannot overwrite each other, and the
/// extension of what was actually fetched rather than of what the URL claimed.
#[must_use]
pub fn media_file_name(url: &str, extension: &str) -> String {
    // Only the *path* of the URL names the file. A bare `https://example.com/` has no path at all,
    // and naming that file `example.png` would put a host name in the reader's media folder.
    let after_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    let path = after_scheme
        .find('/')
        .map_or("", |slash| &after_scheme[slash..]);
    let stem = path
        .split(['?', '#'])
        .next()
        .unwrap_or(path)
        .rsplit('/')
        .find(|segment| !segment.is_empty())
        .map(sanitise_stem)
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "image".to_owned());
    let hash = short_hash(url);
    format!("{stem}-{hash}.{extension}")
}

fn sanitise_stem(segment: &str) -> String {
    let without_extension = match segment.rsplit_once('.') {
        Some((stem, extension))
            if !stem.is_empty() && extension.len() <= 5 && !extension.is_empty() =>
        {
            stem
        }
        _ => segment,
    };
    let mut out = String::with_capacity(without_extension.len());
    for character in without_extension.chars() {
        if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
            out.push(character.to_ascii_lowercase());
        } else if character.is_alphanumeric() {
            out.push(character);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-');
    // A stem long enough to matter is also long enough to be unreadable in a file listing.
    trimmed.chars().take(48).collect()
}

fn short_hash(value: &str) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in value.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:08x}", (hash ^ (hash >> 32)) as u32)
}

/// The extension of the bytes we actually received, when it is one this build can decode.
///
/// A URL lies: `…/photo` has no extension, `…/photo.php` is a JPEG, and `…/x.svg` is a format the
/// `image` crate here has no decoder for. Naming the file after the bytes is what makes the link
/// written back into the note resolve on the next open.
#[must_use]
pub fn decodable_extension(bytes: &[u8]) -> Option<&'static str> {
    use image::ImageFormat;
    let format = image::guess_format(bytes).ok()?;
    match format {
        ImageFormat::Png => Some("png"),
        ImageFormat::Jpeg => Some("jpg"),
        ImageFormat::WebP => Some("webp"),
        ImageFormat::Gif => Some("gif"),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct LocaliseRequest {
    pub document_id: DocumentId,
    /// The revision the ranges were computed against. A rewrite that lands on a different revision
    /// would splice offsets into text it never described, so the result is discarded instead.
    pub revision: Revision,
    pub source: Arc<str>,
    pub targets: Vec<NetworkImageTarget>,
    pub media_dir: PathBuf,
    pub note_dir: PathBuf,
    /// The container the downloaded picture is written as (iteration 113). The same choice the
    /// paste modal offers, so a screenshot saved from the web and one pasted from the clipboard do
    /// not end up as different formats by accident.
    pub format: ImageIngestFormat,
}

#[derive(Clone, Debug)]
pub struct LocalisedImages {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub source: String,
    pub saved: usize,
    pub failed: usize,
    /// The first failure, kept so the notice can say *why* rather than only how many.
    pub first_error: Option<String>,
}

#[derive(Debug)]
pub enum LocaliseOutcome {
    Done(LocalisedImages),
    /// Nothing was written: the media directory could not be created.
    Refused {
        document_id: DocumentId,
        message: String,
    },
}

pub struct LocaliseWorker {
    pub requests: async_channel::Sender<LocaliseRequest>,
    pub results: async_channel::Receiver<LocaliseOutcome>,
}

impl LocaliseWorker {
    #[must_use]
    pub fn spawn() -> Self {
        let (request_tx, request_rx) = async_channel::bounded(4);
        let (result_tx, result_rx) = async_channel::bounded(4);
        thread::Builder::new()
            .name("inkvault-image-localise".into())
            .spawn(move || worker_loop(&request_rx, &result_tx))
            .expect("failed to start image localise worker");
        Self {
            requests: request_tx,
            results: result_rx,
        }
    }
}

fn worker_loop(
    rx: &async_channel::Receiver<LocaliseRequest>,
    tx: &async_channel::Sender<LocaliseOutcome>,
) {
    while let Ok(request) = rx.recv_blocking() {
        let outcome = localise(&request);
        let _ = tx.send_blocking(outcome);
    }
}

fn localise(request: &LocaliseRequest) -> LocaliseOutcome {
    if let Err(error) = std::fs::create_dir_all(&request.media_dir) {
        return LocaliseOutcome::Refused {
            document_id: request.document_id,
            message: format!("could not create the media folder: {error}"),
        };
    }
    let mut replacements: Vec<(std::ops::Range<usize>, String)> =
        Vec::with_capacity(request.targets.len());
    let mut used: HashSet<String> = HashSet::new();
    let mut saved = 0usize;
    let mut failed = 0usize;
    let mut first_error = None;
    for target in &request.targets {
        let source = InlineImageSource::Remote(target.url.clone());
        let bytes = match fetch_remote_image(match &source {
            InlineImageSource::Remote(url) => url,
            _ => unreachable!("constructed as remote above"),
        }) {
            Ok(bytes) => bytes,
            Err(error) => {
                failed += 1;
                first_error.get_or_insert(error);
                continue;
            }
        };
        let Some(source_format) = sniff_format(&bytes) else {
            failed += 1;
            first_error.get_or_insert_with(|| "the response was not a decodable image".to_owned());
            continue;
        };
        // The chosen container is applied here, on the worker, before the name is picked: the
        // extension has to follow the bytes that are actually written, not the URL or the source.
        let converted = convert_for_media(&bytes, source_format, request.format);
        let (bytes, extension) = match converted {
            Some(copy) => {
                let extension = copy.extension();
                (copy.bytes, extension)
            }
            None => {
                let extension = decodable_extension(&bytes)
                    .unwrap_or_else(|| crate::image_preview::extension_for(source_format));
                (bytes, extension)
            }
        };
        let mut name = media_file_name(&target.url, extension);
        let mut attempt = 1u32;
        while !used.insert(name.clone()) {
            name = media_file_name(&target.url, extension);
            let stem = name
                .rsplit_once('.')
                .map_or(name.as_str(), |(stem, _)| stem);
            name = format!("{stem}-{attempt}.{extension}");
            attempt += 1;
        }
        let path = request.media_dir.join(&name);
        if let Err(error) = std::fs::write(&path, &bytes) {
            failed += 1;
            first_error.get_or_insert_with(|| format!("could not write {name}: {error}"));
            continue;
        }
        let Some(link) = relative_link(&request.note_dir, &path) else {
            failed += 1;
            first_error
                .get_or_insert_with(|| format!("{name} is outside the folder the note can reach"));
            continue;
        };
        replacements.push((target.range.clone(), link));
        saved += 1;
    }
    LocaliseOutcome::Done(LocalisedImages {
        document_id: request.document_id,
        revision: request.revision,
        source: rewrite_targets(&request.source, &replacements),
        saved,
        failed,
        first_error,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_markdown_image_targets_are_found_and_the_range_is_the_target_alone() {
        let source = "text\n![alt](https://example.com/a.png)\n";
        let found = scan_network_images(source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].url, "https://example.com/a.png");
        assert_eq!(&source[found[0].range.clone()], "https://example.com/a.png");
    }

    #[test]
    fn a_fenced_code_block_is_not_scanned() {
        let source = "```md\n![alt](https://example.com/a.png)\n```\n";
        assert!(scan_network_images(source).is_empty());
        let after =
            "```\n![alt](https://example.com/a.png)\n```\n![b](https://example.com/b.png)\n";
        assert_eq!(scan_network_images(after).len(), 1);
    }

    #[test]
    fn a_local_target_is_not_a_network_image() {
        let source = "![a](media/a.png) ![b](https://example.com/b.png) ![c](ftp://x/y.png)";
        let found = scan_network_images(source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].url, "https://example.com/b.png");
    }

    #[test]
    fn the_rewrite_touches_only_the_targets() {
        let source = "a ![alt](https://x/a.png) b ![two](https://x/b.png) c";
        let found = scan_network_images(source);
        let replacements: Vec<_> = found
            .iter()
            .map(|target| (target.range.clone(), format!("media/{}", target.url.len())))
            .collect();
        let rewritten = rewrite_targets(source, &replacements);
        assert_eq!(rewritten, "a ![alt](media/15) b ![two](media/15) c");
    }

    #[test]
    fn a_link_is_relative_to_the_note_and_not_to_the_vault() {
        assert_eq!(
            relative_link(Path::new("/v"), Path::new("/v/media/a.png")).as_deref(),
            Some("media/a.png")
        );
        assert_eq!(
            relative_link(Path::new("/v/notes/deep"), Path::new("/v/media/a.png")).as_deref(),
            Some("../../media/a.png")
        );
        assert_eq!(
            relative_link(Path::new("/other"), Path::new("/v/media/a.png")),
            None
        );
    }

    #[test]
    fn a_name_survives_a_url_that_has_no_usable_stem() {
        assert_eq!(media_file_name("https://x/photo", "jpg"), {
            format!("photo-{}.jpg", short_hash("https://x/photo"))
        });
        assert!(media_file_name("https://x/", "png").starts_with("image-"));
        assert!(media_file_name("https://x/a%20b.png", "png").starts_with("a-20b-"));
        // The host never becomes the file name.
        assert!(media_file_name("https://example.com/", "png").starts_with("image-"));
    }

    #[test]
    fn a_short_hash_separates_two_urls_with_one_name() {
        assert_ne!(
            media_file_name("https://a/x.png", "png"),
            media_file_name("https://b/x.png", "png")
        );
    }

    #[test]
    fn the_media_folder_is_one_the_note_can_reach() {
        // A note inside the vault keeps the vault-level convention.
        assert_eq!(
            media_directory_for(Path::new("/v"), Path::new("/v/notes")),
            PathBuf::from("/v/media")
        );
        // A note outside the vault — the external-file case — gets a folder beside itself, because
        // the vault's `media/` shares no directory with it and the link would not resolve.
        let external_note = Path::new("/elsewhere/1212");
        let external_media = media_directory_for(Path::new("/v"), external_note);
        assert_eq!(external_media, PathBuf::from("/elsewhere/1212/media"));
        // The proof that the choice is the right one: both links resolve, and both are what the
        // rewrite writes into the note.
        assert_eq!(
            relative_link(
                Path::new("/v/notes"),
                &media_directory_for(Path::new("/v"), Path::new("/v/notes")).join("a.jpg")
            )
            .as_deref(),
            Some("../media/a.jpg")
        );
        assert_eq!(
            relative_link(external_note, &external_media.join("a.jpg")).as_deref(),
            Some("media/a.jpg")
        );
    }

    #[test]
    fn logical_vault_links_do_not_need_native_paths() {
        assert_eq!(
            relative_vault_link("note.md", "media/x.png").as_deref(),
            Some("media/x.png")
        );
        assert_eq!(
            relative_vault_link("notes/note.md", "notes/media/x.png").as_deref(),
            Some("media/x.png")
        );
        assert_eq!(
            relative_vault_link("notes/note.md", "media/x.png").as_deref(),
            Some("../media/x.png")
        );
        assert_eq!(
            relative_vault_link("notes/daily/note.md", "media/x.png").as_deref(),
            Some("../../media/x.png")
        );
        assert_eq!(relative_vault_link("notes/note.md", "../outside.png"), None);
        assert_eq!(
            relative_vault_link("notes/note.md", "/tmp/outside.png"),
            None
        );
    }
}
