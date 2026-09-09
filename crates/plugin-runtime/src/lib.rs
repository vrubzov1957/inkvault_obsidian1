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

wasmtime::component::bindgen!({
    world: "document-transform-plugin",
    path: "../../wit/document-transform.wit",
});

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
        let component = self.load_component(component_path)?;
        let mut store = self.new_store()?;
        DocumentTransformPlugin::instantiate(&mut store, &component, &self.linker)
            .map_err(|error| RuntimeError::Instantiate(error.to_string()))?;
        Ok(())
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

        let bindings = DocumentTransformPlugin::instantiate(&mut store, &component, &self.linker)
            .map_err(|error| RuntimeError::Instantiate(error.to_string()))?;
        let input = exports::inkvault::document_transform::document_transform::TransformInput {
            command_id: input.command_id,
            source: input.source,
            preferred_line_ending: match input.preferred_line_ending {
                LineEnding::Lf => {
                    exports::inkvault::document_transform::document_transform::LineEnding::Lf
                }
                LineEnding::Crlf => {
                    exports::inkvault::document_transform::document_transform::LineEnding::Crlf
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
                use exports::inkvault::document_transform::document_transform::TransformError;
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
