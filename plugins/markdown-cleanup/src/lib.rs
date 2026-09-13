use inkvault_markdown_cleanup::{CleanupMode, transform};
use inkvault_plugin_sdk::{
    DocumentTransform, TextEdit, TransformError, TransformInput, TransformOutput, Warning,
    validate_output,
};

pub struct MarkdownCleanupPlugin;

impl DocumentTransform for MarkdownCleanupPlugin {
    fn run(input: TransformInput) -> Result<TransformOutput, TransformError> {
        let mode = match input.command_id.as_str() {
            "markdown.cleanup.normalize" => CleanupMode::Normalize,
            "markdown.cleanup.simplify" => CleanupMode::Simplify,
            other => return Err(TransformError::UnsupportedCommand(other.to_owned())),
        };
        let output = transform(&input.source, mode);
        let output = TransformOutput {
            edits: output
                .edits
                .into_iter()
                .map(|edit| TextEdit {
                    start_byte: edit.range.start as u64,
                    end_byte: edit.range.end as u64,
                    replacement: edit.replacement,
                })
                .collect(),
            summary: output.summary,
            warnings: output
                .warnings
                .into_iter()
                .map(|warning| Warning {
                    code: warning.code,
                    message: warning.message,
                })
                .collect(),
        };
        validate_output(&input, &output)?;
        Ok(output)
    }
}

#[cfg(target_arch = "wasm32")]
mod guest {
    use super::MarkdownCleanupPlugin;
    use inkvault_plugin_sdk::{
        DocumentTransform, LineEnding as SdkLineEnding, TransformError as SdkTransformError,
        TransformInput as SdkTransformInput,
    };

    wit_bindgen::generate!({
        world: "document-transform-plugin",
        path: "wit",
    });

    use exports::inkvault::document_transform::document_transform::{
        Guest, LineEnding, TextEdit, TransformError, TransformInput, TransformOutput, Warning,
    };

    struct GuestAdapter;

    impl Guest for GuestAdapter {
        fn run(input: TransformInput) -> Result<TransformOutput, TransformError> {
            let sdk_input = SdkTransformInput {
                command_id: input.command_id,
                source: input.source,
                preferred_line_ending: match input.preferred_line_ending {
                    LineEnding::Lf => SdkLineEnding::Lf,
                    LineEnding::Crlf => SdkLineEnding::Crlf,
                },
            };
            let output =
                <MarkdownCleanupPlugin as DocumentTransform>::run(sdk_input).map_err(map_error)?;
            Ok(TransformOutput {
                edits: output
                    .edits
                    .into_iter()
                    .map(|edit| TextEdit {
                        start_byte: edit.start_byte,
                        end_byte: edit.end_byte,
                        replacement: edit.replacement,
                    })
                    .collect(),
                summary: output.summary,
                warnings: output
                    .warnings
                    .into_iter()
                    .map(|warning| Warning {
                        code: warning.code,
                        message: warning.message,
                    })
                    .collect(),
            })
        }
    }

    fn map_error(error: SdkTransformError) -> TransformError {
        match error {
            SdkTransformError::UnsupportedCommand(message) => {
                TransformError::UnsupportedCommand(message)
            }
            SdkTransformError::UnsupportedInput(message) => {
                TransformError::UnsupportedInput(message)
            }
            SdkTransformError::PolicyLimit(message) => TransformError::PolicyLimit(message),
            SdkTransformError::Failed(message) => TransformError::Failed(message),
        }
    }

    export!(GuestAdapter);
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_plugin_sdk::LineEnding;

    /// Apply SDK edits the way a host applies them: highest byte range first, so ranges that are
    /// still ahead of the cursor stay valid while later ones are rewritten.
    fn apply(source: &str, edits: &[TextEdit]) -> String {
        let mut out = source.to_owned();
        for edit in edits.iter().rev() {
            out.replace_range(
                edit.start_byte as usize..edit.end_byte as usize,
                &edit.replacement,
            );
        }
        out
    }

    #[test]
    fn example_plugin_logic_runs_through_the_public_sdk_contract() {
        let source = "* one\n+ two\n";
        let input = TransformInput {
            command_id: "markdown.cleanup.normalize".into(),
            source: source.into(),
            preferred_line_ending: LineEnding::Lf,
        };
        let output = <MarkdownCleanupPlugin as DocumentTransform>::run(input).unwrap();
        // `inkvault_markdown_cleanup::transform` coalesces nearby micro-edits into transport-sized
        // batches before returning, so this asserts the applied document and the published summary
        // contract rather than a raw edit count or single-character replacements.
        assert!(!output.edits.is_empty());
        assert_eq!(apply(source, &output.edits), "- one\n- two\n");
        assert!(output.summary.starts_with("Partial cleanup: "));
        assert_eq!(output.warnings.len(), 1);
        assert_eq!(output.warnings[0].code, "lossy-partial-cleanup");
    }

    #[test]
    fn example_plugin_rejects_unsupported_commands_through_the_sdk_contract() {
        let input = TransformInput {
            command_id: "markdown.cleanup.unknown".into(),
            source: "text\n".into(),
            preferred_line_ending: LineEnding::Lf,
        };
        assert!(matches!(
            <MarkdownCleanupPlugin as DocumentTransform>::run(input),
            Err(TransformError::UnsupportedCommand(command))
                if command == "markdown.cleanup.unknown"
        ));
    }
}
