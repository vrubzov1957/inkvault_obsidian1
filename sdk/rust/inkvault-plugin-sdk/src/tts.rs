//! Host-independent authoring contract for `inkvault:tts-provider@0.1.0`.
//! The WASM guest receives text/config values and returns declarative transport plans; it never
//! receives editor, filesystem, process, socket, secret, GPUI or audio-device handles.

pub const API_VERSION: &str = "inkvault:tts-provider@0.1.0";
pub const MAX_SEGMENT_CHARS: usize = 1_200;
pub const MAX_REQUEST_BYTES: usize = 256 * 1024;
pub const MAX_RESPONSE_BYTES: u32 = 4 * 1024 * 1024;
pub const MAX_CONTINUATION_BYTES: usize = 64 * 1024;
pub const DEFAULT_TIMEOUT_MS: u32 = 20_000;
/// Long HTTP allowance for local/self-hosted renderers. The host keeps HTTP cooperatively
/// cancellable, so Stop/seek does not wait for this wall-clock ceiling.
pub const MAX_TIMEOUT_MS: u32 = 30 * 60 * 1_000;
pub const MAX_WEBSOCKET_TIMEOUT_MS: u32 = 180_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioFormat {
    PcmS16Le,
    Wav,
    Mp3,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceInfo {
    pub id: String,
    pub name: String,
    pub language: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
    pub default_voice_id: String,
    pub voices: Vec<VoiceInfo>,
    pub default_model: String,
    pub models: Vec<String>,
    pub supports_language: bool,
    pub supports_speed: bool,
    pub supports_style: bool,
    pub requires_network: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SynthesisInput {
    pub text: String,
    pub language: Option<String>,
    pub voice_id: String,
    pub model: String,
    pub speed: Option<f32>,
    pub style: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub name: String,
    pub value: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretHeader {
    pub name: String,
    pub secret_slot: String,
    pub prefix: String,
    pub suffix: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpPlan {
    pub origin_id: String,
    pub method: String,
    pub path: String,
    pub headers: Vec<Header>,
    pub secret_headers: Vec<SecretHeader>,
    pub body: Vec<u8>,
    pub max_response_bytes: u32,
    pub timeout_ms: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebSocketMessage {
    pub binary: bool,
    pub data: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebSocketPlan {
    pub origin_id: String,
    pub path: String,
    pub headers: Vec<Header>,
    pub messages: Vec<WebSocketMessage>,
    /// Optional ASCII/UTF-8 marker that terminates a bounded receive loop without waiting for the
    /// peer to close the socket (Edge Read Aloud uses `Path:turn.end`).
    pub completion_marker: Option<String>,
    pub max_response_bytes: u32,
    pub timeout_ms: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportPlan {
    Local,
    Http(HttpPlan),
    WebSocket(WebSocketPlan),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedRequest {
    pub transport: TransportPlan,
    pub continuation: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<Header>,
    pub body: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebSocketResponse {
    pub messages: Vec<WebSocketMessage>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportResponse {
    Local,
    Http(HttpResponse),
    WebSocket(WebSocketResponse),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PcmInfo {
    pub sample_rate_hz: u32,
    pub channels: u8,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SynthesisOutput {
    pub format: AudioFormat,
    pub pcm: Option<PcmInfo>,
    pub audio: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderError {
    InvalidConfig(String),
    Unsupported(String),
    Remote(String),
    InvalidResponse(String),
    OutputLimit,
    Failed(String),
}

pub trait TtsProvider {
    fn providers() -> Vec<ProviderInfo>;
    fn prepare(
        provider_id: String,
        input: SynthesisInput,
    ) -> Result<PreparedRequest, ProviderError>;
    fn finish(
        provider_id: String,
        continuation: Vec<u8>,
        response: TransportResponse,
    ) -> Result<SynthesisOutput, ProviderError>;
}

pub fn validate_input(input: &SynthesisInput) -> Result<(), ProviderError> {
    let chars = input.text.chars().count();
    if chars == 0 || chars > MAX_SEGMENT_CHARS {
        return Err(ProviderError::InvalidConfig(format!(
            "segment must contain 1..={MAX_SEGMENT_CHARS} characters"
        )));
    }
    if input
        .speed
        .is_some_and(|v| !v.is_finite() || !(0.5..=2.0).contains(&v))
    {
        return Err(ProviderError::InvalidConfig(
            "speed must be within 0.5..=2.0".into(),
        ));
    }
    Ok(())
}
pub fn validate_prepared(value: &PreparedRequest) -> Result<(), ProviderError> {
    if value.continuation.len() > MAX_CONTINUATION_BYTES {
        return Err(ProviderError::OutputLimit);
    }
    let (bytes, cap, timeout, max_timeout) = match &value.transport {
        TransportPlan::Local => (0, MAX_RESPONSE_BYTES, DEFAULT_TIMEOUT_MS, MAX_TIMEOUT_MS),
        TransportPlan::Http(v) => (
            v.body.len(),
            v.max_response_bytes,
            v.timeout_ms,
            MAX_TIMEOUT_MS,
        ),
        TransportPlan::WebSocket(v) => (
            v.messages.iter().map(|m| m.data.len()).sum(),
            v.max_response_bytes,
            v.timeout_ms,
            MAX_WEBSOCKET_TIMEOUT_MS,
        ),
    };
    if bytes > MAX_REQUEST_BYTES
        || cap > MAX_RESPONSE_BYTES
        || timeout == 0
        || timeout > max_timeout
    {
        return Err(ProviderError::OutputLimit);
    }
    Ok(())
}
pub fn validate_output(value: &SynthesisOutput) -> Result<(), ProviderError> {
    if value.audio.is_empty() || value.audio.len() > MAX_RESPONSE_BYTES as usize {
        return Err(ProviderError::OutputLimit);
    }
    if value.format == AudioFormat::PcmS16Le && value.pcm.is_none() {
        return Err(ProviderError::InvalidResponse(
            "PCM metadata missing".into(),
        ));
    }
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;

    fn input_with_chars(count: usize) -> SynthesisInput {
        SynthesisInput {
            text: "x".repeat(count),
            language: None,
            voice_id: "voice".into(),
            model: "model".into(),
            speed: Some(1.0),
            style: None,
        }
    }

    #[test]
    fn guest_tts_segment_limit_matches_host_hard_cap() {
        assert_eq!(MAX_SEGMENT_CHARS, 1_200);
        assert!(validate_input(&input_with_chars(MAX_SEGMENT_CHARS)).is_ok());
        assert!(validate_input(&input_with_chars(MAX_SEGMENT_CHARS + 1)).is_err());
    }

    #[test]
    fn http_allows_legacy_gpu_timeout_without_expanding_websocket_ceiling() {
        let http = PreparedRequest {
            transport: TransportPlan::Http(HttpPlan {
                origin_id: "loopback".into(),
                method: "POST".into(),
                path: "/v1/audio/speech".into(),
                headers: Vec::new(),
                secret_headers: Vec::new(),
                body: Vec::new(),
                max_response_bytes: MAX_RESPONSE_BYTES,
                timeout_ms: MAX_TIMEOUT_MS,
            }),
            continuation: Vec::new(),
        };
        assert!(validate_prepared(&http).is_ok());

        let websocket = PreparedRequest {
            transport: TransportPlan::WebSocket(WebSocketPlan {
                origin_id: "edge".into(),
                path: "/tts".into(),
                headers: Vec::new(),
                messages: Vec::new(),
                completion_marker: None,
                max_response_bytes: MAX_RESPONSE_BYTES,
                timeout_ms: MAX_WEBSOCKET_TIMEOUT_MS + 1,
            }),
            continuation: Vec::new(),
        };
        assert!(validate_prepared(&websocket).is_err());
    }
}
