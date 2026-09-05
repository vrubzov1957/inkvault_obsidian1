use async_channel::{Receiver, Sender};
use gpui::RenderImage;
use inkvault_core::{DocumentId, Revision, display_map::EmbeddedImageContentKey};
use std::{
    collections::{HashMap, HashSet},
    io::Cursor,
    sync::Arc,
    thread,
};

const MAX_ENCODED_DATA_URI_BYTES: usize = 32 * 1024 * 1024;
const MAX_IMAGE_DIMENSION: u32 = 8192;
const MAX_DECODED_IMAGE_BYTES: usize = 64 * 1024 * 1024;
pub const INLINE_IMAGE_CACHE_MAX_BYTES: usize = 128 * 1024 * 1024;

/// Content identity is computed once by the DisplayMap while it already scans the target.
pub type InlineImageKey = EmbeddedImageContentKey;

/// One virtual editor row waiting for an in-flight content-keyed image decode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InlineImageOwner {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub line_index: usize,
}

#[derive(Clone, Debug)]
pub struct InlineImageRequest {
    pub key: InlineImageKey,
    pub target: String,
}

#[derive(Debug)]
pub struct InlineImageResult {
    pub key: InlineImageKey,
    pub decoded: Result<DecodedInlineImage, String>,
}

#[derive(Debug)]
pub struct DecodedInlineImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub struct InlineImageWorker {
    pub requests: Sender<InlineImageRequest>,
    pub results: Receiver<InlineImageResult>,
}

impl InlineImageWorker {
    #[must_use]
    pub fn spawn(capacity: usize) -> Self {
        let (request_tx, request_rx) = async_channel::bounded(capacity.max(2));
        let (result_tx, result_rx) = async_channel::bounded(capacity.max(2));
        thread::Builder::new()
            .name("inkvault-inline-image".into())
            .spawn(move || worker_loop(request_rx, result_tx))
            .expect("failed to start inline image worker");
        Self {
            requests: request_tx,
            results: result_rx,
        }
    }
}

fn worker_loop(rx: Receiver<InlineImageRequest>, tx: Sender<InlineImageResult>) {
    while let Ok(request) = rx.recv_blocking() {
        let result = InlineImageResult {
            key: request.key,
            decoded: decode_data_image(&request.target),
        };
        let _ = tx.send_blocking(result);
    }
}

#[derive(Clone)]
pub enum InlineImageState {
    Pending,
    Ready {
        image: Arc<RenderImage>,
        width: u32,
        height: u32,
    },
    Failed,
}

struct InlineImageCacheEntry {
    state: InlineImageState,
    waiters: HashSet<InlineImageOwner>,
    decoded_bytes: usize,
    last_access: u64,
}

#[derive(Default)]
pub struct InlineImageCache {
    entries: HashMap<InlineImageKey, InlineImageCacheEntry>,
    decoded_bytes: usize,
    access_tick: u64,
    evicted_images: Vec<Arc<RenderImage>>,
}

impl InlineImageCache {
    fn bump_access_tick(&mut self) -> u64 {
        self.access_tick = self.access_tick.saturating_add(1);
        self.access_tick
    }

    /// Returns the current state. Pending consumers are registered as waiters so one content-keyed
    /// decode can invalidate every current row that needs the image without duplicating work.
    pub fn get(
        &mut self,
        key: InlineImageKey,
        owner: InlineImageOwner,
    ) -> Option<InlineImageState> {
        let tick = self.bump_access_tick();
        let entry = self.entries.get_mut(&key)?;
        entry.last_access = tick;
        if matches!(&entry.state, InlineImageState::Pending) {
            entry.waiters.insert(owner);
        }
        Some(entry.state.clone())
    }

    pub fn mark_pending(&mut self, key: InlineImageKey, owner: InlineImageOwner) {
        let tick = self.bump_access_tick();
        match self.entries.get_mut(&key) {
            Some(entry) => {
                entry.last_access = tick;
                if matches!(&entry.state, InlineImageState::Pending) {
                    entry.waiters.insert(owner);
                }
            }
            None => {
                self.entries.insert(
                    key,
                    InlineImageCacheEntry {
                        state: InlineImageState::Pending,
                        waiters: HashSet::from([owner]),
                        decoded_bytes: 0,
                        last_access: tick,
                    },
                );
            }
        }
    }

    /// Materializes the already-decoded RGBA buffer into GPUI's lightweight image wrapper on the
    /// UI thread. Expensive parsing/decompression stays in `inkvault-inline-image`.
    ///
    /// Returns the exact document/revision rows that were waiting while this content key decoded.
    pub fn apply_result(&mut self, result: InlineImageResult) -> Vec<InlineImageOwner> {
        let waiters = self
            .entries
            .remove(&result.key)
            .map(|entry| {
                if let InlineImageState::Ready { image, .. } = entry.state {
                    self.decoded_bytes = self.decoded_bytes.saturating_sub(entry.decoded_bytes);
                    self.evicted_images.push(image);
                }
                entry.waiters
            })
            .unwrap_or_default();
        let tick = self.bump_access_tick();

        let (state, decoded_bytes) = match result.decoded {
            Ok(decoded) => {
                let bytes = decoded.pixels.len();
                if bytes > MAX_DECODED_IMAGE_BYTES {
                    (InlineImageState::Failed, 0)
                } else {
                    self.evict_ready_to_fit(bytes);
                    if self.decoded_bytes.saturating_add(bytes) > INLINE_IMAGE_CACHE_MAX_BYTES {
                        (InlineImageState::Failed, 0)
                    } else if let Some(buffer) =
                        image::RgbaImage::from_raw(decoded.width, decoded.height, decoded.pixels)
                    {
                        let image = Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]));
                        self.decoded_bytes = self.decoded_bytes.saturating_add(bytes);
                        (
                            InlineImageState::Ready {
                                image,
                                width: decoded.width,
                                height: decoded.height,
                            },
                            bytes,
                        )
                    } else {
                        (InlineImageState::Failed, 0)
                    }
                }
            }
            Err(_) => (InlineImageState::Failed, 0),
        };

        self.entries.insert(
            result.key,
            InlineImageCacheEntry {
                state,
                waiters: HashSet::new(),
                decoded_bytes,
                last_access: tick,
            },
        );
        waiters.into_iter().collect()
    }

    fn evict_ready_to_fit(&mut self, incoming_bytes: usize) {
        while self.decoded_bytes.saturating_add(incoming_bytes) > INLINE_IMAGE_CACHE_MAX_BYTES {
            let candidate = self
                .entries
                .iter()
                .filter(|(_, entry)| matches!(&entry.state, InlineImageState::Ready { .. }))
                .min_by_key(|(_, entry)| entry.last_access)
                .map(|(key, _)| *key);
            let Some(candidate) = candidate else {
                break;
            };
            let Some(entry) = self.entries.remove(&candidate) else {
                break;
            };
            self.decoded_bytes = self.decoded_bytes.saturating_sub(entry.decoded_bytes);
            if let InlineImageState::Ready { image, .. } = entry.state {
                // GPU sprite-atlas cleanup needs `Window::drop_image`, which is done at the start
                // of the next render where a Window is available.
                self.evicted_images.push(image);
            }
        }
    }

    pub fn take_evicted_images(&mut self) -> Vec<Arc<RenderImage>> {
        std::mem::take(&mut self.evicted_images)
    }
}

#[must_use]
pub fn supported_data_image_target(target: &str) -> bool {
    data_uri_parts(target).is_some()
}

fn decode_data_image(target: &str) -> Result<DecodedInlineImage, String> {
    if target.len() > MAX_ENCODED_DATA_URI_BYTES {
        return Err("encoded image payload exceeds the preview limit".into());
    }
    let (_, payload) = data_uri_parts(target)
        .ok_or_else(|| "unsupported or malformed data image URI".to_owned())?;
    let bytes = decode_base64(payload)?;
    if bytes.is_empty() {
        return Err("empty image payload".into());
    }

    // Probe dimensions before a full decode so a small compressed image cannot expand to an
    // unbounded bitmap. This check runs off the UI thread together with the actual decode.
    let reader = image::ImageReader::new(Cursor::new(bytes.as_slice()))
        .with_guessed_format()
        .map_err(|_| "could not identify image format".to_owned())?;
    let format = reader
        .format()
        .ok_or_else(|| "could not identify image format".to_owned())?;
    let (width, height) = reader
        .into_dimensions()
        .map_err(|_| "could not read image dimensions".to_owned())?;
    validate_dimensions(width, height)?;

    // `image` 0.25.x supports strict width/height limits plus a best-effort allocation limit.
    // Apply both in addition to our explicit post-decode byte check.
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(MAX_DECODED_IMAGE_BYTES as u64);
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes.as_slice()), format);
    reader.limits(limits);
    let decoded = reader
        .decode()
        .map_err(|_| "could not decode embedded image".to_owned())?;
    let width = decoded.width();
    let height = decoded.height();
    validate_dimensions(width, height)?;
    let pixels = decoded.to_rgba8().into_raw();
    if pixels.len() > MAX_DECODED_IMAGE_BYTES {
        return Err("decoded image exceeds the preview memory limit".into());
    }
    Ok(DecodedInlineImage {
        width,
        height,
        pixels,
    })
}

fn validate_dimensions(width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err("image has zero dimensions".into());
    }
    if width > MAX_IMAGE_DIMENSION || height > MAX_IMAGE_DIMENSION {
        return Err("image dimensions exceed the preview limit".into());
    }
    let bytes = usize::try_from(width)
        .ok()
        .and_then(|width| {
            usize::try_from(height)
                .ok()
                .map(|height| width.saturating_mul(height).saturating_mul(4))
        })
        .unwrap_or(usize::MAX);
    if bytes > MAX_DECODED_IMAGE_BYTES {
        return Err("decoded image exceeds the preview memory limit".into());
    }
    Ok(())
}

fn data_uri_parts(target: &str) -> Option<(&str, &str)> {
    let (metadata, payload) = target.split_once(',')?;
    let mut parts = metadata.split(';');
    let mime = parts.next()?;
    if !matches!(
        mime,
        "data:image/png"
            | "data:image/jpeg"
            | "data:image/jpg"
            | "data:image/webp"
            | "data:image/gif"
    ) {
        return None;
    }
    if !parts.any(|part| part.eq_ignore_ascii_case("base64")) {
        return None;
    }
    Some((mime, payload))
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let mut output = Vec::with_capacity(input.len().saturating_mul(3) / 4);
    let mut quartet = [0_u8; 4];
    let mut len = 0usize;
    let mut saw_padding = false;

    for byte in input.bytes() {
        if byte.is_ascii_whitespace() {
            continue;
        }
        if saw_padding && byte != b'=' {
            return Err("invalid base64 padding".into());
        }
        quartet[len] = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => {
                saw_padding = true;
                64
            }
            _ => return Err("invalid base64 character".into()),
        };
        len += 1;
        if len == 4 {
            if quartet[0] == 64 || quartet[1] == 64 {
                return Err("invalid base64 padding".into());
            }
            output.push((quartet[0] << 2) | (quartet[1] >> 4));
            if quartet[2] != 64 {
                output.push((quartet[1] << 4) | (quartet[2] >> 2));
            }
            if quartet[3] != 64 {
                if quartet[2] == 64 {
                    return Err("invalid base64 padding".into());
                }
                output.push((quartet[2] << 6) | quartet[3]);
            }
            len = 0;
            quartet = [0; 4];
        }
    }
    if len != 0 {
        return Err("truncated base64 payload".into());
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_decoder_handles_padding() {
        assert_eq!(decode_base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(decode_base64("TQ==").unwrap(), b"M");
    }

    #[test]
    fn only_supported_base64_image_data_uris_are_accepted() {
        assert!(supported_data_image_target("data:image/png;base64,AAAA"));
        assert!(supported_data_image_target("data:image/jpeg;base64,AAAA"));
        assert!(!supported_data_image_target("data:text/plain;base64,AAAA"));
        assert!(!supported_data_image_target(
            "https://example.com/image.png"
        ));
    }

    #[test]
    fn one_content_key_coalesces_waiters_across_document_revisions() {
        let key = EmbeddedImageContentKey {
            hash_a: 1,
            hash_b: 2,
            len: 4,
        };
        let first = InlineImageOwner {
            document_id: DocumentId(1),
            revision: Revision(10),
            line_index: 4,
        };
        let second = InlineImageOwner {
            document_id: DocumentId(1),
            revision: Revision(11),
            line_index: 4,
        };
        let mut cache = InlineImageCache::default();
        cache.mark_pending(key, first);
        assert!(matches!(
            cache.get(key, second),
            Some(InlineImageState::Pending)
        ));
        let waiters = cache.apply_result(InlineImageResult {
            key,
            decoded: Err("fixture failure".into()),
        });
        assert_eq!(waiters.len(), 2);
        assert!(waiters.contains(&first));
        assert!(waiters.contains(&second));
    }

    #[test]
    fn one_pixel_png_decodes_with_bounded_dimensions() {
        let uri = concat!(
            "data:image/png;base64,",
            "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
        );
        let decoded = decode_data_image(uri).expect("decode");
        assert_eq!((decoded.width, decoded.height), (1, 1));
        assert_eq!(decoded.pixels.len(), 4);
    }
}
