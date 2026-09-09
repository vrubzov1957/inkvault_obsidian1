use inkvault_plugin_runtime::{DOCUMENT_TRANSFORM_API, TTS_PROVIDER_API};
use std::collections::HashSet;
use thiserror::Error;

pub const PLUGIN_KIND_WASM_COMPONENT: &str = "wasm-component";
pub const COMMAND_KIND_DOCUMENT_TRANSFORM: &str = "document-transform";
const MAX_MANIFEST_BYTES: usize = 64 * 1024;
const MAX_COMMANDS: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginCommand {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub activity_rail: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub api: String,
    pub kind: String,
    pub commands: Vec<PluginCommand>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ManifestError {
    #[error("plugin manifest is larger than {MAX_MANIFEST_BYTES} bytes")]
    TooLarge,
    #[error("manifest line {line}: {message}")]
    Syntax { line: usize, message: String },
    #[error("manifest is missing required field `{0}`")]
    Missing(&'static str),
    #[error("unsupported plugin API `{0}`")]
    UnsupportedApi(String),
    #[error("unsupported plugin kind `{0}`")]
    UnsupportedKind(String),
    #[error("invalid plugin id `{0}`")]
    InvalidPluginId(String),
    #[error("invalid command id `{0}`")]
    InvalidCommandId(String),
    #[error("duplicate command id `{0}`")]
    DuplicateCommand(String),
    #[error("manifest contains too many commands")]
    TooManyCommands,
}

impl PluginManifest {
    pub fn parse(bytes: &[u8]) -> Result<Self, ManifestError> {
        if bytes.len() > MAX_MANIFEST_BYTES {
            return Err(ManifestError::TooLarge);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| ManifestError::Syntax {
            line: 1,
            message: "manifest must be UTF-8".into(),
        })?;
        let mut id = None;
        let mut name = None;
        let mut version = None;
        let mut api = None;
        let mut kind = None;
        let mut commands = Vec::<PluginCommand>::new();
        let mut current_command: Option<PluginCommandDraft> = None;
        let mut skip_tts_section = false;

        for (index, raw_line) in text.lines().enumerate() {
            let line_number = index + 1;
            let line = strip_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            if line == "[[commands]]" {
                skip_tts_section = false;
                if let Some(draft) = current_command.take() {
                    commands.push(draft.finish(line_number)?);
                }
                if commands.len() >= MAX_COMMANDS {
                    return Err(ManifestError::TooManyCommands);
                }
                current_command = Some(PluginCommandDraft::default());
                continue;
            }
            if matches!(
                line,
                "[[providers]]" | "[[network.origins]]" | "[[secrets]]"
            ) && api.as_deref() == Some(TTS_PROVIDER_API)
            {
                skip_tts_section = true;
                current_command = None;
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(ManifestError::Syntax {
                    line: line_number,
                    message: "expected `key = value`".into(),
                });
            };
            let key = key.trim();
            let value = value.trim();
            if skip_tts_section {
                // TTS profile/origin/secret details are validated at the dedicated runtime and
                // transport boundary; this v0.1 catalog parser only owns package identity.
                continue;
            }
            if let Some(command) = current_command.as_mut() {
                match key {
                    "id" => command.id = Some(parse_string(value, line_number)?),
                    "title" => command.title = Some(parse_string(value, line_number)?),
                    "kind" => command.kind = Some(parse_string(value, line_number)?),
                    "activity-rail" => {
                        command.activity_rail = Some(parse_bool(value, line_number)?)
                    }
                    other => {
                        return Err(ManifestError::Syntax {
                            line: line_number,
                            message: format!("unknown command field `{other}`"),
                        });
                    }
                }
            } else {
                let parsed = parse_string(value, line_number)?;
                match key {
                    "id" => id = Some(parsed),
                    "name" => name = Some(parsed),
                    "version" => version = Some(parsed),
                    "api" => api = Some(parsed),
                    "kind" => kind = Some(parsed),
                    other => {
                        return Err(ManifestError::Syntax {
                            line: line_number,
                            message: format!("unknown root field `{other}`"),
                        });
                    }
                }
            }
        }
        if let Some(draft) = current_command.take() {
            commands.push(draft.finish(text.lines().count().max(1))?);
        }

        let manifest = Self {
            id: id.ok_or(ManifestError::Missing("id"))?,
            name: name.ok_or(ManifestError::Missing("name"))?,
            version: version.ok_or(ManifestError::Missing("version"))?,
            api: api.ok_or(ManifestError::Missing("api"))?,
            kind: kind.ok_or(ManifestError::Missing("kind"))?,
            commands,
        };
        manifest.validate()?;
        Ok(manifest)
    }

    fn validate(&self) -> Result<(), ManifestError> {
        if !is_identifier(&self.id) || self.id.len() > 128 {
            return Err(ManifestError::InvalidPluginId(self.id.clone()));
        }
        if !matches!(self.api.as_str(), DOCUMENT_TRANSFORM_API | TTS_PROVIDER_API) {
            return Err(ManifestError::UnsupportedApi(self.api.clone()));
        }
        if self.kind != PLUGIN_KIND_WASM_COMPONENT {
            return Err(ManifestError::UnsupportedKind(self.kind.clone()));
        }
        if !is_bounded_text(&self.name, 128) || !is_bounded_text(&self.version, 64) {
            return Err(ManifestError::Syntax {
                line: 1,
                message: "name/version is outside v0.1 text policy".into(),
            });
        }
        let mut seen = HashSet::new();
        for command in &self.commands {
            if !is_identifier(&command.id) || command.id.len() > 256 {
                return Err(ManifestError::InvalidCommandId(command.id.clone()));
            }
            if !is_bounded_text(&command.title, 160) {
                return Err(ManifestError::Syntax {
                    line: 1,
                    message: format!("command `{}` has an invalid title", command.id),
                });
            }
            if command.kind != COMMAND_KIND_DOCUMENT_TRANSFORM {
                return Err(ManifestError::Syntax {
                    line: 1,
                    message: format!("unsupported command kind `{}`", command.kind),
                });
            }
            if !seen.insert(command.id.clone()) {
                return Err(ManifestError::DuplicateCommand(command.id.clone()));
            }
        }
        if self.api == DOCUMENT_TRANSFORM_API && self.commands.is_empty() {
            return Err(ManifestError::Syntax {
                line: 1,
                message: "a document-transform plugin must declare at least one command".into(),
            });
        }
        if self.api == TTS_PROVIDER_API && !self.commands.is_empty() {
            return Err(ManifestError::Syntax {
                line: 1,
                message: "a TTS provider plugin cannot declare document-transform commands".into(),
            });
        }
        Ok(())
    }
}

#[derive(Default)]
struct PluginCommandDraft {
    id: Option<String>,
    title: Option<String>,
    kind: Option<String>,
    activity_rail: Option<bool>,
}

impl PluginCommandDraft {
    fn finish(self, line: usize) -> Result<PluginCommand, ManifestError> {
        Ok(PluginCommand {
            id: self.id.ok_or_else(|| ManifestError::Syntax {
                line,
                message: "command is missing `id`".into(),
            })?,
            title: self.title.ok_or_else(|| ManifestError::Syntax {
                line,
                message: "command is missing `title`".into(),
            })?,
            kind: self.kind.ok_or_else(|| ManifestError::Syntax {
                line,
                message: "command is missing `kind`".into(),
            })?,
            activity_rail: self.activity_rail.unwrap_or(false),
        })
    }
}

fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '#' if !quoted => return &line[..index],
            _ => {}
        }
    }
    line
}

fn parse_string(value: &str, line: usize) -> Result<String, ManifestError> {
    if value.len() < 2 || !value.starts_with('"') || !value.ends_with('"') {
        return Err(ManifestError::Syntax {
            line,
            message: "expected a quoted string".into(),
        });
    }
    let mut out = String::new();
    let mut chars = value[1..value.len() - 1].chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let Some(escaped) = chars.next() else {
            return Err(ManifestError::Syntax {
                line,
                message: "unterminated escape".into(),
            });
        };
        out.push(match escaped {
            '\\' => '\\',
            '"' => '"',
            'n' => '\n',
            't' => '\t',
            _ => {
                return Err(ManifestError::Syntax {
                    line,
                    message: format!("unsupported escape `\\{escaped}`"),
                });
            }
        });
    }
    Ok(out)
}

fn parse_bool(value: &str, line: usize) -> Result<bool, ManifestError> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(ManifestError::Syntax {
            line,
            message: "expected `true` or `false`".into(),
        }),
    }
}

fn is_bounded_text(value: &str, max_bytes: usize) -> bool {
    !value.is_empty() && value.len() <= max_bytes && !value.chars().any(char::is_control)
}

fn is_identifier(value: &str) -> bool {
    let bytes = value.as_bytes();
    let Some(first) = bytes.first().copied() else {
        return false;
    };
    let Some(last) = bytes.last().copied() else {
        return false;
    };
    let is_alnum = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    is_alnum(first)
        && is_alnum(last)
        && !value.contains("..")
        && bytes
            .iter()
            .copied()
            .all(|byte| is_alnum(byte) || matches!(byte, b'.' | b'_' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_v01_manifest_and_rejects_unknown_fields() {
        let manifest = PluginManifest::parse(
            br#"id = "example.clean"
name = "Cleaner"
version = "0.1.0"
api = "inkvault:document-transform@0.1.0"
kind = "wasm-component"
[[commands]]
id = "clean.normalize"
title = "Normalize"
kind = "document-transform"
activity-rail = true
"#,
        )
        .unwrap();
        assert_eq!(manifest.commands.len(), 1);
        assert!(manifest.commands[0].activity_rail);

        let invalid = br#"id = "example.clean"
name = "Cleaner"
version = "0.1.0"
api = "inkvault:document-transform@0.1.0"
kind = "wasm-component"
network = true
"#;
        assert!(matches!(
            PluginManifest::parse(invalid),
            Err(ManifestError::Syntax { .. })
        ));
    }

    #[test]
    fn manifest_human_text_cannot_smuggle_multiline_ui_content() {
        let source = br#"id = "example.clean"
name = "Cleaner\nInjected"
version = "0.1.0"
api = "inkvault:document-transform@0.1.0"
kind = "wasm-component"
[[commands]]
id = "clean.normalize"
title = "Normalize"
kind = "document-transform"
"#;
        assert!(matches!(
            PluginManifest::parse(source),
            Err(ManifestError::Syntax { .. })
        ));
    }

    #[test]
    fn plugin_id_cannot_escape_the_install_directory() {
        for invalid_id in [".", "..", ".hidden", "escape..path", "escape/child"] {
            let source = format!(
                "id = \"{invalid_id}\"\nname = \"Cleaner\"\nversion = \"0.1.0\"\napi = \"inkvault:document-transform@0.1.0\"\nkind = \"wasm-component\"\n[[commands]]\nid = \"clean.normalize\"\ntitle = \"Normalize\"\nkind = \"document-transform\"\n"
            );
            assert!(matches!(
                PluginManifest::parse(source.as_bytes()),
                Err(ManifestError::InvalidPluginId(_))
            ));
        }
    }
}
