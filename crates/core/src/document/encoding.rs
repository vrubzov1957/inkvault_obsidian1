use crate::{CoreError, CoreResult};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineEnding {
    Lf,
    Crlf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedText {
    pub text: String,
    pub line_ending: LineEnding,
    pub had_utf8_bom: bool,
}

pub fn decode_utf8(path: &Path, bytes: &[u8]) -> CoreResult<DecodedText> {
    let (had_utf8_bom, payload) = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        (true, &bytes[3..])
    } else {
        (false, bytes)
    };
    let raw =
        std::str::from_utf8(payload).map_err(|_| CoreError::InvalidUtf8(path.to_path_buf()))?;
    let crlf = raw.as_bytes().windows(2).filter(|w| *w == b"\r\n").count();
    let lf = raw.as_bytes().iter().filter(|b| **b == b'\n').count();
    let line_ending = if crlf > 0 && crlf.saturating_mul(2) >= lf {
        LineEnding::Crlf
    } else {
        LineEnding::Lf
    };
    let text = raw.replace("\r\n", "\n");
    Ok(DecodedText {
        text,
        line_ending,
        had_utf8_bom,
    })
}

#[must_use]
pub fn encode_utf8(text: &str, line_ending: LineEnding, with_bom: bool) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() + usize::from(with_bom) * 3);
    if with_bom {
        bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    }
    match line_ending {
        LineEnding::Lf => bytes.extend_from_slice(text.as_bytes()),
        LineEnding::Crlf => {
            for segment in text.split_inclusive('\n') {
                if let Some(body) = segment.strip_suffix('\n') {
                    bytes.extend_from_slice(body.as_bytes());
                    bytes.extend_from_slice(b"\r\n");
                } else {
                    bytes.extend_from_slice(segment.as_bytes());
                }
            }
        }
    }
    bytes
}
