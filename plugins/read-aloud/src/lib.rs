use inkvault_plugin_sdk::tts::*;
use std::time::{SystemTime, UNIX_EPOCH};

// Wall-clock ceiling for one local OpenAI-compatible request.
//
// Iteration 44 raised this to 30 minutes to avoid "repeated work" on slow Pascal-era cards. The
// field trace falsified that trade: a *stalled* request is indistinguishable from a slow one from
// the client side, so the long ceiling did not buy patience, it bought a 30-minute frozen queue.
// Playback stopped mid-chunk, no further request was issued, and the session only recovered when
// curl finally gave up - which is why the freeze looked like it healed by itself 20-30 minutes
// later.
//
// Repeating work is no longer the cost it was assumed to be. The server keys its persistent
// raw-waveform cache on the full render identity and single-flights identical in-flight renders, so
// a timeout-driven retry either returns the cached audio immediately or joins the render that is
// already running. A bounded ceiling therefore converts a stall into a fast, cheap recovery instead
// of a long silence. 180 s matches the WebSocket ceiling so both transports share one budget.
const LOCAL_TTS_TIMEOUT_MS: u32 = 180_000;

pub struct Providers;
const EDGE_TOKEN: &str = "6A5AA1D4EAFF4E9FB37E23D68491D6F4";
/// The browser version the endpoint is told we are, and the tail of `Sec-MS-GEC-Version`.
const EDGE_VERSION: &str = "143.0.3650.75";
/// The `Sec-MS-GEC` *token generation* the endpoint now requires.
///
/// Generation 1 — the bare SHA-256 this plugin sent until iteration 75 — is refused with 403 at the
/// WebSocket handshake, which the reader saw as the connection being cut off. Generation 2 is the
/// `<cs64>-<sha256>` pair [`edge_gec`] builds. The leading digit names the generation, not the
/// browser: the version that follows it is [`EDGE_VERSION`].
const EDGE_GEC_GENERATION: &str = "2";

impl TtsProvider for Providers {
    fn providers() -> Vec<ProviderInfo> {
        vec![
            info(
                "mock",
                "Offline test voice",
                "test-tone",
                &["test-tone"],
                "fixture-v1",
                &["fixture-v1"],
                false,
            ),
            info(
                "edge",
                "Edge Read Aloud (unofficial)",
                "ru-RU-SvetlanaNeural",
                &[
                    "ru-RU-SvetlanaNeural",
                    "ru-RU-DmitryNeural",
                    "en-US-AriaNeural",
                    "en-US-GuyNeural",
                ],
                "edge-read-aloud",
                &["edge-read-aloud"],
                true,
            ),
            info(
                "gemini",
                "Gemini TTS",
                "Kore",
                &["Kore", "Puck", "Charon", "Aoede", "Fenrir"],
                "gemini-3.1-flash-tts-preview",
                &["gemini-3.1-flash-tts-preview"],
                true,
            ),
            info(
                "openai",
                "OpenAI Speech",
                "coral",
                &[
                    "alloy", "ash", "ballad", "coral", "echo", "nova", "onyx", "sage", "shimmer",
                    "verse",
                ],
                "gpt-4o-mini-tts",
                &["gpt-4o-mini-tts", "tts-1", "tts-1-hd"],
                true,
            ),
            // OmniVoice is the default local engine; the loopback server also still exposes
            // VoxCPM2 and the generic OpenAI-compatible model names. `chernyak` is the shared
            // reference-clone voice both local engines register by default.
            info(
                "loopback-openai",
                "Local OpenAI-compatible",
                "chernyak",
                &["default", "chernyak"],
                "omnivoice",
                &[
                    "omnivoice",
                    "voxcpm2",
                    "local-tts",
                    "qwen3-tts",
                    "kokoro",
                    "higgs-audio",
                ],
                true,
            ),
        ]
    }

    fn prepare(
        provider_id: String,
        input: SynthesisInput,
    ) -> Result<PreparedRequest, ProviderError> {
        validate_input(&input)?;
        let prepared = match provider_id.as_str() {
            "mock" => Ok(PreparedRequest {
                transport: TransportPlan::Local,
                continuation: input.text.into_bytes(),
            }),
            "edge" => edge_prepare(input),
            "gemini" => gemini_prepare(input),
            "openai" => openai_prepare(input, "openai", "openai-api-key", DEFAULT_TIMEOUT_MS),
            "loopback-openai" => {
                openai_prepare(input, "loopback", "loopback-api-key", LOCAL_TTS_TIMEOUT_MS)
            }
            other => Err(ProviderError::Unsupported(other.into())),
        }?;
        validate_prepared(&prepared)?;
        Ok(prepared)
    }

    fn finish(
        provider_id: String,
        continuation: Vec<u8>,
        response: TransportResponse,
    ) -> Result<SynthesisOutput, ProviderError> {
        let output = match provider_id.as_str() {
            "mock" => mock_finish(continuation, response),
            "edge" => edge_finish(response),
            "gemini" => gemini_finish(response),
            "openai" | "loopback-openai" => container_finish(response),
            other => Err(ProviderError::Unsupported(other.into())),
        }?;
        validate_output(&output)?;
        Ok(output)
    }
}

fn info(
    id: &str,
    name: &str,
    voice: &str,
    voices: &[&str],
    model: &str,
    models: &[&str],
    network: bool,
) -> ProviderInfo {
    ProviderInfo {
        id: id.into(),
        name: name.into(),
        default_voice_id: voice.into(),
        voices: voices
            .iter()
            .map(|v| VoiceInfo {
                id: (*v).into(),
                name: (*v).into(),
                language: None,
            })
            .collect(),
        default_model: model.into(),
        models: models.iter().map(|v| (*v).into()).collect(),
        supports_language: id != "mock",
        supports_speed: id != "gemini",
        supports_style: matches!(id, "gemini" | "openai" | "loopback-openai"),
        requires_network: network,
    }
}

fn openai_prepare(
    input: SynthesisInput,
    origin: &str,
    slot: &str,
    timeout_ms: u32,
) -> Result<PreparedRequest, ProviderError> {
    let spoken_text = normalize_transport_text(&input.text);
    let local_engine = origin == "loopback" && accepts_local_request_extensions(&input.model);
    let local_language = if local_engine {
        input
            .language
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .map(str::to_owned)
            .or_else(|| infer_local_tts_language(&spoken_text).map(str::to_owned))
    } else {
        None
    };
    let style = input
        .style
        .as_deref()
        .filter(|v| !v.trim().is_empty())
        .and_then(|value| provider_instruction(origin, &input.model, value))
        .map(|v| format!(",\"instructions\":\"{}\"", json(v)))
        .unwrap_or_default();
    let speed = input
        .speed
        .map(|v| format!(",\"speed\":{v:.3}"))
        .unwrap_or_default();
    // `language` and `seed` are intentionally local extensions. They are never sent to OpenAI,
    // which keeps that provider on the documented request schema. `language` strengthens the
    // server-side native-pronunciation guard on both local engines.
    //
    // The deterministic seed is only sent for VoxCPM2, whose loopback seed defaults to random: there
    // the anchor is what keeps independently planned InkVault chunks on one stochastic draw. OmniVoice
    // is deliberately excluded. Its profiles are reviewed at a fixed seed inside `voices.toml`, and
    // because `position_temperature > 0` the seed *is* part of the reviewed voice - the same text at
    // another seed is another voice. Inventing a client anchor would replace the approved reference
    // clone with an unreviewed sample, which is exactly the drift this plugin must not cause. The
    // server also enforces the reviewed seed, so this is the client half of one rule.
    let local_extensions = if local_engine {
        let language = local_language
            .as_deref()
            .map(|value| format!(",\"language\":\"{}\"", json(value)))
            .unwrap_or_default();
        if input.model.eq_ignore_ascii_case("voxcpm2") {
            let seed = loopback_continuity_seed(&input, local_language.as_deref());
            format!("{language},\"seed\":{seed}")
        } else {
            language
        }
    } else {
        String::new()
    };
    let body = format!(
        "{{\"model\":\"{}\",\"voice\":\"{}\",\"input\":\"{}\",\"response_format\":\"mp3\"{style}{speed}{local_extensions}}}",
        json(&input.model),
        json(&input.voice_id),
        json(&spoken_text),
    );
    Ok(PreparedRequest {
        transport: TransportPlan::Http(HttpPlan {
            origin_id: origin.into(),
            method: "POST".into(),
            path: "/v1/audio/speech".into(),
            headers: vec![
                Header {
                    name: "content-type".into(),
                    value: "application/json".into(),
                },
                Header {
                    name: "accept".into(),
                    value: "audio/mpeg".into(),
                },
            ],
            secret_headers: vec![SecretHeader {
                name: "authorization".into(),
                secret_slot: slot.into(),
                prefix: "Bearer ".into(),
                suffix: String::new(),
            }],
            body: body.into_bytes(),
            max_response_bytes: MAX_RESPONSE_BYTES,
            timeout_ms,
        }),
        continuation: Vec::new(),
    })
}

/// Local engines served by the bundled loopback OpenAI-compatible endpoint that understand
/// InkVault's non-standard `language` and `seed` request fields.
///
/// The list is deliberately explicit. A public OpenAI request and an unknown local model such as
/// Kokoro, Qwen or Higgs must keep the documented request schema, because sending fields a server
/// does not know can turn a working render into a hard 400.
fn accepts_local_request_extensions(model: &str) -> bool {
    model.eq_ignore_ascii_case("omnivoice") || model.eq_ignore_ascii_case("voxcpm2")
}

/// `instructions` items OmniVoice 0.2.1 accepts, as reported by its own validation error.
///
/// OmniVoice is a voice-**design** tag model: `instruct` is a comma-separated selection from this
/// closed set, not free-form prose. Sending one unknown item rejects the entire request with
/// `400 Unsupported instruct items`, so an arbitrary InkVault Reading Style must never be forwarded
/// verbatim. The Chinese tag set is intentionally absent: InkVault only ships English presets and
/// a custom value is forwarded only when every comma-separated item is listed here.
const OMNIVOICE_INSTRUCT_ITEMS: [&str; 23] = [
    "american accent",
    "australian accent",
    "british accent",
    "canadian accent",
    "child",
    "chinese accent",
    "elderly",
    "female",
    "high pitch",
    "indian accent",
    "japanese accent",
    "korean accent",
    "low pitch",
    "male",
    "middle-aged",
    "moderate pitch",
    "portuguese accent",
    "russian accent",
    "teenager",
    "very high pitch",
    "very low pitch",
    "whisper",
    "young adult",
];

/// Returns the instruction to send for the selected engine, or `None` when the engine cannot accept
/// the value and the request must rely on its own server-side voice conditioning instead.
///
/// OmniVoice has no equivalent of InkVault's prose narration hint, so for that engine the default is
/// "auto": the field is omitted entirely and the server's voice profile owns the conditioning. Only
/// an explicit OmniVoice design tag set is forwarded.
fn provider_instruction<'a>(origin: &str, model: &str, style: &'a str) -> Option<&'a str> {
    if origin == "loopback" && model.eq_ignore_ascii_case("omnivoice") {
        return omnivoice_instruct(style);
    }
    // Public OpenAI, Gemini and VoxCPM2 all accept a natural-language style instruction.
    Some(style)
}

/// Validates a candidate OmniVoice `instruct` value. Unknown or prose values return `None` so the
/// request stays on the documented schema and the server applies the voice profile's own design
/// instruction or clone conditioning.
fn omnivoice_instruct(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return None;
    }
    let mut items = 0usize;
    for item in trimmed.split(',') {
        let item = item.trim().to_ascii_lowercase();
        if !OMNIVOICE_INSTRUCT_ITEMS.contains(&item.as_str()) {
            return None;
        }
        items += 1;
    }
    (items > 0).then_some(trimmed)
}

fn infer_local_tts_language(text: &str) -> Option<&'static str> {
    let mut cyrillic = 0usize;
    let mut alphabetic = 0usize;
    for ch in text.chars() {
        if !ch.is_alphabetic() {
            continue;
        }
        alphabetic += 1;
        if matches!(ch as u32, 0x0400..=0x052f) {
            cyrillic += 1;
        }
    }
    (cyrillic >= 3 && cyrillic.saturating_mul(3) >= alphabetic.saturating_mul(2)).then_some("ru")
}

fn loopback_continuity_seed(input: &SynthesisInput, language: Option<&str>) -> u32 {
    // Stable FNV-1a over voice-shaping settings, deliberately excluding text. Every segment in a
    // Read Aloud session therefore receives the same non-zero seed while a voice/model/style change
    // produces another anchor. The 31-bit range matches the loopback server's request seed handling.
    //
    // Sent for VoxCPM2 only. OmniVoice has its own reviewed per-profile seed and must keep it, so
    // `openai_prepare` never forwards this anchor to that engine.
    let mut hash = 2_166_136_261u32;
    for value in [
        input.model.as_str(),
        input.voice_id.as_str(),
        input.style.as_deref().unwrap_or(""),
        language.unwrap_or(""),
    ] {
        for byte in value
            .as_bytes()
            .iter()
            .copied()
            .chain(std::iter::once(0xff))
        {
            hash ^= u32::from(byte);
            hash = hash.wrapping_mul(16_777_619);
        }
    }
    (hash & 0x7fff_ffff).max(1)
}

/// The only text preparation the plugin performs.
///
/// The host owns *what is said*. `inkvault-core::speech` projects the note -- dropping Markdown
/// syntax, separating paragraphs with a blank line and giving every spoken unit a sentence-final
/// mark -- before any text reaches a plugin, and it does so once for every provider. The plugin owns
/// *how it is sent*: provider selection, escaping, headers, seeds.
///
/// The plugin used to keep a second opinion here: a line-oriented pass that appended a full stop
/// wherever a line was followed by a blank line, with its own idea of which marks count as terminal
/// (`…`, `:`, `;` counted there but not in the host). That is exactly how the same note ends up
/// spoken differently by different providers, because only the OpenAI-compatible path ran it. The
/// second opinion is gone; the host is the single authority.
///
/// What is left is the transport-level normalisation every provider needs: one line-ending
/// convention, no trailing horizontal whitespace, and no run of blank lines longer than one
/// paragraph gap.
fn normalize_transport_text(text: &str) -> String {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut output = String::with_capacity(normalized.len());
    let mut blank_lines = 0usize;
    let mut written = 0usize;
    for line in normalized.split('\n') {
        let trimmed = line.trim_end_matches([' ', '\t']);
        if trimmed.is_empty() {
            blank_lines += 1;
            if blank_lines > 1 {
                continue;
            }
        } else {
            blank_lines = 0;
        }
        if written > 0 {
            output.push('\n');
        }
        output.push_str(trimmed);
        written += 1;
    }
    output
}

fn gemini_prepare(input: SynthesisInput) -> Result<PreparedRequest, ProviderError> {
    let prompt = input
        .style
        .filter(|v| !v.is_empty())
        .map_or(input.text.clone(), |style| {
            format!("{style}\n\n{}", input.text)
        });
    let body = format!(
        "{{\"model\":\"{}\",\"input\":\"{}\",\"response_format\":{{\"type\":\"audio\"}},\"generation_config\":{{\"speech_config\":[{{\"voice\":\"{}\"}}]}}}}",
        json(&input.model),
        json(&prompt),
        json(&input.voice_id),
    );
    Ok(PreparedRequest {
        transport: TransportPlan::Http(HttpPlan {
            origin_id: "gemini".into(),
            method: "POST".into(),
            path: "/v1beta/interactions".into(),
            headers: vec![Header {
                name: "content-type".into(),
                value: "application/json".into(),
            }],
            secret_headers: vec![SecretHeader {
                name: "x-goog-api-key".into(),
                secret_slot: "gemini-api-key".into(),
                prefix: String::new(),
                suffix: String::new(),
            }],
            body: body.into_bytes(),
            max_response_bytes: MAX_RESPONSE_BYTES,
            timeout_ms: DEFAULT_TIMEOUT_MS,
        }),
        continuation: Vec::new(),
    })
}

fn edge_prepare(input: SynthesisInput) -> Result<PreparedRequest, ProviderError> {
    let timestamp = edge_timestamp();
    let config = format!(
        "X-Timestamp:{timestamp}\r\nContent-Type:application/json; charset=utf-8\r\nPath:speech.config\r\n\r\n{{\"context\":{{\"synthesis\":{{\"audio\":{{\"metadataoptions\":{{\"sentenceBoundaryEnabled\":\"true\",\"wordBoundaryEnabled\":\"false\"}},\"outputFormat\":\"audio-24khz-48kbitrate-mono-mp3\"}}}}}}}}\r\n"
    );
    let rate = ((input.speed.unwrap_or(1.0) - 1.0) * 100.0).round() as i32;
    let inferred_language = input
        .voice_id
        .split('-')
        .take(2)
        .collect::<Vec<_>>()
        .join("-");
    let inferred_fallback = if inferred_language.len() == 5 {
        inferred_language.as_str()
    } else {
        "en-US"
    };
    let language = input
        .language
        .as_deref()
        .filter(|value| !value.is_empty())
        .unwrap_or(inferred_fallback);
    let ssml = format!(
        "X-RequestId:{}\r\nContent-Type:application/ssml+xml\r\nX-Timestamp:{timestamp}Z\r\nPath:ssml\r\n\r\n<speak version='1.0' xml:lang='{}'><voice name='{}'><prosody rate='{rate:+}%'>{}</prosody></voice></speak>",
        request_id(),
        xml(language),
        xml(&input.voice_id),
        xml(&input.text)
    );
    let path = format!(
        "/consumer/speech/synthesize/readaloud/edge/v1?TrustedClientToken={EDGE_TOKEN}&Sec-MS-GEC={}&Sec-MS-GEC-Version={EDGE_GEC_GENERATION}-{EDGE_VERSION}&ConnectionId={}",
        edge_gec(),
        request_id()
    );
    Ok(PreparedRequest {
        transport: TransportPlan::WebSocket(WebSocketPlan {
            origin_id: "edge".into(),
            path,
            headers: vec![
                Header {
                    name: "pragma".into(),
                    value: "no-cache".into(),
                },
                Header {
                    name: "cache-control".into(),
                    value: "no-cache".into(),
                },
                Header {
                    name: "origin".into(),
                    value: "chrome-extension://jdiccldimpdaibmpdkjnbmckianbfold".into(),
                },
                Header {
                    name: "user-agent".into(),
                    value: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0".into(),
                },
                Header {
                    name: "accept-language".into(),
                    value: "en-US,en;q=0.9".into(),
                },
                Header {
                    name: "cookie".into(),
                    value: format!("muid={};", edge_muid()),
                },
            ],
            messages: vec![
                WebSocketMessage {
                    binary: false,
                    data: config.into_bytes(),
                },
                WebSocketMessage {
                    binary: false,
                    data: ssml.into_bytes(),
                },
            ],
            completion_marker: Some("Path:turn.end".into()),
            max_response_bytes: MAX_RESPONSE_BYTES,
            timeout_ms: DEFAULT_TIMEOUT_MS,
        }),
        continuation: Vec::new(),
    })
}

fn mock_finish(
    text: Vec<u8>,
    response: TransportResponse,
) -> Result<SynthesisOutput, ProviderError> {
    if !matches!(response, TransportResponse::Local) {
        return Err(ProviderError::InvalidResponse(
            "mock expects local transport".into(),
        ));
    }
    let samples = String::from_utf8(text)
        .map_err(|_| ProviderError::InvalidResponse("invalid continuation".into()))?
        .chars()
        .count()
        .clamp(2, 80)
        * 1200;
    let mut pcm = Vec::with_capacity(samples * 2);
    for i in 0..samples {
        pcm.extend_from_slice(&(if i % 120 < 60 { 3000i16 } else { -3000i16 }).to_le_bytes());
    }
    Ok(SynthesisOutput {
        format: AudioFormat::Wav,
        pcm: None,
        audio: wav(&pcm),
    })
}

fn container_finish(response: TransportResponse) -> Result<SynthesisOutput, ProviderError> {
    let TransportResponse::Http(value) = response else {
        return Err(ProviderError::InvalidResponse("expected HTTP".into()));
    };
    success(&value)?;
    Ok(SynthesisOutput {
        format: AudioFormat::Mp3,
        pcm: None,
        audio: value.body,
    })
}

fn gemini_finish(response: TransportResponse) -> Result<SynthesisOutput, ProviderError> {
    let TransportResponse::Http(value) = response else {
        return Err(ProviderError::InvalidResponse("expected HTTP".into()));
    };
    success(&value)?;
    let content_type = value
        .headers
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case("content-type"))
        .map(|h| h.value.as_str())
        .unwrap_or("");
    let audio = if content_type.starts_with("audio/") {
        value.body
    } else {
        let text = std::str::from_utf8(&value.body)
            .map_err(|_| ProviderError::InvalidResponse("Gemini JSON is not UTF-8".into()))?;
        base64_decode(gemini_audio_data(text).ok_or_else(|| {
            ProviderError::InvalidResponse("Gemini output_audio.data missing".into())
        })?)?
    };
    Ok(SynthesisOutput {
        format: AudioFormat::PcmS16Le,
        pcm: Some(PcmInfo {
            sample_rate_hz: 24_000,
            channels: 1,
        }),
        audio,
    })
}

fn edge_finish(response: TransportResponse) -> Result<SynthesisOutput, ProviderError> {
    let TransportResponse::WebSocket(value) = response else {
        return Err(ProviderError::InvalidResponse("expected WebSocket".into()));
    };
    let mut audio = Vec::new();
    let mut ended = false;
    for message in value.messages {
        if !message.binary {
            ended |= String::from_utf8_lossy(&message.data).contains("Path:turn.end");
            continue;
        }
        if message.data.len() < 2 {
            continue;
        }
        let n = u16::from_be_bytes([message.data[0], message.data[1]]) as usize;
        if message.data.len() < n + 2 {
            return Err(ProviderError::InvalidResponse(
                "truncated Edge frame".into(),
            ));
        }
        if String::from_utf8_lossy(&message.data[2..2 + n]).contains("Path:audio") {
            audio.extend_from_slice(&message.data[2 + n..]);
        }
        if audio.len() > MAX_RESPONSE_BYTES as usize {
            return Err(ProviderError::OutputLimit);
        }
    }
    if !ended || audio.is_empty() {
        return Err(ProviderError::InvalidResponse(
            "Edge turn ended without audio".into(),
        ));
    }
    Ok(SynthesisOutput {
        format: AudioFormat::Mp3,
        pcm: None,
        audio,
    })
}

fn success(response: &HttpResponse) -> Result<(), ProviderError> {
    if (200..300).contains(&response.status) {
        Ok(())
    } else {
        Err(ProviderError::Remote(format!(
            "HTTP {}: {}",
            response.status,
            String::from_utf8_lossy(&response.body)
                .chars()
                .take(240)
                .collect::<String>()
        )))
    }
}

fn json(v: &str) -> String {
    v.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn xml(v: &str) -> String {
    v.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\'', "&apos;")
        .replace('"', "&quot;")
}

fn request_id() -> String {
    format!(
        "{:032x}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |v| v.as_nanos())
    )
}

fn edge_muid() -> String {
    let seed = format!("{}:{}:{}", request_id(), EDGE_TOKEN, edge_gec());
    sha256(seed.as_bytes())[..16]
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect()
}

fn edge_timestamp() -> String {
    const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs()) as i64;
    let days = seconds.div_euclid(86_400);
    let seconds_of_day = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_unix_days(days);
    let weekday = WEEKDAYS[(days + 4).rem_euclid(7) as usize];
    let hour = seconds_of_day / 3_600;
    let minute = seconds_of_day % 3_600 / 60;
    let second = seconds_of_day % 60;
    format!(
        "{weekday} {} {day:02} {year:04} {hour:02}:{minute:02}:{second:02} GMT+0000 (Coordinated Universal Time)",
        MONTHS[(month - 1) as usize]
    )
}

fn civil_from_unix_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    (year, month, day)
}

fn wav(pcm: &[u8]) -> Vec<u8> {
    let n = pcm.len() as u32;
    let mut v = Vec::with_capacity(pcm.len() + 44);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(n + 36).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    v.extend_from_slice(&24000u32.to_le_bytes());
    v.extend_from_slice(&48000u32.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&n.to_le_bytes());
    v.extend_from_slice(pcm);
    v
}

fn gemini_audio_data(text: &str) -> Option<&str> {
    let audio = &text[text.find("\"output_audio\"")?..];
    let rest = &audio[audio.find("\"data\"")? + 6..];
    let rest = &rest[rest.find(':')? + 1..].trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(&rest[..rest.find('"')?])
}

fn base64_decode(v: &str) -> Result<Vec<u8>, ProviderError> {
    let mut out = Vec::new();
    let (mut a, mut bits) = (0u32, 0u8);
    for b in v.bytes() {
        if b == b'=' {
            break;
        }
        let d = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(ProviderError::InvalidResponse("invalid base64".into())),
        };
        a = (a << 6) | u32::from(d);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((a >> bits) as u8);
            a &= (1u32 << bits).saturating_sub(1);
        }
    }
    Ok(out)
}

/// `Sec-MS-GEC` — the token the Edge read-aloud endpoint demands.
///
/// Every iteration up to 75 sent the *v1* token: the bare SHA-256 of `(ticks + TrustedClientToken)`
/// under `Sec-MS-GEC-Version=1-…`. Microsoft then started answering **403** to that construction at
/// the WebSocket handshake, which is what the reader saw as "the connection is cut off". The token
/// below is the *v2* form `edge_tts` 7.3.1 sends, and both halves of that statement are measured
/// against the live endpoint rather than inferred (see the iteration-76 worklog §2.1).
///
/// The format is `<16 hex>-<64 hex>`: a CS64 digest and a digest produced by a deliberately
/// non-standard SHA-256, both keyed on the same ASCII salt.
fn edge_gec() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |v| v.as_secs());
    edge_gec_at(secs)
}

/// The token for an explicit unix second, so a test can pin it.
///
/// The salt is rounded down to a five-minute boundary in Windows file time, exactly as the
/// reference does: `(unix + 11644473600)` seconds, floored to 300, in 100-nanosecond ticks.
fn edge_gec_at(unix_seconds: u64) -> String {
    let ticks = ((unix_seconds + 11_644_473_600) / 300 * 300) * 10_000_000;
    let salt = format!("{ticks}{EDGE_TOKEN}");
    let digest = edge_token_digest(salt.as_bytes());
    let (low, high) = cs64_digest(salt.as_bytes(), &digest);
    let mut token = String::with_capacity(81);
    // `struct.pack("<II", low, high).hex()`: each accumulator is written little-endian, then both
    // halves are upper-cased as one 16-character string.
    for byte in low.to_le_bytes().iter().chain(high.to_le_bytes().iter()) {
        token.push_str(&format!("{byte:02X}"));
    }
    token.push('-');
    for byte in digest {
        token.push_str(&format!("{byte:02X}"));
    }
    token
}

/// The digest half of the v2 token: `edge_tts/drm.py::_sha256_digest`.
///
/// Two deviations from SHA-256, and both are load-bearing — this is a transcription, not an
/// implementation to tidy up:
///
/// * the initial state comes from [`edge_seed_state`] over the salt's **first seven bytes**, and
///   those seven bytes are then not hashed at all;
/// * the padding carries a bit-length of `8 * (len + 57)` rather than `8 * len`.
///
/// The compression function between them is the ordinary one, so [`edge_compress`] is shared with
/// [`sha256`].
///
/// The caller always passes a salt of at least seven bytes (`ticks` is 18 digits and the client
/// token is 32 characters).
fn edge_token_digest(salt: &[u8]) -> [u8; 32] {
    let (seed, body) = salt.split_at(7);
    let length = 57 + salt.len() as u64;
    let mut message = body.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&(length * 8).to_be_bytes());

    let mut state = edge_seed_state(seed);
    for block in message.as_chunks::<64>().0 {
        let mut words = [0u32; 64];
        for (index, word) in block.as_chunks::<4>().0.iter().enumerate() {
            words[index] = u32::from_be_bytes(*word);
        }
        edge_expand_schedule(&mut words, 16);
        let working = edge_compress(state, &words, 0, false);
        // The feed-forward addition, as in SHA-256: the compression's output is *added* to the
        // state that entered it, not written over it.
        for (slot, value) in state.iter_mut().zip(working) {
            *slot = slot.wrapping_add(value);
        }
    }
    let mut digest = [0u8; 32];
    let (chunks, _) = digest.as_chunks_mut::<4>();
    for (chunk, word) in chunks.iter_mut().zip(state) {
        *chunk = word.to_be_bytes();
    }
    digest
}

/// The bespoke initial state: `edge_tts/drm.py::_sha256_init`.
///
/// One compression over a 64-word block whose first fourteen words are *constants*
/// ([`EDGE_SCHEDULE_CONSTANTS`]) and whose last two are the seven seed bytes, entered at **round
/// 14** with round constant 14 replaced by [`EDGE_ROUND_ADJUSTMENT`] and the result added to the
/// standard SHA-256 IV. Rounds 0..14 never run, which is why the block's low words are constants
/// rather than message.
fn edge_seed_state(seed: &[u8]) -> [u32; 8] {
    let mut words = [0u32; 64];
    words[14] = u32::from_be_bytes([0, seed[0], seed[1], seed[2]]);
    words[15] = u32::from_be_bytes([seed[3], seed[4], seed[5], seed[6]]);
    for index in 16..30 {
        let mut value = EDGE_SCHEDULE_CONSTANTS[index - 16];
        if index - 2 >= 14 {
            let mut term = edge_sigma1(words[index - 2]);
            if index == 16 {
                term ^= EDGE_SIGMA1_ADJUSTMENT;
            }
            value = value.wrapping_add(term);
        }
        if index - 7 >= 14 {
            value = value.wrapping_add(words[index - 7]);
        }
        if index - 15 >= 14 {
            let mut term = edge_sigma0(words[index - 15]);
            if index == 29 {
                term ^= EDGE_SIGMA0_ADJUSTMENT;
            }
            value = value.wrapping_add(term);
        }
        words[index] = value;
    }
    words[30] = edge_sigma1(words[28])
        .wrapping_add(words[23])
        .wrapping_add(edge_sigma0(words[15]))
        .wrapping_add(words[14])
        .wrapping_add(EDGE_ROUND_ADJUSTMENT)
        .wrapping_sub(SHA256_ROUND_CONSTANTS[14]);
    edge_expand_schedule(&mut words, 31);

    let working = edge_compress(EDGE_SEED_STATE, &words, 14, true);
    let mut state = [0u32; 8];
    for (index, value) in working.iter().enumerate() {
        state[index] = EDGE_INITIAL_STATE[index].wrapping_add(*value);
    }
    state
}

/// `edge_tts/drm.py::_cs64_digest` — the 16-hex half of the v2 token.
///
/// A keyed 64-bit mixing of the salt's little-endian words against the first eight bytes of its
/// digest. Every constant below is part of the answer; none of it can be simplified away.
fn cs64_digest(salt: &[u8], digest: &[u8; 32]) -> (u32, u32) {
    const FACTOR: u32 = 0x8289_3933;
    const ADJUSTMENT0: u32 = 0xF2F9_0B1A;
    const ADJUSTMENT1: u32 = 0x0B1A_0000;
    const TERM_ODD: u32 = 0xEF05_69FB;
    const TERM_EVEN: u32 = 0xC317_13DB;
    const SWAP_A: u32 = 0x76F5_0F34;
    const SWAP_B: u32 = 0xC3EF_EA97;
    const SWAP_C: u32 = 0x1881_CE3C;
    const SWAP_D: u32 = 0x35BD_1EC9;
    const STATE_FIRST: u32 = 0xCF98_B111;
    const STATE_MIDDLE: [u32; 3] = [0x8708_5B9F, 0x12CE_B96D, 0x257E_1D83];
    const STATE_SECOND: [u32; 2] = [0xA274_16F5, 0xD383_96FF];
    const STATE_TAIL: [u32; 2] = [0x7C93_2B89, 0xBFA4_9F69];
    const COEFFICIENTS: [(u32, u32); 14] = [
        (0xE82E_91B1, 0xB327_00D0),
        (0x44DE_24C6, 0x88DF_F51D),
        (0x3BEB_65BC, 0x2951_4038),
        (0xC89C_5933, 0xB328_CBDF),
        (0x8D1E_C211, 0xD405_B4D5),
        (0x314E_F5D5, 0x26E5_5F3C),
        (0xE924_91B1, 0x6078_01C6),
        (0xF0A5_B9D5, 0x82B2_C1FB),
        (0x0606_4CF3, 0xFA51_A3DA),
        (0xDA79_FA60, 0x207C_C464),
        (0xBED2_0560, 0x3C3C_74F3),
        (0x89F9_C9F8, 0xD2D1_4B61),
        (0x35FA_38C6, 0xBB04_A2C1),
        (0xCB49_E3C6, 0xC562_6167),
    ];

    let key_a = u32::from_le_bytes([digest[0], digest[1], digest[2], digest[3]]) | 1;
    let key_b = u32::from_le_bytes([digest[4], digest[5], digest[6], digest[7]]) | 1;
    let factors = [key_a.wrapping_mul(FACTOR), key_b.wrapping_mul(FACTOR)];

    let mut terms = COEFFICIENTS
        .iter()
        .enumerate()
        .map(|(index, (coefficient, _))| coefficient.wrapping_mul(factors[index % 2]))
        .collect::<Vec<_>>();
    let mut offsets = COEFFICIENTS
        .iter()
        .map(|(_, offset)| *offset)
        .collect::<Vec<_>>();

    // The salt is prefixed with one zero byte and padded to a whole, even number of little-endian
    // words — `_words_le4_even(b"\x00" + data)`.
    let mut bytes = Vec::with_capacity(salt.len() + 1);
    bytes.push(0u8);
    bytes.extend_from_slice(salt);
    while bytes.len() % 4 != 0 {
        bytes.push(0);
    }
    let mut words = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| u32::from_le_bytes(*chunk))
        .collect::<Vec<_>>();
    if words.len() % 2 != 0 {
        words.push(0);
    }

    for (index, word) in words.into_iter().enumerate() {
        let mut term = word.wrapping_mul(if index % 2 == 0 { key_a } else { key_b });
        let mut offset =
            word.rotate_left(16)
                .wrapping_mul(if index % 2 == 0 { TERM_ODD } else { TERM_EVEN });
        if index == 0 {
            term = term.wrapping_add(ADJUSTMENT0.wrapping_mul(factors[0]));
            offset = offset.wrapping_add(ADJUSTMENT1);
        }
        terms.push(term);
        offsets.push(offset);
    }

    let mut swap_acc = 0u32;
    let mut swap_last = 0u32;
    let mut state = 0u32;
    let mut acc = 0u32;
    for index in (0..terms.len()).step_by(2) {
        let (x, y) = (terms[index], terms[index + 1]);
        let mixed = (offsets[index].wrapping_add(x)).rotate_left(16);
        let scaled = mixed.wrapping_mul(SWAP_A);
        swap_acc = swap_acc.wrapping_add(
            scaled
                .rotate_left(16)
                .wrapping_mul(SWAP_B)
                .wrapping_add(scaled),
        );
        let mixed = (offsets[index + 1].wrapping_add(y)).rotate_left(16);
        let scaled = mixed.wrapping_mul(SWAP_C);
        swap_last = scaled
            .rotate_left(16)
            .wrapping_mul(SWAP_D)
            .wrapping_add(scaled);
        swap_acc = swap_acc.wrapping_add(swap_last);

        state = state.wrapping_mul(key_a).wrapping_add(x);
        state = state.rotate_left(16).wrapping_mul(STATE_FIRST);
        for constant in STATE_MIDDLE {
            state = state.rotate_left(16).wrapping_mul(constant);
        }
        acc = acc.wrapping_add(state);

        let mut folded = state.wrapping_mul(key_b).wrapping_add(y);
        for constant in STATE_SECOND {
            folded = folded.rotate_left(16).wrapping_mul(constant);
        }
        state = folded
            .rotate_left(16)
            .wrapping_mul(STATE_TAIL[0])
            .rotate_left(16)
            .wrapping_mul(STATE_TAIL[1]);
        acc = acc.wrapping_add(state);
    }
    (swap_last ^ state, swap_acc ^ acc)
}

/// `((value >> 7) ^ (value << 25) ^ (value >> 18) ^ (value << 14) ^ (value >> 3)) & MASK`.
///
/// The reference writes both rotations as raw shifts and masks once at the end; over 32 bits that
/// is `ROTR7 ^ ROTR18 ^ SHR3`, which is what this says.
fn edge_sigma0(value: u32) -> u32 {
    value.rotate_right(7) ^ value.rotate_right(18) ^ (value >> 3)
}

/// `((value >> 17) ^ (value << 15) ^ (value >> 19) ^ (value << 13) ^ (value >> 10)) & MASK` —
/// `ROTR17 ^ ROTR19 ^ SHR10`, for the reason in [`edge_sigma0`].
fn edge_sigma1(value: u32) -> u32 {
    value.rotate_right(17) ^ value.rotate_right(19) ^ (value >> 10)
}

/// The standard SHA-256 message schedule, from `start` to the end of the block.
fn edge_expand_schedule(words: &mut [u32; 64], start: usize) {
    for index in start..64 {
        let low = edge_sigma0(words[index - 15]);
        let high = edge_sigma1(words[index - 2]);
        words[index] = words[index - 16]
            .wrapping_add(low)
            .wrapping_add(words[index - 7])
            .wrapping_add(high);
    }
}

/// The standard SHA-256 compression function, able to start at a round other than 0 and to use
/// [`EDGE_ROUND_ADJUSTMENT`] in place of round constant 14.
///
/// Both are needed by [`edge_seed_state`], which enters the rounds at 14; the ordinary hash passes
/// `first_round = 0` and `adjusted_constant = false`.
fn edge_compress(
    state: [u32; 8],
    words: &[u32; 64],
    first_round: usize,
    adjusted_constant: bool,
) -> [u32; 8] {
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
    for (index, word) in words.iter().enumerate().skip(first_round) {
        let constant = if adjusted_constant && index == 14 {
            EDGE_ROUND_ADJUSTMENT
        } else {
            SHA256_ROUND_CONSTANTS[index]
        };
        let big_sigma1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let t1 = h
            .wrapping_add(big_sigma1)
            .wrapping_add((e & f) ^ (!e & g))
            .wrapping_add(constant)
            .wrapping_add(*word);
        let big_sigma0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let t2 = big_sigma0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }
    [a, b, c, d, e, f, g, h]
}

/// The standard SHA-256 round constants, shared by the ordinary hash and by the Edge token's
/// bespoke entry point.
const SHA256_ROUND_CONSTANTS: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// The standard SHA-256 initial state, added to the working registers at the end of
/// [`edge_seed_state`].
const EDGE_INITIAL_STATE: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

/// The register state [`edge_seed_state`] enters round 14 with.
const EDGE_SEED_STATE: [u32; 8] = [
    0xfd9fbea2, 0x91243ce7, 0xbe499094, 0xcd2e1e0a, 0x6c006f49, 0x04bd35ab, 0xfeb0a7e4, 0x03effbd2,
];

/// The constants that stand in for message words 0..=13 of the seed block.
const EDGE_SCHEDULE_CONSTANTS: [u32; 14] = [
    0xeb24bf9e, 0x1558691f, 0xa0c09ee2, 0x0cfa32ba, 0xa622ee8c, 0xd1dd9491, 0xc0dd25a0, 0xf9e70ab6,
    0xf0c31573, 0x7058ce4e, 0x7188e606, 0x00e5ab33, 0xd258b060, 0x72766564,
];

/// Round constant 14 in the seed compression.
const EDGE_ROUND_ADJUSTMENT: u32 = 0xc9dc06a7;
/// The tweak applied to σ0 when the schedule word at index 29 is built.
const EDGE_SIGMA0_ADJUSTMENT: u32 = 0x059c0b80;
/// The tweak applied to σ1 when the schedule word at index 16 is built.
const EDGE_SIGMA1_ADJUSTMENT: u32 = 0x000b92c0;

fn sha256(input: &[u8]) -> [u8; 32] {
    let mut m = input.to_vec();
    let len = (m.len() as u64) * 8;
    m.push(128);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&len.to_be_bytes());
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    for block in m.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, c) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*c);
        }
        edge_expand_schedule(&mut w, 16);
        let working = edge_compress(h, &w, 0, false);
        for (s, v) in h.iter_mut().zip(working) {
            *s = s.wrapping_add(v);
        }
    }
    let mut o = [0; 32];
    let (chunks, _) = o.as_chunks_mut::<4>();
    for (c, v) in chunks.iter_mut().zip(h) {
        *c = v.to_be_bytes();
    }
    o
}

#[cfg(target_arch = "wasm32")]
mod guest {
    use super::Providers;
    use inkvault_plugin_sdk::tts as s;

    wit_bindgen::generate!({ world: "tts-provider-plugin", path: "wit" });
    use exports::inkvault::tts_provider::tts_provider as w;

    struct Adapter;

    impl w::Guest for Adapter {
        fn providers() -> Vec<w::ProviderInfo> {
            <Providers as s::TtsProvider>::providers()
                .into_iter()
                .map(|p| w::ProviderInfo {
                    id: p.id,
                    name: p.name,
                    default_voice_id: p.default_voice_id,
                    voices: p
                        .voices
                        .into_iter()
                        .map(|v| w::VoiceInfo {
                            id: v.id,
                            name: v.name,
                            language: v.language,
                        })
                        .collect(),
                    default_model: p.default_model,
                    models: p.models,
                    supports_language: p.supports_language,
                    supports_speed: p.supports_speed,
                    supports_style: p.supports_style,
                    requires_network: p.requires_network,
                })
                .collect()
        }

        fn prepare(
            id: String,
            i: w::SynthesisInput,
        ) -> Result<w::PreparedRequest, w::ProviderError> {
            let i = s::SynthesisInput {
                text: i.text,
                language: i.language,
                voice_id: i.voice_id,
                model: i.model,
                speed: i.speed,
                style: i.style,
            };
            <Providers as s::TtsProvider>::prepare(id, i)
                .map(plan)
                .map_err(err)
        }

        fn finish(
            id: String,
            c: w::Continuation,
            r: w::TransportResponse,
        ) -> Result<w::SynthesisOutput, w::ProviderError> {
            <Providers as s::TtsProvider>::finish(id, c.opaque, response(r))
                .map(output)
                .map_err(err)
        }
    }

    fn h(v: s::Header) -> w::Header {
        w::Header {
            name: v.name,
            value: v.value,
        }
    }

    fn m(v: s::WebSocketMessage) -> w::WebsocketMessage {
        w::WebsocketMessage {
            binary: v.binary,
            data: v.data,
        }
    }

    fn plan(v: s::PreparedRequest) -> w::PreparedRequest {
        let transport = match v.transport {
            s::TransportPlan::Local => w::TransportPlan::Local,
            s::TransportPlan::Http(p) => w::TransportPlan::Http(w::HttpPlan {
                origin_id: p.origin_id,
                method: p.method,
                path: p.path,
                headers: p.headers.into_iter().map(h).collect(),
                secret_headers: p
                    .secret_headers
                    .into_iter()
                    .map(|x| w::SecretHeader {
                        name: x.name,
                        secret_slot: x.secret_slot,
                        prefix: x.prefix,
                        suffix: x.suffix,
                    })
                    .collect(),
                body: p.body,
                max_response_bytes: p.max_response_bytes,
                timeout_ms: p.timeout_ms,
            }),
            s::TransportPlan::WebSocket(p) => w::TransportPlan::Websocket(w::WebsocketPlan {
                origin_id: p.origin_id,
                path: p.path,
                headers: p.headers.into_iter().map(h).collect(),
                messages: p.messages.into_iter().map(m).collect(),
                completion_marker: p.completion_marker,
                max_response_bytes: p.max_response_bytes,
                timeout_ms: p.timeout_ms,
            }),
        };
        w::PreparedRequest {
            transport,
            continuation: w::Continuation {
                opaque: v.continuation,
            },
        }
    }

    fn response(v: w::TransportResponse) -> s::TransportResponse {
        match v {
            w::TransportResponse::Local => s::TransportResponse::Local,
            w::TransportResponse::Http(p) => s::TransportResponse::Http(s::HttpResponse {
                status: p.status,
                headers: p
                    .headers
                    .into_iter()
                    .map(|x| s::Header {
                        name: x.name,
                        value: x.value,
                    })
                    .collect(),
                body: p.body,
            }),
            w::TransportResponse::Websocket(p) => {
                s::TransportResponse::WebSocket(s::WebSocketResponse {
                    messages: p
                        .messages
                        .into_iter()
                        .map(|x| s::WebSocketMessage {
                            binary: x.binary,
                            data: x.data,
                        })
                        .collect(),
                })
            }
        }
    }

    fn output(v: s::SynthesisOutput) -> w::SynthesisOutput {
        w::SynthesisOutput {
            format: match v.format {
                s::AudioFormat::PcmS16Le => w::AudioFormat::PcmS16le,
                s::AudioFormat::Wav => w::AudioFormat::Wav,
                s::AudioFormat::Mp3 => w::AudioFormat::Mp3,
            },
            pcm: v.pcm.map(|p| w::PcmInfo {
                sample_rate_hz: p.sample_rate_hz,
                channels: p.channels,
            }),
            audio: v.audio,
        }
    }

    fn err(v: s::ProviderError) -> w::ProviderError {
        match v {
            s::ProviderError::InvalidConfig(x) => w::ProviderError::InvalidConfig(x),
            s::ProviderError::Unsupported(x) => w::ProviderError::Unsupported(x),
            s::ProviderError::Remote(x) => w::ProviderError::Remote(x),
            s::ProviderError::InvalidResponse(x) => w::ProviderError::InvalidResponse(x),
            s::ProviderError::OutputLimit => w::ProviderError::OutputLimit,
            s::ProviderError::Failed(x) => w::ProviderError::Failed(x),
        }
    }

    export!(Adapter);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_is_wav() {
        let i = SynthesisInput {
            text: "hello".into(),
            language: None,
            voice_id: "test-tone".into(),
            model: "fixture-v1".into(),
            speed: None,
            style: None,
        };
        let p = <Providers as TtsProvider>::prepare("mock".into(), i).unwrap();
        let o = <Providers as TtsProvider>::finish(
            "mock".into(),
            p.continuation,
            TransportResponse::Local,
        )
        .unwrap();
        assert_eq!(&o.audio[..4], b"RIFF");
    }

    #[test]
    fn local_openai_prepare_keeps_one_bounded_budget_for_both_engines() {
        // Both local engines are equally slow on legacy GPUs, so the wall-clock budget and the
        // local extension set must not depend on which of them is selected. The budget itself is
        // deliberately bounded: a stalled local request and a slow one look identical client-side,
        // so a long ceiling only hides the stall (ADR-0037).
        for model in ["voxcpm2", "omnivoice"] {
            let input = SynthesisInput {
                text: "Первая строка  \nВторая строка\n\nТретий абзац".into(),
                language: None,
                voice_id: "chernyak".into(),
                model: model.into(),
                speed: None,
                style: Some("Professional narrator".into()),
            };
            let prepared = <Providers as TtsProvider>::prepare("loopback-openai".into(), input)
                .unwrap_or_else(|error| panic!("prepare {model} request: {error:?}"));
            let TransportPlan::Http(plan) = prepared.transport else {
                panic!("local OpenAI-compatible provider must use HTTP");
            };
            assert_eq!(plan.timeout_ms, LOCAL_TTS_TIMEOUT_MS);
            assert_eq!(plan.timeout_ms, 180_000);
            let body = String::from_utf8(plan.body).expect("JSON body");
            assert!(body.contains("\"language\":\"ru\""));
            // Only VoxCPM2 needs a client anchor: its loopback seed is random by default, while
            // OmniVoice keeps the reviewed seed pinned in `voices.toml`.
            assert_eq!(
                body.contains("\"seed\":"),
                model == "voxcpm2",
                "{model} body: {body}"
            );
            assert!(body.contains(&format!("\"model\":\"{model}\"")));
            assert!(!body.contains("Первая строка.  "));
            // Trailing horizontal whitespace is a Markdown hard break, not a sentence boundary: it
            // is trimmed and the plugin adds no punctuation of its own, because the host owns the
            // sentence-final marks.
            assert!(body.contains("Первая строка\\nВторая строка\\n\\nТретий абзац"));
        }
    }

    #[test]
    fn voxcpm2_keeps_the_natural_language_style_instruction() {
        let prepared = openai_prepare(
            SynthesisInput {
                text: "Привет".into(),
                language: Some("ru".into()),
                voice_id: "chernyak".into(),
                model: "voxcpm2".into(),
                speed: None,
                style: Some("Professional narrator".into()),
            },
            "loopback",
            "loopback-api-key",
            LOCAL_TTS_TIMEOUT_MS,
        )
        .expect("prepare VoxCPM2 request");
        let TransportPlan::Http(plan) = prepared.transport else {
            panic!("loopback provider must use HTTP");
        };
        let body = String::from_utf8(plan.body).expect("JSON body");
        assert!(body.contains("\"instructions\":\"Professional narrator\""));
    }

    #[test]
    fn omnivoice_drops_prose_style_but_forwards_a_valid_design_instruction() {
        let prose = openai_prepare(
            SynthesisInput {
                text: "Привет".into(),
                language: Some("ru".into()),
                voice_id: "chernyak".into(),
                model: "omnivoice".into(),
                speed: None,
                style: Some("Calm warm narration. Keep the delivery measured and even.".into()),
            },
            "loopback",
            "loopback-api-key",
            LOCAL_TTS_TIMEOUT_MS,
        )
        .expect("prepare OmniVoice request");
        let TransportPlan::Http(plan) = prose.transport else {
            panic!("loopback provider must use HTTP");
        };
        let body = String::from_utf8(plan.body).expect("JSON body");
        // OmniVoice validates `instruct` against a closed tag set and answers 400 for anything else,
        // so a prose Reading Style must be omitted rather than forwarded.
        assert!(!body.contains("\"instructions\":"), "body: {body}");
        assert!(body.contains("\"language\":\"ru\""));
        // No seed: the reviewed OmniVoice profile owns the stochastic anchor.
        assert!(!body.contains("\"seed\":"), "body: {body}");

        let designed = openai_prepare(
            SynthesisInput {
                text: "Привет".into(),
                language: Some("ru".into()),
                voice_id: "chernyak".into(),
                model: "omnivoice".into(),
                speed: None,
                style: Some("male, low pitch".into()),
            },
            "loopback",
            "loopback-api-key",
            LOCAL_TTS_TIMEOUT_MS,
        )
        .expect("prepare OmniVoice design request");
        let TransportPlan::Http(plan) = designed.transport else {
            panic!("loopback provider must use HTTP");
        };
        let body = String::from_utf8(plan.body).expect("JSON body");
        assert!(body.contains("\"instructions\":\"male, low pitch\""));
    }

    #[test]
    fn omnivoice_instruct_accepts_only_the_documented_tag_vocabulary() {
        assert_eq!(
            omnivoice_instruct("male, low pitch"),
            Some("male, low pitch")
        );
        assert_eq!(omnivoice_instruct("  Whisper  "), Some("Whisper"));
        assert_eq!(
            omnivoice_instruct("ELDERLY,MIDDLE-AGED"),
            Some("ELDERLY,MIDDLE-AGED")
        );
        // Prose, unknown tags and empty values must never reach the engine.
        for value in [
            "",
            "   ",
            "Professional narrator",
            "male, sultry",
            "говорит медленно, шёпотом",
        ] {
            assert_eq!(omnivoice_instruct(value), None, "value: {value:?}");
        }
    }

    #[test]
    fn loopback_defaults_to_omnivoice_and_still_offers_voxcpm2() {
        let provider = <Providers as TtsProvider>::providers()
            .into_iter()
            .find(|provider| provider.id == "loopback-openai")
            .expect("loopback-openai provider is declared");
        assert_eq!(provider.default_model, "omnivoice");
        assert!(provider.models.iter().any(|model| model == "omnivoice"));
        assert!(provider.models.iter().any(|model| model == "voxcpm2"));
        // The reference-clone voice is shared by both local engines and stays the default.
        assert_eq!(provider.default_voice_id, "chernyak");
        assert!(provider.voices.iter().any(|voice| voice.id == "chernyak"));
    }

    #[test]
    fn local_request_extensions_are_limited_to_known_loopback_engines() {
        for model in ["omnivoice", "OmniVoice", "voxcpm2", "VoxCPM2"] {
            assert!(
                accepts_local_request_extensions(model),
                "{model} must receive local extensions"
            );
        }
        for model in [
            "kokoro",
            "qwen3-tts",
            "higgs-audio",
            "local-tts",
            "gpt-4o-mini-tts",
            "",
        ] {
            assert!(
                !accepts_local_request_extensions(model),
                "{model} must stay on the documented OpenAI schema"
            );
        }
    }

    #[test]
    fn loopback_engines_keep_distinct_stable_seed_anchors() {
        let input = SynthesisInput {
            text: "Первый кусок".into(),
            language: Some("ru".into()),
            voice_id: "chernyak".into(),
            model: "omnivoice".into(),
            speed: Some(1.0),
            style: Some("Professional narrator".into()),
        };
        let omnivoice = loopback_continuity_seed(&input, Some("ru"));
        let mut voxcpm2 = input.clone();
        voxcpm2.model = "voxcpm2".into();
        let voxcpm2 = loopback_continuity_seed(&voxcpm2, Some("ru"));
        assert_ne!(omnivoice, voxcpm2);
        assert_ne!(omnivoice, 0);
        assert_ne!(voxcpm2, 0);
    }

    #[test]
    fn only_voxcpm2_invents_a_client_seed_anchor() {
        let prepare = |model: &str| {
            let prepared = openai_prepare(
                SynthesisInput {
                    text: "Первый кусок".into(),
                    language: Some("ru".into()),
                    voice_id: "chernyak".into(),
                    model: model.into(),
                    speed: None,
                    style: None,
                },
                "loopback",
                "loopback-api-key",
                LOCAL_TTS_TIMEOUT_MS,
            )
            .expect("prepare loopback request");
            let TransportPlan::Http(plan) = prepared.transport else {
                panic!("loopback provider must use HTTP");
            };
            String::from_utf8(plan.body).expect("JSON body")
        };

        // VoxCPM2's loopback seed defaults to random, so InkVault supplies the anchor that keeps
        // independently planned chunks on one stochastic draw.
        let voxcpm2 = prepare("voxcpm2");
        assert!(voxcpm2.contains("\"seed\":"), "body: {voxcpm2}");
        assert!(voxcpm2.contains("\"language\":\"ru\""), "body: {voxcpm2}");

        // OmniVoice profiles are reviewed at a fixed seed, and `position_temperature > 0` makes that
        // seed part of the voice, so the client must not replace the approved anchor with its own.
        let omnivoice = prepare("omnivoice");
        assert!(!omnivoice.contains("\"seed\":"), "body: {omnivoice}");
        assert!(
            omnivoice.contains("\"language\":\"ru\""),
            "body: {omnivoice}"
        );
    }

    #[test]
    fn transport_normalisation_never_invents_punctuation() {
        // The host owns the sentence-final marks and the paragraph gaps, so the plugin must pass the
        // text through unchanged apart from the line-ending convention. It used to append a full
        // stop after any line that was followed by a blank line -- a second, differently-shaped
        // authority for the same decision, applied to this provider only.
        assert_eq!(
            normalize_transport_text("One  \nTwo!\n\nThree:\n\nFour\nFive"),
            "One\nTwo!\n\nThree:\n\nFour\nFive"
        );
        assert_eq!(
            normalize_transport_text("Quoted »\n\nNext"),
            "Quoted »\n\nNext"
        );
        assert_eq!(normalize_transport_text("a\r\nb\rc"), "a\nb\nc");
        assert_eq!(normalize_transport_text("a\n\n\n\nb"), "a\n\nb");
        assert_eq!(normalize_transport_text(""), "");
        assert_eq!(
            normalize_transport_text("Trailing newline\n"),
            "Trailing newline\n"
        );
    }

    #[test]
    fn loopback_seed_is_stable_across_text_chunks_but_changes_with_style() {
        let mut input = SynthesisInput {
            text: "Первый кусок".into(),
            language: Some("ru".into()),
            voice_id: "chernyak".into(),
            model: "voxcpm2".into(),
            speed: Some(1.0),
            style: Some("Professional narrator".into()),
        };
        let first = loopback_continuity_seed(&input, Some("ru"));
        input.text = "Совсем другой кусок".into();
        let second = loopback_continuity_seed(&input, Some("ru"));
        input.style = Some("Calm warm narration".into());
        let changed = loopback_continuity_seed(&input, Some("ru"));

        assert_eq!(first, second);
        assert_ne!(first, changed);
        assert_ne!(first, 0);
    }

    #[test]
    fn public_openai_request_keeps_standard_schema_without_local_extensions() {
        let prepared = openai_prepare(
            SynthesisInput {
                text: "Hello".into(),
                language: Some("en-US".into()),
                voice_id: "coral".into(),
                model: "gpt-4o-mini-tts".into(),
                speed: Some(1.0),
                style: Some("Warm narrator".into()),
            },
            "openai",
            "openai-api-key",
            DEFAULT_TIMEOUT_MS,
        )
        .expect("prepare OpenAI request");
        let TransportPlan::Http(plan) = prepared.transport else {
            panic!("OpenAI must use HTTP");
        };
        let body = String::from_utf8(plan.body).expect("JSON body");
        assert!(body.contains("\"instructions\":\"Warm narrator\""));
        assert!(!body.contains("\"language\":"));
        assert!(!body.contains("\"seed\":"));
    }

    #[test]
    fn non_voxcpm_loopback_request_keeps_generic_openai_compatible_schema() {
        let prepared = openai_prepare(
            SynthesisInput {
                text: "Привет".into(),
                language: Some("ru".into()),
                voice_id: "af_heart".into(),
                model: "kokoro".into(),
                speed: Some(1.0),
                style: Some("Warm narrator".into()),
            },
            "loopback",
            "local-tts-api-key",
            LOCAL_TTS_TIMEOUT_MS,
        )
        .expect("prepare generic local OpenAI-compatible request");
        let TransportPlan::Http(plan) = prepared.transport else {
            panic!("loopback provider must use HTTP");
        };
        let body = String::from_utf8(plan.body).expect("JSON body");
        assert!(body.contains("\"instructions\":\"Warm narrator\""));
        assert!(!body.contains("\"language\":"));
        assert!(!body.contains("\"seed\":"));
    }

    #[test]
    fn gemini_prepare_uses_interactions_audio_schema() {
        let input = SynthesisInput {
            text: "Hello".into(),
            language: Some("en-US".into()),
            voice_id: "Kore".into(),
            model: "gemini-3.1-flash-tts-preview".into(),
            speed: None,
            style: Some("Warm narrator".into()),
        };
        let prepared = gemini_prepare(input).expect("prepare Gemini request");
        let TransportPlan::Http(plan) = prepared.transport else {
            panic!("Gemini must use HTTP");
        };
        let body = String::from_utf8(plan.body).expect("JSON body");
        assert_eq!(plan.path, "/v1beta/interactions");
        assert!(body.contains("\"response_format\":{\"type\":\"audio\"}"));
        assert!(body.contains("\"generation_config\":{\"speech_config\":[{\"voice\":\"Kore\"}]}"));
        assert!(!body.contains("\"response_format\":{\"speech_config\""));
    }

    #[test]
    fn gemini_audio_data_is_scoped_to_output_audio() {
        let json = r#"{"data":"wrong","output_audio":{"data":"AQID"}}"#;
        assert_eq!(gemini_audio_data(json), Some("AQID"));
    }

    #[test]
    fn edge_voice_infers_ssml_language_when_host_does_not_supply_one() {
        let prepared = edge_prepare(SynthesisInput {
            text: "Привет".into(),
            language: None,
            voice_id: "ru-RU-SvetlanaNeural".into(),
            model: "edge-read-aloud".into(),
            speed: Some(1.0),
            style: None,
        })
        .expect("prepare Edge request");
        let TransportPlan::WebSocket(plan) = prepared.transport else {
            panic!("expected websocket");
        };
        let ssml = String::from_utf8(plan.messages[1].data.clone()).expect("utf8");
        assert!(ssml.contains("xml:lang='ru-RU'"));
    }

    #[test]
    fn edge_calendar_conversion_matches_unix_epoch() {
        assert_eq!(civil_from_unix_days(0), (1970, 1, 1));
        assert_eq!(civil_from_unix_days(20_000), (2024, 10, 4));
    }

    #[test]
    fn sha_vector() {
        assert_eq!(
            sha256(b"abc")
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    /// The v2 token for fixed seconds, produced by `edge_tts` 7.3.1's own
    /// `drm.generate_sec_ms_gec_v2` — the implementation this plugin is a port of.
    ///
    /// These vectors are the whole safety net for the port. `edge_gec_at` is a transcription of a
    /// deliberately non-standard digest (a bespoke seed state, two schedule tweaks, a replaced round
    /// constant and a forged padding length), so "it looks like SHA-256" proves nothing; a single
    /// wrong constant still produces 64 plausible-looking hex characters. The endpoint answers 403
    /// to a wrong token, so the only honest way to know the port is right is to compare against the
    /// library the endpoint is known to accept.
    #[test]
    fn edge_token_matches_the_reference_implementation() {
        for (unix_seconds, expected) in [
            (
                0,
                "52BC7A17B50DFEC9-28C4394775C8751CD2F6859C030C06DB1489ACAB3B3A7651831FC26895177ED6",
            ),
            (
                1_000_000_000,
                "5E9153719FADA922-14D2A75113EC5862E17303287DCDB197E3A671DF9FCC53C100D6B27928384B98",
            ),
            (
                1_760_000_000,
                "6D50DDDB91812C33-DD68EFB01898B0750C9797D51A5FF93471DFDAE6888A1039D532CBDCCE54545D",
            ),
            (
                1_760_000_299,
                "BAF4076F572BFE4E-2D6FBE5C0E24F56622EB94F37395F2D153C6C0C451DAAE2249A459BB3AFAD62C",
            ),
            (
                1_760_000_300,
                "BAF4076F572BFE4E-2D6FBE5C0E24F56622EB94F37395F2D153C6C0C451DAAE2249A459BB3AFAD62C",
            ),
            (
                4_102_444_800,
                "DD230DB44FEE2FD7-DA0D4FA797866E36C992FABB81DD2F9DB37EB74D675D63228277003DCD3F9F8C",
            ),
        ] {
            assert_eq!(
                edge_gec_at(unix_seconds),
                expected,
                "token at {unix_seconds}"
            );
        }
    }

    /// The salt is floored to a five-minute boundary, so the token is constant across a bucket and
    /// different on either side of it.
    ///
    /// A test that pinned one instant would still pass with the floor deleted — the answer would be
    /// a *different* wrong token. The three assertions together are what make the floor observable.
    #[test]
    fn edge_token_is_constant_inside_a_five_minute_bucket() {
        // A bucket starts on a multiple of 300 unix seconds, because the Windows-epoch offset the
        // ticks are measured from (11_644_473_600) is itself a multiple of 300.
        let bucket = 1_760_000_400;
        assert_eq!(bucket % 300, 0, "the test must start on a bucket boundary");
        assert_eq!(edge_gec_at(bucket), edge_gec_at(bucket + 299));
        assert_eq!(edge_gec_at(bucket + 300), edge_gec_at(bucket + 599));
        assert_ne!(
            edge_gec_at(bucket),
            edge_gec_at(bucket + 300),
            "the bucket edge must move the token"
        );
    }

    /// The URL asks for token generation 2 with the version the endpoint expects, and carries a
    /// well-formed `<16 hex>-<64 hex>` token.
    ///
    /// The `!contains("=1-")` line is the regression guard for the exact defect this iteration
    /// exists to fix.
    #[test]
    fn edge_request_declares_the_v2_token_version() {
        let prepared = edge_prepare(SynthesisInput {
            text: "Привет".into(),
            language: None,
            voice_id: "ru-RU-SvetlanaNeural".into(),
            model: "edge-read-aloud".into(),
            speed: Some(1.0),
            style: None,
        })
        .expect("prepare Edge request");
        let TransportPlan::WebSocket(plan) = prepared.transport else {
            panic!("expected websocket");
        };
        assert!(
            plan.path.contains("Sec-MS-GEC-Version=2-143.0.3650.75"),
            "path: {}",
            plan.path
        );
        assert!(
            !plan.path.contains("Sec-MS-GEC-Version=1-"),
            "path: {}",
            plan.path
        );
        let token = plan
            .path
            .split("Sec-MS-GEC=")
            .nth(1)
            .and_then(|rest| rest.split('&').next())
            .expect("the path carries a Sec-MS-GEC value");
        let (cs64, digest) = token.split_once('-').expect("token carries both halves");
        assert_eq!(cs64.len(), 16, "cs64 half of {token}");
        assert_eq!(digest.len(), 64, "digest half of {token}");
        assert!(
            token
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() || byte == b'-'),
            "token is not upper-case hex: {token}"
        );
    }
}
