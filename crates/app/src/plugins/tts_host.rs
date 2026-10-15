use super::manifest::{PluginNetworkOrigin, PluginSecret, PluginTtsProvider};
use crate::render_telemetry;
use directories::UserDirs;
use inkvault_plugin_runtime::{
    PluginRuntime, RuntimeEngine, TtsAudioFormat, TtsHeader, TtsHttpPlan, TtsHttpResponse,
    TtsSynthesisInput, TtsSynthesisOutput, TtsTransportPlan, TtsTransportResponse,
    TtsWebsocketMessage, TtsWebsocketPlan, TtsWebsocketResponse,
};
use std::net::TcpStream;
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Once,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use thiserror::Error;
use tungstenite::{
    HandshakeError, Message, WebSocket, client::IntoClientRequest, client_tls_with_config,
    handshake::client::Response, http::HeaderName, http::HeaderValue, http::Request,
    protocol::WebSocketConfig, stream::MaybeTlsStream,
};

const MAX_SECRET_BYTES: usize = 16 * 1024;
const MAX_HEADER_FILE_BYTES: usize = 16 * 1024;
const MAX_RECORDING_BYTES: usize = 512 * 1024 * 1024;
const MAX_TTS_WEBSOCKET_MESSAGES: usize = 8 * 1024;
pub const TTS_MAX_ATTEMPTS: u8 = 5;
const TTS_RETRY_BASE_DELAY_MS: u64 = 250;
const TTS_RETRY_MAX_DELAY_MS: u64 = 2_000;
const TTS_RETRY_AFTER_MAX_MS: u64 = 120_000;
const HTTP_CANCEL_POLL_MS: u64 = 20;
/// Granularity at which an exponential-backoff wait re-checks its cancellation token.
const RETRY_BACKOFF_SLICE: Duration = Duration::from_millis(50);
/// How long the WebSocket transport may spend getting a *socket*: the TCP connect, plus a proxy's
/// handshake and the TLS handshake when one is configured. The whole request is bounded separately
/// by the plan's own timeout, so this only has to be long enough for a slow SOCKS hop.
const TTS_WEBSOCKET_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const STALE_AUDIO_TEMP_MAX_AGE: Duration = Duration::from_secs(48 * 60 * 60);
#[cfg(any(target_os = "macos", target_os = "windows"))]
const CREDENTIAL_SERVICE: &str = "dev.inkvault.tts";
static TEMP_NONCE: AtomicU64 = AtomicU64::new(1);
static AUDIO_TEMP_CLEANUP: Once = Once::new();

#[derive(Clone, Debug)]
pub struct PluginTtsBackend {
    pub plugin_id: String,
    pub component_path: PathBuf,
    pub provider: PluginTtsProvider,
    pub origin: Option<PluginNetworkOrigin>,
    pub secret: Option<PluginSecret>,
    /// How this backend reaches its origin, when the reader configured a proxy.
    ///
    /// Carried on the backend rather than passed to each call, because it is a property of *this
    /// provider's* connection and the host has one network edge: every request the guest asks for
    /// goes through the same tunnel, so there is no call site that could accidentally omit it.
    /// `None` is a direct connection, which is also what an unusable address resolves to.
    pub proxy: Option<super::proxy::Proxy>,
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
    #[error("TTS remote provider failed: {message}")]
    Remote {
        message: String,
        retryable: bool,
        retry_after: Option<Duration>,
    },
    #[error("TTS request cancelled: {0}")]
    Cancelled(String),
    #[error("TTS audio playback failed: {0}")]
    Playback(String),
}

impl TtsHostError {
    #[must_use]
    pub(super) fn is_retryable(&self) -> bool {
        match self {
            Self::Network(_) => true,
            Self::Remote { retryable, .. } => *retryable,
            Self::Runtime(message) => message.contains("remote provider:"),
            Self::Policy(_) | Self::Credential(_) | Self::Cancelled(_) | Self::Playback(_) => false,
        }
    }

    #[must_use]
    pub(super) fn retry_after(&self) -> Option<Duration> {
        match self {
            Self::Remote { retry_after, .. } => *retry_after,
            _ => None,
        }
    }

    #[must_use]
    pub(super) fn is_cancelled(&self) -> bool {
        matches!(self, Self::Cancelled(_))
    }
}

/// Cooperative cancellation shared by the Read Aloud scheduler and the blocking transport edge.
/// HTTP requests poll it while curl is active, so a seek/stop closes the socket promptly instead of
/// leaving stale generation work attached to the local server until the provider timeout expires.
#[derive(Clone, Debug)]
pub struct TtsCancellation {
    cancelled: Arc<AtomicBool>,
}

impl Default for TtsCancellation {
    fn default() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl TtsCancellation {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }

    fn check(&self) -> Result<(), TtsHostError> {
        if self.is_cancelled() {
            Err(TtsHostError::Cancelled(
                "playback request superseded".into(),
            ))
        } else {
            Ok(())
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct RetryAdvice {
    retryable: Option<bool>,
    retry_after: Option<Duration>,
}

#[derive(Debug)]
pub struct TtsRetryResult {
    pub output: TtsSynthesisOutput,
    pub attempts: u8,
    pub render_duration: Duration,
}

/// Synthesize with a small host-owned exponential backoff. Guests remain declarative: they never
/// sleep or gain another transport capability. Policy/credential failures are fail-fast; network
/// failures and HTTP responses that match OpenAI's retry convention (408/409/429/5xx unless
/// `x-should-retry` overrides it) are eligible for retry and may supply a bounded Retry-After.
///
/// This is the only synthesis entry point. The non-cancellable wrapper that used to live here was
/// removed: every caller either owns a cancellation token (playback, render-to-file) or can supply
/// a fresh one, and a retry path that cannot be interrupted is exactly what turns a stalled
/// provider into a frozen queue.
pub fn synthesize_with_retry_cancellable(
    backend: &PluginTtsBackend,
    text: String,
    voice: String,
    model: String,
    speed: f32,
    style: String,
    cancellation: &TtsCancellation,
) -> Result<TtsRetryResult, TtsHostError> {
    let started = Instant::now();
    let mut attempt = 1u8;
    loop {
        cancellation.check()?;
        match synthesize_cancellable(
            backend,
            text.clone(),
            voice.clone(),
            model.clone(),
            speed,
            style.clone(),
            cancellation,
        ) {
            Ok(output) => {
                return Ok(TtsRetryResult {
                    output,
                    attempts: attempt,
                    render_duration: started.elapsed(),
                });
            }
            Err(error) if attempt < TTS_MAX_ATTEMPTS && error.is_retryable() => {
                let delay = retry_delay_for_error(&error, attempt);
                if render_telemetry::enabled() {
                    eprintln!(
                        "[tts-telemetry] retry provider={} attempt={}/{} backoff_ms={} error={}",
                        backend.provider.id,
                        attempt,
                        TTS_MAX_ATTEMPTS,
                        delay.as_millis(),
                        error,
                    );
                }
                // A server-directed `Retry-After` can legitimately be tens of seconds. Sleeping it
                // in one uninterruptible call would keep a superseded request alive well past the
                // gesture that replaced it, so the wait is sliced and re-checks the token.
                sleep_cancellable(delay, cancellation)?;
                attempt += 1;
            }
            Err(error) => return Err(error),
        }
    }
}

/// Sleep in bounded slices so Stop/seek/supersede is honored during exponential backoff.
fn sleep_cancellable(delay: Duration, cancellation: &TtsCancellation) -> Result<(), TtsHostError> {
    let deadline = Instant::now() + delay;
    loop {
        cancellation.check()?;
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(());
        }
        thread::sleep(remaining.min(RETRY_BACKOFF_SLICE));
    }
}

fn retry_delay(failed_attempt: u8) -> Duration {
    let exponent = u32::from(failed_attempt.saturating_sub(1)).min(8);
    Duration::from_millis(
        TTS_RETRY_BASE_DELAY_MS
            .saturating_mul(1u64 << exponent)
            .min(TTS_RETRY_MAX_DELAY_MS),
    )
}

#[must_use]
pub(super) fn retry_delay_for_error(error: &TtsHostError, failed_attempt: u8) -> Duration {
    error
        .retry_after()
        .unwrap_or_else(|| retry_delay(failed_attempt))
}

/// Single-attempt synthesis. Callers that need the host-owned backoff use
/// [`synthesize_with_retry_cancellable`]; callers that own their own scheduler (Read Aloud) call
/// this directly and keep retry accounting on the worker so the audible chunk can be promoted
/// ahead of speculative lookahead.
pub fn synthesize_cancellable(
    backend: &PluginTtsBackend,
    text: String,
    voice: String,
    model: String,
    speed: f32,
    style: String,
    cancellation: &TtsCancellation,
) -> Result<TtsSynthesisOutput, TtsHostError> {
    cancellation.check()?;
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
    cancellation.check()?;
    let response = execute_transport(backend, prepared.transport, cancellation)?;
    let advice = transport_retry_advice(&response);
    cancellation.check()?;
    runtime
        .tts_finish(
            &backend.component_path,
            &backend.provider.id,
            prepared.continuation,
            response,
        )
        .map_err(|error| {
            let message = error.to_string();
            if message.contains("remote provider:")
                && let Some(retryable) = advice.retryable
            {
                TtsHostError::Remote {
                    message,
                    retryable,
                    retry_after: advice.retry_after,
                }
            } else {
                TtsHostError::Runtime(message)
            }
        })
}

fn execute_transport(
    backend: &PluginTtsBackend,
    plan: TtsTransportPlan,
    cancellation: &TtsCancellation,
) -> Result<TtsTransportResponse, TtsHostError> {
    cancellation.check()?;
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
                backend,
                origin,
                plan,
                cancellation,
            )?))
        }
        TtsTransportPlan::Websocket(plan) => {
            let origin = checked_origin(backend, &plan.origin_id, "ws", "wss")?;
            Ok(TtsTransportResponse::Websocket(execute_websocket(
                origin,
                backend.proxy.as_ref(),
                plan,
            )?))
        }
    }
}

fn transport_retry_advice(response: &TtsTransportResponse) -> RetryAdvice {
    let TtsTransportResponse::Http(response) = response else {
        return RetryAdvice::default();
    };
    if (200..300).contains(&response.status) {
        return RetryAdvice::default();
    }
    let retry_after = retry_after_from_headers(&response.headers);
    // Match the OpenAI SDK guard: a server-directed delay beyond two minutes is treated as a
    // request not to retry, rather than silently replacing it with a much shorter local backoff.
    // This is particularly important for an interactive player where retrying against explicit
    // overload advice can keep stale work ahead of the chunk the listener actually needs.
    if retry_after.is_some_and(|delay| delay > Duration::from_millis(TTS_RETRY_AFTER_MAX_MS)) {
        return RetryAdvice {
            retryable: Some(false),
            retry_after: None,
        };
    }
    let explicit = response
        .headers
        .iter()
        .find(|header| header.name.eq_ignore_ascii_case("x-should-retry"))
        .and_then(
            |header| match header.value.trim().to_ascii_lowercase().as_str() {
                "true" => Some(true),
                "false" => Some(false),
                _ => None,
            },
        );
    let fallback = matches!(response.status, 408 | 409 | 429) || response.status >= 500;
    RetryAdvice {
        retryable: Some(explicit.unwrap_or(fallback)),
        retry_after: retry_after.filter(|delay| {
            *delay > Duration::ZERO && *delay <= Duration::from_millis(TTS_RETRY_AFTER_MAX_MS)
        }),
    }
}

fn retry_after_from_headers(headers: &[TtsHeader]) -> Option<Duration> {
    for (name, divisor) in [("retry-after-ms", 1_000.0), ("retry-after", 1.0)] {
        let Some(header) = headers
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case(name))
        else {
            continue;
        };
        let Ok(value) = header.value.trim().parse::<f64>() else {
            continue;
        };
        let seconds = value / divisor;
        if seconds.is_finite() && seconds > 0.0 {
            let max_seconds = TTS_RETRY_AFTER_MAX_MS as f64 / 1_000.0;
            if seconds > max_seconds {
                // Return a small sentinel above the accepted ceiling instead of constructing a
                // Duration from an untrusted arbitrarily-large float (which can panic).
                return Some(Duration::from_millis(TTS_RETRY_AFTER_MAX_MS + 1));
            }
            return Some(Duration::from_secs_f64(seconds));
        }
    }
    None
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
    cancellation: &TtsCancellation,
) -> Result<TtsHttpResponse, TtsHostError> {
    cancellation.check()?;
    validate_relative_path(&plan.path)?;
    if !matches!(plan.method.as_str(), "POST" | "PUT") {
        return Err(TtsHostError::Policy(format!(
            "HTTP method `{}` is not allowed for TTS",
            plan.method
        )));
    }
    let started = Instant::now();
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
    let max_time = plan.timeout_ms.div_ceil(1000).max(1).to_string();
    let connect_time = plan.timeout_ms.min(5_000).div_ceil(1000).max(1).to_string();
    let max_size = plan.max_response_bytes.to_string();
    // With a proxy the reader configured, `--proxy` is what routes the request and `--noproxy *`
    // must go: the two are contradictory, and curl honours the exclusion. Without one, `--noproxy *`
    // stays, because it is what keeps an ambient `http_proxy` in the environment from silently
    // taking over a request the host is accountable for.
    let proxy_args: Vec<String> = match &backend.proxy {
        Some(proxy) => vec!["--proxy".into(), proxy.curl_url()],
        None => vec!["--noproxy".into(), "*".into()],
    };
    let mut child = Command::new("curl");
    child
        .args(["--silent", "--show-error", "--no-buffer"])
        .args(&proxy_args)
        .args([
            "--proto",
            proto,
            "--max-time",
            &max_time,
            "--connect-timeout",
            &connect_time,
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
        .stderr(Stdio::piped());
    // A TTS render can run for minutes; on Windows an unhidden curl is a terminal window that stays
    // up for exactly that long.
    crate::platform::hide_console_window(&mut child);
    let mut child = child
        .spawn()
        .map_err(|error| TtsHostError::Network(format!("could not start curl: {error}")))?;
    let Some(mut stdin) = child.stdin.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(TtsHostError::Network(
            "curl stdin pipe is unavailable".into(),
        ));
    };
    if let Err(error) = stdin.write_all(&plan.body) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(TtsHostError::Network(error.to_string()));
    }
    drop(stdin);

    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(TtsHostError::Network(
            "curl stdout pipe is unavailable".into(),
        ));
    };
    let Some(mut stderr) = child.stderr.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(TtsHostError::Network(
            "curl stderr pipe is unavailable".into(),
        ));
    };
    let status = loop {
        if cancellation.is_cancelled() {
            let _ = child.kill();
            let _ = child.wait();
            return Err(TtsHostError::Cancelled(
                "playback request superseded".into(),
            ));
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => thread::sleep(Duration::from_millis(HTTP_CANCEL_POLL_MS)),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(TtsHostError::Network(format!(
                    "could not poll curl process: {error}"
                )));
            }
        }
    };
    let mut stdout_bytes = Vec::new();
    stdout
        .read_to_end(&mut stdout_bytes)
        .map_err(|error| TtsHostError::Network(error.to_string()))?;
    let mut stderr_bytes = Vec::new();
    stderr
        .read_to_end(&mut stderr_bytes)
        .map_err(|error| TtsHostError::Network(error.to_string()))?;
    cancellation.check()?;
    if !status.success() {
        return Err(TtsHostError::Network(format!(
            "curl exited with {status}: {}",
            String::from_utf8_lossy(&stderr_bytes).trim()
        )));
    }
    let status_text = String::from_utf8_lossy(&stdout_bytes);
    let status = status_text
        .trim()
        .parse::<u16>()
        .map_err(|_| TtsHostError::Network("curl returned an invalid HTTP status".into()))?;
    let body = read_bounded(&response_body, plan.max_response_bytes as usize)?;
    let headers = parse_response_headers(&response_headers)?;
    if render_telemetry::enabled() {
        // Phase attribution for a slow chunk: `wall_ms` is what the client paid, while the
        // server-reported queue/generation/encode split tells us whether the time was spent waiting
        // in the provider's FIFO, inside the model, or in the transport. Without this a stalled
        // request is indistinguishable from a slow-but-healthy render.
        eprintln!(
            "[tts-telemetry] transport-http status={} wall_ms={} bytes={} server_queue_ms={} server_generation_ms={} server_encode_ms={} cache={} coalesced={} request_id={}",
            status,
            started.elapsed().as_secs_f64() * 1_000.0,
            body.len(),
            header_value(&headers, "x-tts-queue-wait-ms").unwrap_or("-"),
            header_value(&headers, "x-tts-generation-ms").unwrap_or("-"),
            header_value(&headers, "x-tts-encode-ms").unwrap_or("-"),
            header_value(&headers, "x-audio-cache").unwrap_or("-"),
            header_value(&headers, "x-tts-coalesced").unwrap_or("-"),
            header_value(&headers, "x-request-id").unwrap_or("-"),
        );
    }
    Ok(TtsHttpResponse {
        status,
        headers,
        body,
    })
}

fn header_value<'a>(headers: &'a [TtsHeader], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|header| header.name.eq_ignore_ascii_case(name))
        .map(|header| header.value.as_str())
}

/// Connect a WebSocket, through `proxy` when the reader configured one.
///
/// `tungstenite::connect_with_config` opens its own TCP socket, so it has no seam for a proxy. The
/// seam it does expose is `client_tls_with_config`, which takes any `Read + Write` stream and wraps
/// it in TLS itself with the same default configuration the direct path builds (rustls over the
/// native root store — checked against `tungstenite` 0.30's own `wrap_stream`). So the tunnel is
/// opened here and the socket handed over: the HTTP upgrade, the TLS settings and the no-redirect
/// policy all stay tungstenite's, exactly as they were before a proxy existed.
fn connect_websocket(
    request: Request<()>,
    proxy: Option<&super::proxy::Proxy>,
    config: WebSocketConfig,
) -> Result<(WebSocket<MaybeTlsStream<TcpStream>>, Response), TtsHostError> {
    let uri = request.uri();
    let host = uri
        .host()
        .ok_or_else(|| TtsHostError::Network("the approved origin has no host".into()))?;
    // The `http` crate keeps an IPv6 literal's brackets; a socket address does not want them.
    let host = host
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(host);
    let port = uri
        .port_u16()
        .unwrap_or(if uri.scheme_str() == Some("wss") {
            443
        } else {
            80
        });
    let stream = super::proxy::connect_through(proxy, host, port, TTS_WEBSOCKET_CONNECT_TIMEOUT)
        .map_err(|error| TtsHostError::Network(error.to_string()))?;
    client_tls_with_config(request, stream, Some(config), None).map_err(|error| match error {
        HandshakeError::Failure(failure) => TtsHostError::Network(failure.to_string()),
        HandshakeError::Interrupted(_) => {
            TtsHostError::Network("WebSocket handshake was interrupted".into())
        }
    })
}

fn execute_websocket(
    origin: &PluginNetworkOrigin,
    proxy: Option<&super::proxy::Proxy>,
    plan: TtsWebsocketPlan,
) -> Result<TtsWebsocketResponse, TtsHostError> {
    let timeout = Duration::from_millis(u64::from(plan.timeout_ms));
    let origin = origin.clone();
    let proxy = proxy.cloned();
    let (tx, rx) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("inkvault-tts-websocket".into())
        .spawn(move || {
            let _ = tx.send(execute_websocket_inner(&origin, proxy.as_ref(), plan));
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
    proxy: Option<&super::proxy::Proxy>,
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
    let (mut socket, _response) = connect_websocket(request, proxy, config)?;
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
        if total > plan.max_response_bytes as usize || messages.len() >= MAX_TTS_WEBSOCKET_MESSAGES
        {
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
    // A credential prompt is not something the user asked to see a terminal for.
    crate::platform::hide_console_window(&mut command);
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

/// Playback-ready TTS artifact. Conversion and private temp-file I/O happen while the previous
/// chunk is still playing; the audible boundary only has to spawn the platform player.
#[derive(Clone, Debug)]
pub struct PreparedAudio {
    inner: Arc<PreparedAudioFile>,
}

#[derive(Debug)]
struct PreparedAudioFile {
    path: PathBuf,
    extension: &'static str,
    byte_len: u64,
}

impl Drop for PreparedAudioFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

impl PreparedAudio {
    #[must_use]
    pub fn byte_len(&self) -> u64 {
        self.inner.byte_len
    }

    /// A playback artifact that begins `offset` seconds into this one, or `None` when that cannot be
    /// done exactly.
    ///
    /// The platform player cannot seek — macOS `afplay` accepts `-t`/`-r`/`-q`/`-v` and no start
    /// offset (checked against `/usr/bin/afplay -h` on macOS 26) — so a pause that takes the player
    /// away can only be survived at a position by handing the player a *shorter file*. Two kinds of
    /// artifact can be shortened without decoding anything:
    ///
    /// * a PCM container ([`pcm_payload`]: RIFF/WAVE and AIFF/AIFF-C), cut at a sample frame and
    ///   re-headed as WAV;
    /// * an MPEG audio stream, cut at a *frame* boundary and left as MPEG audio, because MPEG audio
    ///   frames are independently addressed ([`mp3_cut_offset`]).
    ///
    /// The second kind is not a nicety. The plugin layer labels every OpenAI-compatible response
    /// `mp3` (`container_finish`), and Edge synthesis answers in MP3 too, so refusing MP3 outright
    /// meant a pause could never be survived at a position for either of them — the chunk restarted
    /// from its beginning every time, which is exactly the report this cut answers.
    ///
    /// The container is therefore decided by the **bytes**, not by the extension the render was
    /// filed under: a server that ignores the requested `response_format` must not have its audio
    /// mistaken for something the host refuses to cut.
    ///
    /// Anything else — a foreign or truncated header, a compressed AIFF-C, a free-format MPEG
    /// stream — still answers `None`, and the caller replays the chunk from its beginning rather
    /// than playing samples that are not what the highlight claims.
    #[must_use]
    pub fn trimmed_from(&self, offset: Duration) -> Option<PreparedAudio> {
        if offset.is_zero() {
            return None;
        }
        let bytes = fs::read(&self.inner.path).ok()?;
        if let Ok(payload) = pcm_payload(&bytes) {
            return cut_pcm_artifact(&bytes, payload, offset);
        }
        cut_mp3_artifact(&bytes, offset)
    }
}

/// The PCM artifact that begins `offset` seconds in, re-headed as a WAV.
///
/// The result is a WAV for every PCM source: one output format means the player, the duration reader
/// and the recorder all keep seeing what they already understand, whatever the source container was.
fn cut_pcm_artifact(bytes: &[u8], payload: PcmPayload, offset: Duration) -> Option<PreparedAudio> {
    let frame_bytes = usize::from(payload.channels) * 2;
    // Round down to a whole frame: resuming a fraction of a frame early repeats a sliver of audio,
    // while rounding up would silently skip words.
    let frames = (offset.as_secs_f64() * f64::from(payload.sample_rate)).floor();
    if !frames.is_finite() || frames <= 0.0 {
        return None;
    }
    let skip = (frames as usize).checked_mul(frame_bytes)?;
    if skip >= payload.data_len {
        return None;
    }
    let samples = bytes.get(payload.data_start + skip..payload.data_start + payload.data_len)?;
    let samples = pcm16_little_endian(samples, payload.big_endian);
    let mut trimmed = wav_header(payload.sample_rate, payload.channels, samples.len()).ok()?;
    trimmed.extend_from_slice(&samples);
    write_cut_artifact("wav", &trimmed)
}

/// The MPEG audio stream that begins `offset` seconds in, still MPEG audio.
///
/// The tail is handed to the player unchanged: MPEG audio carries no sample index to rewrite, and a
/// player reading it from a frame boundary needs no header to make sense of it.
fn cut_mp3_artifact(bytes: &[u8], offset: Duration) -> Option<PreparedAudio> {
    let start = mp3_cut_offset(bytes, offset.as_secs_f64())?;
    let trimmed = bytes.get(start..)?;
    if trimmed.is_empty() {
        return None;
    }
    write_cut_artifact("mp3", trimmed)
}

/// Write a cut artifact to a private temp file, or `None` when the write fails.
fn write_cut_artifact(extension: &'static str, bytes: &[u8]) -> Option<PreparedAudio> {
    let path = audio_temp_path(extension).ok()?;
    if write_private(&path, bytes).is_err() {
        let _ = fs::remove_file(&path);
        return None;
    }
    Some(PreparedAudio {
        inner: Arc::new(PreparedAudioFile {
            path,
            extension,
            byte_len: bytes.len() as u64,
        }),
    })
}

pub fn prepare_audio(output: TtsSynthesisOutput) -> Result<PreparedAudio, TtsHostError> {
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
    let path = audio_temp_path(extension)?;
    if let Err(error) = write_private(&path, &bytes) {
        let _ = fs::remove_file(&path);
        return Err(TtsHostError::Playback(error.to_string()));
    }
    Ok(PreparedAudio {
        inner: Arc::new(PreparedAudioFile {
            path,
            extension,
            byte_len: bytes.len() as u64,
        }),
    })
}

pub fn spawn_prepared_audio(audio: &PreparedAudio) -> Result<Child, TtsHostError> {
    spawn_audio_player(&audio.inner.path, audio.inner.extension)
}

#[cfg(target_os = "windows")]
fn windows_playback_control_path(child: &Child) -> PathBuf {
    std::env::temp_dir().join(format!("inkvault-tts-playback-{}.ctl", child.id()))
}

/// Delete the control file the Windows player polls, if it left one behind.
///
/// There is deliberately no pause/resume counterpart. Pausing a chunk is not a signal to the player
/// on any platform -- `read_aloud::pause_worker` kills the player and remembers how far into the
/// chunk it had got, because a frozen process is not a frozen audio device (see the comment on that
/// function). The control file exists only so the PowerShell `MediaPlayer` loop can be stopped
/// without leaving the file behind, so this is the whole Windows-specific surface.
#[cfg(target_os = "windows")]
pub fn cleanup_prepared_audio_control(child: &Child) {
    let _ = fs::remove_file(windows_playback_control_path(child));
}

/// Prepare local/system speech ahead of the audible boundary when the platform offers a built-in
/// render-to-file path. On macOS this moves `say`/Speech Synthesis Manager setup off the stitching
/// boundary; playback can then use the same already-materialized `afplay` path as network TTS.
/// Other platforms currently return `None`, preserving the direct speech-process fallback.
pub fn prepare_system_audio(
    text: &str,
    voice: &str,
    speed: f32,
) -> Result<Option<PreparedAudio>, TtsHostError> {
    #[cfg(target_os = "macos")]
    {
        let path = audio_temp_path("aiff")?;
        let mut command = Command::new("/usr/bin/say");
        command
            .arg("-o")
            .arg(&path)
            .arg("-r")
            .arg(format!("{}", (speed.clamp(0.5, 2.0) * 190.0) as u32));
        if !voice.trim().is_empty() {
            command.arg("-v").arg(voice);
        }
        command
            .arg(text)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let status = command
            .status()
            .map_err(|error| TtsHostError::Playback(format!("say render unavailable: {error}")))?;
        if !status.success() {
            let _ = fs::remove_file(&path);
            return Err(TtsHostError::Playback(format!(
                "say render exited with {status}"
            )));
        }
        let byte_len = fs::metadata(&path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        Ok(Some(PreparedAudio {
            inner: Arc::new(PreparedAudioFile {
                path,
                extension: "aiff",
                byte_len,
            }),
        }))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (text, voice, speed);
        Ok(None)
    }
}

#[must_use]
pub fn audio_duration_seconds(output: &TtsSynthesisOutput) -> Option<f64> {
    match output.format {
        TtsAudioFormat::PcmS16Le => {
            let pcm = output.pcm?;
            let bytes_per_second = u64::from(pcm.sample_rate_hz)
                .checked_mul(u64::from(pcm.channels))?
                .checked_mul(2)?;
            (bytes_per_second > 0).then(|| output.audio.len() as f64 / bytes_per_second as f64)
        }
        TtsAudioFormat::Wav => wav_pcm_info(&output.audio).ok().map(|info| {
            info.data_len as f64
                / (u64::from(info.sample_rate) * u64::from(info.channels) * 2) as f64
        }),
        TtsAudioFormat::Mp3 => mp3_duration_seconds(&output.audio),
    }
}

/// Estimate trailing digital/near-digital silence for PCM that the host can inspect without
/// decoding. MP3 stays `None`; recording/playback never mutates provider audio based on this
/// diagnostic yet. A small amplitude threshold avoids treating quantization noise as speech.
#[must_use]
pub fn trailing_silence_seconds(output: &TtsSynthesisOutput) -> Option<f64> {
    const SILENCE_ABS_THRESHOLD: i16 = 96;
    match output.format {
        TtsAudioFormat::PcmS16Le => {
            let pcm = output.pcm?;
            trailing_pcm_s16le_seconds(
                &output.audio,
                pcm.sample_rate_hz,
                pcm.channels,
                SILENCE_ABS_THRESHOLD,
            )
        }
        TtsAudioFormat::Wav => {
            let info = wav_pcm_info(&output.audio).ok()?;
            let data = output
                .audio
                .get(info.data_start..info.data_start.checked_add(info.data_len)?)?;
            trailing_pcm_s16le_seconds(data, info.sample_rate, info.channels, SILENCE_ABS_THRESHOLD)
        }
        TtsAudioFormat::Mp3 => None,
    }
}

fn trailing_pcm_s16le_seconds(
    bytes: &[u8],
    sample_rate: u32,
    channels: u8,
    silence_abs_threshold: i16,
) -> Option<f64> {
    let frame_bytes = usize::from(channels).checked_mul(2)?;
    if sample_rate == 0 || frame_bytes == 0 {
        return None;
    }
    let mut silent_frames = 0usize;
    for frame in bytes.chunks_exact(frame_bytes).rev() {
        let silent = frame.as_chunks::<2>().0.iter().all(|sample| {
            i16::from_le_bytes([sample[0], sample[1]]).saturating_abs() <= silence_abs_threshold
        });
        if !silent {
            break;
        }
        silent_frames += 1;
    }
    Some(silent_frames as f64 / f64::from(sample_rate))
}

#[derive(Debug, Default)]
pub struct RecordingAssembler {
    format: Option<RecordingFormat>,
    temp_path: Option<PathBuf>,
    file: Option<File>,
    bytes_written: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RecordingFormat {
    Mp3,
    Pcm { sample_rate: u32, channels: u8 },
}

impl RecordingAssembler {
    pub fn append(&mut self, output: TtsSynthesisOutput) -> Result<(), TtsHostError> {
        match output.format {
            TtsAudioFormat::Mp3 => {
                if self
                    .format
                    .is_some_and(|format| format != RecordingFormat::Mp3)
                {
                    return Err(TtsHostError::Playback(
                        "TTS provider changed audio format during recording".into(),
                    ));
                }
                self.format = Some(RecordingFormat::Mp3);
                let frames = strip_mp3_chunk_tags(&output.audio);
                if frames.is_empty() {
                    return Err(TtsHostError::Playback(
                        "TTS provider returned an empty MP3 recording chunk".into(),
                    ));
                }
                self.extend_bounded(frames)?;
            }
            TtsAudioFormat::PcmS16Le => {
                let pcm = output
                    .pcm
                    .ok_or_else(|| TtsHostError::Playback("PCM metadata is missing".into()))?;
                self.append_pcm(pcm.sample_rate_hz, pcm.channels, &output.audio)?;
            }
            TtsAudioFormat::Wav => {
                let info = wav_pcm_info(&output.audio)?;
                let data = output
                    .audio
                    .get(info.data_start..info.data_start + info.data_len)
                    .ok_or_else(|| TtsHostError::Playback("WAV data chunk is truncated".into()))?;
                self.append_pcm(info.sample_rate, info.channels, data)?;
            }
        }
        Ok(())
    }

    fn append_pcm(
        &mut self,
        sample_rate: u32,
        channels: u8,
        bytes: &[u8],
    ) -> Result<(), TtsHostError> {
        let format = RecordingFormat::Pcm {
            sample_rate,
            channels,
        };
        if self.format.is_some_and(|current| current != format) {
            return Err(TtsHostError::Playback(
                "TTS provider changed PCM format during recording".into(),
            ));
        }
        if !(8_000..=192_000).contains(&sample_rate)
            || !(1..=2).contains(&channels)
            || !bytes.len().is_multiple_of(usize::from(channels) * 2)
        {
            return Err(TtsHostError::Playback(
                "TTS provider returned invalid PCM recording data".into(),
            ));
        }
        self.format = Some(format);
        self.extend_bounded(bytes)
    }

    fn extend_bounded(&mut self, bytes: &[u8]) -> Result<(), TtsHostError> {
        let new_len = self
            .bytes_written
            .checked_add(bytes.len() as u64)
            .ok_or_else(|| TtsHostError::Playback("recording size overflow".into()))?;
        if new_len > MAX_RECORDING_BYTES as u64 {
            return Err(TtsHostError::Playback(format!(
                "recording exceeds the {} MiB host limit",
                MAX_RECORDING_BYTES / 1024 / 1024
            )));
        }
        if bytes.is_empty() {
            return Ok(());
        }
        if self.file.is_none() {
            let path = audio_temp_path("recording-part")?;
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let file = options
                .open(&path)
                .map_err(|error| TtsHostError::Playback(error.to_string()))?;
            self.temp_path = Some(path);
            self.file = Some(file);
        }
        self.file
            .as_mut()
            .expect("recording temp file initialized")
            .write_all(bytes)
            .map_err(|error| TtsHostError::Playback(error.to_string()))?;
        self.bytes_written = new_len;
        Ok(())
    }

    pub fn finish_to_downloads_named(
        mut self,
        source_name: &str,
        provider_suffix: &str,
    ) -> Result<PathBuf, TtsHostError> {
        let format = self
            .format
            .ok_or_else(|| TtsHostError::Playback("recording contains no audio".into()))?;
        if self.bytes_written == 0 {
            return Err(TtsHostError::Playback("recording contains no audio".into()));
        }
        if let Some(mut file) = self.file.take() {
            file.flush()
                .map_err(|error| TtsHostError::Playback(error.to_string()))?;
            file.sync_all()
                .map_err(|error| TtsHostError::Playback(error.to_string()))?;
        }
        let temp_path = self
            .temp_path
            .as_ref()
            .ok_or_else(|| TtsHostError::Playback("recording temp file is missing".into()))?
            .clone();
        let extension = match format {
            RecordingFormat::Mp3 => "mp3",
            RecordingFormat::Pcm { .. } => "wav",
        };
        let downloads = UserDirs::new()
            .and_then(|dirs| dirs.download_dir().map(Path::to_path_buf))
            .ok_or_else(|| {
                TtsHostError::Playback("system Downloads directory is unavailable".into())
            })?;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_secs());
        let mut source_name = sanitize_recording_filename(source_name);
        if source_name.is_empty() {
            source_name = "InkVault-Read-Aloud".into();
        }
        let provider_suffix = sanitize_recording_filename(provider_suffix);
        let provider_suffix = if provider_suffix.is_empty() {
            String::new()
        } else {
            format!("_{provider_suffix}")
        };
        for suffix in 0..100u32 {
            let suffix = (suffix > 0).then(|| format!("-{suffix}"));
            let name = format!(
                "{source_name}{provider_suffix}-{timestamp}{}.{}",
                suffix.as_deref().unwrap_or(""),
                extension
            );
            let path = downloads.join(name);
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut destination = match options.open(&path) {
                Ok(file) => file,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(TtsHostError::Playback(error.to_string())),
            };
            let copy_result = (|| -> Result<(), TtsHostError> {
                if let RecordingFormat::Pcm {
                    sample_rate,
                    channels,
                } = format
                {
                    let data_len = usize::try_from(self.bytes_written).map_err(|_| {
                        TtsHostError::Playback("recording payload is too large".into())
                    })?;
                    destination
                        .write_all(&wav_header(sample_rate, channels, data_len)?)
                        .map_err(|error| TtsHostError::Playback(error.to_string()))?;
                }
                let mut source = File::open(&temp_path)
                    .map_err(|error| TtsHostError::Playback(error.to_string()))?;
                std::io::copy(&mut source, &mut destination)
                    .map_err(|error| TtsHostError::Playback(error.to_string()))?;
                destination
                    .flush()
                    .map_err(|error| TtsHostError::Playback(error.to_string()))?;
                destination
                    .sync_all()
                    .map_err(|error| TtsHostError::Playback(error.to_string()))?;
                Ok(())
            })();
            if let Err(error) = copy_result {
                drop(destination);
                let _ = fs::remove_file(&path);
                return Err(error);
            }
            return Ok(path);
        }
        Err(TtsHostError::Playback(
            "could not allocate a unique recording file in Downloads".into(),
        ))
    }
}

fn sanitize_recording_filename(value: &str) -> String {
    let mut out = value
        .trim()
        .chars()
        .map(|ch| {
            if ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            {
                '_'
            } else {
                ch
            }
        })
        .collect::<String>();
    while out.ends_with(' ') || out.ends_with('.') {
        out.pop();
    }
    out.chars().take(96).collect()
}

impl Drop for RecordingAssembler {
    fn drop(&mut self) {
        self.file.take();
        if let Some(path) = self.temp_path.take() {
            let _ = fs::remove_file(path);
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct WavPcmInfo {
    sample_rate: u32,
    channels: u8,
    data_start: usize,
    data_len: usize,
}

fn wav_pcm_info(bytes: &[u8]) -> Result<WavPcmInfo, TtsHostError> {
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(TtsHostError::Playback("invalid WAV container".into()));
    }
    let mut cursor = 12usize;
    let mut sample_rate = None;
    let mut channels = None;
    let mut bits = None;
    let mut pcm_encoding = false;
    let mut data = None;
    while cursor.saturating_add(8) <= bytes.len() {
        let id = &bytes[cursor..cursor + 4];
        let size =
            u32::from_le_bytes(bytes[cursor + 4..cursor + 8].try_into().ok().unwrap()) as usize;
        let start = cursor + 8;
        let end = start.saturating_add(size);
        if end > bytes.len() {
            return Err(TtsHostError::Playback("WAV chunk is truncated".into()));
        }
        if id == b"fmt " && size >= 16 {
            let encoding = u16::from_le_bytes(bytes[start..start + 2].try_into().ok().unwrap());
            let channel_count =
                u16::from_le_bytes(bytes[start + 2..start + 4].try_into().ok().unwrap());
            let rate = u32::from_le_bytes(bytes[start + 4..start + 8].try_into().ok().unwrap());
            let sample_bits =
                u16::from_le_bytes(bytes[start + 14..start + 16].try_into().ok().unwrap());
            pcm_encoding = encoding == 1;
            channels = u8::try_from(channel_count).ok();
            sample_rate = Some(rate);
            bits = Some(sample_bits);
        } else if id == b"data" {
            data = Some((start, size));
        }
        cursor = end.saturating_add(size & 1);
    }
    let (data_start, data_len) =
        data.ok_or_else(|| TtsHostError::Playback("WAV has no data chunk".into()))?;
    let sample_rate =
        sample_rate.ok_or_else(|| TtsHostError::Playback("WAV has no PCM format chunk".into()))?;
    let channels =
        channels.ok_or_else(|| TtsHostError::Playback("WAV channel count is invalid".into()))?;
    if !pcm_encoding
        || bits != Some(16)
        || !(1..=2).contains(&channels)
        || !(8_000..=192_000).contains(&sample_rate)
        || !data_len.is_multiple_of(usize::from(channels) * 2)
    {
        return Err(TtsHostError::Playback(
            "recording supports PCM 16-bit WAV provider output only".into(),
        ));
    }
    Ok(WavPcmInfo {
        sample_rate,
        channels,
        data_start,
        data_len,
    })
}

/// The 16-bit PCM samples of a playback artifact, and where they sit inside it.
///
/// This exists for exactly one caller: cutting a chunk's audio at a position, which a pause needs
/// because the platform player cannot seek. Only the two containers this application can produce
/// are recognised — RIFF/WAVE (every plugin render, and the host's own `pcm_to_wav`) and
/// AIFF/AIFF-C (`/usr/bin/say -o`, the macOS system voice). A provider's MP3 has no PCM to locate
/// without a decoder and an unknown header declares no layout at all, so both are refused rather
/// than guessed at.
#[derive(Clone, Copy, Debug)]
struct PcmPayload {
    sample_rate: u32,
    channels: u8,
    /// Offset of the first sample byte.
    data_start: usize,
    /// Length of the samples in bytes.
    data_len: usize,
    /// The samples are stored big-endian, as `AIFF` and `AIFC`'s `NONE`/`twos` are.
    big_endian: bool,
}

fn pcm_payload(bytes: &[u8]) -> Result<PcmPayload, TtsHostError> {
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        let info = wav_pcm_info(bytes)?;
        return Ok(PcmPayload {
            sample_rate: info.sample_rate,
            channels: info.channels,
            data_start: info.data_start,
            data_len: info.data_len,
            big_endian: false,
        });
    }
    if bytes.len() >= 12 && &bytes[..4] == b"FORM" && matches!(&bytes[8..12], b"AIFF" | b"AIFC") {
        return aiff_pcm_payload(bytes);
    }
    Err(TtsHostError::Playback(
        "the playback artifact is not a PCM container the host can cut".into(),
    ))
}

/// Locate the PCM payload of an `AIFF`/`AIFC` file such as the one `/usr/bin/say -o` writes.
///
/// Two chunks matter: `COMM` (format) and `SSND` (samples). Both carry big-endian fields, and
/// `SSND`'s own `offset` pads the front of the sound data — so the payload is
/// `SSND start + 8 + offset` for `SSND size - 8 - offset` bytes, not simply the rest of the chunk.
fn aiff_pcm_payload(bytes: &[u8]) -> Result<PcmPayload, TtsHostError> {
    let compressed = &bytes[8..12] == b"AIFC";
    let mut cursor = 12usize;
    let mut format = None;
    let mut sound = None;
    while cursor.saturating_add(8) <= bytes.len() {
        let id = &bytes[cursor..cursor + 4];
        let size = u32::from_be_bytes(bytes[cursor + 4..cursor + 8].try_into().unwrap()) as usize;
        let start = cursor + 8;
        let end = start.saturating_add(size);
        if end > bytes.len() {
            return Err(TtsHostError::Playback("AIFF chunk is truncated".into()));
        }
        if id == b"COMM" && size >= 18 {
            format = Some(start);
        } else if id == b"SSND" && size >= 8 {
            sound = Some((start, size));
        }
        cursor = end.saturating_add(size & 1);
    }
    let format_start =
        format.ok_or_else(|| TtsHostError::Playback("AIFF has no usable COMM chunk".into()))?;
    let (sound_start, sound_size) =
        sound.ok_or_else(|| TtsHostError::Playback("AIFF has no SSND chunk".into()))?;

    // `COMM` is `channels` (2), `numSampleFrames` (4), `sampleSize` (2), `sampleRate` (10), and —
    // in AIFF-C — `compressionType` (4). The sample count is not read: `SSND`'s own size is what
    // bounds the samples that can actually be cut.
    let channel_count =
        u16::from_be_bytes(bytes[format_start..format_start + 2].try_into().unwrap());
    let sample_bits = u16::from_be_bytes(
        bytes[format_start + 6..format_start + 8]
            .try_into()
            .unwrap(),
    );
    let sample_rate = aiff_sample_rate(&bytes[format_start + 8..format_start + 18])?;
    // `NONE` and `twos` are the same 16-bit signed big-endian samples under two names; `sowt` is
    // the byte-swapped (little-endian) spelling of exactly the same data. Anything else — `ima4`,
    // `MAC3`, a decoded-not-PCM payload — has no samples this can copy.
    let big_endian = if compressed {
        match bytes.get(format_start + 18..format_start + 22) {
            Some(b"NONE" | b"twos") => true,
            Some(b"sowt") => false,
            _ => {
                return Err(TtsHostError::Playback(
                    "the AIFF-C sound is compressed, so it has no PCM to cut".into(),
                ));
            }
        }
    } else {
        true
    };

    let offset =
        u32::from_be_bytes(bytes[sound_start..sound_start + 4].try_into().unwrap()) as usize;
    let data_start = sound_start
        .checked_add(8)
        .and_then(|start| start.checked_add(offset))
        .ok_or_else(|| TtsHostError::Playback("AIFF sound offset overflows".into()))?;
    let data_len = sound_size
        .checked_sub(8)
        .and_then(|len| len.checked_sub(offset))
        .ok_or_else(|| TtsHostError::Playback("AIFF sound offset is past its own chunk".into()))?;
    let channels = u8::try_from(channel_count)
        .ok()
        .filter(|channels| (1..=2).contains(channels))
        .ok_or_else(|| TtsHostError::Playback("AIFF channel count is invalid".into()))?;
    if data_start.saturating_add(data_len) > bytes.len() {
        return Err(TtsHostError::Playback(
            "AIFF sound data is truncated".into(),
        ));
    }
    if sample_bits != 16
        || !(8_000..=192_000).contains(&sample_rate)
        || !data_len.is_multiple_of(usize::from(channels) * 2)
    {
        return Err(TtsHostError::Playback(
            "cutting a playback artifact supports 16-bit PCM only".into(),
        ));
    }
    Ok(PcmPayload {
        sample_rate,
        channels,
        data_start,
        data_len,
        big_endian,
    })
}

/// The sample rate in an `AIFF` `COMM` chunk: an 80-bit IEEE-754 extended float, big-endian.
///
/// The sign bit is ignored rather than honoured — a negative sample rate is nonsense, and the
/// caller's range check rejects it — so this only has to be right about the exponent bias (16383)
/// and the explicit integer bit the 64-bit mantissa carries.
fn aiff_sample_rate(bytes: &[u8]) -> Result<u32, TtsHostError> {
    let bytes: [u8; 10] = bytes
        .get(..10)
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or_else(|| TtsHostError::Playback("AIFF sample rate is truncated".into()))?;
    let exponent = u16::from_be_bytes([bytes[0] & 0x7f, bytes[1]]);
    let mantissa = u64::from_be_bytes(bytes[2..10].try_into().unwrap());
    if exponent == 0x7fff {
        return Err(TtsHostError::Playback(
            "AIFF sample rate is not finite".into(),
        ));
    }
    let rate = if exponent == 0 && mantissa == 0 {
        0.0
    } else {
        (mantissa as f64) * 2f64.powi(i32::from(exponent) - 16_383 - 63)
    };
    let rate = rate.round();
    if !rate.is_finite() || rate < 1.0 || rate > f64::from(u32::MAX) {
        return Err(TtsHostError::Playback(
            "AIFF sample rate is out of range".into(),
        ));
    }
    Ok(rate as u32)
}

/// The same 16-bit samples in little-endian order, which is what a WAV holds.
///
/// A `sowt` artifact is already little-endian, so the copy is the whole job; `twos`/`NONE` need
/// every sample's two bytes exchanged. This is one pass over the samples of a single chunk — a few
/// hundred kilobytes at most — on a path that runs once per resume, never per frame.
fn pcm16_little_endian(samples: &[u8], big_endian: bool) -> Vec<u8> {
    let mut bytes = samples.to_vec();
    if big_endian {
        // The caller has already checked that the payload is a whole number of 16-bit frames.
        for sample in bytes.as_chunks_mut::<2>().0 {
            sample.swap(0, 1);
        }
    }
    bytes
}

fn strip_id3_prefix(bytes: &[u8]) -> &[u8] {
    if bytes.len() < 10 || &bytes[..3] != b"ID3" {
        return bytes;
    }
    let size = bytes[6..10].iter().fold(0usize, |value, byte| {
        (value << 7) | usize::from(byte & 0x7f)
    });
    bytes.get(10usize.saturating_add(size)..).unwrap_or(bytes)
}

fn strip_mp3_chunk_tags(bytes: &[u8]) -> &[u8] {
    let frames = strip_id3_prefix(bytes);
    if frames.len() >= 128 && &frames[frames.len() - 128..frames.len() - 125] == b"TAG" {
        &frames[..frames.len() - 128]
    } else {
        frames
    }
}

/// One MPEG audio frame header, as both the duration reader and the cut need it.
struct Mp3Frame {
    /// Bytes this frame occupies, padding slot included.
    len: usize,
    /// Seconds of audio this frame decodes to.
    seconds: f64,
}

/// Parse the MPEG audio frame header that starts at `cursor`, or `None` when none does.
///
/// Only Layer III is accepted, because that is what every provider in this workspace emits, and a
/// header whose fields are the reserved or free-format values declares no frame length at all —
/// guessing one would desynchronise the walk and every offset it produced afterwards.
fn mp3_frame_at(bytes: &[u8], cursor: usize) -> Option<Mp3Frame> {
    let header = u32::from_be_bytes(bytes.get(cursor..cursor + 4)?.try_into().ok()?);
    if header & 0xffe0_0000 != 0xffe0_0000 {
        return None;
    }
    let version = (header >> 19) & 0b11;
    let layer = (header >> 17) & 0b11;
    let bitrate_index = ((header >> 12) & 0x0f) as usize;
    let sample_index = ((header >> 10) & 0x03) as usize;
    let padding = ((header >> 9) & 1) as usize;
    if layer != 0b01
        || matches!(version, 0b01)
        || bitrate_index == 0
        || bitrate_index == 15
        || sample_index == 3
    {
        return None;
    }
    let sample_rates = match version {
        0b11 => [44_100usize, 48_000, 32_000],
        0b10 => [22_050usize, 24_000, 16_000],
        0b00 => [11_025usize, 12_000, 8_000],
        _ => return None,
    };
    let bitrates_mpeg1 = [
        0usize, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0,
    ];
    let bitrates_mpeg2 = [
        0usize, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
    ];
    let bitrate_kbps = if version == 0b11 {
        bitrates_mpeg1[bitrate_index]
    } else {
        bitrates_mpeg2[bitrate_index]
    };
    let sample_rate = sample_rates[sample_index];
    let samples_per_frame = if version == 0b11 { 1152usize } else { 576usize };
    let coefficient = if version == 0b11 { 144usize } else { 72usize };
    let len = coefficient.saturating_mul(bitrate_kbps.saturating_mul(1000)) / sample_rate + padding;
    if len < 4 {
        return None;
    }
    Some(Mp3Frame {
        len,
        seconds: samples_per_frame as f64 / sample_rate as f64,
    })
}

fn mp3_duration_seconds(bytes: &[u8]) -> Option<f64> {
    let bytes = strip_id3_prefix(bytes);
    let mut cursor = 0usize;
    let mut seconds = 0.0f64;
    let mut frames = 0usize;
    while cursor + 4 <= bytes.len() {
        let Some(frame) = mp3_frame_at(bytes, cursor) else {
            cursor += 1;
            continue;
        };
        if cursor.saturating_add(frame.len) > bytes.len() {
            break;
        }
        seconds += frame.seconds;
        frames += 1;
        cursor += frame.len;
    }
    (frames > 0).then_some(seconds)
}

/// The byte offset at which the MPEG audio frame *containing* `seconds` begins.
///
/// MPEG audio is a chain of self-contained frames, so a stream can be cut at a frame boundary
/// without decoding a single sample — the only way a resume can survive on a platform player that
/// cannot seek, for the container this host cannot turn into PCM.
///
/// The frame is chosen by rounding down, exactly as the PCM cut does: the resumed audio repeats at
/// most one frame (about 26 ms at 44.1 kHz) rather than skipping the words that fall inside it.
///
/// Two limits are deliberate and are reported as `None` so the caller falls back to replaying the
/// chunk from its beginning:
///
/// * a position before the first frame ends leaves nothing to cut;
/// * an MPEG bit reservoir means the first frame kept may reference main data that lived in the
///   frames just dropped. That costs one frame's worth of fidelity at the seam — a fraction of a
///   syllable — where the alternative is the whole chunk from its beginning.
///
/// `None` also covers bytes that are not an MPEG audio stream at all.
fn mp3_cut_offset(bytes: &[u8], seconds: f64) -> Option<usize> {
    if !seconds.is_finite() || seconds <= 0.0 {
        return None;
    }
    let stripped = strip_id3_prefix(bytes);
    // An ID3v2 tag is metadata rather than audio: the walk has to start at the first frame, and the
    // offset it returns has to index the whole file the player is handed.
    let base = bytes.len().checked_sub(stripped.len())?;
    let mut cursor = 0usize;
    let mut elapsed = 0.0f64;
    while cursor + 4 <= stripped.len() {
        let Some(frame) = mp3_frame_at(stripped, cursor) else {
            cursor += 1;
            continue;
        };
        if cursor.saturating_add(frame.len) > stripped.len() {
            break;
        }
        if elapsed + frame.seconds > seconds {
            return (cursor > 0).then_some(base + cursor);
        }
        elapsed += frame.seconds;
        cursor += frame.len;
    }
    None
}

fn pcm_to_wav(sample_rate: u32, channels: u8, pcm: Vec<u8>) -> Result<Vec<u8>, TtsHostError> {
    let header = wav_header(sample_rate, channels, pcm.len())?;
    let mut wav = Vec::with_capacity(pcm.len() + header.len());
    wav.extend_from_slice(&header);
    wav.extend_from_slice(&pcm);
    Ok(wav)
}

fn wav_header(sample_rate: u32, channels: u8, data_len: usize) -> Result<Vec<u8>, TtsHostError> {
    let data_len = u32::try_from(data_len)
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
    let mut wav = Vec::with_capacity(44);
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
    AUDIO_TEMP_CLEANUP.call_once(|| cleanup_stale_audio_temp_files(&dir));
    let nonce = TEMP_NONCE.fetch_add(1, Ordering::Relaxed);
    Ok(dir.join(format!("audio-{}-{nonce}.{extension}", std::process::id())))
}

fn cleanup_stale_audio_temp_files(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !name.starts_with("audio-") {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        let stale = metadata
            .modified()
            .ok()
            .and_then(|modified| SystemTime::now().duration_since(modified).ok())
            .is_some_and(|age| age >= STALE_AUDIO_TEMP_MAX_AGE);
        if stale {
            let _ = fs::remove_file(path);
        }
    }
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
        let script = r#"Add-Type -AssemblyName PresentationCore;
$ctl=Join-Path ([IO.Path]::GetTempPath()) ("inkvault-tts-playback-" + $PID + ".ctl");
if(-not (Test-Path -LiteralPath $ctl)){[IO.File]::WriteAllText($ctl,"play")};
$p=New-Object System.Windows.Media.MediaPlayer;
$p.Open([Uri]$env:INKVAULT_AUDIO_PATH);
$p.Play();
$paused=$false;
try {
  while($true){
    $cmd="play";
    try {$cmd=[IO.File]::ReadAllText($ctl).Trim().ToLowerInvariant()} catch {};
    if($cmd -eq "pause" -and -not $paused){$p.Pause(); $paused=$true}
    elseif($cmd -eq "play" -and $paused){$p.Play(); $paused=$false};
    if(-not $paused -and $p.NaturalDuration.HasTimeSpan -and $p.Position -ge $p.NaturalDuration.TimeSpan){break};
    Start-Sleep -Milliseconds 20;
  }
} finally {
  $p.Close();
  Remove-Item -LiteralPath $ctl -Force -ErrorAction SilentlyContinue;
}"#;
        let mut command = Command::new("powershell.exe");
        command
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("INKVAULT_AUDIO_PATH", path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // This player runs for the length of a spoken chunk; without the flag the user watches a
        // terminal window appear and sit there for the whole paragraph.
        crate::platform::hide_console_window(&mut command);
        return command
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
        let info = wav_pcm_info(&wav).unwrap();
        assert_eq!(info.sample_rate, 24_000);
        assert_eq!(info.channels, 1);
        assert_eq!(info.data_len, 4);
    }

    #[test]
    fn recording_assembler_merges_provider_pcm_chunks_without_container_duplication() {
        let mut assembler = RecordingAssembler::default();
        assembler
            .append(TtsSynthesisOutput {
                format: TtsAudioFormat::PcmS16Le,
                pcm: Some(inkvault_plugin_runtime::TtsPcmInfo {
                    sample_rate_hz: 24_000,
                    channels: 1,
                }),
                audio: vec![0, 0, 1, 0],
            })
            .unwrap();
        let wav = pcm_to_wav(24_000, 1, vec![2, 0, 3, 0]).unwrap();
        assembler
            .append(TtsSynthesisOutput {
                format: TtsAudioFormat::Wav,
                pcm: None,
                audio: wav,
            })
            .unwrap();
        assert_eq!(
            assembler.format,
            Some(RecordingFormat::Pcm {
                sample_rate: 24_000,
                channels: 1,
            })
        );
        assert_eq!(assembler.bytes_written, 8);
        let temp_path = assembler.temp_path.clone().unwrap();
        assert_eq!(fs::read(&temp_path).unwrap(), vec![0, 0, 1, 0, 2, 0, 3, 0]);
        drop(assembler);
        assert!(!temp_path.exists());
    }

    #[test]
    fn recording_assembler_rejects_format_change_mid_document() {
        let mut assembler = RecordingAssembler::default();
        assembler
            .append(TtsSynthesisOutput {
                format: TtsAudioFormat::Mp3,
                pcm: None,
                audio: vec![0xff, 0xfb, 0x90, 0x64],
            })
            .unwrap();
        assert!(
            assembler
                .append(TtsSynthesisOutput {
                    format: TtsAudioFormat::PcmS16Le,
                    pcm: Some(inkvault_plugin_runtime::TtsPcmInfo {
                        sample_rate_hz: 24_000,
                        channels: 1,
                    }),
                    audio: vec![0, 0],
                })
                .is_err()
        );
    }

    #[test]
    fn recording_filename_components_are_sanitized_and_bounded() {
        assert_eq!(
            sanitize_recording_filename("  note: one.md  "),
            "note_ one.md"
        );
        assert_eq!(sanitize_recording_filename("edge"), "edge");
        assert_eq!(sanitize_recording_filename(""), "");
        assert!(
            sanitize_recording_filename(&"x".repeat(120))
                .chars()
                .count()
                <= 96
        );
    }

    /// A prepared artifact backed by a real private temp file, so `trimmed_from` exercises the same
    /// read-and-rewrite path the worker uses rather than an in-memory shortcut.
    fn prepared(bytes: &[u8], extension: &'static str) -> PreparedAudio {
        let path = audio_temp_path(extension).expect("temp path");
        write_private(&path, bytes).expect("write the artifact");
        PreparedAudio {
            inner: Arc::new(PreparedAudioFile {
                path,
                extension,
                byte_len: bytes.len() as u64,
            }),
        }
    }

    /// `0.125 s` at 8000 Hz is exactly 1000 frames, and both values are exact binary fractions, so
    /// the frame arithmetic below is not measuring floating-point rounding.
    const EXACT_HALF_FRAME_PAST_1000: f64 = 0.125 + 0.5 / 8000.0;

    fn samples(frame_count: usize) -> Vec<i16> {
        (0..frame_count)
            .map(|frame| frame as i16 * 7 - 3000)
            .collect()
    }

    fn pcm_body(samples: &[i16], big_endian: bool) -> Vec<u8> {
        let mut body = Vec::with_capacity(samples.len() * 2);
        for sample in samples {
            body.extend_from_slice(&if big_endian {
                sample.to_be_bytes()
            } else {
                sample.to_le_bytes()
            });
        }
        body
    }

    /// The little-endian rendering of `samples`, which is what every trimmed artifact must hold.
    fn expected_pcm(samples: &[i16]) -> Vec<u8> {
        pcm_body(samples, false)
    }

    fn aiff_chunk(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut chunk = Vec::with_capacity(8 + body.len() + 1);
        chunk.extend_from_slice(id);
        chunk.extend_from_slice(&(body.len() as u32).to_be_bytes());
        chunk.extend_from_slice(body);
        if body.len() % 2 == 1 {
            chunk.push(0);
        }
        chunk
    }

    /// An `AIFC` file shaped like the one `/usr/bin/say -o` writes: `FVER`, a `COMM` whose sample
    /// rate is an 80-bit extended float and whose compression type names the sample order, and an
    /// `SSND` carrying the samples.
    fn aifc(samples: &[i16], compression: &[u8; 4], big_endian: bool) -> Vec<u8> {
        // 8000 Hz as AIFF stores it. The encoding was verified against a real render: `say` writes
        // 22050 Hz as `400dac44000000000000`, which decodes to exactly 22050.
        const RATE_8000: [u8; 10] = [0x40, 0x0b, 0xfa, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        let mut comm = Vec::new();
        comm.extend_from_slice(&1u16.to_be_bytes());
        comm.extend_from_slice(&(samples.len() as u32).to_be_bytes());
        comm.extend_from_slice(&16u16.to_be_bytes());
        comm.extend_from_slice(&RATE_8000);
        comm.extend_from_slice(compression);
        // The compression name, a Pascal string padded to an even length, exactly as the real
        // files carry one.
        let name = b"not compressed";
        comm.push(name.len() as u8);
        comm.extend_from_slice(name);
        comm.push(0);

        let pcm = pcm_body(samples, big_endian);
        let mut ssnd = Vec::with_capacity(8 + pcm.len());
        ssnd.extend_from_slice(&0u32.to_be_bytes());
        ssnd.extend_from_slice(&0u32.to_be_bytes());
        ssnd.extend_from_slice(&pcm);

        let mut form = Vec::new();
        form.extend_from_slice(b"AIFC");
        form.extend_from_slice(&aiff_chunk(b"FVER", &0x0000_a280u32.to_be_bytes()));
        form.extend_from_slice(&aiff_chunk(b"COMM", &comm));
        // `say` pads its renders with an odd-sized `FLLR` chunk, which is where the chunk walker's
        // even-alignment rule earns its keep: a walker that forgot the pad byte would read the next
        // chunk id one byte early and never find `SSND`.
        form.extend_from_slice(&aiff_chunk(b"FLLR", &[0u8; 11]));
        form.extend_from_slice(&aiff_chunk(b"SSND", &ssnd));

        let mut file = Vec::with_capacity(8 + form.len());
        file.extend_from_slice(b"FORM");
        file.extend_from_slice(&(form.len() as u32).to_be_bytes());
        file.extend_from_slice(&form);
        file
    }

    fn trimmed_pcm(audio: &PreparedAudio) -> Vec<u8> {
        let bytes = fs::read(&audio.inner.path).expect("read the trimmed artifact");
        let info = wav_pcm_info(&bytes).expect("the trimmed artifact is a WAV");
        assert_eq!(info.sample_rate, 8_000);
        assert_eq!(info.channels, 1);
        assert_eq!(audio.inner.extension, "wav");
        bytes[info.data_start..info.data_start + info.data_len].to_vec()
    }

    #[test]
    fn a_resume_trims_a_wav_to_the_paused_frame() {
        let all = samples(1004);
        let source = prepared(&pcm_to_wav(8_000, 1, pcm_body(&all, false)).unwrap(), "wav");

        let trimmed = source
            .trimmed_from(Duration::from_secs_f64(EXACT_HALF_FRAME_PAST_1000))
            .expect("a WAV can be cut");
        // Half a frame past 1000 rounds *down*: resuming a fraction early repeats a sliver of
        // audio, where rounding up would silently drop a word.
        assert_eq!(trimmed_pcm(&trimmed), expected_pcm(&all[1000..]));
    }

    #[test]
    fn a_resume_trims_a_big_endian_aiff_into_a_little_endian_wav() {
        let all = samples(1004);
        let source = prepared(&aifc(&all, b"twos", true), "aiff");

        let trimmed = source
            .trimmed_from(Duration::from_secs_f64(EXACT_HALF_FRAME_PAST_1000))
            .expect("a `twos` AIFF-C can be cut");
        // The system voice renders AIFF-C `twos` (big-endian). Playing those bytes as a WAV would
        // be noise, so the samples are exchanged into the little-endian order a WAV declares.
        assert_eq!(trimmed_pcm(&trimmed), expected_pcm(&all[1000..]));
    }

    #[test]
    fn a_resume_trims_a_little_endian_aiff_without_swapping_its_samples() {
        let all = samples(1004);
        let source = prepared(&aifc(&all, b"sowt", false), "aiff");

        let trimmed = source
            .trimmed_from(Duration::from_secs_f64(EXACT_HALF_FRAME_PAST_1000))
            .expect("a `sowt` AIFF-C can be cut");
        assert_eq!(trimmed_pcm(&trimmed), expected_pcm(&all[1000..]));
    }

    #[test]
    fn an_artifact_the_host_cannot_cut_is_refused_rather_than_guessed() {
        // A compressed AIFF-C has no PCM to locate without a decoder, and an unknown container
        // declares no layout at all. Both must refuse: a guessed byte offset would play samples that
        // are not the position the highlight claims.
        let foreign = prepared(&[0u8; 64], "bin");
        assert!(foreign.trimmed_from(Duration::from_secs(1)).is_none());
        let compressed = prepared(&aifc(&samples(1004), b"ima4", true), "aiff");
        assert!(
            compressed
                .trimmed_from(Duration::from_secs_f64(0.125))
                .is_none()
        );
        // An MPEG stream too short to hold one whole frame declares no audio either, so there is no
        // frame boundary to cut at.
        let truncated = prepared(&[0xff, 0xfb, 0x90, 0x64, 0, 0, 0, 0], "mp3");
        assert!(truncated.trimmed_from(Duration::from_secs(1)).is_none());

        // A position at the very start needs no trim, and one past the end has nothing to play.
        let wav = prepared(
            &pcm_to_wav(8_000, 1, pcm_body(&samples(1004), false)).unwrap(),
            "wav",
        );
        assert!(wav.trimmed_from(Duration::ZERO).is_none());
        assert!(wav.trimmed_from(Duration::from_secs(10)).is_none());
    }

    /// `frames` MPEG-1 Layer III frames at 128 kbps / 44.1 kHz — the shape the OpenAI-compatible and
    /// Edge providers both answer in.
    ///
    /// Every frame is a real 417-byte frame: the header carries the bitrate and sample-rate indices
    /// that make the walk land exactly on the next one, and the body is filler, because the cut is a
    /// byte operation that never looks inside a frame.
    fn mp3_stream(frames: usize) -> Vec<u8> {
        const FRAME_LEN: usize = 417;
        let mut stream = Vec::with_capacity(frames * FRAME_LEN);
        for _ in 0..frames {
            stream.extend_from_slice(&[0xff, 0xfb, 0x90, 0x00]);
            stream.extend_from_slice(&[0u8; FRAME_LEN - 4]);
        }
        stream
    }

    /// One frame at 44.1 kHz is `1152 / 44100` seconds, so 40 frames is just over a second.
    const MP3_FRAME_LEN: usize = 417;

    #[test]
    fn a_resume_cuts_an_mp3_at_a_frame_boundary() {
        let stream = mp3_stream(40);
        let source = prepared(&stream, "mp3");

        // 0.5 s falls inside frame 19 (frame 19 starts at 19 * 1152 / 44100 = 0.4963 s).
        let trimmed = source
            .trimmed_from(Duration::from_secs_f64(0.5))
            .expect("an MPEG stream can be cut");
        // The cut stays MPEG audio: there is no sample index to rewrite, and the player reads it
        // from the frame boundary without a header.
        assert_eq!(trimmed.inner.extension, "mp3");
        let cut = fs::read(&trimmed.inner.path).expect("read the cut");
        assert_eq!(
            cut,
            stream[19 * MP3_FRAME_LEN..],
            "the cut must start at a frame boundary"
        );
        assert!(cut.len() < stream.len());

        // Rounding down keeps the frame the position falls inside, so the cut begins at or before
        // the position asked for and less than one frame before it: no word is skipped, and at most
        // one frame is repeated.
        let frame_seconds = 1152.0 / 44_100.0;
        let start_seconds = 19.0 * frame_seconds;
        assert!(start_seconds <= 0.5);
        assert!(0.5 < start_seconds + frame_seconds);

        // The cut and the duration reader share one frame parser, so they must agree about the same
        // bytes.
        let duration = mp3_duration_seconds(&stream).expect("a frame walk yields a duration");
        assert!((duration - 40.0 * frame_seconds).abs() < 1e-9);

        // A position before the first frame ends has nothing to cut, and neither does one past the
        // end of the stream.
        assert!(
            source
                .trimmed_from(Duration::from_secs_f64(0.001))
                .is_none()
        );
        assert!(source.trimmed_from(Duration::from_secs(10)).is_none());
    }

    #[test]
    fn an_mp3_cut_measures_from_the_first_frame_past_the_id3_tag() {
        // An ID3v2 tag is metadata, not audio: the walk starts at the first frame, and the offset it
        // returns still indexes the whole file the player is handed.
        let tag_len = 1_000usize;
        let mut file = Vec::new();
        file.extend_from_slice(b"ID3\x04\x00\x00");
        file.extend_from_slice(&[0, 0, ((tag_len >> 7) & 0x7f) as u8, (tag_len & 0x7f) as u8]);
        file.extend_from_slice(&vec![0u8; tag_len]);
        let audio_start = file.len();
        let stream = mp3_stream(40);
        file.extend_from_slice(&stream);

        let trimmed = prepared(&file, "mp3")
            .trimmed_from(Duration::from_secs_f64(0.5))
            .expect("an MPEG stream behind an ID3 tag can be cut");
        let cut = fs::read(&trimmed.inner.path).expect("read the cut");
        assert_eq!(cut, stream[19 * MP3_FRAME_LEN..]);
        assert_eq!(cut.len(), file.len() - audio_start - 19 * MP3_FRAME_LEN);
    }

    #[test]
    fn the_cut_follows_the_bytes_not_the_extension_the_render_was_filed_under() {
        // The plugin layer labels every OpenAI-compatible response `mp3` whatever the server
        // actually sent, and a server that ignores the requested `response_format` is ordinary
        // enough that the wrong label must not be what decides whether a pause survives at a
        // position.
        let all = samples(1004);
        let mislabelled = prepared(&pcm_to_wav(8_000, 1, pcm_body(&all, false)).unwrap(), "mp3");
        let trimmed = mislabelled
            .trimmed_from(Duration::from_secs_f64(EXACT_HALF_FRAME_PAST_1000))
            .expect("a WAV is cut as PCM whatever it was filed under");
        assert_eq!(trimmed.inner.extension, "wav");
        assert_eq!(trimmed_pcm(&trimmed), expected_pcm(&all[1000..]));

        let mislabelled = prepared(&mp3_stream(40), "wav");
        let trimmed = mislabelled
            .trimmed_from(Duration::from_secs_f64(0.5))
            .expect("an MPEG stream is cut as MPEG audio whatever it was filed under");
        assert_eq!(trimmed.inner.extension, "mp3");
    }

    #[test]
    fn retry_backoff_is_bounded() {
        assert_eq!(retry_delay(1), Duration::from_millis(250));
        assert_eq!(retry_delay(2), Duration::from_millis(500));
        assert_eq!(retry_delay(3), Duration::from_millis(1_000));
        assert_eq!(retry_delay(4), Duration::from_millis(2_000));
        assert_eq!(retry_delay(8), Duration::from_millis(2_000));
    }

    #[test]
    fn retry_backoff_wait_is_interruptible() {
        let cancellation = TtsCancellation::default();
        cancellation.cancel();
        let started = Instant::now();
        // A cancelled token must not sleep the full server-directed delay before reporting back.
        let result = sleep_cancellable(Duration::from_secs(30), &cancellation);
        assert!(result.is_err_and(|error| error.is_cancelled()));
        assert!(started.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn retry_backoff_wait_completes_when_not_cancelled() {
        let cancellation = TtsCancellation::default();
        sleep_cancellable(Duration::from_millis(20), &cancellation).unwrap();
    }

    #[test]
    fn trailing_pcm_silence_is_measured_without_mutating_audio() {
        let audio = vec![2u8, 1, 0, 0, 0, 0, 0, 0];
        let output = TtsSynthesisOutput {
            format: TtsAudioFormat::PcmS16Le,
            pcm: Some(inkvault_plugin_runtime::TtsPcmInfo {
                sample_rate_hz: 3,
                channels: 1,
            }),
            audio: audio.clone(),
        };
        let trailing = trailing_silence_seconds(&output).unwrap();
        assert!((trailing - 1.0).abs() < f64::EPSILON);
        assert_eq!(output.audio, audio);
    }

    #[test]
    fn retry_policy_is_transient_only() {
        assert!(TtsHostError::Network("timeout".into()).is_retryable());
        assert!(TtsHostError::Runtime("remote provider: overloaded".into()).is_retryable());
        assert!(
            TtsHostError::Remote {
                message: "busy".into(),
                retryable: true,
                retry_after: Some(Duration::from_millis(250)),
            }
            .is_retryable()
        );
        assert!(
            !TtsHostError::Remote {
                message: "bad request".into(),
                retryable: false,
                retry_after: None,
            }
            .is_retryable()
        );
        assert!(!TtsHostError::Policy("denied".into()).is_retryable());
        assert!(!TtsHostError::Credential("missing".into()).is_retryable());
        assert!(!TtsHostError::Cancelled("seek".into()).is_retryable());
    }

    #[test]
    fn openai_http_retry_advice_obeys_status_headers_and_delay() {
        let response = |status, headers| {
            TtsTransportResponse::Http(TtsHttpResponse {
                status,
                headers,
                body: Vec::new(),
            })
        };
        assert_eq!(
            transport_retry_advice(&response(429, Vec::new())).retryable,
            Some(true)
        );
        assert_eq!(
            transport_retry_advice(&response(400, Vec::new())).retryable,
            Some(false)
        );
        let no_retry = transport_retry_advice(&response(
            503,
            vec![TtsHeader {
                name: "X-Should-Retry".into(),
                value: "false".into(),
            }],
        ));
        assert_eq!(no_retry.retryable, Some(false));
        let delayed = transport_retry_advice(&response(
            429,
            vec![TtsHeader {
                name: "retry-after-ms".into(),
                value: "1500".into(),
            }],
        ));
        assert_eq!(delayed.retryable, Some(true));
        assert_eq!(delayed.retry_after, Some(Duration::from_millis(1_500)));

        let excessive_delay = transport_retry_advice(&response(
            429,
            vec![TtsHeader {
                name: "retry-after-ms".into(),
                value: "180000".into(),
            }],
        ));
        assert_eq!(excessive_delay.retryable, Some(false));
        assert_eq!(excessive_delay.retry_after, None);

        let excessive_beats_explicit_retry = transport_retry_advice(&response(
            503,
            vec![
                TtsHeader {
                    name: "x-should-retry".into(),
                    value: "true".into(),
                },
                TtsHeader {
                    name: "retry-after".into(),
                    value: "999999999999999999999999999999999999999999999".into(),
                },
            ],
        ));
        assert_eq!(excessive_beats_explicit_retry.retryable, Some(false));
        assert_eq!(excessive_beats_explicit_retry.retry_after, None);
    }

    #[test]
    fn retry_after_seconds_is_used_when_millisecond_header_is_absent() {
        let headers = vec![TtsHeader {
            name: "Retry-After".into(),
            value: "2.5".into(),
        }];
        assert_eq!(
            retry_after_from_headers(&headers),
            Some(Duration::from_millis(2_500))
        );
    }

    #[test]
    fn cancellation_is_shared_between_scheduler_and_transport() {
        let cancellation = TtsCancellation::default();
        let clone = cancellation.clone();
        assert!(!clone.is_cancelled());
        cancellation.cancel();
        assert!(clone.is_cancelled());
        assert!(clone.check().unwrap_err().is_cancelled());
    }

    #[test]
    fn prepared_audio_file_lives_until_last_cache_reference_drops() {
        let audio = prepare_audio(TtsSynthesisOutput {
            format: TtsAudioFormat::PcmS16Le,
            pcm: Some(inkvault_plugin_runtime::TtsPcmInfo {
                sample_rate_hz: 24_000,
                channels: 1,
            }),
            audio: vec![0, 0, 1, 0],
        })
        .expect("prepare audio");
        let path = audio.inner.path.clone();
        let cached = audio.clone();
        assert!(path.exists());
        assert!(audio.byte_len() >= 44);
        drop(audio);
        assert!(path.exists());
        drop(cached);
        assert!(!path.exists());
    }
}
