//! The preview a pasted picture is embedded as (iteration 109, item 3).
//!
//! ## Why a preview at all
//!
//! A `data:` URI lives **inside the note**. The reader pasted a two-megabyte photograph, the note
//! grew by 2.7 MB of base64, and every projection, save, search pass and Git diff afterwards paid
//! for bytes nobody reads: the editor draws the picture at a few hundred pixels wide, so everything
//! above that is stored to be thrown away at paint time. A preview is the picture at the size the
//! editor actually draws it, and it is the difference between a note that opens in a frame and one
//! that opens in half a second.
//!
//! ## The format is decided by the picture, not by a preference
//!
//! * **Nothing to do** — a picture whose long side is already at most [`PREVIEW_MAX_EDGE`] keeps its
//!   own bytes. Re-encoding a 200×100 diagram to save nothing would only add a generation loss, and
//!   an animated GIF that small keeps its animation.
//! * **Transparency** — lossless WebP. `image` 0.25's WebP encoder is lossless only (VP8L), which is
//!   exactly what an alpha channel needs: it is smaller than PNG and, per the crate's own docs,
//!   reaches that ratio in a fraction of PNG's encoding time. PNG is the fallback when the encoder
//!   refuses.
//! * **Everything else** — JPEG at [`JPEG_QUALITY`]. Lossy WebP would be smaller still, but this
//!   crate cannot write it: `image`'s encoder is lossless only, and `libwebp` is a new dependency
//!   for one call site. JPEG is the format every decoder in the world reads, and at 960 px and
//!   quality 82 a photograph is a few hundred kilobytes rather than megabytes.
//!
//! A GIF larger than the ceiling becomes a still preview. That is not a loss the editor can avoid:
//! the inline-image decoder answers one frame (`RenderImage` is built from a single RGBA buffer in
//! `inline_image::decode_image_bytes`), so the animation was never drawn in the note in the first
//! place — the still preview is exactly what the editor shows.
//!
//! ## It never refuses a paste
//!
//! Every failure — an undecodable payload, a resize that returns nothing, an encoder that writes no
//! bytes — answers `None`, and the caller falls back to the picture's own bytes. A preview is an
//! optimisation of what the reader asked for; failing it must not fail the paste.

use gpui::ImageFormat;
use image::ImageEncoder;
use std::io::Cursor;

/// The longest side a preview may have, in pixels.
///
/// The number the reader named: 960, raised from 480 in iteration 109's follow-up because a picture
/// on a wide window is drawn larger than 480 px and the smaller preview was visibly soft there. It
/// is still a preview — a photograph is reduced to this and encoded at a fraction of its own bytes,
/// which is what keeps the note small and the projection cheap.
pub const PREVIEW_MAX_EDGE: u32 = 960;

/// The longest side a file written into `media/` may have (iteration 112, item 11).
///
/// Larger than the inline preview because a media file is the copy the reader keeps and re-uses:
/// 1536 px is the brief's number and the usual "good enough to print small or view large" point,
/// while a note's inline preview only has to look sharp in a column.
pub const MEDIA_MAX_EDGE: u32 = 1536;

/// The container a media copy should be written as (iteration 113).
///
/// The paste modal used to convert without asking: transparency became WebP and everything else
/// JPEG, both capped at [`MEDIA_MAX_EDGE`]. That is still `Auto`, and it stays the default; `Webp`
/// and `Jpeg` are the reader's explicit answer, applied even to a picture that already fits, because
/// asking for WebP and getting the source PNG back would be a control that does nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageIngestFormat {
    /// WebP for transparency, JPEG otherwise, and the source bytes when it already fits.
    /// For an SVG source this keeps the vector document as `.svg`.
    #[default]
    Auto,
    /// PNG, losslessly. For an SVG source it rasterises the document at the ceiling.
    Png,
    /// Lossless WebP: the only WebP container this build can write.
    Webp,
    /// JPEG at [`JPEG_QUALITY`]. Transparency is flattened onto white, because JPEG has no alpha.
    Jpeg,
    /// Keep an SVG document unchanged as `.svg` (or `image/svg+xml` base64). Ignored for rasters.
    Svg,
}

impl ImageIngestFormat {
    pub const ALL: [Self; 5] = [Self::Auto, Self::Png, Self::Webp, Self::Jpeg, Self::Svg];
}

/// The JPEG quality a photographic preview is written at.
///
/// 82 is the usual "no visible artefacts at this size" point for a 960 px picture: the ringing that
/// a lower quality puts around text and hard edges is visible on a screenshot, and the file saved
/// above 82 is a few kilobytes on a preview this small.
const JPEG_QUALITY: u8 = 82;

/// One picture, reduced to the size a note embeds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImagePreview {
    pub bytes: Vec<u8>,
    pub format: ImageFormat,
    pub width: u32,
    pub height: u32,
    /// Whether these are the source's own bytes. `false` means the picture already fit and was left
    /// alone, which the caller reports differently: nothing was converted.
    pub reencoded: bool,
}

impl ImagePreview {
    /// The file extension this container is written with, so a copy's name follows its bytes.
    #[must_use]
    pub fn extension(&self) -> &'static str {
        extension_for(self.format)
    }

    #[must_use]
    pub fn mime(&self) -> &'static str {
        match self.format {
            ImageFormat::Png => "image/png",
            ImageFormat::Jpeg => "image/jpeg",
            ImageFormat::Webp => "image/webp",
            ImageFormat::Gif => "image/gif",
            ImageFormat::Svg => "image/svg+xml",
            _ => "image/png",
        }
    }
}

/// The preview for one pasted picture, or `None` when the picture's own bytes should be used.
///
/// `format` is what the caller sniffed from the bytes; it is trusted for the format *name* only,
/// and the decode re-identifies the payload through `image`'s own reader, so a mislabelled file
/// cannot make the encoder write the wrong container.
#[must_use]
pub fn preview_for_embedding(bytes: &[u8], format: ImageFormat) -> Option<ImagePreview> {
    reencoded_at_most(bytes, format, PREVIEW_MAX_EDGE)
}

/// The copy a pasted picture is stored as under `media/` (iteration 112, item 11).
///
/// Same format rules as the inline preview — lossless WebP when the picture has alpha, JPEG
/// otherwise — applied at [`MEDIA_MAX_EDGE`]. `None` means the source's own bytes should be used:
/// already small, undecodable, or an encoder refused; a media copy must never fail the paste.
#[must_use]
pub fn media_copy(bytes: &[u8], format: ImageFormat) -> Option<ImagePreview> {
    reencoded_at_most(bytes, format, MEDIA_MAX_EDGE)
}

/// The media copy written as the reader's chosen container (iteration 113).
///
/// `Auto` is exactly [`media_copy`]. An explicit container always converts — that is what choosing
/// it means — and is still capped at [`MEDIA_MAX_EDGE`]. `None` means the source's own bytes should
/// be used; a format choice must never fail the paste.
#[must_use]
pub fn convert_for_media(
    bytes: &[u8],
    format: ImageFormat,
    target: ImageIngestFormat,
) -> Option<ImagePreview> {
    if format == ImageFormat::Svg {
        return match target {
            ImageIngestFormat::Auto | ImageIngestFormat::Svg => svg_unchanged(bytes),
            ImageIngestFormat::Png | ImageIngestFormat::Webp | ImageIngestFormat::Jpeg => {
                rasterized_svg(bytes, target, MEDIA_MAX_EDGE)
            }
        };
    }
    match target {
        ImageIngestFormat::Auto => media_copy(bytes, format),
        ImageIngestFormat::Png | ImageIngestFormat::Webp | ImageIngestFormat::Jpeg => {
            reencoded_as(bytes, format, target, MEDIA_MAX_EDGE)
        }
        // An SVG target has no meaning for a raster source; keep the raster's own bytes.
        ImageIngestFormat::Svg => media_copy(bytes, format),
    }
}

/// The base64 payload a pasted picture is embedded as, honouring the chosen save format
/// (iteration 125, item 10). `None` means the caller uses the source's own bytes and MIME type —
/// which is exactly what an unchanged SVG does.
#[must_use]
pub fn embed_preview(
    bytes: &[u8],
    format: ImageFormat,
    target: ImageIngestFormat,
) -> Option<ImagePreview> {
    if format == ImageFormat::Svg {
        return match target {
            ImageIngestFormat::Auto | ImageIngestFormat::Svg => None,
            ImageIngestFormat::Png | ImageIngestFormat::Webp | ImageIngestFormat::Jpeg => {
                rasterized_svg(bytes, target, PREVIEW_MAX_EDGE)
            }
        };
    }
    match target {
        ImageIngestFormat::Auto | ImageIngestFormat::Svg => preview_for_embedding(bytes, format),
        ImageIngestFormat::Png | ImageIngestFormat::Webp | ImageIngestFormat::Jpeg => {
            reencoded_as(bytes, format, target, PREVIEW_MAX_EDGE)
        }
    }
}

/// An SVG document that is already valid: keep its vector bytes unchanged.
fn svg_unchanged(bytes: &[u8]) -> Option<ImagePreview> {
    let (width, height) = crate::inline_image::svg_dimensions(bytes)?;
    Some(ImagePreview {
        bytes: bytes.to_vec(),
        format: ImageFormat::Svg,
        width,
        height,
        reencoded: false,
    })
}

/// Render an SVG to the chosen raster container, capped at `max_edge`.
fn rasterized_svg(bytes: &[u8], target: ImageIngestFormat, max_edge: u32) -> Option<ImagePreview> {
    let (pixels, width, height) = crate::inline_image::rasterize_svg_rgba(bytes, max_edge)?;
    let rgba = image::RgbaImage::from_raw(width, height, pixels)?;
    encode_decoded(&image::DynamicImage::ImageRgba8(rgba), target, true)
}

/// The `image` format name for a payload's magic bytes, when this build can decode it.
#[must_use]
pub fn sniff_format(bytes: &[u8]) -> Option<ImageFormat> {
    if crate::inline_image::svg_dimensions(bytes).is_some() {
        return Some(ImageFormat::Svg);
    }
    match image::guess_format(bytes).ok()? {
        image::ImageFormat::Png => Some(ImageFormat::Png),
        image::ImageFormat::Jpeg => Some(ImageFormat::Jpeg),
        image::ImageFormat::WebP => Some(ImageFormat::Webp),
        image::ImageFormat::Gif => Some(ImageFormat::Gif),
        _ => None,
    }
}

/// The picture's pixel dimensions, read from its header.
///
/// Public because the original-copy path has to verify a picture before writing it unchanged into
/// `media/`, and the warning thresholds are stated in pixels. `None` means the header cannot be
/// read, which is the one case where "insert the original" must refuse: the file would be stored
/// without the editor ever proving it is a picture.
#[must_use]
pub fn image_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if let Some(dimensions) = crate::inline_image::svg_dimensions(bytes) {
        return Some(dimensions);
    }
    probe_dimensions(bytes)
}

/// The extension a container is written with on disk.
#[must_use]
pub fn extension_for(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Png => "png",
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Webp => "webp",
        ImageFormat::Gif => "gif",
        ImageFormat::Svg => "svg",
        _ => "png",
    }
}

fn reencoded_as(
    bytes: &[u8],
    format: ImageFormat,
    target: ImageIngestFormat,
    max_edge: u32,
) -> Option<ImagePreview> {
    if format == ImageFormat::Svg {
        return rasterized_svg(bytes, target, max_edge);
    }
    let image_format = image_format_of(format)?;
    let (width, height) = probe_dimensions(bytes)?;
    let fits = width.max(height) <= max_edge;
    let already_target = matches!(
        (target, format),
        (ImageIngestFormat::Png, ImageFormat::Png)
            | (ImageIngestFormat::Webp, ImageFormat::Webp)
            | (ImageIngestFormat::Jpeg, ImageFormat::Jpeg)
    );
    if fits && already_target {
        return Some(ImagePreview {
            bytes: bytes.to_vec(),
            format,
            width,
            height,
            reencoded: false,
        });
    }
    let decoded = decode(bytes, image_format)?;
    let resized = if fits {
        decoded
    } else {
        decoded.resize(max_edge, max_edge, image::imageops::FilterType::Triangle)
    };
    encode_decoded(&resized, target, true)
}

/// Encode an already-decoded picture as the chosen raster container.
fn encode_decoded(
    resized: &image::DynamicImage,
    target: ImageIngestFormat,
    reencoded: bool,
) -> Option<ImagePreview> {
    let width = resized.width();
    let height = resized.height();
    if width == 0 || height == 0 {
        return None;
    }
    let (bytes, format) = match target {
        ImageIngestFormat::Png => {
            let rgba = resized.to_rgba8();
            let mut png = Vec::new();
            image::codecs::png::PngEncoder::new(&mut png)
                .write_image(
                    rgba.as_raw(),
                    width,
                    height,
                    image::ExtendedColorType::Rgba8,
                )
                .ok()
                .filter(|()| !png.is_empty())?;
            (png, ImageFormat::Png)
        }
        // Lossless only: this crate writes VP8L and nothing else, so an explicit WebP is exact.
        ImageIngestFormat::Webp => {
            let rgba = resized.to_rgba8();
            let mut webp = Vec::new();
            image::codecs::webp::WebPEncoder::new_lossless(&mut webp)
                .encode(
                    rgba.as_raw(),
                    width,
                    height,
                    image::ExtendedColorType::Rgba8,
                )
                .ok()
                .filter(|()| !webp.is_empty())?;
            (webp, ImageFormat::Webp)
        }
        ImageIngestFormat::Jpeg => {
            let rgb = flatten_onto_white(resized);
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY)
                .encode(rgb.as_raw(), width, height, image::ExtendedColorType::Rgb8)
                .ok()?;
            if jpeg.is_empty() {
                return None;
            }
            (jpeg, ImageFormat::Jpeg)
        }
        // Not raster containers; the callers handle Auto/Svg before reaching the encoder.
        ImageIngestFormat::Auto | ImageIngestFormat::Svg => return None,
    };
    Some(ImagePreview {
        bytes,
        format,
        width,
        height,
        reencoded,
    })
}

/// JPEG has no alpha channel, so transparency is composited onto white rather than dropped: a
/// transparent screenshot must not turn black where it was see-through.
fn flatten_onto_white(image: &image::DynamicImage) -> image::RgbImage {
    if !image.color().has_alpha() {
        return image.to_rgb8();
    }
    let rgba = image.to_rgba8();
    image::RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let pixel = rgba.get_pixel(x, y);
        let alpha = u32::from(pixel[3]);
        let over_white =
            |channel: u8| ((u32::from(channel) * alpha + 255 * (255 - alpha)) / 255) as u8;
        image::Rgb([
            over_white(pixel[0]),
            over_white(pixel[1]),
            over_white(pixel[2]),
        ])
    })
}

fn reencoded_at_most(bytes: &[u8], format: ImageFormat, max_edge: u32) -> Option<ImagePreview> {
    let image_format = image_format_of(format)?;
    let (width, height) = probe_dimensions(bytes)?;
    if width.max(height) <= max_edge {
        // Already preview-sized. Keeping the bytes is the only lossless answer, and it is also the
        // one that leaves an animated GIF animated.
        return Some(ImagePreview {
            bytes: bytes.to_vec(),
            format,
            width,
            height,
            reencoded: false,
        });
    }
    let decoded = decode(bytes, image_format)?;
    let resized = decoded.resize(max_edge, max_edge, image::imageops::FilterType::Triangle);
    let width = resized.width();
    let height = resized.height();
    if width == 0 || height == 0 {
        return None;
    }
    let (encoded, format) = if resized.color().has_alpha() {
        let rgba = resized.to_rgba8();
        let mut webp = Vec::new();
        match image::codecs::webp::WebPEncoder::new_lossless(&mut webp).encode(
            rgba.as_raw(),
            width,
            height,
            image::ExtendedColorType::Rgba8,
        ) {
            Ok(()) if !webp.is_empty() => (webp, ImageFormat::Webp),
            // The encoder is the only part of this module that can refuse; PNG is the same
            // information in a container this crate has always been able to write.
            _ => {
                let mut png = Vec::new();
                image::codecs::png::PngEncoder::new(&mut png)
                    .write_image(
                        rgba.as_raw(),
                        width,
                        height,
                        image::ExtendedColorType::Rgba8,
                    )
                    .ok()?;
                (png, ImageFormat::Png)
            }
        }
    } else {
        let rgb = resized.to_rgb8();
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY)
            .encode(rgb.as_raw(), width, height, image::ExtendedColorType::Rgb8)
            .ok()?;
        (jpeg, ImageFormat::Jpeg)
    };
    if encoded.is_empty() {
        return None;
    }
    Some(ImagePreview {
        bytes: encoded,
        format,
        width,
        height,
        reencoded: true,
    })
}

/// The `image` crate's name for a format the clipboard reported.
///
/// `None` for a format this module cannot decode, which is also a format the editor's inline-image
/// decoder refuses: the paste path never offers those.
fn image_format_of(format: ImageFormat) -> Option<image::ImageFormat> {
    match format {
        ImageFormat::Png => Some(image::ImageFormat::Png),
        ImageFormat::Jpeg => Some(image::ImageFormat::Jpeg),
        ImageFormat::Webp => Some(image::ImageFormat::WebP),
        ImageFormat::Gif => Some(image::ImageFormat::Gif),
        _ => None,
    }
}

/// The picture's dimensions, read from its header without decoding the pixels.
fn probe_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if let Some(dimensions) = crate::inline_image::svg_dimensions(bytes) {
        return Some(dimensions);
    }
    let reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let (width, height) = reader.into_dimensions().ok()?;
    (width > 0 && height > 0).then_some((width, height))
}

/// Decode the payload under the same ceilings the inline-image worker applies.
///
/// A preview is generated from bytes the reader pasted, so a crafted file could otherwise ask for
/// an unbounded bitmap on the foreground thread. The ceilings are the worker's own constants rather
/// than a second set of numbers: one decoder's limits are the other's.
fn decode(bytes: &[u8], format: image::ImageFormat) -> Option<image::DynamicImage> {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(crate::inline_image::MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(crate::inline_image::MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(crate::inline_image::MAX_DECODED_IMAGE_BYTES as u64);
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    reader.decode().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_of(width: u32, height: u32, alpha: bool) -> Vec<u8> {
        let mut bytes = Vec::new();
        if alpha {
            let image = image::RgbaImage::from_fn(width, height, |x, y| {
                image::Rgba([
                    (x % 251) as u8,
                    (y % 253) as u8,
                    128,
                    if x < width / 2 { 0 } else { 255 },
                ])
            });
            image::codecs::png::PngEncoder::new(&mut bytes)
                .write_image(
                    image.as_raw(),
                    width,
                    height,
                    image::ExtendedColorType::Rgba8,
                )
                .expect("encode rgba png");
        } else {
            let image = image::RgbImage::from_fn(width, height, |x, y| {
                image::Rgb([(x % 251) as u8, (y % 253) as u8, 128])
            });
            image::codecs::png::PngEncoder::new(&mut bytes)
                .write_image(
                    image.as_raw(),
                    width,
                    height,
                    image::ExtendedColorType::Rgb8,
                )
                .expect("encode rgb png");
        }
        bytes
    }

    /// A fixture that behaves like a photograph: no two neighbouring pixels are equal, so PNG
    /// cannot compress it and the comparison against a JPEG preview means something. A smooth
    /// gradient would be a PNG that is already smaller than any lossy encoding of it, which says
    /// nothing about the case the reader reported.
    fn photo_png_of(width: u32, height: u32) -> Vec<u8> {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let image = image::RgbImage::from_fn(width, height, |_, _| {
            let value = next();
            image::Rgb([value as u8, (value >> 8) as u8, (value >> 16) as u8])
        });
        let mut bytes = Vec::new();
        image::codecs::png::PngEncoder::new(&mut bytes)
            .write_image(
                image.as_raw(),
                width,
                height,
                image::ExtendedColorType::Rgb8,
            )
            .expect("encode photo png");
        bytes
    }

    fn decode_preview(preview: &ImagePreview) -> image::DynamicImage {
        image::load_from_memory(&preview.bytes).expect("the preview is a decodable picture")
    }

    /// The reported case: a photograph far wider than the ceiling becomes a small JPEG, at the
    /// ceiling on its long side and in proportion on the other.
    #[test]
    fn a_large_photo_becomes_a_960_pixel_jpeg() {
        let source = photo_png_of(1600, 1200);
        let preview = preview_for_embedding(&source, ImageFormat::Png).expect("a preview");
        assert!(preview.reencoded);
        assert_eq!(preview.format, ImageFormat::Jpeg);
        assert_eq!((preview.width, preview.height), (960, 720));
        assert_eq!(preview.mime(), "image/jpeg");
        assert!(
            preview.bytes.len() * 4 < source.len(),
            "the preview must be a fraction of the source: {} vs {}",
            preview.bytes.len(),
            source.len()
        );
        let decoded = decode_preview(&preview);
        assert_eq!((decoded.width(), decoded.height()), (960, 720));
    }

    /// An alpha channel is information, so the preview keeps it — and keeps it losslessly.
    #[test]
    fn a_transparent_image_keeps_its_transparency() {
        let source = png_of(1600, 1200, true);
        let preview = preview_for_embedding(&source, ImageFormat::Png).expect("a preview");
        assert!(preview.reencoded);
        assert_eq!(
            preview.format,
            ImageFormat::Webp,
            "lossless WebP is the smaller lossless container this crate can write"
        );
        assert_eq!((preview.width, preview.height), (960, 720));
        let decoded = decode_preview(&preview);
        assert!(decoded.color().has_alpha(), "the preview is still RGBA");
        // The left half of the fixture is fully transparent and the right half opaque; a lossy
        // encoder would have blended the two into a halo.
        let pixel = decoded.to_rgba8();
        assert_eq!(pixel.get_pixel(0, 0)[3], 0, "transparency survived");
        assert_eq!(pixel.get_pixel(959, 0)[3], 255, "opacity survived");
    }

    /// A picture that already fits is left byte for byte alone: no generation loss, no surprise
    /// format change, and an animated GIF keeps animating.
    #[test]
    fn an_image_that_already_fits_is_left_untouched() {
        let source = png_of(200, 100, false);
        let preview = preview_for_embedding(&source, ImageFormat::Png).expect("a preview");
        assert!(!preview.reencoded);
        assert_eq!(preview.format, ImageFormat::Png);
        assert_eq!(preview.bytes, source);
        assert_eq!((preview.width, preview.height), (200, 100));
    }

    /// A payload the decoder cannot read is not an error the paste has to survive: the caller keeps
    /// the original bytes.
    #[test]
    fn an_undecodable_payload_answers_nothing() {
        assert!(preview_for_embedding(b"not a picture", ImageFormat::Png).is_none());
    }

    /// The header's dimensions are available without a preview, which is what the original-copy
    /// warning asks before it writes anything (iteration 115, item 2).
    #[test]
    fn image_dimensions_read_the_header_and_refuse_a_non_picture() {
        let source = png_of(640, 480, false);
        assert_eq!(image_dimensions(&source), Some((640, 480)));
        assert_eq!(image_dimensions(b"not a picture"), None);
    }

    /// The media copy uses the same rules at 1536 px, not the inline preview's 960 (iteration 112,
    /// item 11).
    #[test]
    fn a_media_copy_is_capped_at_1536_pixels() {
        let photo = photo_png_of(2000, 1200);
        let copy = media_copy(&photo, ImageFormat::Png).expect("a media copy");
        assert!(copy.reencoded);
        assert_eq!(copy.format, ImageFormat::Jpeg);
        assert_eq!((copy.width, copy.height), (1536, 922));

        let transparent = png_of(2000, 1200, true);
        let copy = media_copy(&transparent, ImageFormat::Png).expect("a media copy");
        assert_eq!(copy.format, ImageFormat::Webp);
        assert_eq!((copy.width, copy.height), (1536, 922));
        assert!(decode_preview(&copy).color().has_alpha());

        let small = png_of(200, 100, false);
        let copy = media_copy(&small, ImageFormat::Png).expect("a media copy");
        assert!(
            !copy.reencoded,
            "a picture below the media ceiling is left alone"
        );
        assert_eq!(copy.bytes, small);
    }

    /// An explicit WebP is written even when the picture already fits, and keeps its alpha
    /// losslessly (iteration 113).
    #[test]
    fn an_explicit_webp_converts_even_a_small_picture() {
        let source = png_of(400, 200, true);
        let copy = convert_for_media(&source, ImageFormat::Png, ImageIngestFormat::Webp)
            .expect("a webp copy");
        assert!(copy.reencoded, "choosing WebP must not hand the PNG back");
        assert_eq!(copy.format, ImageFormat::Webp);
        assert_eq!(copy.extension(), "webp");
        assert_eq!((copy.width, copy.height), (400, 200));
        let decoded = decode_preview(&copy);
        assert!(decoded.color().has_alpha(), "lossless WebP keeps alpha");
        assert_eq!(decoded.to_rgba8().get_pixel(0, 0)[3], 0);
    }

    /// JPEG cannot carry transparency, so it is composited onto white instead of lost.
    #[test]
    fn an_explicit_jpeg_flattens_transparency_onto_white() {
        let source = png_of(400, 200, true);
        let copy = convert_for_media(&source, ImageFormat::Png, ImageIngestFormat::Jpeg)
            .expect("a jpeg copy");
        assert_eq!(copy.format, ImageFormat::Jpeg);
        assert_eq!(copy.extension(), "jpg");
        let decoded = decode_preview(&copy).to_rgb8();
        let transparent_pixel = decoded.get_pixel(0, 0);
        assert!(
            transparent_pixel.0.iter().all(|channel| *channel > 240),
            "a transparent pixel becomes white, not black: {transparent_pixel:?}"
        );
    }

    /// An explicit format is still a media copy: the 1536 px ceiling applies.
    #[test]
    fn an_explicit_format_is_capped_at_the_media_ceiling() {
        let photo = photo_png_of(2000, 1200);
        let copy = convert_for_media(&photo, ImageFormat::Png, ImageIngestFormat::Webp)
            .expect("a webp copy");
        assert_eq!((copy.width, copy.height), (1536, 922));
        assert_eq!(copy.format, ImageFormat::Webp);
    }

    /// `Auto` is the old behaviour, byte for byte: a picture that fits is left alone.
    #[test]
    fn auto_is_the_unchanged_media_copy() {
        let source = png_of(200, 100, false);
        let copy = convert_for_media(&source, ImageFormat::Png, ImageIngestFormat::Auto)
            .expect("a media copy");
        assert!(!copy.reencoded);
        assert_eq!(copy.bytes, source);
    }

    /// The preview is never enlarged: a picture below the ceiling on one side and above it on the
    /// other keeps its aspect ratio and its short side.
    #[test]
    fn a_tall_picture_is_capped_by_its_long_side() {
        let source = png_of(300, 1600, false);
        let preview = preview_for_embedding(&source, ImageFormat::Png).expect("a preview");
        assert_eq!((preview.width, preview.height), (180, 960));
    }

    const SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="6"><rect width="12" height="6" fill="#0f0"/></svg>"##;

    #[test]
    fn svg_media_keeps_vector_or_rasterises_to_the_chosen_container() {
        let vector =
            convert_for_media(SVG, ImageFormat::Svg, ImageIngestFormat::Auto).expect("vector copy");
        assert_eq!(vector.format, ImageFormat::Svg);
        assert_eq!(vector.extension(), "svg");
        assert_eq!((vector.width, vector.height), (12, 6));
        assert_eq!(vector.bytes, SVG);
        for target in [
            ImageIngestFormat::Png,
            ImageIngestFormat::Webp,
            ImageIngestFormat::Jpeg,
        ] {
            let copy = convert_for_media(SVG, ImageFormat::Svg, target).expect("raster copy");
            assert!(copy.reencoded);
            assert_eq!(
                copy.format,
                match target {
                    ImageIngestFormat::Png => ImageFormat::Png,
                    ImageIngestFormat::Webp => ImageFormat::Webp,
                    ImageIngestFormat::Jpeg => ImageFormat::Jpeg,
                    _ => unreachable!(),
                }
            );
            let decoded = decode_preview(&copy);
            assert_eq!((decoded.width(), decoded.height()), (12, 6));
        }
    }

    #[test]
    fn svg_embedding_stays_vector_for_auto_and_rasterises_for_explicit_targets() {
        assert!(embed_preview(SVG, ImageFormat::Svg, ImageIngestFormat::Auto).is_none());
        assert!(embed_preview(SVG, ImageFormat::Svg, ImageIngestFormat::Svg).is_none());
        let png =
            embed_preview(SVG, ImageFormat::Svg, ImageIngestFormat::Png).expect("raster preview");
        assert_eq!(png.format, ImageFormat::Png);
        assert!(png.reencoded);
        assert!(image_dimensions(SVG).is_some());
        assert_eq!(sniff_format(SVG), Some(ImageFormat::Svg));
    }
}
