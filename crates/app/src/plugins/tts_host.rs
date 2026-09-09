use super::manifest::{PluginNetworkOrigin, PluginSecret, PluginTtsProvider};
use inkvault_plugin_runtime::{
    PluginRuntime, RuntimeEngine, TtsAudioFormat, TtsHeader, TtsHttpPlan, TtsHttpResponse,
    TtsSynthesisInput, TtsSynthesisOutput, TtsTransportPlan, TtsTransportResponse,
    TtsWebsocketMessage, TtsWebsocketPlan, TtsWebsocketResponse,
};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};
use thiserror::Error;
use tungstenite::{
    Message,
    client::{IntoClientRequest, connect_with_config},
    http::{HeaderName, HeaderValue},
    protocol::WebSocketConfig,
};

const MAX_SECRET_BYTES: usize = 16 * 1024;
const MAX_HEADER_FILE_BYTES: usize = 16 * 1024;
#[cfg(any(target_os = "macos", target_os = "windows"))]
const CREDENTIAL_SERVICE: &str = "dev.inkvault.tts";
static TEMP_NONCE: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug)]
pub struct PluginTtsBackend {
    pub plugin_id: String,
    pub component_path: PathBuf,
    pub provider: PluginTtsProvider,
    pub origin: Option<PluginNetworkOrigin>,
    pub secret: Option<PluginSecret>,
}

impl PluginTtsBackend {
    #[must_use]
    pub fn approval_key(&self) -> Option<String> {
        let origin = self.origin.as_ref()?;
        Some(format!(
            "{}|{}|{}|{}",
            self.plugin_id, self.provider.id, origin.id, origin.origin
        ))
    }

    #[must_use]
    pub fn display_name(&self) -> &str {
        &self.provider.name
    }
}

#[derive(Debug, Error)]
pub enum TtsHostError {
    #[error("TTS plugin runtime failed: {0}")]
    Runtime(String),
    #[error("TTS provider transport was denied: {0}")]
    Policy(String),
    #[error("TTS credential error: {0}")]
    Credential(String),
    #[error("TTS network request failed: {0}")]
    Network(String),
    #[error("TTS audio playback failed: {0}")]
    Playback(String),
}

pub fn synthesize(
    backend: &PluginTtsBackend,
    text: String,
    voice: String,
    model: String,
    speed: f32,
    style: String,
) -> Result<TtsSynthesisOutput, TtsHostError> {
    let mut runtime = PluginRuntime::new(RuntimeEngine::Pulley)
        .map_err(|error| TtsHostError::Runtime(error.to_string()))?;
    let input = TtsSynthesisInput {
        text,
        language: None,
        voice_id: voice,
        model,
        speed: backend.provider.supports_speed.then_some(speed),
        style: (backend.provider.supports_style && !style.trim().is_empty()).then_some(style),
    };
    let prepared = runtime
        .tts_prepare(&backend.component_path, &backend.provider.id, input)
        .map_err(|error| TtsHostError::Runtime(error.to_string()))?;
    let response = execute_transport(backend, prepared.transport)?;
    runtime
        .tts_finish(
            &backend.component_path,
            &backend.provider.id,
            prepared.continuation,
            response,
        )
        .map_err(|error| TtsHostError::Runtime(error.to_string()))
}

fn execute_transport(
    backend: &PluginTtsBackend,
    plan: TtsTransportPlan,
) -> Result<TtsTransportResponse, TtsHostError> {
    match plan {
        TtsTransportPlan::Local => {
            if backend.provider.requires_network || backend.origin.is_some() {
                return Err(TtsHostError::Policy(
                    "network provider returned a local transport plan".into(),
                ));
            }
            Ok(TtsTransportResponse::Local)
        }
        TtsTransportPlan::Http(plan) => {
            let origin = checked_origin(backend, &plan.origin_id, "http", "https")?;
            Ok(TtsTransportResponse::Http(execute_http(
                backend, origin, plan,
            )?))
        }
        TtsTransportPlan::Websocket(plan) => {
            let origin = checked_origin(backend, &plan.origin_id, "ws", "wss")?;
            Ok(TtsTransportResponse::Websocket(execute_websocket(
                origin, plan,
            )?))
        }
    }
}

fn checked_origin<'a>(
    backend: &'a PluginTtsBackend,
    origin_id: &str,
    clear_scheme: &str,
    tls_scheme: &str,
) -> Result<&'a PluginNetworkOrigin, TtsHostError> {
    if !backend.provider.requires_network {
        return Err(TtsHostError::Policy(
            "offline provider attempted network access".into(),
        ));
    }
    let origin = backend.origin.as_ref().ok_or_else(|| {
        TtsHostError::Policy("provider manifest has no approved network origin".into())
    })?;
    if origin.id != origin_id {
        return Err(TtsHostError::Policy(format!(
            "guest requested origin `{origin_id}` but provider declares `{}`",
            origin.id
        )));
    }
    let scheme = origin
        .origin
        .split_once("://")
        .map(|(scheme, _)| scheme)
        .unwrap_or_default();
    if scheme != clear_scheme && scheme != tls_scheme {
        return Err(TtsHostError::Policy(format!(
            "origin scheme `{scheme}` is incompatible with the requested transport"
        )));
    }
    Ok(origin)
}

fn validate_relative_path(path: &str) -> Result<(), TtsHostError> {
    let lower = path.to_ascii_lowercase();
    if !path.starts_with('/')
        || path.starts_with("//")
        || path.chars().any(char::is_control)
        || path.contains('\\')
        || lower.contains("://")
        || lower.contains("%2e")
        || path
            .split(['?', '#'])
            .next()
            .unwrap_or(path)
            .split('/')
            .any(|part| part == "..")
        || path.contains('#')
    {
        return Err(TtsHostError::Policy(
            "provider returned an unsafe transport path".into(),
        ));
    }
    Ok(())
}

fn validate_header(name: &str, value: &str) -> Result<(), TtsHostError> {
    if name.is_empty()
        || name.chars().any(|ch| ch.is_control() || ch == ':')
        || value.chars().any(|ch| matches!(ch, '\r' | '\n'))
    {
        return Err(TtsHostError::Policy(
            "provider returned an invalid header".into(),
        ));
    }
    let lower = name.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "host" | "content-length" | "connection" | "upgrade" | "proxy-authorization"
    ) || lower.starts_with("sec-websocket-")
    {
        return Err(TtsHostError::Policy(format!(
            "provider cannot override reserved header `{name}`"
        )));
    }
    Ok(())
}

fn execute_http(
    backend: &PluginTtsBackend,
    origin: &PluginNetworkOrigin,
    plan: TtsHttpPlan,
) -> Result<TtsHttpResponse, TtsHostError> {
    validate_relative_path(&plan.path)?;
    if !matches!(plan.method.as_str(), "POST" | "PUT") {
        return Err(TtsHostError::Policy(format!(
            "HTTP method `{}` is not allowed for TTS",
            plan.method
        )));
    }
    let mut headers = plan.headers;
    for header in &headers {
        validate_header(&header.name, &header.value)?;
    }
    for header in plan.secret_headers {
        validate_header(&header.name, &header.prefix)?;
        validate_header(&header.name, &header.suffix)?;
        let declared = backend.secret.as_ref().ok_or_else(|| {
            TtsHostError::Policy("guest requested a secret but provider declares none".into())
        })?;
        if declared.id != header.secret_slot
            || backend.provider.secret_slot.as_deref() != Some(header.secret_slot.as_str())
        {
            return Err(TtsHostError::Policy(format!(
                "guest requested undeclared secret slot `{}`",
                header.secret_slot
            )));
        }
        match load_secret(&backend.plugin_id, &header.secret_slot)? {
            Some(secret) => headers.push(TtsHeader {
                name: header.name,
                value: format!("{}{}{}", header.prefix, secret, header.suffix),
            }),
            None if declared.optional => {}
            None => {
                return Err(TtsHostError::Credential(format!(
                    "{} is not configured",
                    declared.label
                )));
            }
        }
    }
    if headers
        .iter()
        .map(|header| header.name.len() + header.value.len() + 4)
        .sum::<usize>()
        > MAX_HEADER_FILE_BYTES
    {
        return Err(TtsHostError::Policy(
            "HTTP headers exceed host policy".into(),
        ));
    }

    let temp = PrivateTempFiles::new("http")?;
    let header_file = temp.path("request-headers.txt");
    let response_headers = temp.path("response-headers.txt");
    let response_body = temp.path("response-body.bin");
    write_private(
        &header_file,
        headers
            .iter()
            .map(|header| format!("{}: {}\n", header.name, header.value))
            .collect::<String>()
            .as_bytes(),
    )
    .map_err(|error| TtsHostError::Network(error.to_string()))?;
    write_private(&response_headers, b"")
        .map_err(|error| TtsHostError::Network(error.to_string()))?;
    write_private(&response_body, b"").map_err(|error| TtsHostError::Network(error.to_string()))?;

    let url = format!("{}{}", origin.origin, plan.path);
    let proto = if origin.origin.starts_with("https://") {
        "=https"
    } else {
        "=http"
    };
    let max_time = ((plan.timeout_ms + 999) / 1000).max(1).to_string();
    let max_size = plan.max_response_bytes.to_string();
    let mut child = Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--no-buffer",
            "--noproxy",
            "*",
            "--proto",
            proto,
            "--max-time",
            &max_time,
            "--max-filesize",
            &max_size,
            "--request",
            &plan.method,
            "--header",
        ])
        .arg(format!("@{}", header_file.display()))
        .arg("--dump-header")
        .arg(&response_headers)
        .arg("--output")
        .arg(&response_body)
        .args(["--write-out", "%{http_code}", "--data-binary", "@-"])
        .arg(&url)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| TtsHostError::Network(format!("could not start curl: {error}")))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(&plan.body)
            .map_err(|error| TtsHostError::Network(error.to_string()))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|error| TtsHostError::Network(error.to_string()))?;
    if !output.status.success() {
        return Err(TtsHostError::Network(format!(
            "curl exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    let status_text = String::from_utf8_lossy(&output.stdout);
    let status = status_text
        .trim()
        .parse::<u16>()
        .map_err(|_| TtsHostError::Network("curl returned an invalid HTTP status".into()))?;
    let body = read_bounded(&response_body, plan.max_response_bytes as usize)?;
    let headers = parse_response_headers(&response_headers)?;
    Ok(TtsHttpResponse {
        status,
        headers,
        body,
    })
}

fn execute_websocket(
    origin: &PluginNetworkOrigin,
    plan: TtsWebsocketPlan,
) -> Result<TtsWebsocketResponse, TtsHostError> {
    let timeout = Duration::from_millis(u64::from(plan.timeout_ms));
    let origin = origin.clone();
    let (tx, rx) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("inkvault-tts-websocket".into())
        .spawn(move || {
            let _ = tx.send(execute_websocket_inner(&origin, plan));
        })
        .map_err(|error| {
            TtsHostError::Network(format!("could not start WebSocket worker: {error}"))
        })?;
    match rx.recv_timeout(timeout) {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Timeout) => Err(TtsHostError::Network(
            "WebSocket request exceeded provider timeout".into(),
        )),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(TtsHostError::Network(
            "WebSocket request worker disconnected".into(),
        )),
    }
}

fn execute_websocket_inner(
    origin: &PluginNetworkOrigin,
    plan: TtsWebsocketPlan,
) -> Result<TtsWebsocketResponse, TtsHostError> {
    validate_relative_path(&plan.path)?;
    let url = format!("{}{}", origin.origin, plan.path);
    let mut request = url
        .as_str()
        .into_client_request()
        .map_err(|error| TtsHostError::Network(error.to_string()))?;
    for header in &plan.headers {
        validate_header(&header.name, &header.value)?;
        let name = HeaderName::from_bytes(header.name.as_bytes())
            .map_err(|_| TtsHostError::Policy("invalid WebSocket header name".into()))?;
        let value = HeaderValue::from_str(&header.value)
            .map_err(|_| TtsHostError::Policy("invalid WebSocket header value".into()))?;
        request.headers_mut().insert(name, value);
    }
    let config = WebSocketConfig::default()
        .max_message_size(Some(plan.max_response_bytes as usize))
        .max_frame_size(Some(plan.max_response_bytes as usize));
    // No redirects: the manifest-approved origin is the only authority the guest may contact.
    let (mut socket, _response) = connect_with_config(request, Some(config), 0)
        .map_err(|error| TtsHostError::Network(error.to_string()))?;
    for message in plan.messages {
        let message = if message.binary {
            Message::Binary(message.data.into())
        } else {
            let text = String::from_utf8(message.data)
                .map_err(|_| TtsHostError::Policy("WebSocket text message is not UTF-8".into()))?;
            Message::Text(text.into())
        };
        socket
            .send(message)
            .map_err(|error| TtsHostError::Network(error.to_string()))?;
    }

    let marker = plan.completion_marker.map(|marker| marker.into_bytes());
    let mut messages = Vec::new();
    let mut total = 0usize;
    loop {
        let message = socket
            .read()
            .map_err(|error| TtsHostError::Network(error.to_string()))?;
        let (binary, data) = match message {
            Message::Text(text) => (false, text.as_bytes().to_vec()),
            Message::Binary(data) => (true, data.to_vec()),
            Message::Close(_) => break,
            Message::Ping(data) => {
                socket
                    .send(Message::Pong(data))
                    .map_err(|error| TtsHostError::Network(error.to_string()))?;
                continue;
            }
            Message::Pong(_) => continue,
            _ => continue,
        };
        total = total.saturating_add(data.len());
        if total > plan.max_response_bytes as usize || messages.len() >= 512 {
            return Err(TtsHostError::Network(
                "WebSocket response exceeded the bounded host cap".into(),
            ));
        }
        let complete = marker
            .as_ref()
            .is_some_and(|marker| contains_bytes(&data, marker));
        messages.push(TtsWebsocketMessage { binary, data });
        if complete {
            break;
        }
    }
    let _ = socket.close(None);
    Ok(TtsWebsocketResponse { messages })
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

fn parse_response_headers(path: &Path) -> Result<Vec<TtsHeader>, TtsHostError> {
    let text =
        fs::read_to_string(path).map_err(|error| TtsHostError::Network(error.to_string()))?;
    let mut result = Vec::new();
    for line in text.lines() {
        if line.starts_with("HTTP/") {
            result.clear();
            continue;
        }
        if line.trim().is_empty() {
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            if result.len() >= 32 {
                break;
            }
            let name = name.trim().to_owned();
            let value = value.trim().to_owned();
            if validate_header(&name, &value).is_ok() {
                result.push(TtsHeader { name, value });
            }
        }
    }
    Ok(result)
}

fn read_bounded(path: &Path, cap: usize) -> Result<Vec<u8>, TtsHostError> {
    let metadata = fs::metadata(path).map_err(|error| TtsHostError::Network(error.to_string()))?;
    if metadata.len() > cap as u64 {
        return Err(TtsHostError::Network(
            "provider response exceeded the declared size cap".into(),
        ));
    }
    let file = File::open(path).map_err(|error| TtsHostError::Network(error.to_string()))?;
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take((cap + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| TtsHostError::Network(error.to_string()))?;
    if bytes.len() > cap {
        return Err(TtsHostError::Network(
            "provider response exceeded the declared size cap".into(),
        ));
    }
    Ok(bytes)
}

pub fn store_secret(plugin_id: &str, slot: &str, secret: &str) -> Result<(), TtsHostError> {
    validate_credential_key(plugin_id, slot)?;
    if secret.is_empty() || secret.len() > MAX_SECRET_BYTES {
        return Err(TtsHostError::Credential(
            "credential must contain 1..=16384 bytes".into(),
        ));
    }
    store_secret_platform(plugin_id, slot, secret)
}

pub fn delete_secret(plugin_id: &str, slot: &str) -> Result<(), TtsHostError> {
    validate_credential_key(plugin_id, slot)?;
    delete_secret_platform(plugin_id, slot)
}

pub fn load_secret(plugin_id: &str, slot: &str) -> Result<Option<String>, TtsHostError> {
    validate_credential_key(plugin_id, slot)?;
    load_secret_platform(plugin_id, slot)
}

fn validate_credential_key(plugin_id: &str, slot: &str) -> Result<(), TtsHostError> {
    let safe = |value: &str| {
        !value.is_empty()
            && value.len() <= 160
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
    };
    if !safe(plugin_id) || !safe(slot) {
        return Err(TtsHostError::Credential(
            "invalid plugin or credential identifier".into(),
        ));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn account(plugin_id: &str, slot: &str) -> String {
    format!("{plugin_id}:{slot}")
}

#[cfg(target_os = "macos")]
fn store_secret_platform(plugin_id: &str, slot: &str, secret: &str) -> Result<(), TtsHostError> {
    security_framework::passwords::set_generic_password(
        CREDENTIAL_SERVICE,
        &account(plugin_id, slot),
        secret.as_bytes(),
    )
    .map_err(|error| TtsHostError::Credential(error.to_string()))
}

#[cfg(target_os = "macos")]
fn load_secret_platform(plugin_id: &str, slot: &str) -> Result<Option<String>, TtsHostError> {
    match security_framework::passwords::get_generic_password(
        CREDENTIAL_SERVICE,
        &account(plugin_id, slot),
    ) {
        Ok(bytes) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| TtsHostError::Credential("stored credential is not UTF-8".into())),
        Err(error) if error.code() == -25_300 => Ok(None),
        Err(error) => Err(TtsHostError::Credential(error.to_string())),
    }
}

#[cfg(target_os = "macos")]
fn delete_secret_platform(plugin_id: &str, slot: &str) -> Result<(), TtsHostError> {
    match security_framework::passwords::delete_generic_password(
        CREDENTIAL_SERVICE,
        &account(plugin_id, slot),
    ) {
        Ok(()) => Ok(()),
        Err(error) if error.code() == -25_300 => Ok(()),
        Err(error) => Err(TtsHostError::Credential(error.to_string())),
    }
}

#[cfg(target_os = "linux")]
fn store_secret_platform(plugin_id: &str, slot: &str, secret: &str) -> Result<(), TtsHostError> {
    let mut child = Command::new("secret-tool")
        .args([
            "store",
            "--label",
            "InkVault TTS credential",
            "application",
            "inkvault",
            "plugin",
            plugin_id,
            "slot",
            slot,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| TtsHostError::Credential(format!("secret-tool unavailable: {error}")))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(secret.as_bytes())
            .map_err(|error| TtsHostError::Credential(error.to_string()))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|error| TtsHostError::Credential(error.to_string()))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(TtsHostError::Credential(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

#[cfg(target_os = "linux")]
fn load_secret_platform(plugin_id: &str, slot: &str) -> Result<Option<String>, TtsHostError> {
    let output = Command::new("secret-tool")
        .args([
            "lookup",
            "application",
            "inkvault",
            "plugin",
            plugin_id,
            "slot",
            slot,
        ])
        .output()
        .map_err(|error| TtsHostError::Credential(format!("secret-tool unavailable: {error}")))?;
    if output.status.success() {
        let secret = String::from_utf8(output.stdout)
            .map_err(|_| TtsHostError::Credential("stored credential is not UTF-8".into()))?;
        let secret = secret.trim_end_matches(['\r', '\n']).to_owned();
        return if secret.is_empty() {
            Ok(None)
        } else {
            Ok(Some(secret))
        };
    }
    Ok(None)
}

#[cfg(target_os = "linux")]
fn delete_secret_platform(plugin_id: &str, slot: &str) -> Result<(), TtsHostError> {
    let output = Command::new("secret-tool")
        .args([
            "clear",
            "application",
            "inkvault",
            "plugin",
            plugin_id,
            "slot",
            slot,
        ])
        .output()
        .map_err(|error| TtsHostError::Credential(format!("secret-tool unavailable: {error}")))?;
    if output.status.success() || output.status.code() == Some(1) {
        Ok(())
    } else {
        Err(TtsHostError::Credential(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

#[cfg(target_os = "windows")]
fn powershell_secret_script(action: &str) -> &'static str {
    match action {
        "store" => {
            "[Windows.Security.Credentials.PasswordVault,Windows.Security.Credentials,ContentType=WindowsRuntime] > $null; $v=New-Object Windows.Security.Credentials.PasswordVault; try {$old=$v.Retrieve($env:INKVAULT_CRED_RESOURCE,$env:INKVAULT_CRED_ACCOUNT); $v.Remove($old)} catch {}; $c=New-Object Windows.Security.Credentials.PasswordCredential($env:INKVAULT_CRED_RESOURCE,$env:INKVAULT_CRED_ACCOUNT,$env:INKVAULT_CRED_VALUE); $v.Add($c)"
        }
        "load" => {
            "[Windows.Security.Credentials.PasswordVault,Windows.Security.Credentials,ContentType=WindowsRuntime] > $null; $v=New-Object Windows.Security.Credentials.PasswordVault; try {$c=$v.Retrieve($env:INKVAULT_CRED_RESOURCE,$env:INKVAULT_CRED_ACCOUNT); $c.RetrievePassword(); [Console]::Out.Write($c.Password)} catch { exit 3 }"
        }
        _ => {
            "[Windows.Security.Credentials.PasswordVault,Windows.Security.Credentials,ContentType=WindowsRuntime] > $null; $v=New-Object Windows.Security.Credentials.PasswordVault; try {$c=$v.Retrieve($env:INKVAULT_CRED_RESOURCE,$env:INKVAULT_CRED_ACCOUNT); $v.Remove($c)} catch {}"
        }
    }
}

#[cfg(target_os = "windows")]
fn windows_credential_command(
    plugin_id: &str,
    slot: &str,
    action: &str,
    secret: Option<&str>,
) -> Result<std::process::Output, TtsHostError> {
    let mut command = Command::new("powershell.exe");
    command.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        powershell_secret_script(action),
    ]);
    command.env("INKVAULT_CRED_RESOURCE", CREDENTIAL_SERVICE);
    command.env("INKVAULT_CRED_ACCOUNT", format!("{plugin_id}:{slot}"));
    if let Some(secret) = secret {
        command.env("INKVAULT_CRED_VALUE", secret);
    }
    command
        .output()
        .map_err(|error| TtsHostError::Credential(error.to_string()))
}

#[cfg(target_os = "windows")]
fn store_secret_platform(plugin_id: &str, slot: &str, secret: &str) -> Result<(), TtsHostError> {
    let output = windows_credential_command(plugin_id, slot, "store", Some(secret))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(TtsHostError::Credential(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

#[cfg(target_os = "windows")]
fn load_secret_platform(plugin_id: &str, slot: &str) -> Result<Option<String>, TtsHostError> {
    let output = windows_credential_command(plugin_id, slot, "load", None)?;
    if output.status.code() == Some(3) {
        return Ok(None);
    }
    if !output.status.success() {
        return Err(TtsHostError::Credential(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    let secret = String::from_utf8(output.stdout)
        .map_err(|_| TtsHostError::Credential("stored credential is not UTF-8".into()))?;
    Ok((!secret.is_empty()).then_some(secret))
}

#[cfg(target_os = "windows")]
fn delete_secret_platform(plugin_id: &str, slot: &str) -> Result<(), TtsHostError> {
    let output = windows_credential_command(plugin_id, slot, "delete", None)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(TtsHostError::Credential(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

pub fn spawn_audio(output: TtsSynthesisOutput) -> Result<(Child, PathBuf), TtsHostError> {
    let (extension, bytes) = match output.format {
        TtsAudioFormat::Wav => ("wav", output.audio),
        TtsAudioFormat::Mp3 => ("mp3", output.audio),
        TtsAudioFormat::PcmS16Le => {
            let pcm = output
                .pcm
                .ok_or_else(|| TtsHostError::Playback("PCM metadata is missing".into()))?;
            (
                "wav",
                pcm_to_wav(pcm.sample_rate_hz, pcm.channels, output.audio)?,
            )
        }
    };
    let temp = audio_temp_path(extension)?;
    write_private(&temp, &bytes).map_err(|error| TtsHostError::Playback(error.to_string()))?;
    match spawn_audio_player(&temp, extension) {
        Ok(child) => Ok((child, temp)),
        Err(error) => {
            let _ = fs::remove_file(&temp);
            Err(error)
        }
    }
}

pub fn cleanup_audio(path: &Path) {
    let _ = fs::remove_file(path);
}

fn pcm_to_wav(sample_rate: u32, channels: u8, pcm: Vec<u8>) -> Result<Vec<u8>, TtsHostError> {
    let data_len = u32::try_from(pcm.len())
        .map_err(|_| TtsHostError::Playback("PCM payload is too large".into()))?;
    let channels = u16::from(channels);
    let block_align = channels
        .checked_mul(2)
        .ok_or_else(|| TtsHostError::Playback("invalid PCM channel count".into()))?;
    let byte_rate = sample_rate
        .checked_mul(u32::from(block_align))
        .ok_or_else(|| TtsHostError::Playback("invalid PCM sample rate".into()))?;
    let riff_len = data_len
        .checked_add(36)
        .ok_or_else(|| TtsHostError::Playback("PCM payload is too large".into()))?;
    let mut wav = Vec::with_capacity(pcm.len() + 44);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_len.to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    wav.extend_from_slice(&pcm);
    Ok(wav)
}

fn audio_temp_path(extension: &str) -> Result<PathBuf, TtsHostError> {
    let dir = std::env::temp_dir().join("inkvault-tts");
    fs::create_dir_all(&dir).map_err(|error| TtsHostError::Playback(error.to_string()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
    }
    let nonce = TEMP_NONCE.fetch_add(1, Ordering::Relaxed);
    Ok(dir.join(format!("audio-{}-{nonce}.{extension}", std::process::id())))
}

fn spawn_audio_player(path: &Path, extension: &str) -> Result<Child, TtsHostError> {
    #[cfg(not(target_os = "linux"))]
    let _ = extension;
    #[cfg(target_os = "macos")]
    {
        return Command::new("/usr/bin/afplay")
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| TtsHostError::Playback(format!("afplay unavailable: {error}")));
    }
    #[cfg(target_os = "windows")]
    {
        let script = "Add-Type -AssemblyName PresentationCore; $p=New-Object System.Windows.Media.MediaPlayer; $p.Open([Uri]$env:INKVAULT_AUDIO_PATH); $p.Play(); while(-not $p.NaturalDuration.HasTimeSpan){Start-Sleep -Milliseconds 20}; Start-Sleep -Milliseconds ([int]$p.NaturalDuration.TimeSpan.TotalMilliseconds + 50); $p.Close()";
        return Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("INKVAULT_AUDIO_PATH", path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| TtsHostError::Playback(error.to_string()));
    }
    #[cfg(target_os = "linux")]
    {
        let candidates: &[(&str, &[&str])] = if extension == "wav" {
            &[("pw-play", &[]), ("paplay", &[]), ("aplay", &[])]
        } else {
            &[
                ("ffplay", &["-nodisp", "-autoexit", "-loglevel", "quiet"]),
                ("mpv", &["--no-video", "--really-quiet"]),
                ("cvlc", &["--play-and-exit", "--quiet"]),
            ]
        };
        for (program, args) in candidates {
            match Command::new(program)
                .args(*args)
                .arg(path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(child) => return Ok(child),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(TtsHostError::Playback(error.to_string())),
            }
        }
        return Err(TtsHostError::Playback(
            "no supported Linux audio player found (pw-play/paplay/aplay or ffplay/mpv/cvlc)"
                .into(),
        ));
    }
    #[allow(unreachable_code)]
    Err(TtsHostError::Playback(format!(
        "audio playback is unsupported on this platform for {extension}"
    )))
}

fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.flush()
}

struct PrivateTempFiles {
    root: PathBuf,
}

impl PrivateTempFiles {
    fn new(label: &str) -> Result<Self, TtsHostError> {
        let nonce = TEMP_NONCE.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "inkvault-tts-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&root).map_err(|error| TtsHostError::Network(error.to_string()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&root, fs::Permissions::from_mode(0o700))
                .map_err(|error| TtsHostError::Network(error.to_string()))?;
        }
        Ok(Self { root })
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }
}

impl Drop for PrivateTempFiles {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transport_path_rejects_authority_escape() {
        assert!(validate_relative_path("/v1/audio/speech").is_ok());
        assert!(validate_relative_path("//example.invalid/path").is_err());
        assert!(validate_relative_path("https://example.invalid").is_err());
        assert!(validate_relative_path("/%2e%2e/private").is_err());
    }

    #[test]
    fn pcm_wrapper_has_canonical_wav_header() {
        let wav = pcm_to_wav(24_000, 1, vec![0, 0, 1, 0]).unwrap();
        assert_eq!(&wav[..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
    }
}
