//! Regenerate `assets/icons/InkVault.ico` from `assets/icons/InkVault.png`.
//!
//! Run from the repository root:
//!
//! ```text
//! cargo run -p inkvault-app --example generate_windows_icon
//! ```
//!
//! The PNG is the single source of truth for the mark -- it is what the README and the macOS bundle
//! icon derive from -- and the `.ico` is generated from it rather than hand-drawn, so the Windows
//! executable, the `.md` association icon and the macOS bundle can never drift apart.
//!
//! The generated file is committed because `build.rs` needs it on every Windows build, including
//! the ones that never run this example (CI, a fresh clone, a contributor who only wants to compile).
//! Re-run this only after replacing `assets/icons/InkVault.png`.
//!
//! Every frame is a 32-bit BGRA DIB rather than a PNG-compressed frame: Windows accepts both, but
//! `rc.exe` is only reliable with the DIB form, and one code path keeps the file byte-for-byte
//! reproducible.

use std::{fs, path::PathBuf};

use image::{RgbaImage, imageops::FilterType};

/// The sizes Explorer, the taskbar and the `.md` association ask for. 256 is the largest an ICO
/// entry can describe (a width of 256 is stored as 0), and the intermediate sizes are what makes
/// the taskbar button and the Alt-Tab entry stay legible instead of being downscaled from 256.
const SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/icons/InkVault.png");
    let target = source.with_extension("ico");
    let master = image::open(&source)?.to_rgba8();
    if master.width() != master.height() {
        return Err(format!("{} must be square to become an .ico", source.display()).into());
    }

    let frames = SIZES
        .iter()
        .map(|&size| {
            // `resize` keeps the source pixel type, so this is an `RgbaImage` already.
            let resized: RgbaImage =
                image::imageops::resize(&master, size, size, FilterType::Lanczos3);
            Frame {
                size,
                dib: dib_frame(&resized),
            }
        })
        .collect::<Vec<_>>();

    fs::write(&target, ico(&frames))?;
    println!(
        "wrote {} ({} bytes, sizes {:?})",
        target.display(),
        fs::metadata(&target)?.len(),
        SIZES
    );
    Ok(())
}

/// One ICO directory entry plus its DIB payload.
struct Frame {
    size: u32,
    dib: Vec<u8>,
}

/// ICONDIR, one ICONDIRENTRY per frame, then the payloads -- the layout `rc.exe` and the shell read.
fn ico(frames: &[Frame]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0u16.to_le_bytes()); // reserved
    bytes.extend_from_slice(&1u16.to_le_bytes()); // type: 1 = icon, 2 = cursor
    bytes.extend_from_slice(&(frames.len() as u16).to_le_bytes());
    // Offsets are relative to the start of the file, so the directory size has to be known first.
    let mut offset = 6 + 16 * frames.len() as u32;
    for frame in frames {
        // A dimension of 256 is stored as 0 in the single-byte field.
        let dimension = if frame.size == 256 {
            0u8
        } else {
            frame.size as u8
        };
        bytes.push(dimension);
        bytes.push(dimension);
        bytes.push(0); // palette size, meaningful only for < 8bpp
        bytes.push(0); // reserved
        bytes.extend_from_slice(&1u16.to_le_bytes()); // colour planes
        bytes.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        bytes.extend_from_slice(&(frame.dib.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&offset.to_le_bytes());
        offset += frame.dib.len() as u32;
    }
    for frame in frames {
        bytes.extend_from_slice(&frame.dib);
    }
    bytes
}

/// A `BITMAPINFOHEADER` with the colour data, followed by the 1bpp AND mask that ends every ICO
/// frame. The header's height is twice the image height because the two planes are stored stacked:
/// the colour rows first, then the mask rows, both bottom-up.
fn dib_frame(image: &RgbaImage) -> Vec<u8> {
    let size = image.width();
    let colour_bytes = (size * size * 4) as usize;
    // Mask rows are 1bpp and padded to a 4-byte boundary.
    let mask_stride = size.div_ceil(32) * 4;
    let mask_bytes = (mask_stride * size) as usize;

    let mut bytes = Vec::with_capacity(40 + colour_bytes + mask_bytes);
    bytes.extend_from_slice(&40u32.to_le_bytes()); // biSize
    bytes.extend_from_slice(&(size as i32).to_le_bytes()); // biWidth
    bytes.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // biHeight
    bytes.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    bytes.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    bytes.extend_from_slice(&0u32.to_le_bytes()); // biCompression = BI_RGB
    bytes.extend_from_slice(&((colour_bytes + mask_bytes) as u32).to_le_bytes()); // biSizeImage
    bytes.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    bytes.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    bytes.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    bytes.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant

    // Colour plane, bottom-up, BGRA.
    for y in (0..size).rev() {
        for x in 0..size {
            let [r, g, b, a] = image.get_pixel(x, y).0;
            bytes.extend_from_slice(&[b, g, r, a]);
        }
    }
    // AND mask: all zero means "fully opaque" for every pixel. The alpha channel above carries the
    // real shape; a mask of ones would punch the icon's rounded corners back to black.
    bytes.resize(bytes.len() + mask_bytes, 0);
    bytes
}
