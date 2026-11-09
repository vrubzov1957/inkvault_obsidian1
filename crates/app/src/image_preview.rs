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
    #[must_use]
    pub fn mime(&self) -> &'static str {
        match self.format {
            ImageFormat::Png => "image/png",
            ImageFormat::Jpeg => "image/jpeg",
            ImageFormat::Webp => "image/webp",
            ImageFormat::Gif => "image/gif",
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
    let image_format = image_format_of(format)?;
    let (width, height) = probe_dimensions(bytes)?;
    if width.max(height) <= PREVIEW_MAX_EDGE {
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
    let resized = decoded.resize(
        PREVIEW_MAX_EDGE,
        PREVIEW_MAX_EDGE,
        image::imageops::FilterType::Triangle,
    );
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

    /// The preview is never enlarged: a picture below the ceiling on one side and above it on the
    /// other keeps its aspect ratio and its short side.
    #[test]
    fn a_tall_picture_is_capped_by_its_long_side() {
        let source = png_of(300, 1600, false);
        let preview = preview_for_embedding(&source, ImageFormat::Png).expect("a preview");
        assert_eq!((preview.width, preview.height), (180, 960));
    }
}
