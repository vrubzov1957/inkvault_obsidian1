use inkvault_plugin_runtime::{DOCUMENT_TRANSFORM_API, TTS_PROVIDER_API};
use std::collections::{HashMap, HashSet};
use thiserror::Error;

pub const PLUGIN_KIND_WASM_COMPONENT: &str = "wasm-component";
pub const COMMAND_KIND_DOCUMENT_TRANSFORM: &str = "document-transform";
const MAX_MANIFEST_BYTES: usize = 64 * 1024;
const MAX_COMMANDS: usize = 64;
const MAX_TTS_PROVIDERS: usize = 32;
const MAX_TTS_ORIGINS: usize = 32;
const MAX_TTS_SECRETS: usize = 32;
const MAX_TTS_CHOICES: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginCommand {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub activity_rail: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginNetworkOrigin {
    pub id: String,
    pub origin: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginSecret {
    pub id: String,
    pub label: String,
    pub optional: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginTtsProvider {
    pub id: String,
    pub name: String,
    pub default_voice: String,
    pub voices: Vec<String>,
    pub default_model: String,
    pub models: Vec<String>,
    pub requires_network: bool,
    pub origin_id: Option<String>,
    pub secret_slot: Option<String>,
    pub supports_language: bool,
    pub supports_speed: bool,
    pub supports_style: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub api: String,
    pub kind: String,
    pub commands: Vec<PluginCommand>,
    pub network_origins: Vec<PluginNetworkOrigin>,
    pub secrets: Vec<PluginSecret>,
    pub tts_providers: Vec<PluginTtsProvider>,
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
    #[error("invalid plugin icon `{0}`; expected a package-local .svg basename")]
    InvalidIcon(String),
    #[error("invalid plugin color `{0}`; expected #RRGGBB")]
    InvalidColor(String),
    #[error("invalid command id `{0}`")]
    InvalidCommandId(String),
    #[error("duplicate command id `{0}`")]
    DuplicateCommand(String),
    #[error("duplicate TTS id `{0}`")]
    DuplicateTtsId(String),
    #[error("manifest contains too many commands")]
    TooManyCommands,
    #[error("manifest contains too many TTS declarations")]
    TooManyTtsDeclarations,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SectionKind {
    Root,
    Command,
    Origin,
    Secret,
    Provider,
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
        let mut icon = None;
        let mut color = None;
        let mut api = None;
        let mut kind = None;
        let mut sections = ManifestSections::default();
        let mut section = SectionKind::Root;

        for (index, raw_line) in text.lines().enumerate() {
            let line_number = index + 1;
            let line = strip_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            let next_section = match line {
                "[[commands]]" => Some(SectionKind::Command),
                "[[network.origins]]" => Some(SectionKind::Origin),
                "[[secrets]]" => Some(SectionKind::Secret),
                "[[providers]]" => Some(SectionKind::Provider),
                _ => None,
            };
            if let Some(next) = next_section {
                sections.finish_section(line_number, section)?;
                section = next;
                sections.begin_section(next)?;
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
            match section {
                SectionKind::Root => {
                    let parsed = parse_string(value, line_number)?;
                    match key {
                        "id" => id = Some(parsed),
                        "name" => name = Some(parsed),
                        "version" => version = Some(parsed),
                        "icon" => icon = Some(parsed),
                        "color" => color = Some(parsed),
                        "api" => api = Some(parsed),
                        "kind" => kind = Some(parsed),
                        other => return unknown_field(line_number, "root", other),
                    }
                }
                SectionKind::Command => {
                    let current = sections.command.as_mut().expect("command draft");
                    match key {
                        "id" => current.id = Some(parse_string(value, line_number)?),
                        "title" => current.title = Some(parse_string(value, line_number)?),
                        "kind" => current.kind = Some(parse_string(value, line_number)?),
                        "activity-rail" => {
                            current.activity_rail = Some(parse_bool(value, line_number)?)
                        }
                        other => return unknown_field(line_number, "command", other),
                    }
                }
                SectionKind::Origin => {
                    let current = sections.origin.as_mut().expect("origin draft");
                    match key {
                        "id" => current.id = Some(parse_string(value, line_number)?),
                        "origin" => current.origin = Some(parse_string(value, line_number)?),
                        other => return unknown_field(line_number, "network origin", other),
                    }
                }
                SectionKind::Secret => {
                    let current = sections.secret.as_mut().expect("secret draft");
                    match key {
                        "id" => current.id = Some(parse_string(value, line_number)?),
                        "label" => current.label = Some(parse_string(value, line_number)?),
                        "optional" => current.optional = Some(parse_bool(value, line_number)?),
                        other => return unknown_field(line_number, "secret", other),
                    }
                }
                SectionKind::Provider => {
                    let current = sections.provider.as_mut().expect("provider draft");
                    match key {
                        "id" => current.id = Some(parse_string(value, line_number)?),
                        "name" => current.name = Some(parse_string(value, line_number)?),
                        "default-voice" => {
                            current.default_voice = Some(parse_string(value, line_number)?)
                        }
                        "voices" => current.voices = Some(parse_string_array(value, line_number)?),
                        "default-model" => {
                            current.default_model = Some(parse_string(value, line_number)?)
                        }
                        "models" => current.models = Some(parse_string_array(value, line_number)?),
                        "requires-network" => {
                            current.requires_network = Some(parse_bool(value, line_number)?)
                        }
                        "origin-id" => current.origin_id = Some(parse_string(value, line_number)?),
                        "secret-slot" => {
                            current.secret_slot = Some(parse_string(value, line_number)?)
                        }
                        "supports-language" => {
                            current.supports_language = Some(parse_bool(value, line_number)?)
                        }
                        "supports-speed" => {
                            current.supports_speed = Some(parse_bool(value, line_number)?)
                        }
                        "supports-style" => {
                            current.supports_style = Some(parse_bool(value, line_number)?)
                        }
                        other => return unknown_field(line_number, "provider", other),
                    }
                }
            }
        }
        sections.finish_section(text.lines().count().max(1), section)?;

        let ManifestSections {
            commands,
            origins,
            secrets,
            providers,
            ..
        } = sections;
        let manifest = Self {
            id: id.ok_or(ManifestError::Missing("id"))?,
            name: name.ok_or(ManifestError::Missing("name"))?,
            version: version.ok_or(ManifestError::Missing("version"))?,
            icon,
            color,
            api: api.ok_or(ManifestError::Missing("api"))?,
            kind: kind.ok_or(ManifestError::Missing("kind"))?,
            commands,
            network_origins: origins,
            secrets,
            tts_providers: providers,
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

        if let Some(icon) = self.icon.as_deref()
            && !is_safe_svg_basename(icon)
        {
            return Err(ManifestError::InvalidIcon(icon.to_owned()));
        }
        if let Some(color) = self.color.as_deref()
            && !is_hex_color(color)
        {
            return Err(ManifestError::InvalidColor(color.to_owned()));
        }

        let mut seen_commands = HashSet::new();
        for command in &self.commands {
            if !is_identifier(&command.id) || command.id.len() > 256 {
                return Err(ManifestError::InvalidCommandId(command.id.clone()));
            }
            if !is_bounded_text(&command.title, 160) {
                return invalid("command title is outside policy");
            }
            if command.kind != COMMAND_KIND_DOCUMENT_TRANSFORM {
                return invalid(&format!("unsupported command kind `{}`", command.kind));
            }
            if !seen_commands.insert(command.id.clone()) {
                return Err(ManifestError::DuplicateCommand(command.id.clone()));
            }
        }

        if self.api == DOCUMENT_TRANSFORM_API {
            if self.commands.is_empty() {
                return invalid("a document-transform plugin must declare at least one command");
            }
            if !self.network_origins.is_empty()
                || !self.secrets.is_empty()
                || !self.tts_providers.is_empty()
            {
                return invalid("document-transform v0.1 cannot declare TTS capabilities");
            }
            return Ok(());
        }

        if !self.commands.is_empty() {
            return invalid("a TTS provider plugin cannot declare document-transform commands");
        }
        if self.tts_providers.is_empty() {
            return invalid("a TTS provider plugin must declare at least one provider");
        }

        let mut origin_map = HashMap::new();
        for origin in &self.network_origins {
            if !is_identifier(&origin.id)
                || origin.id.len() > 128
                || !is_safe_origin(&origin.origin)
            {
                return invalid(&format!("invalid TTS origin `{}`", origin.id));
            }
            if origin_map.insert(origin.id.as_str(), origin).is_some() {
                return Err(ManifestError::DuplicateTtsId(origin.id.clone()));
            }
        }
        let mut secret_ids = HashSet::new();
        for secret in &self.secrets {
            if !is_identifier(&secret.id)
                || secret.id.len() > 128
                || !is_bounded_text(&secret.label, 160)
            {
                return invalid(&format!("invalid TTS secret `{}`", secret.id));
            }
            if !secret_ids.insert(secret.id.as_str()) {
                return Err(ManifestError::DuplicateTtsId(secret.id.clone()));
            }
        }
        let mut provider_ids = HashSet::new();
        for provider in &self.tts_providers {
            if !is_identifier(&provider.id)
                || provider.id.len() > 128
                || !is_bounded_text(&provider.name, 160)
                || provider.voices.is_empty()
                || provider.voices.len() > MAX_TTS_CHOICES
                || provider.models.is_empty()
                || provider.models.len() > MAX_TTS_CHOICES
                || provider
                    .voices
                    .iter()
                    .chain(provider.models.iter())
                    .any(|value| !is_bounded_text(value, 256))
            {
                return invalid(&format!("invalid TTS provider `{}`", provider.id));
            }
            if !provider_ids.insert(provider.id.as_str()) {
                return Err(ManifestError::DuplicateTtsId(provider.id.clone()));
            }
            if !provider
                .voices
                .iter()
                .any(|voice| voice == &provider.default_voice)
            {
                return invalid(&format!(
                    "provider `{}` default voice is not declared",
                    provider.id
                ));
            }
            if !provider
                .models
                .iter()
                .any(|model| model == &provider.default_model)
            {
                return invalid(&format!(
                    "provider `{}` default model is not declared",
                    provider.id
                ));
            }
            match (&provider.origin_id, provider.requires_network) {
                (Some(origin_id), true) if origin_map.contains_key(origin_id.as_str()) => {}
                (Some(_), true) => {
                    return invalid(&format!(
                        "provider `{}` references an unknown origin",
                        provider.id
                    ));
                }
                (None, true) => {
                    return invalid(&format!(
                        "provider `{}` requires network but has no origin-id",
                        provider.id
                    ));
                }
                (Some(_), false) => {
                    return invalid(&format!(
                        "offline provider `{}` cannot declare an origin-id",
                        provider.id
                    ));
                }
                (None, false) => {}
            }
            if let Some(slot) = provider.secret_slot.as_deref()
                && !secret_ids.contains(slot)
            {
                return invalid(&format!(
                    "provider `{}` references an unknown secret slot",
                    provider.id
                ));
            }
        }
        Ok(())
    }

    pub fn origin(&self, id: &str) -> Option<&PluginNetworkOrigin> {
        self.network_origins.iter().find(|origin| origin.id == id)
    }

    pub fn secret(&self, id: &str) -> Option<&PluginSecret> {
        self.secrets.iter().find(|secret| secret.id == id)
    }
}

/// Draft slots and finished sections for one manifest parse.
///
/// A section header flushes the draft the previous section was filling, so the drafts and the
/// collections they feed have to travel together. Keeping them in one value also stops
/// `finish_section` from growing a parameter per section kind as the manifest schema expands.
#[derive(Default)]
struct ManifestSections {
    commands: Vec<PluginCommand>,
    origins: Vec<PluginNetworkOrigin>,
    secrets: Vec<PluginSecret>,
    providers: Vec<PluginTtsProvider>,
    command: Option<PluginCommandDraft>,
    origin: Option<PluginNetworkOriginDraft>,
    secret: Option<PluginSecretDraft>,
    provider: Option<PluginTtsProviderDraft>,
}

impl ManifestSections {
    /// Flush the draft belonging to `section` into its collection. Called when a new section header
    /// is reached and once more at end of input.
    fn finish_section(&mut self, line: usize, section: SectionKind) -> Result<(), ManifestError> {
        match section {
            SectionKind::Root => {}
            SectionKind::Command => {
                if let Some(draft) = self.command.take() {
                    self.commands.push(draft.finish(line)?);
                }
            }
            SectionKind::Origin => {
                if let Some(draft) = self.origin.take() {
                    self.origins.push(draft.finish(line)?);
                }
            }
            SectionKind::Secret => {
                if let Some(draft) = self.secret.take() {
                    self.secrets.push(draft.finish(line)?);
                }
            }
            SectionKind::Provider => {
                if let Some(draft) = self.provider.take() {
                    self.providers.push(draft.finish(line)?);
                }
            }
        }
        Ok(())
    }

    /// Open the draft for a freshly announced section, enforcing that section's declaration cap.
    fn begin_section(&mut self, section: SectionKind) -> Result<(), ManifestError> {
        match section {
            SectionKind::Root => {}
            SectionKind::Command => {
                if self.commands.len() >= MAX_COMMANDS {
                    return Err(ManifestError::TooManyCommands);
                }
                self.command = Some(PluginCommandDraft::default());
            }
            SectionKind::Origin => {
                if self.origins.len() >= MAX_TTS_ORIGINS {
                    return Err(ManifestError::TooManyTtsDeclarations);
                }
                self.origin = Some(PluginNetworkOriginDraft::default());
            }
            SectionKind::Secret => {
                if self.secrets.len() >= MAX_TTS_SECRETS {
                    return Err(ManifestError::TooManyTtsDeclarations);
                }
                self.secret = Some(PluginSecretDraft::default());
            }
            SectionKind::Provider => {
                if self.providers.len() >= MAX_TTS_PROVIDERS {
                    return Err(ManifestError::TooManyTtsDeclarations);
                }
                self.provider = Some(PluginTtsProviderDraft::default());
            }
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
            id: required(self.id, line, "command id")?,
            title: required(self.title, line, "command title")?,
            kind: required(self.kind, line, "command kind")?,
            activity_rail: self.activity_rail.unwrap_or(false),
        })
    }
}

#[derive(Default)]
struct PluginNetworkOriginDraft {
    id: Option<String>,
    origin: Option<String>,
}

impl PluginNetworkOriginDraft {
    fn finish(self, line: usize) -> Result<PluginNetworkOrigin, ManifestError> {
        Ok(PluginNetworkOrigin {
            id: required(self.id, line, "origin id")?,
            origin: required(self.origin, line, "origin")?,
        })
    }
}

#[derive(Default)]
struct PluginSecretDraft {
    id: Option<String>,
    label: Option<String>,
    optional: Option<bool>,
}

impl PluginSecretDraft {
    fn finish(self, line: usize) -> Result<PluginSecret, ManifestError> {
        Ok(PluginSecret {
            id: required(self.id, line, "secret id")?,
            label: required(self.label, line, "secret label")?,
            optional: self.optional.unwrap_or(false),
        })
    }
}

#[derive(Default)]
struct PluginTtsProviderDraft {
    id: Option<String>,
    name: Option<String>,
    default_voice: Option<String>,
    voices: Option<Vec<String>>,
    default_model: Option<String>,
    models: Option<Vec<String>>,
    requires_network: Option<bool>,
    origin_id: Option<String>,
    secret_slot: Option<String>,
    supports_language: Option<bool>,
    supports_speed: Option<bool>,
    supports_style: Option<bool>,
}

impl PluginTtsProviderDraft {
    fn finish(self, line: usize) -> Result<PluginTtsProvider, ManifestError> {
        Ok(PluginTtsProvider {
            id: required(self.id, line, "provider id")?,
            name: required(self.name, line, "provider name")?,
            default_voice: required(self.default_voice, line, "provider default-voice")?,
            voices: self
                .voices
                .ok_or_else(|| syntax(line, "provider is missing `voices`"))?,
            default_model: required(self.default_model, line, "provider default-model")?,
            models: self
                .models
                .ok_or_else(|| syntax(line, "provider is missing `models`"))?,
            requires_network: self.requires_network.unwrap_or(false),
            origin_id: self.origin_id,
            secret_slot: self.secret_slot,
            supports_language: self.supports_language.unwrap_or(false),
            supports_speed: self.supports_speed.unwrap_or(false),
            supports_style: self.supports_style.unwrap_or(false),
        })
    }
}

fn required(
    value: Option<String>,
    line: usize,
    label: &'static str,
) -> Result<String, ManifestError> {
    value.ok_or_else(|| syntax(line, &format!("missing {label}")))
}

fn syntax(line: usize, message: &str) -> ManifestError {
    ManifestError::Syntax {
        line,
        message: message.to_owned(),
    }
}

fn invalid<T>(message: &str) -> Result<T, ManifestError> {
    Err(syntax(1, message))
}

fn unknown_field<T>(line: usize, section: &str, field: &str) -> Result<T, ManifestError> {
    Err(syntax(line, &format!("unknown {section} field `{field}`")))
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
        return Err(syntax(line, "expected a quoted string"));
    }
    let mut out = String::new();
    let mut chars = value[1..value.len() - 1].chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let Some(escaped) = chars.next() else {
            return Err(syntax(line, "unterminated escape"));
        };
        out.push(match escaped {
            '\\' => '\\',
            '"' => '"',
            'n' => '\n',
            't' => '\t',
            _ => return Err(syntax(line, &format!("unsupported escape `\\{escaped}`"))),
        });
    }
    Ok(out)
}

fn parse_string_array(value: &str, line: usize) -> Result<Vec<String>, ManifestError> {
    let value = value.trim();
    if !value.starts_with('[') || !value.ends_with(']') {
        return Err(syntax(line, "expected an array of quoted strings"));
    }
    let inner = value[1..value.len() - 1].trim();
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    let mut values = Vec::new();
    let mut start = 0usize;
    let mut quoted = false;
    let mut escaped = false;
    for (index, ch) in inner.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            ',' if !quoted => {
                values.push(parse_string(inner[start..index].trim(), line)?);
                start = index + 1;
            }
            _ => {}
        }
    }
    if quoted || escaped {
        return Err(syntax(line, "unterminated quoted string in array"));
    }
    values.push(parse_string(inner[start..].trim(), line)?);
    if values.len() > MAX_TTS_CHOICES {
        return Err(ManifestError::TooManyTtsDeclarations);
    }
    Ok(values)
}

fn parse_bool(value: &str, line: usize) -> Result<bool, ManifestError> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(syntax(line, "expected `true` or `false`")),
    }
}

fn is_bounded_text(value: &str, max_bytes: usize) -> bool {
    !value.is_empty() && value.len() <= max_bytes && !value.chars().any(char::is_control)
}

fn is_safe_svg_basename(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.ends_with(".svg")
        && !value.contains('/')
        && !value.contains('\\')
        && !value.contains("..")
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value.as_bytes()[1..]
            .iter()
            .all(|byte| byte.is_ascii_hexdigit())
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

fn is_safe_origin(value: &str) -> bool {
    let Some((scheme, authority)) = value.split_once("://") else {
        return false;
    };
    if authority.is_empty()
        || authority.contains('/')
        || authority.contains('?')
        || authority.contains('#')
        || authority.contains('@')
        || authority.chars().any(char::is_control)
    {
        return false;
    }
    match scheme {
        "https" | "wss" => true,
        "http" | "ws" => {
            let host = authority
                .strip_prefix('[')
                .and_then(|rest| rest.split_once(']').map(|(host, _)| host))
                .unwrap_or_else(|| authority.split(':').next().unwrap_or(authority));
            matches!(host, "127.0.0.1" | "localhost" | "::1") || is_private_lan_host(host)
        }
        _ => false,
    }
}

fn is_private_lan_host(host: &str) -> bool {
    if let Ok(octets) = host
        .split('.')
        .map(|octet| octet.parse::<u8>())
        .collect::<Result<Vec<_>, _>>()
        && octets.len() == 4
    {
        return (octets[0] == 10)
            || (octets[0] == 172 && (16..=31).contains(&octets[1]))
            || (octets[0] == 192 && octets[1] == 168);
    }
    host.starts_with("fc") || host.starts_with("fd")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_document_transform_manifest_and_rejects_unknown_fields() {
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
        assert!(manifest.tts_providers.is_empty());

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
    fn parses_plugin_visual_metadata_and_rejects_unsafe_icon_paths() {
        let manifest = PluginManifest::parse(include_bytes!(
            "../../../../plugins/markdown-cleanup/plugin.toml"
        ))
        .unwrap();
        assert_eq!(manifest.icon.as_deref(), Some("icon.svg"));
        assert_eq!(manifest.color.as_deref(), Some("#A78BFA"));

        let unsafe_icon = include_str!("../../../../plugins/markdown-cleanup/plugin.toml")
            .replace("icon = \"icon.svg\"", "icon = \"../icon.svg\"");
        assert!(matches!(
            PluginManifest::parse(unsafe_icon.as_bytes()),
            Err(ManifestError::InvalidIcon(_))
        ));
        let unsafe_color = include_str!("../../../../plugins/markdown-cleanup/plugin.toml")
            .replace("color = \"#A78BFA\"", "color = \"purple\"");
        assert!(matches!(
            PluginManifest::parse(unsafe_color.as_bytes()),
            Err(ManifestError::InvalidColor(_))
        ));
    }

    #[test]
    fn parses_tts_policy_and_rejects_cleartext_non_loopback_origin() {
        let manifest =
            PluginManifest::parse(include_bytes!("../../../../plugins/read-aloud/plugin.toml"))
                .unwrap();
        assert_eq!(manifest.api, TTS_PROVIDER_API);
        assert_eq!(manifest.tts_providers.len(), 5);
        assert_eq!(manifest.network_origins.len(), 4);
        assert_eq!(manifest.secrets.len(), 3);
        assert_eq!(manifest.tts_providers[1].origin_id.as_deref(), Some("edge"));

        let unsafe_manifest = include_str!("../../../../plugins/read-aloud/plugin.toml")
            .replace("http://127.0.0.1:8000", "http://example.com:8000");
        assert!(PluginManifest::parse(unsafe_manifest.as_bytes()).is_err());
    }

    #[test]
    fn accepts_cleartext_origins_for_private_lan_hosts() {
        for origin in [
            "http://192.168.1.50:8000",
            "http://10.0.0.7:8000",
            "http://172.16.4.2:8000",
            "http://[fd00::1]:8000",
        ] {
            let manifest = include_str!("../../../../plugins/read-aloud/plugin.toml")
                .replace("http://127.0.0.1:8000", origin);
            assert!(
                PluginManifest::parse(manifest.as_bytes()).is_ok(),
                "{origin} should be accepted"
            );
        }
        let unsafe_manifest = include_str!("../../../../plugins/read-aloud/plugin.toml")
            .replace("http://127.0.0.1:8000", "http://172.32.1.9:8000");
        assert!(PluginManifest::parse(unsafe_manifest.as_bytes()).is_err());
    }

    #[test]
    fn tts_provider_references_must_resolve() {
        let source = include_str!("../../../../plugins/read-aloud/plugin.toml")
            .replace("origin-id = \"gemini\"", "origin-id = \"missing\"");
        assert!(PluginManifest::parse(source.as_bytes()).is_err());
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
