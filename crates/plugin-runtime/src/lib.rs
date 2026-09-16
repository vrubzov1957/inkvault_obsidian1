use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};
use thiserror::Error;
use wasmtime::component::{Component, Linker, ResourceTable};
use wasmtime::{Config, Engine, Store, StoreLimits, StoreLimitsBuilder, Trap};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

mod document_transform_bindings {
    wasmtime::component::bindgen!({
        world: "document-transform-plugin",
        path: "../../wit/document-transform.wit",
    });
}

mod tts_provider_bindings {
    wasmtime::component::bindgen!({
        world: "tts-provider-plugin",
        path: "../../wit/tts-provider.wit",
    });
}

pub const DOCUMENT_TRANSFORM_API: &str = "inkvault:document-transform@0.1.0";
pub const TTS_PROVIDER_API: &str = "inkvault:tts-provider@0.1.0";
pub const MAX_INPUT_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_EDIT_COUNT: usize = 50_000;
pub const MAX_TOTAL_REPLACEMENT_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_SINGLE_REPLACEMENT_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_SUMMARY_BYTES: usize = 4 * 1024;
pub const MAX_WARNINGS: usize = 64;
pub const MAX_WARNING_CODE_BYTES: usize = 128;
pub const MAX_WARNING_MESSAGE_BYTES: usize = 2 * 1024;
pub const MAX_COMMAND_ID_BYTES: usize = 256;
pub const DEFAULT_MEMORY_LIMIT_BYTES: usize = 128 * 1024 * 1024;
pub const DEFAULT_FUEL: u64 = 150_000_000;
pub const DEFAULT_HOSTCALL_FUEL: usize = 20 * 1024 * 1024;
pub const MAX_TTS_TEXT_BYTES: usize = 8 * 1024;
pub const MAX_TTS_PROVIDERS: usize = 32;
pub const MAX_TTS_VOICES: usize = 256;
pub const MAX_TTS_MODELS: usize = 128;
pub const MAX_TTS_HEADERS: usize = 32;
pub const MAX_TTS_HEADER_BYTES: usize = 8 * 1024;
pub const MAX_TTS_REQUEST_BYTES: usize = 1024 * 1024;
pub const MAX_TTS_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_TTS_CONTINUATION_BYTES: usize = 64 * 1024;
/// HTTP synthesis may legitimately take many minutes on a user-owned legacy GPU. It remains
/// cancellable at the host transport boundary, so a long wall-clock allowance does not make
/// Stop/seek wait for the full timeout.
pub const MAX_TTS_HTTP_TIMEOUT_MS: u32 = 30 * 60 * 1_000;
/// WebSocket transport is still handled by a bounded receiver thread rather than the cancellable
/// curl path, so keep its previous three-minute ceiling.
pub const MAX_TTS_WEBSOCKET_TIMEOUT_MS: u32 = 180_000;
pub const MAX_TTS_WEBSOCKET_MESSAGES: usize = 8 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RuntimeEngine {
    #[default]
    Pulley,
    NativeCranelift,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    Crlf,
}

#[derive(Clone, Debug)]
pub struct TransformInput {
    pub command_id: String,
    pub source: String,
    pub preferred_line_ending: LineEnding,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuestTextEdit {
    pub start_byte: u64,
    pub end_byte: u64,
    pub replacement: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuestWarning {
    pub code: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformOutput {
    pub edits: Vec<GuestTextEdit>,
    pub summary: String,
    pub warnings: Vec<GuestWarning>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TtsAudioFormat {
    PcmS16Le,
    Wav,
    Mp3,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsVoiceInfo {
    pub id: String,
    pub name: String,
    pub language: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsProviderInfo {
    pub id: String,
    pub name: String,
    pub default_voice_id: String,
    pub voices: Vec<TtsVoiceInfo>,
    pub default_model: String,
    pub models: Vec<String>,
    pub supports_language: bool,
    pub supports_speed: bool,
    pub supports_style: bool,
    pub requires_network: bool,
}

#[derive(Clone, Debug)]
pub struct TtsSynthesisInput {
    pub text: String,
    pub language: Option<String>,
    pub voice_id: String,
    pub model: String,
    pub speed: Option<f32>,
    pub style: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsHeader {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsSecretHeader {
    pub name: String,
    pub secret_slot: String,
    pub prefix: String,
    pub suffix: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsHttpPlan {
    pub origin_id: String,
    pub method: String,
    pub path: String,
    pub headers: Vec<TtsHeader>,
    pub secret_headers: Vec<TtsSecretHeader>,
    pub body: Vec<u8>,
    pub max_response_bytes: u32,
    pub timeout_ms: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsWebsocketMessage {
    pub binary: bool,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsWebsocketPlan {
    pub origin_id: String,
    pub path: String,
    pub headers: Vec<TtsHeader>,
    pub messages: Vec<TtsWebsocketMessage>,
    pub completion_marker: Option<String>,
    pub max_response_bytes: u32,
    pub timeout_ms: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TtsTransportPlan {
    Local,
    Http(TtsHttpPlan),
    Websocket(TtsWebsocketPlan),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsPreparedRequest {
    pub transport: TtsTransportPlan,
    pub continuation: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsHttpResponse {
    pub status: u16,
    pub headers: Vec<TtsHeader>,
    pub body: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsWebsocketResponse {
    pub messages: Vec<TtsWebsocketMessage>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TtsTransportResponse {
    Local,
    Http(TtsHttpResponse),
    Websocket(TtsWebsocketResponse),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TtsPcmInfo {
    pub sample_rate_hz: u32,
    pub channels: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsSynthesisOutput {
    pub format: TtsAudioFormat,
    pub pcm: Option<TtsPcmInfo>,
    pub audio: Vec<u8>,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum GuestTransformError {
    #[error("unsupported command: {0}")]
    UnsupportedCommand(String),
    #[error("unsupported input: {0}")]
    UnsupportedInput(String),
    #[error("plugin policy limit: {0}")]
    PolicyLimit(String),
    #[error("plugin failed: {0}")]
    Failed(String),
}

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("runtime configuration failed: {0}")]
    Configuration(String),
    #[error("component could not be loaded: {0}")]
    ComponentLoad(String),
    #[error("component could not be linked or instantiated: {0}")]
    Instantiate(String),
    #[error("plugin execution queue is busy: {0}")]
    Busy(String),
    #[error("plugin execution exhausted its compute budget")]
    TimedOut,
    #[error("plugin execution exceeded its memory budget")]
    MemoryLimit,
    #[error("component trapped while running: {0}")]
    Trapped(String),
    #[error(transparent)]
    Guest(#[from] GuestTransformError),
    #[error("TTS provider rejected the request: {0}")]
    GuestTts(String),
    #[error("unsupported plugin API `{0}`")]
    UnsupportedApi(String),
    #[error("plugin input exceeds policy: {0}")]
    InputPolicy(String),
    #[error("plugin output exceeds policy: {0}")]
    OutputPolicy(String),
}

struct HostState {
    wasi: WasiCtx,
    table: ResourceTable,
    limits: StoreLimits,
}

impl WasiView for HostState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

#[derive(Clone)]
struct CachedComponent {
    component: Component,
    modified: Option<SystemTime>,
    len: u64,
}

#[derive(Clone)]
pub struct PluginRuntimeFactory {
    engine: Engine,
}

impl PluginRuntimeFactory {
    pub fn new(engine_kind: RuntimeEngine) -> Result<Self, RuntimeError> {
        Ok(Self {
            engine: PluginRuntime::engine_for(engine_kind)?,
        })
    }

    pub fn create(&self) -> Result<PluginRuntime, RuntimeError> {
        PluginRuntime::from_engine(self.engine.clone())
    }
}

pub struct PluginRuntime {
    engine: Engine,
    linker: Linker<HostState>,
    components: HashMap<PathBuf, CachedComponent>,
    memory_limit_bytes: usize,
    fuel: u64,
}

impl PluginRuntime {
    pub fn new(engine_kind: RuntimeEngine) -> Result<Self, RuntimeError> {
        Self::from_engine(Self::engine_for(engine_kind)?)
    }

    /// Builds the immutable Wasmtime engine separately from a runtime lane so several plugin
    /// lanes can share compiled-engine configuration without sharing mutable guest state.
    pub fn engine_for(engine_kind: RuntimeEngine) -> Result<Engine, RuntimeError> {
        let mut config = Config::new();
        config.consume_fuel(true);
        if engine_kind == RuntimeEngine::Pulley {
            let pulley_target = if cfg!(target_pointer_width = "64") {
                "pulley64"
            } else {
                "pulley32"
            };
            config
                .target(pulley_target)
                .map_err(|error| RuntimeError::Configuration(error.to_string()))?;
        }
        Engine::new(&config).map_err(|error| RuntimeError::Configuration(error.to_string()))
    }

    pub fn from_engine(engine: Engine) -> Result<Self, RuntimeError> {
        let mut linker = Linker::<HostState>::new(&engine);
        wasmtime_wasi::p2::add_to_linker_sync(&mut linker)
            .map_err(|error| RuntimeError::Configuration(error.to_string()))?;
        Ok(Self {
            engine,
            linker,
            components: HashMap::new(),
            memory_limit_bytes: DEFAULT_MEMORY_LIMIT_BYTES,
            fuel: DEFAULT_FUEL,
        })
    }

    #[must_use]
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Validate that a component can be linked and instantiated against the exact v0.1 world.
    ///
    /// This is used before a locally installed plugin is enabled, so a manifest plus WebAssembly
    /// magic bytes can never make an incompatible component appear as an active command.
    pub fn validate_component(&mut self, component_path: &Path) -> Result<(), RuntimeError> {
        self.validate_component_for_api(component_path, DOCUMENT_TRANSFORM_API)
    }

    /// Instantiate a component against the exact public WIT world selected by its manifest API.
    /// Each public profile has its own generated bindings module so adding a future world cannot
    /// accidentally collide with generated `exports`/world names from an existing profile.
    pub fn validate_component_for_api(
        &mut self,
        component_path: &Path,
        api: &str,
    ) -> Result<(), RuntimeError> {
        match api {
            DOCUMENT_TRANSFORM_API => {
                let component = self.load_component(component_path)?;
                let mut store = self.new_store()?;
                document_transform_bindings::DocumentTransformPlugin::instantiate(
                    &mut store,
                    &component,
                    &self.linker,
                )
                .map_err(|error| RuntimeError::Instantiate(error.to_string()))?;
                Ok(())
            }
            TTS_PROVIDER_API => self.tts_providers(component_path).map(|_| ()),
            other => Err(RuntimeError::UnsupportedApi(other.to_owned())),
        }
    }

    /// Compile and cache an installed component on the long-lived execution runtime.
    ///
    /// The settings flow validates components before enabling them, but that validation uses a
    /// short-lived runtime. Warming the worker runtime separately keeps first command execution
    /// off the component-compilation path without weakening enable-time validation.
    pub fn preload_component(&mut self, component_path: &Path) -> Result<(), RuntimeError> {
        self.load_component(component_path).map(|_| ())
    }

    pub fn execute(
        &mut self,
        component_path: &Path,
        input: TransformInput,
    ) -> Result<TransformOutput, RuntimeError> {
        validate_input(&input)?;
        let component = self.load_component(component_path)?;
        let mut store = self.new_store()?;

        let bindings = document_transform_bindings::DocumentTransformPlugin::instantiate(
            &mut store,
            &component,
            &self.linker,
        )
        .map_err(|error| RuntimeError::Instantiate(error.to_string()))?;
        let input = document_transform_bindings::exports::inkvault::document_transform::document_transform::TransformInput {
            command_id: input.command_id,
            source: input.source,
            preferred_line_ending: match input.preferred_line_ending {
                LineEnding::Lf => {
                    document_transform_bindings::exports::inkvault::document_transform::document_transform::LineEnding::Lf
                }
                LineEnding::Crlf => {
                    document_transform_bindings::exports::inkvault::document_transform::document_transform::LineEnding::Crlf
                }
            },
        };
        let result = bindings
            .inkvault_document_transform_document_transform()
            .call_run(&mut store, &input)
            .map_err(classify_guest_call_error)?;
        let output = match result {
            Ok(output) => output,
            Err(error) => {
                use document_transform_bindings::exports::inkvault::document_transform::document_transform::TransformError;
                return Err(RuntimeError::Guest(match error {
                    TransformError::UnsupportedCommand(message) => {
                        GuestTransformError::UnsupportedCommand(message)
                    }
                    TransformError::UnsupportedInput(message) => {
                        GuestTransformError::UnsupportedInput(message)
                    }
                    TransformError::PolicyLimit(message) => {
                        GuestTransformError::PolicyLimit(message)
                    }
                    TransformError::Failed(message) => GuestTransformError::Failed(message),
                }));
            }
        };
        let output = TransformOutput {
            edits: output
                .edits
                .into_iter()
                .map(|edit| GuestTextEdit {
                    start_byte: edit.start_byte,
                    end_byte: edit.end_byte,
                    replacement: edit.replacement,
                })
                .collect(),
            summary: output.summary,
            warnings: output
                .warnings
                .into_iter()
                .map(|warning| GuestWarning {
                    code: warning.code,
                    message: warning.message,
                })
                .collect(),
        };
        validate_output(&output)?;
        Ok(output)
    }

    pub fn tts_providers(
        &mut self,
        component_path: &Path,
    ) -> Result<Vec<TtsProviderInfo>, RuntimeError> {
        let component = self.load_component(component_path)?;
        let mut store = self.new_store()?;
        let bindings = tts_provider_bindings::TtsProviderPlugin::instantiate(
            &mut store,
            &component,
            &self.linker,
        )
        .map_err(|error| RuntimeError::Instantiate(error.to_string()))?;
        let providers = bindings
            .inkvault_tts_provider_tts_provider()
            .call_providers(&mut store)
            .map_err(classify_guest_call_error)?;
        if providers.len() > MAX_TTS_PROVIDERS {
            return Err(RuntimeError::OutputPolicy("too many TTS providers".into()));
        }
        let providers = providers
            .into_iter()
            .map(|provider| TtsProviderInfo {
                id: provider.id,
                name: provider.name,
                default_voice_id: provider.default_voice_id,
                voices: provider
                    .voices
                    .into_iter()
                    .map(|voice| TtsVoiceInfo {
                        id: voice.id,
                        name: voice.name,
                        language: voice.language,
                    })
                    .collect(),
                default_model: provider.default_model,
                models: provider.models,
                supports_language: provider.supports_language,
                supports_speed: provider.supports_speed,
                supports_style: provider.supports_style,
                requires_network: provider.requires_network,
            })
            .collect::<Vec<_>>();
        validate_tts_provider_info(&providers)?;
        Ok(providers)
    }

    pub fn tts_prepare(
        &mut self,
        component_path: &Path,
        provider_id: &str,
        input: TtsSynthesisInput,
    ) -> Result<TtsPreparedRequest, RuntimeError> {
        use tts_provider_bindings::exports::inkvault::tts_provider::tts_provider as wit;
        validate_tts_synthesis_input(provider_id, &input)?;
        let component = self.load_component(component_path)?;
        let mut store = self.new_store()?;
        let bindings = tts_provider_bindings::TtsProviderPlugin::instantiate(
            &mut store,
            &component,
            &self.linker,
        )
        .map_err(|error| RuntimeError::Instantiate(error.to_string()))?;
        let input = wit::SynthesisInput {
            text: input.text,
            language: input.language,
            voice_id: input.voice_id,
            model: input.model,
            speed: input.speed,
            style: input.style,
        };
        let result = bindings
            .inkvault_tts_provider_tts_provider()
            .call_prepare(&mut store, provider_id, &input)
            .map_err(classify_guest_call_error)?;
        let prepared = result.map_err(map_tts_guest_error)?;
        let transport = match prepared.transport {
            wit::TransportPlan::Local => TtsTransportPlan::Local,
            wit::TransportPlan::Http(plan) => TtsTransportPlan::Http(TtsHttpPlan {
                origin_id: plan.origin_id,
                method: plan.method,
                path: plan.path,
                headers: plan
                    .headers
                    .into_iter()
                    .map(|header| TtsHeader {
                        name: header.name,
                        value: header.value,
                    })
                    .collect(),
                secret_headers: plan
                    .secret_headers
                    .into_iter()
                    .map(|header| TtsSecretHeader {
                        name: header.name,
                        secret_slot: header.secret_slot,
                        prefix: header.prefix,
                        suffix: header.suffix,
                    })
                    .collect(),
                body: plan.body,
                max_response_bytes: plan.max_response_bytes,
                timeout_ms: plan.timeout_ms,
            }),
            wit::TransportPlan::Websocket(plan) => TtsTransportPlan::Websocket(TtsWebsocketPlan {
                origin_id: plan.origin_id,
                path: plan.path,
                headers: plan
                    .headers
                    .into_iter()
                    .map(|header| TtsHeader {
                        name: header.name,
                        value: header.value,
                    })
                    .collect(),
                messages: plan
                    .messages
                    .into_iter()
                    .map(|message| TtsWebsocketMessage {
                        binary: message.binary,
                        data: message.data,
                    })
                    .collect(),
                completion_marker: plan.completion_marker,
                max_response_bytes: plan.max_response_bytes,
                timeout_ms: plan.timeout_ms,
            }),
        };
        let request = TtsPreparedRequest {
            transport,
            continuation: prepared.continuation.opaque,
        };
        validate_tts_prepared(&request)?;
        Ok(request)
    }

    pub fn tts_finish(
        &mut self,
        component_path: &Path,
        provider_id: &str,
        continuation: Vec<u8>,
        response: TtsTransportResponse,
    ) -> Result<TtsSynthesisOutput, RuntimeError> {
        use tts_provider_bindings::exports::inkvault::tts_provider::tts_provider as wit;
        if continuation.len() > MAX_TTS_CONTINUATION_BYTES {
            return Err(RuntimeError::InputPolicy(
                "TTS continuation is too large".into(),
            ));
        }
        validate_tts_transport_response(&response)?;
        let response = match response {
            TtsTransportResponse::Local => wit::TransportResponse::Local,
            TtsTransportResponse::Http(response) => {
                wit::TransportResponse::Http(wit::HttpResponse {
                    status: response.status,
                    headers: response
                        .headers
                        .into_iter()
                        .map(|header| wit::Header {
                            name: header.name,
                            value: header.value,
                        })
                        .collect(),
                    body: response.body,
                })
            }
            TtsTransportResponse::Websocket(response) => {
                wit::TransportResponse::Websocket(wit::WebsocketResponse {
                    messages: response
                        .messages
                        .into_iter()
                        .map(|message| wit::WebsocketMessage {
                            binary: message.binary,
                            data: message.data,
                        })
                        .collect(),
                })
            }
        };
        let component = self.load_component(component_path)?;
        let mut store = self.new_store()?;
        let bindings = tts_provider_bindings::TtsProviderPlugin::instantiate(
            &mut store,
            &component,
            &self.linker,
        )
        .map_err(|error| RuntimeError::Instantiate(error.to_string()))?;
        let result = bindings
            .inkvault_tts_provider_tts_provider()
            .call_finish(
                &mut store,
                provider_id,
                &wit::Continuation {
                    opaque: continuation,
                },
                &response,
            )
            .map_err(classify_guest_call_error)?;
        let output = result.map_err(map_tts_guest_error)?;
        let output = TtsSynthesisOutput {
            format: match output.format {
                wit::AudioFormat::PcmS16le => TtsAudioFormat::PcmS16Le,
                wit::AudioFormat::Wav => TtsAudioFormat::Wav,
                wit::AudioFormat::Mp3 => TtsAudioFormat::Mp3,
            },
            pcm: output.pcm.map(|pcm| TtsPcmInfo {
                sample_rate_hz: pcm.sample_rate_hz,
                channels: pcm.channels,
            }),
            audio: output.audio,
        };
        validate_tts_output(&output)?;
        Ok(output)
    }

    fn new_store(&self) -> Result<Store<HostState>, RuntimeError> {
        let limits = StoreLimitsBuilder::new()
            .memory_size(self.memory_limit_bytes)
            .instances(32)
            .tables(64)
            .memories(32)
            .trap_on_grow_failure(true)
            .build();
        // Intentionally empty WASI context: no inherited env, filesystem, stdin/stdout, or
        // process authority. TCP/UDP/name lookup are explicitly disabled as defense in depth.
        // Standard-library clocks/random remain host-provided WASIp2 APIs.
        let mut wasi_builder = WasiCtx::builder();
        wasi_builder
            .allow_tcp(false)
            .allow_udp(false)
            .allow_ip_name_lookup(false);
        let wasi = wasi_builder.build();
        let mut store = Store::new(
            &self.engine,
            HostState {
                wasi,
                table: ResourceTable::new(),
                limits,
            },
        );
        store.limiter(|state| &mut state.limits);
        store
            .set_fuel(self.fuel)
            .map_err(|error| RuntimeError::Configuration(error.to_string()))?;
        store.set_hostcall_fuel(DEFAULT_HOSTCALL_FUEL);
        Ok(store)
    }

    fn load_component(&mut self, path: &Path) -> Result<Component, RuntimeError> {
        let metadata =
            fs::metadata(path).map_err(|error| RuntimeError::ComponentLoad(error.to_string()))?;
        if !metadata.is_file() {
            return Err(RuntimeError::ComponentLoad(format!(
                "{} is not a regular file",
                path.display()
            )));
        }
        let modified = metadata.modified().ok();
        let key = path.to_path_buf();
        if let Some(cached) = self.components.get(&key)
            && cached.len == metadata.len()
            && cached.modified == modified
        {
            return Ok(cached.component.clone());
        }
        let component = Component::from_file(&self.engine, path)
            .map_err(|error| RuntimeError::ComponentLoad(error.to_string()))?;
        self.components.insert(
            key,
            CachedComponent {
                component: component.clone(),
                modified,
                len: metadata.len(),
            },
        );
        Ok(component)
    }
}

fn map_tts_guest_error(
    error: tts_provider_bindings::exports::inkvault::tts_provider::tts_provider::ProviderError,
) -> RuntimeError {
    use tts_provider_bindings::exports::inkvault::tts_provider::tts_provider::ProviderError;
    let message = match error {
        ProviderError::InvalidConfig(message) => format!("invalid configuration: {message}"),
        ProviderError::Unsupported(message) => format!("unsupported request: {message}"),
        ProviderError::Remote(message) => format!("remote provider: {message}"),
        ProviderError::InvalidResponse(message) => format!("invalid provider response: {message}"),
        ProviderError::OutputLimit => "provider output limit".to_owned(),
        ProviderError::Failed(message) => message,
    };
    RuntimeError::GuestTts(message)
}

fn validate_tts_provider_info(providers: &[TtsProviderInfo]) -> Result<(), RuntimeError> {
    let mut ids = std::collections::HashSet::new();
    for provider in providers {
        if provider.id.is_empty()
            || provider.id.len() > 128
            || provider.name.is_empty()
            || provider.name.len() > 160
        {
            return Err(RuntimeError::OutputPolicy(
                "invalid TTS provider metadata".into(),
            ));
        }
        if !ids.insert(provider.id.as_str()) {
            return Err(RuntimeError::OutputPolicy(
                "duplicate TTS provider id".into(),
            ));
        }
        if provider.voices.len() > MAX_TTS_VOICES || provider.models.len() > MAX_TTS_MODELS {
            return Err(RuntimeError::OutputPolicy(
                "TTS provider catalog exceeds policy".into(),
            ));
        }
        if provider
            .voices
            .iter()
            .any(|voice| voice.id.len() > 256 || voice.name.len() > 256)
            || provider.models.iter().any(|model| model.len() > 256)
        {
            return Err(RuntimeError::OutputPolicy(
                "TTS provider catalog text exceeds policy".into(),
            ));
        }
    }
    Ok(())
}

fn validate_tts_synthesis_input(
    provider_id: &str,
    input: &TtsSynthesisInput,
) -> Result<(), RuntimeError> {
    if provider_id.is_empty() || provider_id.len() > 128 {
        return Err(RuntimeError::InputPolicy("invalid TTS provider id".into()));
    }
    if input.text.is_empty() || input.text.len() > MAX_TTS_TEXT_BYTES {
        return Err(RuntimeError::InputPolicy(format!(
            "TTS text is {} bytes (max {MAX_TTS_TEXT_BYTES})",
            input.text.len()
        )));
    }
    if input.voice_id.len() > 256
        || input.model.len() > 256
        || input
            .language
            .as_ref()
            .is_some_and(|value| value.len() > 64)
        || input.style.as_ref().is_some_and(|value| value.len() > 2048)
        || input
            .speed
            .is_some_and(|value| !value.is_finite() || !(0.25..=4.0).contains(&value))
    {
        return Err(RuntimeError::InputPolicy("TTS input exceeds policy".into()));
    }
    Ok(())
}

fn validate_tts_headers(headers: &[TtsHeader]) -> Result<(), RuntimeError> {
    if headers.len() > MAX_TTS_HEADERS {
        return Err(RuntimeError::OutputPolicy("too many TTS headers".into()));
    }
    let bytes = headers.iter().fold(0usize, |total, header| {
        total
            .saturating_add(header.name.len())
            .saturating_add(header.value.len())
    });
    if bytes > MAX_TTS_HEADER_BYTES
        || headers.iter().any(|header| {
            header.name.is_empty()
                || header.name.chars().any(char::is_control)
                || header.value.chars().any(|ch| matches!(ch, '\r' | '\n'))
        })
    {
        return Err(RuntimeError::OutputPolicy("invalid TTS headers".into()));
    }
    Ok(())
}

fn validate_tts_prepared(request: &TtsPreparedRequest) -> Result<(), RuntimeError> {
    if request.continuation.len() > MAX_TTS_CONTINUATION_BYTES {
        return Err(RuntimeError::OutputPolicy(
            "TTS continuation is too large".into(),
        ));
    }
    match &request.transport {
        TtsTransportPlan::Local => Ok(()),
        TtsTransportPlan::Http(plan) => {
            validate_tts_headers(&plan.headers)?;
            if plan.secret_headers.len() > MAX_TTS_HEADERS
                || plan.body.len() > MAX_TTS_REQUEST_BYTES
                || plan.max_response_bytes as usize > MAX_TTS_RESPONSE_BYTES
                || plan.max_response_bytes == 0
                || plan.timeout_ms == 0
                || plan.timeout_ms > MAX_TTS_HTTP_TIMEOUT_MS
                || plan.origin_id.len() > 128
                || plan.path.len() > 4096
            {
                return Err(RuntimeError::OutputPolicy(
                    "HTTP TTS plan exceeds policy".into(),
                ));
            }
            for header in &plan.secret_headers {
                if header.name.is_empty()
                    || header.name.len() > 128
                    || header.secret_slot.is_empty()
                    || header.secret_slot.len() > 128
                    || header.prefix.len() + header.suffix.len() > 1024
                {
                    return Err(RuntimeError::OutputPolicy(
                        "secret TTS header exceeds policy".into(),
                    ));
                }
            }
            Ok(())
        }
        TtsTransportPlan::Websocket(plan) => {
            validate_tts_headers(&plan.headers)?;
            let request_bytes = plan.messages.iter().fold(0usize, |total, message| {
                total.saturating_add(message.data.len())
            });
            if plan.messages.len() > 64
                || request_bytes > MAX_TTS_REQUEST_BYTES
                || plan.max_response_bytes as usize > MAX_TTS_RESPONSE_BYTES
                || plan.max_response_bytes == 0
                || plan.timeout_ms == 0
                || plan.timeout_ms > MAX_TTS_WEBSOCKET_TIMEOUT_MS
                || plan.origin_id.len() > 128
                || plan.path.len() > 4096
                || plan.completion_marker.as_ref().is_some_and(|marker| {
                    marker.is_empty() || marker.len() > 256 || !marker.is_ascii()
                })
            {
                return Err(RuntimeError::OutputPolicy(
                    "WebSocket TTS plan exceeds policy".into(),
                ));
            }
            Ok(())
        }
    }
}

fn validate_tts_transport_response(response: &TtsTransportResponse) -> Result<(), RuntimeError> {
    match response {
        TtsTransportResponse::Local => Ok(()),
        TtsTransportResponse::Http(response) => {
            validate_tts_headers(&response.headers)?;
            if response.body.len() > MAX_TTS_RESPONSE_BYTES {
                return Err(RuntimeError::InputPolicy(
                    "TTS HTTP response is too large".into(),
                ));
            }
            Ok(())
        }
        TtsTransportResponse::Websocket(response) => {
            let bytes = response.messages.iter().fold(0usize, |total, message| {
                total.saturating_add(message.data.len())
            });
            if response.messages.len() > MAX_TTS_WEBSOCKET_MESSAGES
                || bytes > MAX_TTS_RESPONSE_BYTES
            {
                return Err(RuntimeError::InputPolicy(
                    "TTS WebSocket response is too large".into(),
                ));
            }
            Ok(())
        }
    }
}

fn validate_tts_output(output: &TtsSynthesisOutput) -> Result<(), RuntimeError> {
    if output.audio.is_empty() || output.audio.len() > MAX_TTS_RESPONSE_BYTES {
        return Err(RuntimeError::OutputPolicy(
            "TTS audio exceeds policy".into(),
        ));
    }
    match output.format {
        TtsAudioFormat::PcmS16Le => {
            let pcm = output.pcm.ok_or_else(|| {
                RuntimeError::OutputPolicy("PCM output is missing metadata".into())
            })?;
            if !(8_000..=192_000).contains(&pcm.sample_rate_hz) || !(1..=2).contains(&pcm.channels)
            {
                return Err(RuntimeError::OutputPolicy("invalid PCM metadata".into()));
            }
            if !output
                .audio
                .len()
                .is_multiple_of(usize::from(pcm.channels) * 2)
            {
                return Err(RuntimeError::OutputPolicy("misaligned PCM payload".into()));
            }
        }
        TtsAudioFormat::Wav | TtsAudioFormat::Mp3 => {
            if output.pcm.is_some() {
                return Err(RuntimeError::OutputPolicy(
                    "container audio unexpectedly supplied PCM metadata".into(),
                ));
            }
        }
    }
    Ok(())
}

fn classify_guest_call_error(error: wasmtime::Error) -> RuntimeError {
    match error.downcast_ref::<Trap>() {
        Some(Trap::OutOfFuel | Trap::Interrupt) => RuntimeError::TimedOut,
        Some(Trap::AllocationTooLarge | Trap::MemoryOutOfBounds) => RuntimeError::MemoryLimit,
        _ => RuntimeError::Trapped(error.to_string()),
    }
}

fn validate_input(input: &TransformInput) -> Result<(), RuntimeError> {
    if input.command_id.len() > MAX_COMMAND_ID_BYTES {
        return Err(RuntimeError::InputPolicy(format!(
            "command id is {} bytes (max {MAX_COMMAND_ID_BYTES})",
            input.command_id.len()
        )));
    }
    if input.source.len() > MAX_INPUT_BYTES {
        return Err(RuntimeError::InputPolicy(format!(
            "source is {} bytes (max {MAX_INPUT_BYTES})",
            input.source.len()
        )));
    }
    Ok(())
}

fn validate_output(output: &TransformOutput) -> Result<(), RuntimeError> {
    if output.edits.len() > MAX_EDIT_COUNT {
        return Err(RuntimeError::OutputPolicy(format!(
            "{} edits returned (max {MAX_EDIT_COUNT})",
            output.edits.len()
        )));
    }
    if output.summary.len() > MAX_SUMMARY_BYTES {
        return Err(RuntimeError::OutputPolicy("summary is too large".into()));
    }
    if output.warnings.len() > MAX_WARNINGS {
        return Err(RuntimeError::OutputPolicy("too many warnings".into()));
    }
    let mut replacement_bytes = 0usize;
    for edit in &output.edits {
        if edit.replacement.len() > MAX_SINGLE_REPLACEMENT_BYTES {
            return Err(RuntimeError::OutputPolicy(
                "single replacement is too large".into(),
            ));
        }
        replacement_bytes = replacement_bytes.saturating_add(edit.replacement.len());
        if replacement_bytes > MAX_TOTAL_REPLACEMENT_BYTES {
            return Err(RuntimeError::OutputPolicy(
                "total replacement bytes exceed policy".into(),
            ));
        }
    }
    for warning in &output.warnings {
        if warning.code.len() > MAX_WARNING_CODE_BYTES
            || warning.message.len() > MAX_WARNING_MESSAGE_BYTES
        {
            return Err(RuntimeError::OutputPolicy("warning is too large".into()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_limits_reject_pathological_guest_data() {
        let output = TransformOutput {
            edits: vec![GuestTextEdit {
                start_byte: 0,
                end_byte: 0,
                replacement: "x".repeat(MAX_SINGLE_REPLACEMENT_BYTES + 1),
            }],
            summary: String::new(),
            warnings: Vec::new(),
        };
        assert!(matches!(
            validate_output(&output),
            Err(RuntimeError::OutputPolicy(_))
        ));
    }
}
