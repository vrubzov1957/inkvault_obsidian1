//! Minimal Rust authoring helpers for `inkvault:document-transform@0.1.0`.
//!
//! The SDK intentionally does not expose editor/vault/runtime handles. A plugin receives one
//! immutable source value and returns an edit proposal. The WIT binding itself is generated in the
//! guest with `wit-bindgen`; these types keep transform logic testable on the host target.
//! Iteration 28 also exposes host-independent value types for the staged Automation profile under
//! [`automation`]; that profile is still behind the installed-plugin activation gate.

pub mod automation;
pub mod tts;

pub const API_VERSION: &str = "inkvault:document-transform@0.1.0";
pub const MAX_INPUT_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_EDIT_COUNT: usize = 50_000;
pub const MAX_TOTAL_REPLACEMENT_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_SINGLE_REPLACEMENT_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_SUMMARY_BYTES: usize = 4 * 1024;
pub const MAX_WARNINGS: usize = 64;
pub const MAX_WARNING_CODE_BYTES: usize = 128;
pub const MAX_WARNING_MESSAGE_BYTES: usize = 2 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    Crlf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformInput {
    pub command_id: String,
    pub source: String,
    pub preferred_line_ending: LineEnding,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub start_byte: u64,
    pub end_byte: u64,
    pub replacement: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warning {
    pub code: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformOutput {
    pub edits: Vec<TextEdit>,
    pub summary: String,
    pub warnings: Vec<Warning>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransformError {
    UnsupportedCommand(String),
    UnsupportedInput(String),
    PolicyLimit(String),
    Failed(String),
}

pub trait DocumentTransform {
    fn run(input: TransformInput) -> Result<TransformOutput, TransformError>;
}

/// Cheap author-side validation. The host repeats all safety checks against the trusted source and
/// revision, so passing this function is never authority to mutate a document.
pub fn validate_output(
    input: &TransformInput,
    output: &TransformOutput,
) -> Result<(), TransformError> {
    if input.source.len() > MAX_INPUT_BYTES {
        return Err(TransformError::PolicyLimit(format!(
            "input is {} bytes; limit is {MAX_INPUT_BYTES}",
            input.source.len()
        )));
    }
    if output.edits.len() > MAX_EDIT_COUNT {
        return Err(TransformError::PolicyLimit(format!(
            "{} edits exceed limit {MAX_EDIT_COUNT}",
            output.edits.len()
        )));
    }
    if output.summary.len() > MAX_SUMMARY_BYTES {
        return Err(TransformError::PolicyLimit("summary exceeds 4 KiB".into()));
    }
    if output.warnings.len() > MAX_WARNINGS {
        return Err(TransformError::PolicyLimit("too many warnings".into()));
    }
    if output.warnings.iter().any(|warning| {
        warning.code.len() > MAX_WARNING_CODE_BYTES
            || warning.message.len() > MAX_WARNING_MESSAGE_BYTES
    }) {
        return Err(TransformError::PolicyLimit(
            "warning metadata exceeds host limits".into(),
        ));
    }
    let mut previous_end = 0u64;
    let mut total_replacement = 0usize;
    for edit in &output.edits {
        let start = usize::try_from(edit.start_byte)
            .map_err(|_| TransformError::PolicyLimit("edit start does not fit usize".into()))?;
        let end = usize::try_from(edit.end_byte)
            .map_err(|_| TransformError::PolicyLimit("edit end does not fit usize".into()))?;
        if edit.start_byte > edit.end_byte
            || start > input.source.len()
            || end > input.source.len()
            || !input.source.is_char_boundary(start)
            || !input.source.is_char_boundary(end)
            || edit.start_byte < previous_end
        {
            return Err(TransformError::PolicyLimit(
                "edits must be ordered, non-overlapping UTF-8 source ranges".into(),
            ));
        }
        if edit.replacement.len() > MAX_SINGLE_REPLACEMENT_BYTES {
            return Err(TransformError::PolicyLimit(
                "single replacement exceeds 2 MiB".into(),
            ));
        }
        total_replacement = total_replacement
            .checked_add(edit.replacement.len())
            .ok_or_else(|| TransformError::PolicyLimit("replacement byte count overflow".into()))?;
        previous_end = edit.end_byte;
    }
    if total_replacement > MAX_TOTAL_REPLACEMENT_BYTES {
        return Err(TransformError::PolicyLimit(
            "total replacement bytes exceed 8 MiB".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validator_rejects_overlap_and_utf8_splits() {
        let input = TransformInput {
            command_id: "test".into(),
            source: "a🙂b".into(),
            preferred_line_ending: LineEnding::Lf,
        };
        let overlap = TransformOutput {
            edits: vec![
                TextEdit {
                    start_byte: 0,
                    end_byte: 1,
                    replacement: "x".into(),
                },
                TextEdit {
                    start_byte: 0,
                    end_byte: 1,
                    replacement: "y".into(),
                },
            ],
            summary: String::new(),
            warnings: Vec::new(),
        };
        assert!(validate_output(&input, &overlap).is_err());
        let split = TransformOutput {
            edits: vec![TextEdit {
                start_byte: 2,
                end_byte: 3,
                replacement: "x".into(),
            }],
            summary: String::new(),
            warnings: Vec::new(),
        };
        assert!(validate_output(&input, &split).is_err());
    }
}
