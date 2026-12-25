use async_channel::{Receiver, Sender};
use gpui::RenderImage;
use inkvault_core::{
    DocumentId, Revision, VaultRelativePath,
    display_map::{EmbeddedImageContentKey, image_content_key},
    vault::storage::{StorageEntryKind, VaultStorage},
};
use latex_rust::{
    Color, Dim, MathBox, MathFont, MathStyle, PngOptions, layout_with_em_size_pt, parse, render_png,
};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    fmt,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU32, Ordering},
    },
    thread,
    time::{Duration, Instant, UNIX_EPOCH},
};

const MAX_ENCODED_DATA_URI_BYTES: usize = 32 * 1024 * 1024;
/// The widest a decoded picture may be, on either axis.
///
/// Shared with [`crate::image_preview`]: a pasted picture is decoded by both modules, and a second
/// ceiling would be a second answer to "how large may a picture be" — the one thing a crafted file
/// is looking for.
pub(crate) const MAX_IMAGE_DIMENSION: u32 = 8192;
pub(crate) const MAX_DECODED_IMAGE_BYTES: usize = 64 * 1024 * 1024;
/// CPU-side ceiling for the decoded BGRA buffers the inline-image cache holds (iteration 130).
///
/// The cache also budgets an estimated GPU copy of every ready raster through
/// [`INLINE_IMAGE_CACHE_TOTAL_BUDGET_BYTES`], so this is the tighter of the two limits.
pub const INLINE_IMAGE_CACHE_MAX_BYTES: usize = 64 * 1024 * 1024;
/// Combined CPU + GPU estimate budget for the inline-image cache (iteration 130).
///
/// gpui 0.3.9's sprite atlas pads large tiles (a dedicated texture is at least 1024 px tall and
/// `etagere` bucket padding adds 25–35 %), so the GPU copy is estimated at
/// [`gpu_estimate_bytes`] of the CPU bytes. The effective CPU ceiling is therefore
/// `128 / 2.25 ≈ 56.9 MiB`, which holds 8–14 display-sized rasters — more than the 3–6 the
/// editor paints at once.
pub const INLINE_IMAGE_CACHE_TOTAL_BUDGET_BYTES: usize = 128 * 1024 * 1024;
/// Source photographs are downscaled before they enter the cache (iteration 130), so the source
/// limits are separate from the output ceilings above: a 24 MP camera photo now decodes instead of
/// failing at the old 16.78 MP cap.
const MAX_SOURCE_IMAGE_DIMENSION: u32 = 16384;
const MAX_SOURCE_IMAGE_PIXELS: u64 = 100_000_000;
const MAX_SOURCE_DECODE_ALLOC_BYTES: u64 = 512 * 1024 * 1024;
/// Per-SVG raster ceiling under display-targeted rasterisation (8 MiB = ~2 Mpx of BGRA).
const SVG_TARGET_MAX_RASTER_BYTES: usize = 8 * 1024 * 1024;
/// Display-targeted rasters round their width to this bucket, so a window resize re-decodes at
/// most once per 64 px.
const RASTER_BUCKET_PX: f32 = 64.0;
/// A `Failed` entry retries after this delay instead of staying in the cache forever.
const FAILED_RETRY_AFTER: Duration = Duration::from_secs(30);
/// Ready rasters of inactive documents are dropped after this grace once the active document
/// changes, so switching files releases the old file's memory without a hard clear on every tab
/// change.
const INACTIVE_DOCUMENT_GRACE: Duration = Duration::from_secs(15);
/// How long a resolved file stamp (`path -> mtime, len`) is reused on the paint thread before the
/// file is checked again, so an externally replaced image gets a new cache key without a `stat`
/// on every frame.
const FILE_STAMP_TTL: Duration = Duration::from_secs(2);

/// Estimated GPU bytes for one cached raster: its pixel buffer plus 25 % for atlas padding.
#[must_use]
fn gpu_estimate_bytes(cpu_bytes: usize) -> usize {
    cpu_bytes.saturating_add(cpu_bytes / 4)
}

/// Whether a CPU buffer of this size overflows the combined CPU + GPU budget.
#[must_use]
fn total_budget_exceeded(cpu_bytes: usize) -> bool {
    cpu_bytes.saturating_add(gpu_estimate_bytes(cpu_bytes)) > INLINE_IMAGE_CACHE_TOTAL_BUDGET_BYTES
}
/// The window's HiDPI scale, as f32 bits, read by the decode worker on every request. One relaxed
/// atomic load per decode and one float compare per shell frame: nothing on the paint hot path
/// parses, allocates or waits on the worker.
static ACTIVE_DPR_BITS: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
/// Cap the HiDPI multiplier at Retina 2×: 3× phone-style densities buy no legibility on a dense
/// 960-unit diagram but quadruple the raster against the 128 MiB preview cache.
const DPR_MAX: f32 = 2.0;
/// Per-SVG raster budget for the DPR boost (4 MiB = ~1 Mpx of BGRA). A 25-diagram note at 2×
/// would otherwise evict its own cache as the reader scrolled and re-decode on every pass.
const SVG_DPR_MAX_RASTER_BYTES: usize = 4 * 1024 * 1024;

/// Publish the active window's HiDPI scale to the decode worker. Called only when the scale
/// actually changes (monitor move / display settings), never per frame.
pub fn set_active_dpr(scale: f32) {
    ACTIVE_DPR_BITS.store(scale.clamp(1.0, DPR_MAX).to_bits(), Ordering::Relaxed);
}

/// The HiDPI scale the worker is rasterising new SVGs and formulas at.
#[must_use]
pub fn active_dpr() -> f32 {
    f32::from_bits(ACTIVE_DPR_BITS.load(Ordering::Relaxed))
}
/// A local file is read whole, so its size is checked before the read rather than after.
const MAX_LOCAL_IMAGE_BYTES: u64 = MAX_ENCODED_DATA_URI_BYTES as u64;
const REMOTE_FETCH_TIMEOUT_SECS: &str = "20";
const REMOTE_CONNECT_TIMEOUT_SECS: &str = "5";
/// Extensions the decoder actually has compiled in (`image` features `png`, `jpeg`, `webp`, `gif`,
/// plus the SVG rasteriser). A local target outside this list is not read at all: `![[Some Note]]`
/// transcludes a note, not a picture, and a missing decoder would only turn it into "preview
/// unavailable".
const DECODABLE_IMAGE_EXTENSIONS: [&str; 7] = ["png", "jpg", "jpeg", "jfif", "webp", "gif", "svg"];

/// Content identity is computed once by the DisplayMap while it already scans the target.
pub type InlineImageKey = EmbeddedImageContentKey;

/// Where one embedded image's bytes come from, resolved before the decode leaves the UI thread.
///
/// The projection hands the paint path a raw target string, which is ambiguous: `media/a.png` is a
/// different file in every note, `C:\…` is not a URL, and a bare name may be neither. Resolution
/// happens once per frame in [`resolve_image_target`] and the worker receives an absolute answer, so
/// the worker never needs to know the vault layout or which note it is decoding for.
#[derive(Clone)]
pub enum InlineImageSource {
    /// The address carries the payload (`data:image/…;base64,…`).
    DataUri(String),
    /// An absolute path on this machine, inside the plain vault or outside it.
    File(PathBuf),
    /// An `http(s)` URL. A request for this only exists once the note has allowed network images.
    Remote(String),
    /// A logical object inside a vault. The worker reads it through the storage contract; it never
    /// translates the logical path into an on-disk path, so encrypted image bytes stay in memory.
    Vault {
        storage: Arc<dyn VaultStorage>,
        path: VaultRelativePath,
        namespace: String,
    },
    /// A block formula, typeset and rasterized on the worker (iteration 102, item 9).
    ///
    /// The worker is the only place LaTeX is parsed: the paint path must never pay for typesetting,
    /// and a formula that changes on every keystroke would otherwise re-typeset every frame. The
    /// pixel size is part of the source because the raster is rendered for one editor font size and
    /// displayed at a fixed 96/144 scale.
    Formula {
        latex: String,
        font_px: u32,
        display: bool,
        color: (u8, u8, u8),
    },
}

impl fmt::Debug for InlineImageSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DataUri(_) => formatter.write_str("DataUri([redacted])"),
            Self::File(path) => formatter.debug_tuple("File").field(path).finish(),
            Self::Remote(url) => formatter.debug_tuple("Remote").field(url).finish(),
            Self::Vault {
                path, namespace, ..
            } => formatter
                .debug_struct("Vault")
                .field("path", path)
                .field("namespace", namespace)
                .finish_non_exhaustive(),
            Self::Formula { latex, .. } => formatter
                .debug_struct("Formula")
                .field("latex", latex)
                .finish_non_exhaustive(),
        }
    }
}

impl PartialEq for InlineImageSource {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::DataUri(a), Self::DataUri(b)) | (Self::Remote(a), Self::Remote(b)) => a == b,
            (Self::File(a), Self::File(b)) => a == b,
            (
                Self::Vault {
                    path: a_path,
                    namespace: a_namespace,
                    ..
                },
                Self::Vault {
                    path: b_path,
                    namespace: b_namespace,
                    ..
                },
            ) => a_path == b_path && a_namespace == b_namespace,
            (
                Self::Formula {
                    latex: a_latex,
                    font_px: a_font,
                    display: a_display,
                    color: a_color,
                },
                Self::Formula {
                    latex: b_latex,
                    font_px: b_font,
                    display: b_display,
                    color: b_color,
                },
            ) => {
                a_latex == b_latex
                    && a_font == b_font
                    && a_display == b_display
                    && a_color == b_color
            }
            _ => false,
        }
    }
}

impl Eq for InlineImageSource {}

impl InlineImageSource {
    /// The cache identity for this source.
    ///
    /// `projected` is the key the DisplayMap computed while projecting, and it is trusted only for a
    /// data URI, where the target *is* the content. Re-hashing a multi-megabyte base64 payload on
    /// every paint frame is precisely what that key exists to prevent. For a file or a URL the
    /// projected key (if any) describes the *address as written in one note*, which is not unique —
    /// so the resolved identity is hashed instead, through the same function.
    #[must_use]
    pub fn cache_key(&self, projected: Option<InlineImageKey>) -> InlineImageKey {
        match self {
            // A formula is already addressed by a cheap identity string built on the UI thread;
            // re-hashing the LaTeX (and the raster, which never reaches this function) here would
            // put the formula's whole source on the per-frame hot path.
            Self::DataUri(_) | Self::Formula { .. } => {
                projected.unwrap_or_else(|| self.hash_identity())
            }
            Self::File(_) | Self::Remote(_) | Self::Vault { .. } => self.hash_identity(),
        }
    }

    fn hash_identity(&self) -> InlineImageKey {
        match self {
            Self::DataUri(target) | Self::Remote(target) => image_content_key(target),
            Self::File(path) => image_content_key(&file_identity_target(path)),
            Self::Vault {
                path, namespace, ..
            } => image_content_key(&format!("inkvault-vault:{namespace}:{}", path.0)),
            Self::Formula {
                latex,
                font_px,
                display,
                color,
            } => image_content_key(&format!(
                "inkvault-formula:v1:{font_px}:{display}:{},{},{}:{latex}",
                color.0, color.1, color.2
            )),
        }
    }

    #[must_use]
    pub fn is_remote(&self) -> bool {
        matches!(self, Self::Remote(_))
    }

    /// One block formula and the cache key that names it.
    ///
    /// The pair is built together because the key has to name every input that changes a pixel:
    /// the LaTeX, the display style, the font size and the colour. A key that omitted the colour
    /// would show a formula typeset for one theme after the reader switched to another.
    #[must_use]
    pub fn formula(
        latex: &str,
        font_px: u32,
        display: bool,
        color: (u8, u8, u8),
    ) -> (Self, InlineImageKey) {
        let source = Self::Formula {
            latex: latex.to_owned(),
            font_px,
            display,
            color,
        };
        let key = source.hash_identity();
        (source, key)
    }
}

/// Resolve one projection target against the note that contains it.
///
/// Returns `None` when the target cannot name an image at all — an empty target, a `#heading` or
/// `^block` reference, or a local path whose extension has no decoder. `None` is not a failure: the
/// caller then paints the plain `IMAGE · …` label, which is what an unresolvable target looks like.
#[must_use]
pub fn resolve_image_target(target: &str, note_dir: Option<&Path>) -> Option<InlineImageSource> {
    let target = target.trim();
    if target.is_empty() {
        return None;
    }
    if data_uri_parts(target).is_some() {
        return Some(InlineImageSource::DataUri(target.to_owned()));
    }
    if let Some(rest) = target
        .strip_prefix("https://")
        .or_else(|| target.strip_prefix("http://"))
    {
        return (!rest.is_empty()).then(|| InlineImageSource::Remote(target.to_owned()));
    }
    if let Some(path) = target.strip_prefix("file://") {
        let path = PathBuf::from(percent_decode_path(path));
        return is_decodable_image_path(&path).then_some(InlineImageSource::File(path));
    }
    let path = if let Some(home_relative) = target.strip_prefix("~/") {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(home_relative))?
    } else if Path::new(target).is_absolute() {
        PathBuf::from(target)
    } else {
        note_dir?.join(target)
    };
    is_decodable_image_path(&path).then_some(InlineImageSource::File(path))
}

/// Resolve an embedded-image target for the active vault without exposing storage details to the
/// renderer. In an encrypted vault, only logical in-vault paths, data URIs and explicitly allowed
/// remote URLs are accepted; absolute/file URLs are not translated into OS paths.
#[must_use]
pub fn resolve_image_source(
    target: &str,
    context: &InlineImageContext,
) -> Option<InlineImageSource> {
    if context.vault_storage.is_none() {
        return resolve_image_target(target, context.note_dir.as_deref());
    }

    // Data and remote targets carry their own address and are handled identically in either backend.
    if data_uri_parts(target.trim()).is_some()
        || target.trim().starts_with("https://")
        || target.trim().starts_with("http://")
    {
        return resolve_image_target(target, None);
    }

    let target = target.trim();
    if target.is_empty()
        || target.starts_with("file://")
        || target.starts_with("~/")
        || Path::new(target).is_absolute()
        || target.contains('\\')
        || target.contains('\0')
        || target.starts_with('/')
        || target
            .split('/')
            .next()
            .is_some_and(|component| component.ends_with(':'))
    {
        return None;
    }
    let note_path = context.vault_note_path.as_ref()?;
    let storage = context.vault_storage.as_ref()?.clone();
    let namespace = context.vault_namespace.as_ref()?.clone();
    let mut components = note_path.0.as_str().split('/').collect::<Vec<_>>();
    components.pop(); // the source note itself, leaving its logical parent directory
    for component in target.split('/') {
        match component {
            "" | "." => continue,
            ".." => {
                components.pop()?;
            }
            value => {
                if value.contains(':') || value.contains('\0') {
                    return None;
                }
                components.push(value);
            }
        }
    }
    if components.is_empty() {
        return None;
    }
    let path_text = components.join("/");
    let path = VaultRelativePath(path_text.into());
    if !is_decodable_image_path(Path::new(path.file_name())) {
        return None;
    }
    Some(InlineImageSource::Vault {
        storage,
        path,
        namespace,
    })
}

thread_local! {
    static FILE_STAMPS: RefCell<HashMap<PathBuf, (Instant, u128, u64)>> = RefCell::new(HashMap::new());
}

/// Read a file's `(mtime nanos, len)` stamp, reusing a two-second memo on the paint thread.
///
/// The cache key for a file must change when the file is replaced on disk, but hashing the key
/// happens for every visible picture on every frame. A short memo keeps the `stat` off the
/// per-frame path while still noticing an external replacement within two seconds.
fn file_stamp(path: &Path) -> (u128, u64) {
    let now = Instant::now();
    let cached = FILE_STAMPS.with(|stamps| {
        stamps
            .borrow()
            .get(path)
            .filter(|(at, _, _)| now.saturating_duration_since(*at) < FILE_STAMP_TTL)
            .map(|(_, modified, len)| (*modified, *len))
    });
    if let Some(stamp) = cached {
        return stamp;
    }
    let stamp = std::fs::metadata(path).map_or((0, 0), |metadata| {
        let modified = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |duration| duration.as_nanos());
        (modified, metadata.len())
    });
    FILE_STAMPS.with(|stamps| {
        let mut stamps = stamps.borrow_mut();
        if stamps.len() >= 512 {
            stamps.clear();
        }
        stamps.insert(path.to_path_buf(), (now, stamp.0, stamp.1));
    });
    stamp
}

/// The string a file source hashes into its cache key: path plus its current disk stamp.
fn file_identity_target(path: &Path) -> String {
    let (modified, len) = file_stamp(path);
    format!(
        "inkvault-file:v1:{modified}:{len}:{}",
        path.to_string_lossy()
    )
}

#[cfg(test)]
fn clear_file_stamp_cache() {
    FILE_STAMPS.with(|stamps| stamps.borrow_mut().clear());
}

fn is_decodable_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            DECODABLE_IMAGE_EXTENSIONS
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        })
}

/// Only the escapes a file URL can legitimately contain. Anything else is left as written rather
/// than guessed at, because a wrong guess becomes a path the reader never wrote.
fn percent_decode_path(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
        {
            out.push(high << 4 | low);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| input.to_owned())
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// What the paint path needs to turn one projection target into bytes.
///
/// Passed once per frame rather than looked up per row: resolving a target is string work, but
/// asking the vault for the note's directory is not, and the answer is the same for every row.
#[derive(Clone, Default)]
pub struct InlineImageContext {
    /// The directory of the note being painted in a plain folder. A relative target resolves against
    /// it, which is why two notes can each have their own `media/a.png`.
    pub note_dir: Option<PathBuf>,
    /// Present for encrypted vaults. Image reads must go through this data-plane handle.
    pub vault_storage: Option<Arc<dyn VaultStorage>>,
    /// Logical source note path, used to resolve sibling/parent image references without a native
    /// plaintext path.
    pub vault_note_path: Option<VaultRelativePath>,
    /// Stable cache namespace for this opened container. Never derived from decrypted filenames.
    pub vault_namespace: Option<String>,
    /// The reader's standing answer for this note's remote images.
    pub network_images: inkvault_core::vault::NetworkImagePolicy,
}

/// One virtual editor row waiting for an in-flight content-keyed image decode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InlineImageOwner {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub line_index: usize,
}

/// The CSS-pixel box an image row is drawn in (iteration 130).
///
/// Passed with a decode request so the worker rasterises the picture for the size it is actually
/// shown at instead of the size declared inside the file. The picture's logical CSS size is
/// unaffected: only the number of device samples changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageDisplayBox {
    pub max_width: f32,
    pub max_height: f32,
}

impl ImageDisplayBox {
    #[must_use]
    pub fn new(max_width: f32, max_height: f32) -> Self {
        Self {
            max_width: max_width.max(1.0),
            max_height: max_height.max(1.0),
        }
    }
}

#[derive(Clone, Debug)]
pub struct InlineImageRequest {
    pub key: InlineImageKey,
    pub source: InlineImageSource,
    /// HiDPI scale sampled on the paint thread when the request was dispatched.
    pub dpr: f32,
    /// Display box in CSS pixels for image rows; `None` keeps the pre-130 sizing (formulas, the
    /// data-URI fast path and the image preview tab).
    pub target_box: Option<ImageDisplayBox>,
}

/// The synthetic owner an image *tab* preview decodes under (iteration 82, correction §11).
///
/// A preview tab has no document: it is a tab whose file is an `Image` node, and its decode
/// rides the same worker and cache as the editor's rows. The owner is what the result drain
/// checks against the active document's id/revision before splicing an editor row — a preview's
/// owner must therefore never name a real document, or a finished preview decode could splice a
/// row of whatever note happens to be open. `u64::MAX` is not an id the allocator will ever
/// hand out (documents are counted up from 1), and the preview repaints through the drain's
/// unconditional `changed`, not through a splice.
#[must_use]
pub fn image_preview_owner() -> InlineImageOwner {
    InlineImageOwner {
        document_id: DocumentId(u64::MAX),
        revision: Revision(0),
        line_index: usize::MAX,
    }
}

/// The cache state for one image-tab preview frame, dispatching a decode when absent.
///
/// Both cache operations run under **one** borrow guard. The inline spelling this function
/// replaced — `match cache.borrow_mut().get(..) { None => cache.borrow_mut().. }` — aborted the
/// app on the reader's first image click, because a `match` scrutinee's temporary `RefMut`
/// lives to the end of the whole `match` and the `mark_pending` arm re-borrows a cell it still
/// holds (`RefCell already borrowed`). Keeping the guard's lifetime explicit here, in one tested
/// place, is what keeps the paint path from growing that trap back.
#[must_use]
pub fn preview_image_state(
    cache: &std::cell::RefCell<InlineImageCache>,
    requests: &Sender<InlineImageRequest>,
    key: InlineImageKey,
    source: InlineImageSource,
) -> InlineImageState {
    image_state_for_owner(cache, requests, key, source, image_preview_owner())
}

/// The same cache dispatch for one editor row, which must name **its own** document, revision and
/// row: the result drain splices those rows when the decode lands. The guard is held for both
/// operations here for the reason [`preview_image_state`] documents.
#[must_use]
pub fn image_state_for_owner(
    cache: &std::cell::RefCell<InlineImageCache>,
    requests: &Sender<InlineImageRequest>,
    key: InlineImageKey,
    source: InlineImageSource,
    owner: InlineImageOwner,
) -> InlineImageState {
    let mut cache = cache.borrow_mut();
    match cache.get(key, owner) {
        Some(state) => state,
        None => {
            if requests
                .try_send(InlineImageRequest {
                    key,
                    source,
                    dpr: active_dpr(),
                    target_box: None,
                })
                .is_ok()
            {
                cache.mark_pending(key, owner);
            }
            InlineImageState::Pending
        }
    }
}

#[derive(Debug)]
pub struct InlineImageResult {
    pub key: InlineImageKey,
    pub decoded: Result<DecodedInlineImage, String>,
    /// The scale the worker decoded at, so a result that landed after a DPR change is discarded
    /// instead of poisoning the cache with a stale-density raster.
    pub dpr: f32,
}

#[derive(Debug)]
pub struct DecodedInlineImage {
    /// Physical pixel width of [`Self::pixels`] (HiDPI samples included for SVG and formulas).
    pub width: u32,
    /// Physical pixel height of [`Self::pixels`].
    pub height: u32,
    /// Logical CSS width the row lays the picture out at: physical width divided by the effective
    /// device scale (`1.0` for rasters, `dpr` for SVG, `dpi / 96` for formulas).
    pub logical_width: u32,
    /// Logical CSS height the row lays the picture out at.
    pub logical_height: u32,
    /// Largest physical width a re-rasterisation may usefully produce (`width` for a raster
    /// limited by its source pixels, the DPR and raster-budget ceiling for an SVG).
    pub native_width: u32,
    /// For a formula raster, the fraction of its total height that lies above the TeX baseline.
    /// `None` for SVG and raster images; the inline overlay then keeps its centred placement.
    pub baseline_fraction: Option<f32>,
    /// **BGRA**, four bytes per pixel — see [`decode_image_bytes`]. The buffer is carried in an
    /// `image::RgbaImage` when it becomes a texture because that is the frame type gpui accepts; the
    /// channel order inside it is the one the renderer samples.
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
            decoded: load_and_decode_for_box(&request.source, request.dpr, request.target_box),
            dpr: request.dpr,
        };
        let _ = tx.send_blocking(result);
    }
}

/// Decode without a display box (the pre-130 sizing, kept for tests).
#[cfg(test)]
fn load_and_decode(source: &InlineImageSource, dpr: f32) -> Result<DecodedInlineImage, String> {
    load_and_decode_for_box(source, dpr, None)
}

fn load_and_decode_for_box(
    source: &InlineImageSource,
    dpr: f32,
    target_box: Option<ImageDisplayBox>,
) -> Result<DecodedInlineImage, String> {
    let mut formula_baseline = None;
    let (bytes, formula_dpi) = match source {
        InlineImageSource::DataUri(target) => (decode_data_uri_bytes(target)?, None),
        InlineImageSource::File(path) => (read_local_image(path)?, None),
        InlineImageSource::Remote(url) => (fetch_remote_image(url)?, None),
        InlineImageSource::Vault { storage, path, .. } => {
            let object = storage
                .read(path)
                .map_err(|_| "could not read image from vault".to_owned())?;
            if !matches!(object.kind, StorageEntryKind::Image(_)) {
                return Err("vault entry is not a supported image".into());
            }
            if object.bytes.len() as u64 > MAX_LOCAL_IMAGE_BYTES {
                return Err("image file exceeds the preview limit".into());
            }
            (object.bytes.to_vec(), None)
        }
        InlineImageSource::Formula {
            latex,
            font_px,
            display,
            color,
        } => {
            let dpi = formula_dpi(dpr);
            let (png, baseline) = render_formula_png(latex, *font_px, *display, *color, dpi)?;
            formula_baseline = Some(baseline);
            (png, Some(dpi))
        }
    };
    // Only pictures are rasterised for a display box: a formula is typeset for one font size at
    // `formula_dpi(dpr)` and is already sized for its row.
    let image_target = match source {
        InlineImageSource::Formula { .. } => None,
        _ => target_box,
    };
    let mut decoded = decode_image_bytes_for_box(&bytes, dpr, image_target)?;
    if let Some(dpi) = formula_dpi {
        // The formula is drawn at `96 / dpi` of its raster size, so `logical_*` is the CSS size
        // regardless of whether the worker used 144 DPI (1× display) or 192 DPI (Retina).
        let display_scale = 96.0 / dpi as f32;
        decoded.logical_width = (decoded.width as f32 * display_scale).round().max(1.0) as u32;
        decoded.logical_height = (decoded.height as f32 * display_scale).round().max(1.0) as u32;
        decoded.baseline_fraction = formula_baseline;
    }
    // A formula that typeset to **nothing** is a failure, not a picture. `latex-rust` answers `Ok`
    // for a construct it parsed but could not set — a `\text{…}` whose characters the embedded face
    // has no glyph for is the case that produced this check — and the reader then saw an empty field
    // where the LaTeX used to be. The pixels are already decoded here, so the test is one pass over
    // the alpha channel on the worker thread and costs the UI nothing. The row's fallback for
    // `Failed` is the source text, which is exactly what the reader asked for: if it cannot be
    // drawn, show the formula.
    if matches!(source, InlineImageSource::Formula { .. }) && !formula_raster_has_ink(&decoded) {
        return Err("the typeset formula has no visible glyphs".into());
    }
    Ok(decoded)
}

/// Whether a formula raster carries any visible glyph.
///
/// Alpha is the fourth byte of the BGRA frame [`decode_image_bytes`] produces, so "no ink" is "every
/// alpha is zero" — the answer `latex-rust` gives for a construct it parsed but could not set.
fn formula_raster_has_ink(decoded: &DecodedInlineImage) -> bool {
    decoded
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[3] != 0)
}

/// The baseline resolution a formula is rasterized at (1.5× a 96-dpi CSS pixel). On a HiDPI
/// display `formula_dpi` raises it to `96 * dpr` so the raster covers every device pixel; the row
/// draws it at `96 / dpi` of its pixel size, so its CSS size never changes.
pub const FORMULA_DPI: i64 = 144;

/// The DPI to typeset a formula at for the active HiDPI scale: 144 on a 1× display (the historic
/// value), 192 on Retina 2×. Never drops below 144, so a 1× display is unchanged.
fn formula_dpi(dpr: f32) -> i64 {
    (FORMULA_DPI as f32)
        .max(96.0 * dpr.clamp(1.0, DPR_MAX))
        .round() as i64
}

/// The embedded STIX face is parsed once per process, not once per formula: loading the font is a
/// face parse, and a document with twenty formulas would pay for twenty if this lived in the
/// conversion.
static FORMULA_FONT: OnceLock<Result<MathFont, String>> = OnceLock::new();

/// Typeset one formula to PNG bytes on the worker thread.
///
/// No fallback and no substitute glyph: `latex-rust` returns an error for a construct it cannot
/// render, and the row says so rather than drawing something the reader did not write.
fn render_formula_png(
    latex: &str,
    font_px: u32,
    display: bool,
    color: (u8, u8, u8),
    dpi: i64,
) -> Result<(Vec<u8>, f32), String> {
    let font = FORMULA_FONT
        .get_or_init(|| MathFont::stix_two_math().map_err(|error| error.to_string()))
        .as_ref()
        .map_err(Clone::clone)?;
    let mut options = PngOptions::new();
    // CSS pixels are the app's unit; `font_size_pt` is points, and 96 px = 72 pt.
    options.font_size_pt = Dim::from_i64(i64::from(font_px.max(1)) * 3 / 4);
    options.dpi = Dim::from_i64(dpi);
    options.color = Color::rgb(color.0, color.1, color.2);
    options.display = display;
    let normalized = normalize_latex_scripts(latex);
    let ast = parse(&normalized).map_err(|error| error.to_string())?;
    let style = if display {
        MathStyle::Display
    } else {
        MathStyle::Text
    };
    let tree = layout_with_em_size_pt(&ast, font, style, &options.font_size_pt)
        .map_err(|error| error.to_string())?;
    let baseline_fraction = formula_baseline_fraction(&tree);
    let png = render_png(&tree, font, &options).map_err(|error| error.to_string())?;
    Ok((png, baseline_fraction))
}

/// Give a leading script an empty base so `latex-rust` can parse `^\circ`, `_i` or `'` at the
/// start of a formula (and after `{`, `&`, or a `\\` row break). Inside a literal `\text{…}`
/// group braces are not inserted, because those bytes are text, not math.
#[must_use]
fn normalize_latex_scripts(latex: &str) -> String {
    let bytes = latex.as_bytes();
    let mut out = String::with_capacity(latex.len() + 8);
    let mut index = 0usize;
    let mut base_missing = true;
    let mut scopes = vec![false];
    let mut pending_literal_scope = false;
    while index < bytes.len() {
        let Some(ch) = latex[index..].chars().next() else {
            break;
        };
        let next = index + ch.len_utf8();
        if ch == '\\' {
            if bytes.get(index + 1) == Some(&b'\\') {
                out.push_str("\\\\");
                index += 2;
                base_missing = true;
                pending_literal_scope = false;
                continue;
            }
            let mut end = index + 1;
            while end < bytes.len() && (bytes[end].is_ascii_alphabetic() || bytes[end] == b'*') {
                end += 1;
            }
            let name = &latex[index + 1..end];
            pending_literal_scope = matches!(
                name,
                "text" | "textrm" | "textbf" | "textit" | "textsf" | "texttt" | "mbox"
            );
            out.push_str(&latex[index..end]);
            index = end;
            base_missing = false;
            continue;
        }
        match ch {
            '{' => {
                let literal = scopes.last().copied().unwrap_or(false) || pending_literal_scope;
                scopes.push(literal);
                out.push(ch);
                index = next;
                base_missing = true;
                pending_literal_scope = false;
            }
            '}' => {
                if scopes.len() > 1 {
                    scopes.pop();
                }
                out.push(ch);
                index = next;
                base_missing = false;
                pending_literal_scope = false;
            }
            '&' => {
                out.push(ch);
                index = next;
                base_missing = true;
                pending_literal_scope = false;
            }
            c if c.is_whitespace() => {
                out.push(c);
                index = next;
            }
            c => {
                let literal = scopes.last().copied().unwrap_or(false);
                if !literal && base_missing && matches!(c, '^' | '_' | '\'') {
                    out.push_str("{}");
                }
                out.push(c);
                index = next;
                base_missing = false;
                pending_literal_scope = false;
            }
        }
    }
    out
}

fn formula_baseline_fraction(tree: &MathBox) -> f32 {
    let height = f32::from_bits(tree.height.to_ieee32_bits());
    let depth = f32::from_bits(tree.depth.to_ieee32_bits());
    let total = height + depth;
    if height.is_finite() && depth.is_finite() && total.is_finite() && total > 0.0 {
        (height / total).clamp(0.0, 1.0)
    } else {
        0.8
    }
}

/// Decode a supported `data:` image URI (raster or SVG) for the paste path (iteration 125).
pub fn decode_data_uri_image(target: &str) -> Result<Vec<u8>, String> {
    decode_data_uri_bytes(target)
}

fn decode_data_uri_bytes(target: &str) -> Result<Vec<u8>, String> {
    if target.len() > MAX_ENCODED_DATA_URI_BYTES {
        return Err("encoded image payload exceeds the preview limit".into());
    }
    let (_, payload) = data_uri_parts(target)
        .ok_or_else(|| "unsupported or malformed data image URI".to_owned())?;
    decode_base64(payload)
}

fn read_local_image(path: &Path) -> Result<Vec<u8>, String> {
    let metadata =
        std::fs::metadata(path).map_err(|error| format!("could not read image: {error}"))?;
    if !metadata.is_file() {
        return Err("image target is not a file".into());
    }
    if metadata.len() > MAX_LOCAL_IMAGE_BYTES {
        return Err("image file exceeds the preview limit".into());
    }
    std::fs::read(path).map_err(|error| format!("could not read image: {error}"))
}

/// The arguments one image fetch runs with.
///
/// A function rather than an inline list so the test can pin the exact spellings. The `--proto`
/// value is the one that already bit once: curl's grammar attaches the `=` prefix to the **whole
/// list** — "`=` then the only protocols allowed" — so `=https,=http` makes curl read a protocol
/// *named* `=http`, judge the entire set invalid, allow nothing, and die with
/// `Protocol "https" disabled` on a perfectly ordinary curl. The list is `=https,http`: only these
/// two transports, so a redirect can never leave the web for `file` or `scp`.
fn image_fetch_args(url: &str) -> Vec<String> {
    vec![
        "--silent".into(),
        "--show-error".into(),
        "--fail".into(),
        "--location".into(),
        "--noproxy".into(),
        "*".into(),
        "--proto".into(),
        "=https,http".into(),
        "--max-time".into(),
        REMOTE_FETCH_TIMEOUT_SECS.into(),
        "--connect-timeout".into(),
        REMOTE_CONNECT_TIMEOUT_SECS.into(),
        "--max-filesize".into(),
        MAX_ENCODED_DATA_URI_BYTES.to_string(),
        "--output".into(),
        "-".into(),
        url.into(),
    ]
}

/// `curl` is already this project's HTTP client for host-owned traffic, and the house rule is that a
/// request the app is accountable for must not be routed by an ambient `http_proxy` it never
/// showed the reader — hence `--noproxy *`. There is no image-specific proxy setting, and inventing
/// one would be a second network configuration surface.
///
/// curl is a platform guarantee, not a machine customisation: macOS and Windows 10 (April 2018
/// update) ship it in the system PATH, and every mainstream Linux distribution has it installed or
/// one package away — the same guarantee the Read Aloud HTTP edge already stands on, so network
/// images add no dependency the reader does not already need for TTS.
pub(crate) fn fetch_remote_image(url: &str) -> Result<Vec<u8>, String> {
    let mut command = Command::new("curl");
    command
        .args(image_fetch_args(url))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    crate::platform::hide_console_window(&mut command);
    let mut child = command.spawn().map_err(|error| {
        format!(
            "could not start curl ({error}) — network images need curl, which macOS and Windows 10 (April 2018 update) ship and most Linux distributions install"
        )
    })?;
    let mut bytes = Vec::new();
    if let Some(mut stdout) = child.stdout.take() {
        // The limit is enforced by `--max-filesize`, but a server that lies about its length must
        // still not be able to grow this buffer without bound.
        let mut bounded = stdout.by_ref().take(MAX_LOCAL_IMAGE_BYTES);
        if bounded.read_to_end(&mut bytes).is_err() {
            let _ = child.kill();
            let _ = child.wait();
            return Err("could not read the image response".into());
        }
    }
    let status = child.wait().map_err(|error| error.to_string())?;
    if !status.success() {
        let mut message = String::new();
        if let Some(mut stderr) = child.stderr.take() {
            let _ = stderr.read_to_string(&mut message);
        }
        let message = message.trim();
        return Err(match status.code() {
            // curl's "the protocol set itself is invalid, or this build cannot speak it" — the
            // failure that cost this app every network image for one release, so it says what it
            // means instead of a bare exit code.
            Some(1) => format!(
                "this machine's curl reports a disabled or unsupported protocol: {message}. Network images need a curl built with TLS"
            ),
            _ if message.is_empty() => format!("image request failed ({status})"),
            _ => format!("image request failed: {message}"),
        });
    }
    if bytes.is_empty() {
        return Err("the image response was empty".into());
    }
    Ok(bytes)
}

#[derive(Clone)]
pub enum InlineImageState {
    Pending,
    Ready {
        image: Arc<RenderImage>,
        width: u32,
        height: u32,
        /// Fraction of the logical height above the TeX baseline (`None` for non-formula images).
        baseline_fraction: Option<f32>,
    },
    Failed,
}

struct InlineImageCacheEntry {
    state: InlineImageState,
    waiters: HashSet<InlineImageOwner>,
    decoded_bytes: usize,
    last_access: u64,
    /// Last frame (`InlineImageCache::frame`) whose render asked for this entry.
    seen_frame: u64,
    /// Most recent document that drew this entry, for active-document eviction priority.
    owner_doc: Option<DocumentId>,
    /// A result whose rows had already left the paint region when it landed; evicted first.
    stale: bool,
    /// When a `Failed` result was stored, for the retry TTL.
    failed_at: Option<Instant>,
    /// Physical width of the current `Ready` raster (0 when not ready).
    raster_width: u32,
    /// Largest useful physical width for a re-rasterisation of this entry.
    refresh_ceiling: u32,
    /// Width bucket already requested for a background re-rasterisation of this entry.
    refresh_pending: Option<u32>,
}

#[derive(Default)]
pub struct InlineImageCache {
    entries: HashMap<InlineImageKey, InlineImageCacheEntry>,
    decoded_bytes: usize,
    access_tick: u64,
    evicted_images: Vec<Arc<RenderImage>>,
    /// Render frames counted through [`Self::begin_frame`]; entries asked for in the current
    /// frame are the ones on screen and are not evicted while any other candidate exists.
    frame: u64,
    /// Document that most recently drew an image; rasters of other documents are evicted first.
    active_doc: Option<DocumentId>,
    /// When set, ready rasters of inactive documents are dropped after this instant.
    inactive_deadline: Option<Instant>,
}

impl InlineImageCache {
    fn bump_access_tick(&mut self) -> u64 {
        self.access_tick = self.access_tick.saturating_add(1);
        self.access_tick
    }

    /// Start a new render frame. The window calls this once per `render`; entries fetched from
    /// `get` until the next call are the ones the current frame paints.
    pub fn begin_frame(&mut self) {
        self.frame = self.frame.saturating_add(1);
    }

    fn note_active_doc(&mut self, document_id: DocumentId) {
        if self.active_doc == Some(document_id) {
            return;
        }
        let had_other_ready = self.entries.values().any(|entry| {
            matches!(entry.state, InlineImageState::Ready { .. })
                && entry.owner_doc.is_some_and(|doc| doc != document_id)
        });
        self.active_doc = Some(document_id);
        self.inactive_deadline = if had_other_ready {
            Some(Instant::now() + INACTIVE_DOCUMENT_GRACE)
        } else {
            None
        };
    }

    /// Returns the current state. Pending consumers are registered as waiters so one content-keyed
    /// decode can invalidate every current row that needs the image without duplicating work.
    pub fn get(
        &mut self,
        key: InlineImageKey,
        owner: InlineImageOwner,
    ) -> Option<InlineImageState> {
        let tick = self.bump_access_tick();
        let frame = self.frame;
        self.note_active_doc(owner.document_id);
        let entry = self.entries.get_mut(&key)?;
        entry.last_access = tick;
        entry.seen_frame = frame;
        entry.owner_doc = Some(owner.document_id);
        if matches!(&entry.state, InlineImageState::Pending) {
            entry.waiters.insert(owner);
        }
        Some(entry.state.clone())
    }

    pub fn mark_pending(&mut self, key: InlineImageKey, owner: InlineImageOwner) {
        let tick = self.bump_access_tick();
        let frame = self.frame;
        self.note_active_doc(owner.document_id);
        match self.entries.get_mut(&key) {
            Some(entry) => {
                entry.last_access = tick;
                entry.seen_frame = frame;
                entry.owner_doc = Some(owner.document_id);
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
                        seen_frame: frame,
                        owner_doc: Some(owner.document_id),
                        stale: false,
                        failed_at: None,
                        raster_width: 0,
                        refresh_ceiling: 0,
                        refresh_pending: None,
                    },
                );
            }
        }
    }

    /// Ask for a background re-rasterisation of a `Ready` entry when the current display box
    /// needs a wider raster than the one cached (iteration 130).
    ///
    /// Returns `true` once per new width bucket: the caller then dispatches a request carrying
    /// `target_box`. The cached raster stays `Ready` and on screen until the new result lands, so
    /// a window resize never flickers. Entries already at their ceiling (a photo at its own pixel
    /// width) are never refreshed again.
    pub fn refresh_if_needed(
        &mut self,
        key: InlineImageKey,
        owner: InlineImageOwner,
        target_box: ImageDisplayBox,
        dpr: f32,
    ) -> bool {
        let frame = self.frame;
        let tick = self.bump_access_tick();
        let Some(entry) = self.entries.get_mut(&key) else {
            return false;
        };
        entry.last_access = tick;
        entry.seen_frame = frame;
        entry.owner_doc = Some(owner.document_id);
        let InlineImageState::Ready { width, height, .. } = &entry.state else {
            return false;
        };
        if entry.refresh_ceiling == 0 || entry.raster_width >= entry.refresh_ceiling {
            return false;
        }
        let logical_width = (*width).max(1) as f32;
        let logical_height = (*height).max(1) as f32;
        let css_scale = (target_box.max_width / logical_width)
            .min(target_box.max_height / logical_height)
            .clamp(0.01, 1.0);
        let needed_px = (logical_width * css_scale * dpr.clamp(1.0, DPR_MAX)).max(1.0);
        let wanted = bucketed_raster_width(needed_px, entry.refresh_ceiling as f32);
        if wanted <= entry.raster_width || entry.refresh_pending == Some(wanted) {
            return false;
        }
        entry.refresh_pending = Some(wanted);
        true
    }

    /// Cancel a recorded refresh request when the worker queue refused it, so the next frame can
    /// try again.
    pub fn cancel_refresh(&mut self, key: InlineImageKey) {
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.refresh_pending = None;
        }
    }

    /// Materializes the already-decoded RGBA buffer into GPUI's lightweight image wrapper on the
    /// UI thread. Expensive parsing/decompression stays in `inkvault-inline-image`.
    ///
    /// Returns the exact document/revision rows that were waiting while this content key decoded.
    pub fn apply_result(&mut self, result: InlineImageResult) -> Vec<InlineImageOwner> {
        let (waiters, seen_frame, owner_doc, stale_before) = match self.entries.remove(&result.key)
        {
            Some(entry) => {
                if let InlineImageState::Ready { image, .. } = entry.state {
                    self.decoded_bytes = self.decoded_bytes.saturating_sub(entry.decoded_bytes);
                    self.evicted_images.push(image);
                }
                (
                    entry.waiters,
                    entry.seen_frame,
                    entry.owner_doc,
                    entry.stale,
                )
            }
            None => (HashSet::new(), 0, None, false),
        };
        // A decode that started before a DPR change must not be cached at the old density; its
        // waiters are still released so they can dispatch a fresh request at the new scale.
        if result.dpr != active_dpr() {
            return waiters.into_iter().collect();
        }
        let tick = self.bump_access_tick();
        let frame = self.frame;
        // A result whose rows were not asked for in the current frame arrived after the row left
        // the paint region; keep it (it may be needed again) but evict it first.
        let stale = stale_before || seen_frame < frame;

        let (state, decoded_bytes, raster_width, refresh_ceiling) = match result.decoded {
            Ok(decoded) => {
                let bytes = decoded.pixels.len();
                let raster_width = decoded.width;
                let refresh_ceiling = decoded.native_width;
                if bytes > MAX_DECODED_IMAGE_BYTES {
                    (InlineImageState::Failed, 0, 0, 0)
                } else {
                    self.evict_ready_to_fit(bytes);
                    let cpu_after = self.decoded_bytes.saturating_add(bytes);
                    if cpu_after > INLINE_IMAGE_CACHE_MAX_BYTES || total_budget_exceeded(cpu_after)
                    {
                        (InlineImageState::Failed, 0, 0, 0)
                    } else if let Some(buffer) =
                        image::RgbaImage::from_raw(decoded.width, decoded.height, decoded.pixels)
                    {
                        let image = Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]));
                        self.decoded_bytes = self.decoded_bytes.saturating_add(bytes);
                        (
                            InlineImageState::Ready {
                                image,
                                width: decoded.logical_width,
                                height: decoded.logical_height,
                                baseline_fraction: decoded.baseline_fraction,
                            },
                            bytes,
                            raster_width,
                            refresh_ceiling,
                        )
                    } else {
                        (InlineImageState::Failed, 0, 0, 0)
                    }
                }
            }
            Err(_) => (InlineImageState::Failed, 0, 0, 0),
        };
        let failed_at = matches!(state, InlineImageState::Failed).then(Instant::now);
        self.entries.insert(
            result.key,
            InlineImageCacheEntry {
                state,
                waiters: HashSet::new(),
                decoded_bytes,
                last_access: if stale { 0 } else { tick },
                seen_frame,
                owner_doc,
                stale,
                failed_at,
                raster_width,
                refresh_ceiling,
                refresh_pending: None,
            },
        );
        waiters.into_iter().collect()
    }

    /// Drop `Failed` entries past their retry delay and ready rasters of documents that have not
    /// been active since the grace period expired. Returns `true` when something changed, so the
    /// window repaints and releases the evicted GPU tiles through `window.drop_image`.
    pub fn maintenance(&mut self, now: Instant) -> bool {
        let mut changed = false;
        let frame = self.frame;
        let active_doc = self.active_doc;
        let expired_failed = self
            .entries
            .iter()
            .filter(|(_, entry)| {
                entry
                    .failed_at
                    .is_some_and(|at| now.saturating_duration_since(at) >= FAILED_RETRY_AFTER)
            })
            .map(|(key, _)| *key)
            .collect::<Vec<_>>();
        for key in expired_failed {
            self.entries.remove(&key);
            changed = true;
        }
        if let Some(deadline) = self.inactive_deadline
            && now >= deadline
        {
            self.inactive_deadline = None;
            let inactive = self
                .entries
                .iter()
                .filter(|(_, entry)| {
                    matches!(&entry.state, InlineImageState::Ready { .. })
                        && entry.owner_doc.is_some_and(|doc| Some(doc) != active_doc)
                        && entry.seen_frame < frame
                })
                .map(|(key, _)| *key)
                .collect::<Vec<_>>();
            for key in inactive {
                if let Some(entry) = self.entries.remove(&key) {
                    self.decoded_bytes = self.decoded_bytes.saturating_sub(entry.decoded_bytes);
                    if let InlineImageState::Ready { image, .. } = entry.state {
                        self.evicted_images.push(image);
                    }
                    changed = true;
                }
            }
        }
        changed
    }

    /// Drop every cached raster when the window's HiDPI scale changes (monitor move, display
    /// settings). Ready textures are handed to `take_evicted_images()` on the next frame so gpui
    /// releases them; pending entries are dropped too, and their in-flight results are rejected
    /// by the `dpr` check in `apply_result`.
    pub fn invalidate_for_dpr_change(&mut self) {
        for (_, entry) in self.entries.drain() {
            if let InlineImageState::Ready { image, .. } = entry.state {
                self.decoded_bytes = self.decoded_bytes.saturating_sub(entry.decoded_bytes);
                self.evicted_images.push(image);
            }
        }
        self.inactive_deadline = None;
        self.bump_access_tick();
    }

    fn evict_ready_to_fit(&mut self, incoming_bytes: usize) {
        loop {
            let cpu_after = self.decoded_bytes.saturating_add(incoming_bytes);
            if cpu_after <= INLINE_IMAGE_CACHE_MAX_BYTES && !total_budget_exceeded(cpu_after) {
                break;
            }
            let Some(candidate) = self.pick_eviction_candidate() else {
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

    /// Choose the least valuable `Ready` entry to evict.
    ///
    /// Entries drawn in the current frame are protected while any entry outside the frame
    /// exists; a single image larger than the remaining budget may still evict the oldest
    /// on-screen entry as a safety fallback. Among candidates, entries from another document go
    /// first, then stale results, then oldest `last_access` (LRU).
    fn pick_eviction_candidate(&mut self) -> Option<InlineImageKey> {
        let active_doc = self.active_doc;
        let frame = self.frame;
        let rank = |entry: &InlineImageCacheEntry| {
            (
                entry.seen_frame >= frame,
                !entry.owner_doc.is_some_and(|doc| Some(doc) != active_doc),
                !entry.stale,
                entry.last_access,
            )
        };
        self.entries
            .iter()
            .filter(|(_, entry)| matches!(&entry.state, InlineImageState::Ready { .. }))
            .filter(|(_, entry)| entry.seen_frame < frame)
            .min_by_key(|(_, entry)| rank(entry))
            .or_else(|| {
                self.entries
                    .iter()
                    .filter(|(_, entry)| matches!(&entry.state, InlineImageState::Ready { .. }))
                    .min_by_key(|(_, entry)| rank(entry))
            })
            .map(|(key, _)| *key)
    }

    pub fn take_evicted_images(&mut self) -> Vec<Arc<RenderImage>> {
        std::mem::take(&mut self.evicted_images)
    }
}

/// Whether a payload is an SVG document rather than a raster container.
///
/// SVGs are XML text, so a raster decoder has nothing to guess from: sniff the opening instead. The
/// check tolerates a BOM, leading whitespace and an XML declaration, which every editor and vector
/// tool emits in some order. Only the first four KiB are inspected; a comment longer than that before
/// the root element is pathological, and refusing it costs nothing a reader would notice.
///
/// Work on raw bytes, never `std::str::from_utf8(head)`: slicing an arbitrary 4 KiB prefix can cut a
/// multibyte UTF-8 character in half (Cyrillic labels in a diagram land there routinely), and a
/// failed UTF-8 check used to misroute a valid SVG to the raster decoder as "preview unavailable".
/// Byte-level sniffing is also strictly cheaper than validating 4 KiB of UTF-8.
fn looks_like_svg(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(4096)];
    let head = head.strip_prefix(b"\xef\xbb\xbf").unwrap_or(head);
    let head = &head[head
        .iter()
        .take_while(|byte| byte.is_ascii_whitespace())
        .count()..];
    head.starts_with(b"<svg")
        || (head.starts_with(b"<?xml") && head.windows(4).any(|window| window == b"<svg"))
}

/// Turn a four-byte-per-pixel frame into the straight-alpha **BGRA** buffer gpui samples.
///
/// The single channel-order boundary in this module. A raster arrives as straight-alpha RGBA, while
/// tiny-skia's SVG pixmap is premultiplied RGBA; `unpremultiply` selects the second conversion before
/// the same red/blue swap. The frame always holds a whole number of pixels, so any remainder is
/// discarded rather than asserted — a partial pixel cannot be a colour.
fn pixels_to_bgra(pixels: &mut [u8], unpremultiply: bool) {
    let (whole_pixels, _) = pixels.as_chunks_mut::<4>();
    for pixel in whole_pixels {
        if unpremultiply {
            let alpha = pixel[3];
            if alpha > 0 && alpha < 255 {
                let channel = |value: u8| {
                    ((u16::from(value) * 255 + u16::from(alpha) / 2) / u16::from(alpha)).min(255)
                        as u8
                };
                pixel[0] = channel(pixel[0]);
                pixel[1] = channel(pixel[1]);
                pixel[2] = channel(pixel[2]);
            }
        }
        pixel.swap(0, 2);
    }
}

/// The SVG parser options, with the system font database loaded once per process.
///
/// `usvg::Options::default()` carries an **empty** font database: text rendered from that default
/// disappears silently, which on a diagram is the whole label. Loading the system faces is an
/// expensive directory sweep, so it happens once and the resulting `Arc` is shared by every decode;
/// `fontdb` is already in the graph through `resvg`.
fn svg_options() -> resvg::usvg::Options<'static> {
    static SYSTEM_FONTS: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    let fonts = SYSTEM_FONTS.get_or_init(|| {
        let mut database = resvg::usvg::fontdb::Database::new();
        database.load_system_fonts();
        Arc::new(database)
    });
    resvg::usvg::Options {
        fontdb: fonts.clone(),
        ..Default::default()
    }
}

/// Round a needed physical width to a 64 px bucket without overshooting (iteration 130).
///
/// Rounds down to the bucket floor when that keeps at least 98 % of the needed width (a 2 %
/// shortage on a dense diagram is invisible to the eye), otherwise up to the next bucket. The
/// result is clamped to `ceiling_px`, so a bucket never rasterises above the source, DPR or
/// raster-budget ceiling.
#[must_use]
fn bucketed_raster_width(needed_px: f32, ceiling_px: f32) -> u32 {
    let ceiling = ceiling_px.max(1.0).floor();
    let needed = needed_px.max(1.0).min(ceiling);
    let floor = (needed / RASTER_BUCKET_PX).floor() * RASTER_BUCKET_PX;
    let width = if floor >= needed * 0.98 {
        floor
    } else {
        (needed / RASTER_BUCKET_PX).ceil() * RASTER_BUCKET_PX
    };
    width.clamp(1.0, ceiling).round() as u32
}

/// Rasterise one SVG document into the BGRA frame the rest of the image path speaks.
///
/// The document's own width/height is its **logical** CSS size, never upscaled by layout; the
/// physical pixmap gets `dpr` times as many samples (capped at [`DPR_MAX`] and by
/// [`SVG_DPR_MAX_RASTER_BYTES`]) so a Retina display draws crisp vector text instead of stretching a
/// 1× bitmap. A document larger than [`MAX_IMAGE_DIMENSION`] is scaled down before allocation, so a
/// hostile `<svg width="100000">` cannot ask for an unbounded buffer. Type inside the picture uses
/// the system font stack resvg was built with (the same build gpui uses for its icons).
#[cfg(test)]
#[allow(dead_code)] // pre-130 entry point kept for the decoder audit guard; tests call the box form
fn decode_svg_bytes(bytes: &[u8], dpr: f32) -> Result<DecodedInlineImage, String> {
    decode_svg_for_box(bytes, dpr, None)
}

/// Rasterise an SVG for a display box (iteration 130): the physical size is the display size ×
/// DPR, rounded to a 64 px bucket and capped by the raster budget, `MAX_IMAGE_DIMENSION` and the
/// device ceiling. `logical_width`/`logical_height` stay the declared `tree.size()`, so layout is
/// unchanged. `target_box = None` keeps the pre-130 HiDPI boost for callers without a box.
fn decode_svg_for_box(
    bytes: &[u8],
    dpr: f32,
    target_box: Option<ImageDisplayBox>,
) -> Result<DecodedInlineImage, String> {
    let tree = resvg::usvg::Tree::from_data(bytes, &svg_options())
        .map_err(|error| format!("could not parse SVG: {error}"))?;
    let size = tree.size();
    let natural_width = size.width().max(1.0);
    let natural_height = size.height().max(1.0);
    let dpr_eff = dpr.clamp(1.0, DPR_MAX);
    let (scale, native_width) = if let Some(target_box) = target_box {
        // Rasterise for the box the row is drawn in: display size × DPR, capped by the raster
        // budget, `MAX_IMAGE_DIMENSION` and the device ceiling. A slow tiny-skia width can only
        // cost the background worker once per 64 px bucket, never a frame.
        let css_scale = (target_box.max_width / natural_width)
            .min(target_box.max_height / natural_height)
            .clamp(0.01, 1.0);
        let scale_ceiling = (MAX_IMAGE_DIMENSION as f32 / natural_width)
            .min(MAX_IMAGE_DIMENSION as f32 / natural_height)
            .min(
                ((SVG_TARGET_MAX_RASTER_BYTES / 4) as f32
                    / (natural_width * natural_height).max(1.0))
                .sqrt(),
            )
            .min(dpr_eff)
            .max(1.0 / natural_width.min(natural_height));
        let needed_px = (natural_width * css_scale * dpr_eff).max(1.0);
        let ceiling_px = (natural_width * scale_ceiling).max(1.0);
        let width = bucketed_raster_width(needed_px, ceiling_px);
        let native_width = ceiling_px.round().clamp(1.0, MAX_IMAGE_DIMENSION as f32) as u32;
        (width as f32 / natural_width, native_width)
    } else {
        // The pre-130 HiDPI boost is bounded by a per-image pixel budget so a dense 25-diagram
        // note cannot evict its own cache on Retina. `budget_scale.max(1.0)` guarantees we never
        // shrink below the SVG's declared logical size.
        let budget_scale = ((SVG_DPR_MAX_RASTER_BYTES / 4) as f32
            / (natural_width * natural_height).max(1.0))
        .sqrt();
        let effective_dpr = dpr_eff.min(budget_scale.max(1.0));
        let base_scale = (MAX_IMAGE_DIMENSION as f32 / natural_width)
            .min(MAX_IMAGE_DIMENSION as f32 / natural_height)
            .min(1.0);
        let native = (natural_width * dpr_eff * base_scale.max(1.0))
            .round()
            .clamp(1.0, MAX_IMAGE_DIMENSION as f32) as u32;
        (base_scale * effective_dpr, native)
    };
    let width = (natural_width * scale).round().max(1.0) as u32;
    let height = (natural_height * scale).round().max(1.0) as u32;
    validate_dimensions(width, height)?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| "could not allocate an SVG raster".to_string())?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut pixels = pixmap.take();
    // tiny-skia stores premultiplied RGBA; gpui samples a straight-alpha **BGRA** buffer. Undo the
    // premultiplication first (otherwise every antialiased edge reads dark) and then swap red and
    // blue, the same order the raster path performs.
    pixels_to_bgra(&mut pixels, true);
    if pixels.len() > MAX_DECODED_IMAGE_BYTES {
        return Err("decoded image exceeds the preview memory limit".into());
    }
    Ok(DecodedInlineImage {
        width,
        height,
        logical_width: natural_width.round().max(1.0) as u32,
        logical_height: natural_height.round().max(1.0) as u32,
        native_width,
        baseline_fraction: None,
        pixels,
    })
}

/// Validate an SVG document and return its natural size (iteration 125, item 10).
///
/// The quick opening sniff is not enough: a pasted file named `.svg` must parse as an actual SVG
/// document before it is offered in the paste prompt. `usvg` also rejects an empty or malformed
/// root, so this is the single verification authority used by file, clipboard and base64 pastes.
pub fn svg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if !looks_like_svg(bytes) {
        return None;
    }
    let tree = resvg::usvg::Tree::from_data(bytes, &svg_options()).ok()?;
    let size = tree.size();
    let width = size.width();
    let height = size.height();
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return None;
    }
    Some((
        width.round().clamp(1.0, u32::MAX as f32) as u32,
        height.round().clamp(1.0, u32::MAX as f32) as u32,
    ))
}

/// Rasterise an SVG into straight-alpha RGBA, capped to `max_edge` on its long side.
///
/// Used by the paste path when the reader chooses a raster media/base64 format for an SVG
/// (iteration 125, item 10). Never enlarged, matching the raster media rules.
pub fn rasterize_svg_rgba(bytes: &[u8], max_edge: u32) -> Option<(Vec<u8>, u32, u32)> {
    if !looks_like_svg(bytes) {
        return None;
    }
    let tree = resvg::usvg::Tree::from_data(bytes, &svg_options()).ok()?;
    let size = tree.size();
    let natural_width = size.width();
    let natural_height = size.height();
    if !natural_width.is_finite()
        || !natural_height.is_finite()
        || natural_width <= 0.0
        || natural_height <= 0.0
    {
        return None;
    }
    let max_edge = max_edge.max(1) as f32;
    let scale = (max_edge / natural_width)
        .min(max_edge / natural_height)
        .min(1.0);
    let width = (natural_width * scale).round().max(1.0) as u32;
    let height = (natural_height * scale).round().max(1.0) as u32;
    validate_dimensions(width, height).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut pixels = pixmap.take();
    // tiny-skia is premultiplied RGBA; the `image` encoder path wants straight RGBA.
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let alpha = pixel[3];
        if alpha > 0 && alpha < 255 {
            let channel = |value: u8| {
                ((u16::from(value) * 255 + u16::from(alpha) / 2) / u16::from(alpha)).min(255) as u8
            };
            pixel[0] = channel(pixel[0]);
            pixel[1] = channel(pixel[1]);
            pixel[2] = channel(pixel[2]);
        }
    }
    if pixels.len() > MAX_DECODED_IMAGE_BYTES {
        return None;
    }
    Some((pixels, width, height))
}

#[cfg(test)]
fn decode_image_bytes(bytes: &[u8], dpr: f32) -> Result<DecodedInlineImage, String> {
    decode_image_bytes_for_box(bytes, dpr, None)
}

/// Target physical size for a raster image: the display box × DPR rounded to a 64 px width
/// bucket, never above the source pixels; without a box the source is kept but clamped to the
/// output ceilings (`MAX_IMAGE_DIMENSION`, `MAX_DECODED_IMAGE_BYTES`) so the preview tab still
/// decodes large photos.
fn raster_target_size(
    source_width: u32,
    source_height: u32,
    dpr: f32,
    target_box: Option<ImageDisplayBox>,
) -> (u32, u32) {
    let source_width_f = source_width.max(1) as f32;
    let source_height_f = source_height.max(1) as f32;
    let dpr_eff = dpr.clamp(1.0, DPR_MAX);
    let output_scale = (MAX_IMAGE_DIMENSION as f32 / source_width_f)
        .min(MAX_IMAGE_DIMENSION as f32 / source_height_f)
        .min(
            ((MAX_DECODED_IMAGE_BYTES / 4) as f32 / (source_width_f * source_height_f).max(1.0))
                .sqrt(),
        )
        .min(1.0);
    let Some(target_box) = target_box else {
        if output_scale >= 0.999 {
            return (source_width, source_height);
        }
        let width = ((source_width_f * output_scale).round().max(1.0) as u32).min(source_width);
        let height = ((source_height_f * output_scale).round().max(1.0) as u32).min(source_height);
        return (width, height);
    };
    let css_scale = (target_box.max_width / source_width_f)
        .min(target_box.max_height / source_height_f)
        .clamp(0.01, 1.0);
    let needed_px = (source_width_f * css_scale * dpr_eff).max(1.0);
    let ceiling_px = (source_width_f * output_scale).max(1.0);
    let width = bucketed_raster_width(needed_px, ceiling_px).min(source_width);
    if width >= source_width {
        return (source_width, source_height);
    }
    let scale = width as f32 / source_width_f;
    let height = ((source_height_f * scale).round().max(1.0) as u32).min(source_height);
    (width, height)
}

/// Downscale straight-alpha RGBA with one cross-platform resize (Bilinear keeps the worker cost
/// close to the old full-size decode; see ADR-0298).
fn downscale_rgba(
    rgba: Vec<u8>,
    source_width: u32,
    source_height: u32,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, String> {
    use fast_image_resize::{
        FilterType, PixelType, ResizeAlg, ResizeOptions, Resizer, images::Image,
    };
    let source = Image::from_vec_u8(source_width, source_height, rgba, PixelType::U8x4)
        .map_err(|_| "could not prepare the image for downscaling".to_owned())?;
    let mut target = Image::new(width, height, PixelType::U8x4);
    let mut resizer = Resizer::new();
    let options = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Bilinear));
    resizer
        .resize(&source, &mut target, Some(&options))
        .map_err(|_| "could not downscale the image".to_owned())?;
    Ok(target.into_vec())
}

fn decode_image_bytes_for_box(
    bytes: &[u8],
    dpr: f32,
    target_box: Option<ImageDisplayBox>,
) -> Result<DecodedInlineImage, String> {
    if bytes.is_empty() {
        return Err("empty image payload".into());
    }
    if looks_like_svg(bytes) {
        return decode_svg_for_box(bytes, dpr, target_box);
    }

    // Probe dimensions before a full decode so a small compressed image cannot expand to an
    // unbounded bitmap. Photos above the old 16.78 MP cap are allowed now: they are downscaled to
    // the display box before they reach the cache (iteration 130).
    let reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| "could not identify image format".to_owned())?;
    let format = reader
        .format()
        .ok_or_else(|| "could not identify image format".to_owned())?;
    let (source_width, source_height) = reader
        .into_dimensions()
        .map_err(|_| "could not read image dimensions".to_owned())?;
    validate_source_dimensions(source_width, source_height)?;

    // `image` 0.25.x supports strict width/height limits plus a best-effort allocation limit.
    // The source decode runs under the source ceilings; the output is validated against the
    // cache ceilings after the downscale.
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_IMAGE_DIMENSION);
    limits.max_image_height = Some(MAX_SOURCE_IMAGE_DIMENSION);
    limits.max_alloc = Some(MAX_SOURCE_DECODE_ALLOC_BYTES);
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    let decoded = reader
        .decode()
        .map_err(|_| "could not decode embedded image".to_owned())?;
    let source_width = decoded.width();
    let source_height = decoded.height();
    validate_source_dimensions(source_width, source_height)?;
    let (width, height) = raster_target_size(source_width, source_height, dpr, target_box);
    // **BGRA, not RGBA.** gpui's `RenderImage` is documented as "in BGRA format" and `as_bytes`
    // hands the frame's raw buffer straight to the sprite atlas, which samples it as `bgra8unorm`.
    // Feeding it RGBA does not fail — it swaps red and blue, which is why every photograph in the
    // editor had blue skin and a beige wall read as cyan (iteration 97, item 3a). The swap happens
    // here, once, at the single point where bytes become a texture: a second swap at paint time
    // would be a second answer to the same question, and the minimap's own atlas is built from its
    // own bytes.
    let rgba = decoded.into_rgba8().into_raw();
    let mut pixels = if width == source_width && height == source_height {
        rgba
    } else {
        downscale_rgba(rgba, source_width, source_height, width, height)?
    };
    validate_dimensions(width, height)?;
    pixels_to_bgra(&mut pixels, false);
    if pixels.len() > MAX_DECODED_IMAGE_BYTES {
        return Err("decoded image exceeds the preview memory limit".into());
    }
    Ok(DecodedInlineImage {
        width,
        height,
        logical_width: source_width,
        logical_height: source_height,
        native_width: source_width,
        baseline_fraction: None,
        pixels,
    })
}

/// Validate a source image's own dimensions before decoding it (iteration 130): up to 16384 px
/// per side and 100 MP, far above the old 16.78 MP ceiling, so a modern camera photo decodes.
fn validate_source_dimensions(width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err("image has zero dimensions".into());
    }
    if width > MAX_SOURCE_IMAGE_DIMENSION || height > MAX_SOURCE_IMAGE_DIMENSION {
        return Err("image dimensions exceed the preview limit".into());
    }
    if u64::from(width).saturating_mul(u64::from(height)) > MAX_SOURCE_IMAGE_PIXELS {
        return Err("image dimensions exceed the preview limit".into());
    }
    Ok(())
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
            | "data:image/svg+xml"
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

    /// **BGRA, not RGBA** (iteration 97, item 3a). gpui's `RenderImage` is documented as "in BGRA
    /// format" and the sprite atlas samples the buffer as `bgra8unorm`, so a frame handed over as
    /// RGBA does not fail — it swaps red and blue, which is why every photograph in the editor had
    /// blue skin and a beige wall read as cyan. The test decodes a one-pixel image of a **known**
    /// colour and reads the bytes back: pure red must arrive as `[0, 0, 255, 255]`.
    ///
    /// A known-answer probe rather than an assertion about the swap's shape, because the shape is
    /// exactly what a future refactor may change: what may not change is that the bytes leaving this
    /// function are in the order the atlas samples.
    #[test]
    fn a_decoded_frame_is_bgra_because_that_is_what_the_sprite_atlas_samples() {
        use image::{ExtendedColorType, ImageEncoder};
        let mut encoded = Vec::new();
        image::codecs::png::PngEncoder::new(&mut encoded)
            .write_image(&[255, 0, 0, 255], 1, 1, ExtendedColorType::Rgba8)
            .expect("encode a 1x1 red png");
        let decoded = decode_image_bytes(&encoded, 1.0).expect("decode");
        assert_eq!((decoded.width, decoded.height), (1, 1));
        assert_eq!(
            decoded.pixels,
            vec![0, 0, 255, 255],
            "red arrived as blue: the frame is RGBA and the atlas reads BGRA"
        );
    }

    /// The formula path's own smoke test: the embedded face loads and `latex-rust` emits a PNG
    /// header. It is deliberately run here, in the worker's module, because this is the only place
    /// that calls the parser — a regression that moved typesetting back onto the UI thread would
    /// still compile, so the contract is pinned by the function that must keep working.
    #[test]
    fn a_formula_is_typeset_to_png_bytes_on_the_worker_path() {
        let (png, baseline) =
            render_formula_png("x^2 + y^2", 16, true, (255, 255, 255), FORMULA_DPI)
                .expect("a supported formula must render");
        assert!(png.starts_with(b"\x89PNG"), "not a PNG: {png:?}");
        assert!(
            (0.4..=1.0).contains(&baseline),
            "a formula baseline must fall inside the raster, got {baseline}"
        );
        assert!(
            render_formula_png("\\notacommand{x}", 16, true, (255, 255, 255), FORMULA_DPI).is_err(),
            "an unsupported construct must be an error, never a fake render"
        );
    }

    /// A leading script is a valid formula in TeX (`$^\circ\text{C}$`, `$^\circ$`) but
    /// `latex-rust` requires an explicit base, so normalisation inserts `{}` before it. Literal
    /// `\text{…}` groups are untouched because their bytes are text, not math.
    #[test]
    fn leading_scripts_get_an_empty_base_and_literal_text_is_untouched() {
        assert_eq!(
            normalize_latex_scripts(r"^\circ\text{C}"),
            r"{}^\circ\text{C}"
        );
        assert_eq!(normalize_latex_scripts(r"^\circ"), r"{}^\circ");
        assert_eq!(normalize_latex_scripts("_i"), "{}_i");
        assert_eq!(normalize_latex_scripts("'x"), "{}'x");
        assert_eq!(normalize_latex_scripts("a & ^2"), "a & {}^2");
        assert_eq!(normalize_latex_scripts(r"a \\ ^3"), r"a \\ {}^3");
        assert_eq!(normalize_latex_scripts(r"\text{^}"), r"\text{^}");
        assert_eq!(normalize_latex_scripts("x^2 + y_1"), "x^2 + y_1");
        for latex in [r"^\circ\text{C}", r"^\circ"] {
            let (png, baseline) =
                render_formula_png(latex, 16, false, (255, 255, 255), FORMULA_DPI)
                    .unwrap_or_else(|error| panic!("{latex}: {error}"));
            assert!(png.starts_with(b"\x89PNG"), "{latex}: not a PNG");
            assert!(
                (0.0..=1.0).contains(&baseline),
                "{latex}: baseline {baseline}"
            );
        }
    }

    /// The baseline fraction follows the TeX box: a subscript adds depth and moves the baseline
    /// closer to the top, while a superscript-only formula sits lower in its raster.
    #[test]
    fn formula_baseline_fraction_reflects_height_and_depth() {
        let (_, superscript) =
            render_formula_png("x^2", 16, false, (255, 255, 255), FORMULA_DPI).expect("x^2");
        let (_, subscript) =
            render_formula_png("x_2", 16, false, (255, 255, 255), FORMULA_DPI).expect("x_2");
        assert!((0.0..=1.0).contains(&superscript));
        assert!((0.0..=1.0).contains(&subscript));
        assert!(
            subscript < superscript,
            "subscript baseline {subscript} should be higher than superscript {superscript}"
        );
        let source = InlineImageSource::formula("x_2", 16, false, (255, 255, 255)).0;
        let decoded = load_and_decode(&source, 1.0).expect("decodes");
        let fraction = decoded.baseline_fraction.expect("formula carries baseline");
        assert!(
            (fraction - subscript).abs() < 0.01,
            "{fraction} vs {subscript}"
        );
    }

    /// A formula whose raster has no ink is reported as a failure, so the row shows the source.
    ///
    /// This is the contract the reader asked for in as many words: if a formula cannot be drawn, the
    /// original text is what has to be on screen. The check lives on the worker, after the decode it
    /// already performs, so it costs one pass over the alpha channel and nothing on the UI thread.
    #[test]
    fn a_formula_that_typesets_to_nothing_is_a_failure_not_a_picture() {
        let blank = DecodedInlineImage {
            width: 8,
            height: 8,
            logical_width: 8,
            logical_height: 8,
            native_width: 8,
            baseline_fraction: None,
            pixels: vec![0; 8 * 8 * 4],
        };
        assert!(
            !formula_raster_has_ink(&blank),
            "an all-zero buffer has no ink"
        );
        let (png, _) =
            render_formula_png("x^2", 16, false, (0, 0, 0), FORMULA_DPI).expect("renders");
        let inked = decode_image_bytes(&png, 1.0).expect("decodes");
        assert!(
            formula_raster_has_ink(&inked),
            "a real formula must carry ink, or the blank check would reject every formula"
        );
    }

    #[test]
    fn the_image_fetch_asks_curl_for_https_and_http_in_grammar_curl_accepts() {
        // `=https,=http` reads plausible and means "no protocols at all": curl attaches the `=`
        // prefix to the whole list, so the second `=` is a protocol *named* `=http`, the set is
        // invalid, and every fetch died with `Protocol "https" disabled` on an ordinary curl. This
        // test is the spelling's keeper.
        let url = "https://example.invalid/picture.png";
        let args = image_fetch_args(url);
        let proto = args
            .windows(2)
            .find(|pair| pair[0] == "--proto")
            .map(|pair| pair[1].as_str());
        assert_eq!(proto, Some("=https,http"));
        assert!(
            !args.iter().any(|arg| arg.contains("=https,=http")),
            "the broken spelling must not come back in any form"
        );
        assert_eq!(
            args.last().map(String::as_str),
            Some(url),
            "the URL is last"
        );
        assert!(
            args.windows(2)
                .any(|pair| pair[0] == "--noproxy" && pair[1] == "*"),
            "the fetch must not be routed by an ambient proxy"
        );
        assert!(
            args.windows(2).any(|pair| pair[0] == "--max-filesize"),
            "the response cap is part of the command, not only the read"
        );
    }

    #[test]
    fn the_preview_owner_never_names_a_real_document() {
        // The drain loop splices editor rows when the owner's document matches the active one;
        // the preview's synthetic owner must be outside every id the allocator hands out.
        let owner = image_preview_owner();
        assert_eq!(owner.document_id, DocumentId(u64::MAX));
        assert_ne!(owner.document_id, DocumentId(1));
        assert_eq!(owner.line_index, usize::MAX);
    }

    #[test]
    fn the_preview_state_function_never_re_borrows_the_cache_it_holds() {
        // The defect this pins: the inline spelling held the cache's `RefMut` across the whole
        // `match` and re-borrowed inside the arm — an abort on the reader's first image click.
        // With that bug this very first call panics, so a green run means the guard is real.
        let cache = std::cell::RefCell::new(InlineImageCache::default());
        let (tx, rx) = async_channel::unbounded();
        let source = InlineImageSource::File(PathBuf::from("/v/a.png"));
        let key = source.cache_key(None);
        // First frame on an empty cache: marks pending and dispatches exactly one request.
        let state = preview_image_state(&cache, &tx, key, source.clone());
        assert!(matches!(state, InlineImageState::Pending));
        assert_eq!(rx.len(), 1);
        // Second frame: still Pending (the decode is in flight), no second request, no second
        // borrow of the cache.
        let state = preview_image_state(&cache, &tx, key, source);
        assert!(matches!(state, InlineImageState::Pending));
        assert_eq!(rx.len(), 1);
    }

    #[test]
    fn base64_decoder_handles_padding() {
        assert_eq!(decode_base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(decode_base64("TQ==").unwrap(), b"M");
    }

    #[test]
    fn only_supported_base64_image_data_uris_are_accepted() {
        assert!(data_uri_parts("data:image/png;base64,AAAA").is_some());
        assert!(data_uri_parts("data:image/jpeg;base64,AAAA").is_some());
        assert!(data_uri_parts("data:image/svg+xml;base64,AAAA").is_some());
        assert!(data_uri_parts("data:text/plain;base64,AAAA").is_none());
        assert!(data_uri_parts("https://example.com/image.png").is_none());
    }

    #[test]
    fn a_local_target_resolves_against_the_note_and_a_remote_one_does_not() {
        let note_dir = Path::new("/vault/notes");
        assert_eq!(
            resolve_image_target("media/a.png", Some(note_dir)),
            Some(InlineImageSource::File(PathBuf::from(
                "/vault/notes/media/a.png"
            )))
        );
        assert_eq!(
            resolve_image_target("../media/a.png", Some(note_dir)),
            Some(InlineImageSource::File(PathBuf::from(
                "/vault/notes/../media/a.png"
            )))
        );
        assert_eq!(
            resolve_image_target("https://example.com/a.png", Some(note_dir)),
            Some(InlineImageSource::Remote(
                "https://example.com/a.png".to_owned()
            ))
        );
        // "Absolute" is the platform's spelling, and only the answer is being asserted: `/tmp/...`
        // is root-relative on Windows, where `is_absolute` is false and an absolute target is a
        // drive path. The rule itself is "the reader's own path, kept as written", in both spellings.
        #[cfg(unix)]
        let absolute = PathBuf::from("/tmp/a.gif");
        #[cfg(windows)]
        let absolute = PathBuf::from(r"C:\tmp\a.gif");
        assert_eq!(
            resolve_image_target(absolute.to_str().unwrap(), None),
            Some(InlineImageSource::File(absolute))
        );
        // A root-relative spelling that is not absolute in this platform's eyes is a relative path,
        // and with no note to resolve it against there is nothing to paint.
        assert_eq!(resolve_image_target("/tmp/a.gif", None), {
            #[cfg(unix)]
            {
                Some(InlineImageSource::File(PathBuf::from("/tmp/a.gif")))
            }
            #[cfg(windows)]
            {
                None
            }
        });
    }

    #[test]
    fn a_target_that_names_no_decodable_image_resolves_to_nothing() {
        // A wikilink embed of a note, not a picture.
        assert_eq!(
            resolve_image_target("Some Note", Some(Path::new("/v"))),
            None
        );
        // An extension no compiled-in decoder handles. SVG is handled since iteration 116.
        assert!(matches!(
            resolve_image_target("a.svg", Some(Path::new("/v"))),
            Some(InlineImageSource::File(path)) if path == Path::new("/v/a.svg")
        ));
        assert_eq!(resolve_image_target("a.bmp", Some(Path::new("/v"))), None);
        // A heading or block reference is not a file.
        assert_eq!(
            resolve_image_target("#heading", Some(Path::new("/v"))),
            None
        );
        assert_eq!(resolve_image_target("", Some(Path::new("/v"))), None);
    }

    #[test]
    fn a_data_uri_keeps_the_projected_key_and_a_file_does_not() {
        let uri = "data:image/png;base64,AAAA";
        let projected = EmbeddedImageContentKey {
            hash_a: 7,
            hash_b: 9,
            len: 3,
        };
        assert_eq!(
            InlineImageSource::DataUri(uri.to_owned()).cache_key(Some(projected)),
            projected
        );
        // The same written target in two different notes must not share a cache entry.
        let first = InlineImageSource::File(PathBuf::from("/v/a/media/x.png"));
        let second = InlineImageSource::File(PathBuf::from("/v/b/media/x.png"));
        assert_ne!(
            first.cache_key(Some(projected)),
            second.cache_key(Some(projected))
        );
    }

    #[test]
    fn a_file_url_is_percent_decoded_before_it_is_read() {
        assert_eq!(
            resolve_image_target("file:///tmp/a%20b.png", None),
            Some(InlineImageSource::File(PathBuf::from("/tmp/a b.png")))
        );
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
            dpr: 1.0,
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
        let decoded =
            decode_image_bytes(&decode_data_uri_bytes(uri).expect("bytes"), 1.0).expect("decode");
        assert_eq!((decoded.width, decoded.height), (1, 1));
        assert_eq!(decoded.pixels.len(), 4);
    }

    const ONE_PIXEL_PNG: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x04, 0x00, 0x00, 0x00, 0xb5,
        0x1c, 0x0c, 0x02, 0x00, 0x00, 0x00, 0x0b, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x64,
        0xf8, 0x0f, 0x00, 0x01, 0x05, 0x01, 0x01, 0x27, 0x18, 0xe3, 0x66, 0x00, 0x00, 0x00, 0x00,
        0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    /// A local file is the one path a `data:` URI test cannot cover, and it is the path the reader
    /// will actually use. Written to a unique temporary directory and removed again, so the test
    /// neither depends on a fixture nor leaves anything behind.
    #[test]
    fn a_local_file_is_read_and_decoded_through_the_same_decoder() {
        let dir = std::env::temp_dir().join(format!(
            "inkvault-inline-image-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("one.png");
        std::fs::write(&path, ONE_PIXEL_PNG).expect("write");
        let decoded = load_and_decode(&InlineImageSource::File(path.clone()), 1.0).expect("decode");
        assert_eq!((decoded.width, decoded.height), (1, 1));
        // A directory is not an image, and must be refused before a read is attempted.
        assert!(load_and_decode(&InlineImageSource::File(dir.clone()), 1.0).is_err());
        // A file that is not an image at all is a failure, not a panic.
        let text = dir.join("note.png");
        std::fs::write(&text, b"not an image").expect("write");
        assert!(load_and_decode(&InlineImageSource::File(text), 1.0).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn encrypted_image_resolution_uses_logical_paths_and_rejects_native_paths() {
        use inkvault_core::{
            VaultRelativePath, VaultRoot,
            vault::storage::{PlainFolderStorage, VaultStorage},
        };
        use std::sync::Arc;

        // A test thread is named `module::test`; `:` is not a legal file-name character on Windows,
        // so the label is reduced to portable characters (iteration 119, the Windows CI job).
        let label: String = std::thread::current()
            .name()
            .unwrap_or("test")
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() {
                    character
                } else {
                    '-'
                }
            })
            .collect();
        let temp = std::env::temp_dir().join(format!(
            "inkvault-image-resolver-{}-{label}",
            std::process::id()
        ));
        std::fs::create_dir_all(&temp).expect("create resolver test directory");
        let root = VaultRoot::open(&temp).expect("open resolver test directory");
        let storage: Arc<dyn VaultStorage> = Arc::new(PlainFolderStorage::open(root));
        let context = InlineImageContext {
            note_dir: None,
            vault_storage: Some(storage),
            vault_note_path: Some(VaultRelativePath("notes/daily.md".into())),
            vault_namespace: Some("test-vault".into()),
            network_images: inkvault_core::vault::NetworkImagePolicy::default(),
        };

        assert!(
            matches!(resolve_image_source("media/photo.png", &context), Some(InlineImageSource::Vault { path, .. }) if path.0.as_str() == "notes/media/photo.png")
        );
        assert!(
            matches!(resolve_image_source("../media/photo.png", &context), Some(InlineImageSource::Vault { path, .. }) if path.0.as_str() == "media/photo.png")
        );
        assert!(resolve_image_source("../../outside.png", &context).is_none());
        assert!(resolve_image_source("/tmp/private.png", &context).is_none());
        assert!(resolve_image_source("file:///tmp/private.png", &context).is_none());
        assert!(resolve_image_source("C:/private.png", &context).is_none());
        assert!(resolve_image_source("notes.txt", &context).is_none());
        assert!(matches!(
            resolve_image_source("https://example.com/photo.png", &context),
            Some(InlineImageSource::Remote(_))
        ));
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn vault_image_source_reads_through_storage_without_a_native_note_path() {
        use inkvault_core::{
            VaultRelativePath, VaultRoot,
            vault::storage::{PlainFolderStorage, VaultStorage},
        };
        use std::sync::Arc;

        let temp = std::env::temp_dir().join(format!(
            "inkvault-vault-image-read-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&temp).expect("create test directory");
        std::fs::write(temp.join("one.png"), ONE_PIXEL_PNG).expect("write image fixture");
        let root = VaultRoot::open(&temp).expect("open test directory");
        let storage: Arc<dyn VaultStorage> = Arc::new(PlainFolderStorage::open(root));
        let source = InlineImageSource::Vault {
            storage,
            path: VaultRelativePath("one.png".into()),
            namespace: "test-vault".into(),
        };
        let decoded = load_and_decode(&source, 1.0).expect("read via storage and decode");
        assert_eq!((decoded.width, decoded.height), (1, 1));
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// An SVG document is recognised from its own opening, not from a raster header.
    ///
    /// The three spellings a real file uses (bare root, XML declaration, BOM) all count; a PNG's
    /// magic bytes and an ordinary text file do not. This is the predicate that routes the payload to
    /// the rasteriser before `image` gets a chance to reject it.
    #[test]
    fn svg_is_recognised_from_its_opening() {
        assert!(looks_like_svg(
            b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>"
        ));
        assert!(looks_like_svg(
            b"<?xml version=\"1.0\"?><svg xmlns=\"http://www.w3.org/2000/svg\"/>"
        ));
        assert!(looks_like_svg(
            "\u{feff}  <svg xmlns=\"http://www.w3.org/2000/svg\"/>".as_bytes()
        ));
        assert!(!looks_like_svg(ONE_PIXEL_PNG));
        assert!(!looks_like_svg(b"# not a picture"));
    }

    /// A valid SVG whose first 4096 bytes end in the middle of a multibyte UTF-8 character must
    /// still be recognised. Truncating the sniff window at an arbitrary byte offset split a Cyrillic
    /// label in real diagrams and made them show "preview unavailable".
    #[test]
    fn svg_is_recognised_when_sniff_window_splits_utf8() {
        let mut svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\">".to_vec();
        svg.extend(std::iter::repeat_n(b' ', 4091 - svg.len()));
        svg.extend_from_slice("ПРИВЕТ".as_bytes());
        svg.extend_from_slice(b"</svg>");
        // Byte 4096 now falls inside a two-byte Cyrillic character.
        assert_ne!(svg[4095] & 0xc0, 0x80);
        assert_eq!(svg[4096] & 0xc0, 0x80);
        assert!(std::str::from_utf8(&svg[..4096]).is_err());
        assert!(looks_like_svg(&svg));
    }

    /// An SVG renders through the same decoder as a raster and arrives as BGRA.
    ///
    /// The fixture is a 10×10 red square. Its centre pixel is opaque red in RGBA and therefore
    /// `[0, 0, 255, 255]` in the BGRA frame gpui samples; getting channel order or dimensions wrong
    /// is exactly the class of defect the raster path already pins.
    #[test]
    fn an_svg_is_rasterised_to_a_bgra_frame() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10" fill="#ff0000"/></svg>"##;
        let decoded = decode_image_bytes(svg, 1.0).expect("rasterise svg");
        assert_eq!((decoded.width, decoded.height), (10, 10));
        let centre = (5 * 10 + 5) * 4;
        assert_eq!(
            &decoded.pixels[centre..centre + 4],
            &[0, 0, 255, 255],
            "red in BGRA"
        );
    }

    /// HiDPI multiplies the SVG's *physical* samples while its logical CSS size stays fixed, so
    /// every layout site draws the same rectangle on 1× and Retina displays and only the raster
    /// density changes.
    #[test]
    fn hidpi_rasterises_svg_at_device_pixels_with_stable_logical_size() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10" fill="#ff0000"/></svg>"##;
        let one = decode_image_bytes(svg, 1.0).expect("1x");
        let two = decode_image_bytes(svg, 2.0).expect("2x");
        assert_eq!((one.width, one.height), (10, 10));
        assert_eq!((two.width, two.height), (20, 20));
        assert_eq!((one.logical_width, one.logical_height), (10, 10));
        assert_eq!((two.logical_width, two.logical_height), (10, 10));
        assert_eq!(two.pixels.len(), 20 * 20 * 4);
    }

    /// The per-SVG raster budget prevents a dense 2×-declared diagram from being boosted a second
    /// time on Retina (which would quadruple its cache footprint and evict a whole note's diagrams).
    #[test]
    fn hidpi_svg_boost_is_bounded_by_the_raster_budget() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="800" viewBox="0 0 1920 800"><rect width="1920" height="800" fill="#F8FAFC"/></svg>"##;
        let decoded = decode_image_bytes(svg, 2.0).expect("decode");
        assert_eq!((decoded.width, decoded.height), (1920, 800));
        assert_eq!((decoded.logical_width, decoded.logical_height), (1920, 800));
    }

    /// Formulas take the same HiDPI treatment: 192 DPI on Retina instead of 144 DPI, divided back
    /// to the same logical CSS size so `T_{max}` does not move or grow when the display changes.
    #[test]
    fn hidpi_formula_gains_samples_without_changing_logical_size() {
        let source = InlineImageSource::formula("T_{max}", 16, false, (0, 0, 0)).0;
        let one = load_and_decode(&source, 1.0).expect("1x formula");
        let two = load_and_decode(&source, 2.0).expect("2x formula");
        assert!(two.width > one.width && two.height > one.height);
        assert!(
            (two.logical_width as i32 - one.logical_width as i32).abs() <= 1
                && (two.logical_height as i32 - one.logical_height as i32).abs() <= 1,
            "logical CSS size drifted: {:?} vs {:?}",
            (one.logical_width, one.logical_height),
            (two.logical_width, two.logical_height)
        );
        assert!(formula_raster_has_ink(&two));
    }

    /// A decode that was dispatched before a DPR change must not be cached at the stale density.
    #[test]
    fn a_result_from_a_superseded_dpr_is_not_cached() {
        let mut cache = InlineImageCache::default();
        let key = EmbeddedImageContentKey {
            hash_a: 7,
            hash_b: 8,
            len: 9,
        };
        let owner = InlineImageOwner {
            document_id: DocumentId(1),
            revision: Revision(1),
            line_index: 0,
        };
        cache.mark_pending(key, owner);
        let waiters = cache.apply_result(InlineImageResult {
            key,
            decoded: Err("stale".into()),
            dpr: active_dpr() + 1.0,
        });
        assert_eq!(waiters, vec![owner]);
        // The stale entry is removed (not cached at the wrong density); the next paint dispatches
        // a fresh request at the active DPR.
        assert!(cache.get(key, owner).is_none());
        cache.invalidate_for_dpr_change();
        assert!(cache.get(key, owner).is_none());
    }

    // --- Iteration 130: display-targeted rasters, cache budget, hygiene ---------------

    const SVG_900X540: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="900" height="540" viewBox="0 0 900 540"><rect width="900" height="540" fill="#F8FAFC"/></svg>"##;

    fn test_key(seed: u32) -> EmbeddedImageContentKey {
        EmbeddedImageContentKey {
            hash_a: u64::from(seed),
            hash_b: u64::from(seed) * 31 + 7,
            len: 100 + seed as usize,
        }
    }

    fn test_owner(document: u64, line: usize) -> InlineImageOwner {
        InlineImageOwner {
            document_id: DocumentId(document),
            revision: Revision(1),
            line_index: line,
        }
    }

    /// A tiny synthetic `RenderImage` wrapped in a `Ready` cache entry with the given accounting
    /// numbers, so budget tests do not allocate tens of megabytes of pixels.
    fn ready_entry(
        bytes: usize,
        seen_frame: u64,
        owner_doc: Option<u64>,
        last_access: u64,
        stale: bool,
    ) -> InlineImageCacheEntry {
        let buffer = image::RgbaImage::new(1, 1);
        let image = Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]));
        InlineImageCacheEntry {
            state: InlineImageState::Ready {
                image,
                width: 1,
                height: 1,
                baseline_fraction: None,
            },
            waiters: HashSet::new(),
            decoded_bytes: bytes,
            last_access,
            seen_frame,
            owner_doc: owner_doc.map(DocumentId),
            stale,
            failed_at: None,
            raster_width: 1,
            refresh_ceiling: 1,
            refresh_pending: None,
        }
    }

    fn insert_ready(
        cache: &mut InlineImageCache,
        key: InlineImageKey,
        bytes: usize,
        seen_frame: u64,
        owner_doc: Option<u64>,
        last_access: u64,
    ) {
        cache.decoded_bytes += bytes;
        cache.entries.insert(
            key,
            ready_entry(bytes, seen_frame, owner_doc, last_access, false),
        );
    }

    #[test]
    fn display_target_rounds_to_a_64px_bucket_without_overshooting() {
        // 1400 -> 1408 (the 98 % rule rejects the 1344 floor).
        assert_eq!(bucketed_raster_width(1400.0, 4000.0), 1408);
        // 1800 -> 1792 (the 1792 floor is 99.6 % of the need, so it beats overshooting to 1856).
        assert_eq!(bucketed_raster_width(1800.0, 4000.0), 1792);
        // 2400 -> 2368 (98.7 % of the need).
        assert_eq!(bucketed_raster_width(2400.0, 4000.0), 2368);
        // 10 -> 64 has no 98 % floor; the ceiling caps it at the image's own 10 px.
        assert_eq!(bucketed_raster_width(10.0, 10.0), 10);
        // A ceiling below the next bucket wins over rounding up.
        assert_eq!(bucketed_raster_width(1500.0, 1470.0), 1470);
    }

    #[test]
    fn svg_display_target_keeps_logical_size_and_proportions() {
        let decoded =
            decode_svg_for_box(SVG_900X540, 2.0, Some(ImageDisplayBox::new(700.0, 696.0)))
                .expect("decode");
        assert_eq!((decoded.logical_width, decoded.logical_height), (900, 540));
        assert_eq!(decoded.width, 1408);
        assert!((i64::from(decoded.height) - 845).abs() <= 1, "{decoded:?}");
        let expected_ratio = 900.0 / 540.0;
        let actual_ratio = f64::from(decoded.width) / f64::from(decoded.height);
        assert!(
            (actual_ratio - expected_ratio).abs() / expected_ratio < 0.01,
            "proportions drifted: {actual_ratio} vs {expected_ratio}"
        );
        // The Retina display box is covered: 700 CSS px at DPR 2 needs 1400 device pixels.
        assert!(decoded.width >= 1400);
        assert_eq!(decoded.native_width, 1800);
    }

    #[test]
    fn a_narrower_column_rasterises_a_smaller_svg_with_the_same_logical_size() {
        let narrow = decode_svg_for_box(SVG_900X540, 2.0, Some(ImageDisplayBox::new(400.0, 696.0)))
            .expect("narrow");
        let wide = decode_svg_for_box(SVG_900X540, 2.0, Some(ImageDisplayBox::new(700.0, 696.0)))
            .expect("wide");
        assert!(
            narrow.width < wide.width,
            "narrow {} vs wide {}",
            narrow.width,
            wide.width
        );
        assert_eq!(
            (narrow.logical_width, narrow.logical_height),
            (wide.logical_width, wide.logical_height)
        );
        assert_eq!(narrow.logical_width, 900);
    }

    #[test]
    fn a_tiny_svg_is_not_upscaled_to_a_bucket() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10" fill="#ff0000"/></svg>"##;
        let decoded =
            decode_svg_for_box(svg, 1.0, Some(ImageDisplayBox::new(700.0, 696.0))).expect("decode");
        assert_eq!((decoded.width, decoded.height), (10, 10));
        assert_eq!(decoded.native_width, 10);
    }

    #[test]
    fn raster_target_downsizes_big_photos_to_the_display_box() {
        // The vault's 3120×4208 JPEG at a 700×696 CSS box on Retina: about 1032×1392, not 50 MiB.
        let (width, height) =
            raster_target_size(3120, 4208, 2.0, Some(ImageDisplayBox::new(700.0, 696.0)));
        assert_eq!(width, 1024);
        assert_eq!(height, 1381);
        // Never upscale a raster past its own pixels.
        assert_eq!(
            raster_target_size(100, 80, 2.0, Some(ImageDisplayBox::new(700.0, 696.0))),
            (100, 80)
        );
        // Without a display box a source larger than the output ceilings is clamped, not rejected.
        let (width, height) = raster_target_size(6000, 4000, 2.0, None);
        assert!(width <= MAX_IMAGE_DIMENSION && height <= MAX_IMAGE_DIMENSION);
        assert!(u64::from(width) * u64::from(height) * 4 <= MAX_DECODED_IMAGE_BYTES as u64);
    }

    #[test]
    fn sources_above_the_old_ceiling_are_allowed_and_downscaled() {
        // 6000×4000 = 24 MP: over the old 16.78 MP output ceiling, now a valid source.
        assert!(validate_source_dimensions(6000, 4000).is_ok());
        assert!(validate_dimensions(6000, 4000).is_err());
        let (width, height) =
            raster_target_size(6000, 4000, 2.0, Some(ImageDisplayBox::new(700.0, 696.0)));
        assert!(width < 6000 && height < 4000);
        assert!(validate_dimensions(width, height).is_ok());
        // A source over 100 MP or over 16384 px per side is still refused before decoding.
        assert!(validate_source_dimensions(11000, 10000).is_err());
        assert!(validate_source_dimensions(17000, 10).is_err());
        assert!(validate_source_dimensions(0, 10).is_err());
    }

    #[test]
    fn a_raster_is_downscaled_to_the_display_box_and_keeps_bgra_and_logical_size() {
        use image::{ExtendedColorType, ImageEncoder};
        let mut encoded = Vec::new();
        let mut rgba = vec![0_u8; 400 * 300 * 4];
        for pixel in rgba.as_chunks_mut::<4>().0 {
            *pixel = [255, 0, 0, 255];
        }
        image::codecs::png::PngEncoder::new(&mut encoded)
            .write_image(&rgba, 400, 300, ExtendedColorType::Rgba8)
            .expect("encode png");
        let decoded =
            decode_image_bytes_for_box(&encoded, 1.0, Some(ImageDisplayBox::new(100.0, 100.0)))
                .expect("decode");
        assert_eq!((decoded.logical_width, decoded.logical_height), (400, 300));
        assert_eq!(decoded.width, 128);
        assert_eq!(decoded.height, 96);
        assert_eq!(decoded.pixels.len(), 128 * 96 * 4);
        assert_eq!(decoded.native_width, 400);
        let centre = (48 * 128 + 64) * 4;
        assert_eq!(&decoded.pixels[centre..centre + 4], &[0, 0, 255, 255]);
    }

    #[test]
    fn a_replaced_file_gets_a_new_cache_key() {
        let dir = std::env::temp_dir().join(format!(
            "inkvault-file-stamp-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("picture.png");
        std::fs::write(&path, b"first").expect("write");
        clear_file_stamp_cache();
        let source = InlineImageSource::File(path.clone());
        let first = source.cache_key(None);
        std::fs::write(&path, b"second, longer payload").expect("rewrite");
        clear_file_stamp_cache();
        let second = source.cache_key(None);
        assert_ne!(first, second, "the file stamp must change the cache key");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cache_budget_counts_cpu_and_gpu_together() {
        assert!(
            !total_budget_exceeded(56 * 1024 * 1024),
            "56 MiB CPU + 1.25× GPU stays inside 128 MiB"
        );
        assert!(
            total_budget_exceeded(58 * 1024 * 1024),
            "58 MiB CPU + 1.25× GPU exceeds 128 MiB"
        );
        const {
            assert!(
                INLINE_IMAGE_CACHE_MAX_BYTES == 64 * 1024 * 1024,
                "the CPU ceiling is 64 MiB"
            );
        }
    }

    #[test]
    fn visible_rasters_are_not_evicted_while_unseen_rasters_exist() {
        let mut cache = InlineImageCache::default();
        cache.begin_frame();
        cache.active_doc = Some(DocumentId(1));
        let visible = test_key(1);
        let unseen = test_key(2);
        insert_ready(&mut cache, visible, 30 * 1024 * 1024, 1, Some(1), 1);
        insert_ready(&mut cache, unseen, 20 * 1024 * 1024, 0, Some(1), 2);
        cache.evict_ready_to_fit(16 * 1024 * 1024);
        assert!(
            cache.entries.contains_key(&visible),
            "on-screen raster evicted"
        );
        assert!(!cache.entries.contains_key(&unseen), "unseen raster kept");
        assert_eq!(cache.take_evicted_images().len(), 1);
    }

    #[test]
    fn fallback_evicts_on_screen_rasters_when_one_image_exceeds_the_budget() {
        let mut cache = InlineImageCache::default();
        cache.begin_frame();
        cache.active_doc = Some(DocumentId(1));
        let visible = test_key(1);
        insert_ready(&mut cache, visible, 40 * 1024 * 1024, 1, Some(1), 1);
        cache.evict_ready_to_fit(50 * 1024 * 1024);
        assert!(!cache.entries.contains_key(&visible));
        assert_eq!(cache.take_evicted_images().len(), 1);
    }

    #[test]
    fn another_documents_rasters_are_evicted_before_the_active_documents() {
        let mut cache = InlineImageCache::default();
        cache.begin_frame();
        cache.active_doc = Some(DocumentId(1));
        let active = test_key(1);
        let other = test_key(2);
        insert_ready(&mut cache, active, 25 * 1024 * 1024, 0, Some(1), 1);
        insert_ready(&mut cache, other, 25 * 1024 * 1024, 0, Some(2), 100);
        cache.evict_ready_to_fit(16 * 1024 * 1024);
        assert!(cache.entries.contains_key(&active), "active document kept");
        assert!(
            !cache.entries.contains_key(&other),
            "other document evicted first"
        );
    }

    #[test]
    fn active_document_change_expires_inactive_rasters_after_the_grace_period() {
        let mut cache = InlineImageCache::default();
        cache.begin_frame();
        cache.active_doc = Some(DocumentId(1));
        let old = test_key(1);
        insert_ready(&mut cache, old, 4 * 1024 * 1024, 1, Some(1), 1);
        cache.begin_frame();
        // A row of document 2 asks for a picture: the active document changes.
        let new_key = test_key(2);
        let owner2 = test_owner(2, 0);
        assert!(cache.get(new_key, owner2).is_none());
        cache.mark_pending(new_key, owner2);
        let now = Instant::now();
        assert!(
            !cache.maintenance(now),
            "grace period must not expire at once"
        );
        assert!(cache.entries.contains_key(&old));
        assert!(
            cache.maintenance(now + INACTIVE_DOCUMENT_GRACE + Duration::from_secs(1)),
            "grace expiry must report a change"
        );
        assert!(!cache.entries.contains_key(&old));
        assert!(
            cache.entries.contains_key(&new_key),
            "the active document stays"
        );
        assert_eq!(cache.take_evicted_images().len(), 1);
    }

    #[test]
    fn failed_entries_retry_after_the_ttl() {
        let mut cache = InlineImageCache::default();
        cache.begin_frame();
        let key = test_key(3);
        let owner = test_owner(1, 0);
        cache.mark_pending(key, owner);
        cache.apply_result(InlineImageResult {
            key,
            decoded: Err("temporary failure".into()),
            dpr: active_dpr(),
        });
        let now = Instant::now();
        assert!(!cache.maintenance(now));
        assert!(matches!(
            cache.get(key, owner),
            Some(InlineImageState::Failed)
        ));
        assert!(cache.maintenance(now + FAILED_RETRY_AFTER + Duration::from_secs(1)));
        assert!(cache.get(key, owner).is_none(), "the failed entry retries");
    }

    #[test]
    fn a_stale_result_is_demoted_and_evicted_first() {
        let mut cache = InlineImageCache {
            active_doc: Some(DocumentId(1)),
            ..Default::default()
        };
        cache.begin_frame();
        let stale_key = test_key(4);
        let owner = test_owner(1, 0);
        cache.mark_pending(stale_key, owner);
        // The row leaves the paint region before the result lands.
        cache.begin_frame();
        let decoded = DecodedInlineImage {
            width: 2,
            height: 2,
            logical_width: 2,
            logical_height: 2,
            native_width: 2,
            baseline_fraction: None,
            pixels: vec![0; 2 * 2 * 4],
        };
        cache.apply_result(InlineImageResult {
            key: stale_key,
            decoded: Ok(decoded),
            dpr: active_dpr(),
        });
        {
            let stale_entry = cache.entries.get_mut(&stale_key).expect("stored");
            assert!(stale_entry.stale, "the unseen result is marked stale");
            assert_eq!(stale_entry.last_access, 0, "stale entries sort last");
            // Give it a heavy payload and a newer access so only the stale flag can order it.
            stale_entry.decoded_bytes = 20 * 1024 * 1024;
            stale_entry.last_access = 999;
        }
        cache.decoded_bytes = 20 * 1024 * 1024;
        // An unseen, non-stale entry with an older access would normally go first; the stale
        // entry still goes first because it was never shown.
        let fresh_unseen = test_key(5);
        insert_ready(&mut cache, fresh_unseen, 30 * 1024 * 1024, 1, Some(1), 5);
        cache.evict_ready_to_fit(10 * 1024 * 1024);
        assert!(!cache.entries.contains_key(&stale_key));
        assert!(cache.entries.contains_key(&fresh_unseen));
    }

    #[test]
    fn refresh_is_requested_once_per_bucket_and_keeps_the_old_raster_ready() {
        let mut cache = InlineImageCache::default();
        cache.begin_frame();
        cache.active_doc = Some(DocumentId(1));
        let key = test_key(6);
        let owner = test_owner(1, 0);
        insert_ready(&mut cache, key, 1408 * 845 * 4, 1, Some(1), 1);
        if let Some(entry) = cache.entries.get_mut(&key) {
            entry.state = InlineImageState::Ready {
                image: Arc::new(RenderImage::new(vec![image::Frame::new(
                    image::RgbaImage::new(1, 1),
                )])),
                width: 900,
                height: 540,
                baseline_fraction: None,
            };
            entry.raster_width = 1408;
            entry.refresh_ceiling = 1800;
        }
        // The 700 CSS box asks for 1400 device pixels: the 1408 raster already covers it.
        let narrow = ImageDisplayBox::new(700.0, 696.0);
        assert!(!cache.refresh_if_needed(key, owner, narrow, 2.0));
        // A wider column asks for 1800 device pixels: one refresh is requested (bucket 1792).
        let wide = ImageDisplayBox::new(900.0, 696.0);
        assert!(cache.refresh_if_needed(key, owner, wide, 2.0));
        assert!(
            !cache.refresh_if_needed(key, owner, wide, 2.0),
            "the same bucket must be requested once"
        );
        // The old raster is still Ready and on screen while the refresh decodes.
        assert!(matches!(
            cache.get(key, owner),
            Some(InlineImageState::Ready { .. })
        ));
        // The refresh result replaces the raster and parks the old image for `drop_image`.
        let decoded = DecodedInlineImage {
            width: 1792,
            height: 1075,
            logical_width: 900,
            logical_height: 540,
            native_width: 1800,
            baseline_fraction: None,
            pixels: vec![0; 1792 * 1075 * 4],
        };
        cache.apply_result(InlineImageResult {
            key,
            decoded: Ok(decoded),
            dpr: active_dpr(),
        });
        assert_eq!(cache.take_evicted_images().len(), 1);
        let updated = cache.entries.get(&key).expect("updated entry");
        assert_eq!(updated.raster_width, 1792);
        assert!(matches!(updated.state, InlineImageState::Ready { .. }));
        // The ceiling is reached: a wider box never requests another decode.
        assert!(!cache.refresh_if_needed(key, owner, ImageDisplayBox::new(4000.0, 4000.0), 2.0));
    }
}
