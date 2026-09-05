use super::transform::TransformInvocation;
use async_channel::{Receiver, Sender};
use inkvault_plugin_runtime::{
    LineEnding as RuntimeLineEnding, PluginRuntime, RuntimeEngine, RuntimeError, TransformInput,
    TransformOutput,
};
use std::{thread, time::Instant};

#[derive(Clone, Debug)]
pub struct PluginRunRequest {
    pub invocation: TransformInvocation,
}

#[derive(Debug)]
pub struct PluginRunResult {
    pub invocation: TransformInvocation,
    pub result: Result<TransformOutput, RuntimeError>,
}

pub struct PluginWorker {
    pub requests: Sender<PluginRunRequest>,
    pub results: Receiver<PluginRunResult>,
}

impl PluginWorker {
    #[must_use]
    pub fn spawn(queue_capacity: usize) -> Self {
        // One serial runtime lives on a dedicated worker thread; no Wasmtime work or plugin
        // code ever runs on GPUI foreground.
        let (request_tx, request_rx) = async_channel::bounded::<PluginRunRequest>(queue_capacity);
        let (result_tx, result_rx) = async_channel::bounded::<PluginRunResult>(queue_capacity);
        thread::Builder::new()
            .name("inkvault-plugin-runtime".into())
            .spawn(move || {
                let mut runtime = PluginRuntime::new(RuntimeEngine::Pulley);
                while let Ok(request) = request_rx.recv_blocking() {
                    let invocation = request.invocation;
                    let started = Instant::now();
                    let input_bytes = invocation.source.len();
                    let result = match runtime.as_mut() {
                        Ok(runtime) => runtime.execute(
                            &invocation.component_path,
                            TransformInput {
                                command_id: invocation.command_id.clone(),
                                source: invocation.source.to_string(),
                                preferred_line_ending: match invocation.preferred_line_ending {
                                    inkvault_core::document::LineEnding::Lf => {
                                        RuntimeLineEnding::Lf
                                    }
                                    inkvault_core::document::LineEnding::Crlf => {
                                        RuntimeLineEnding::Crlf
                                    }
                                },
                            },
                        ),
                        Err(error) => Err(RuntimeError::Configuration(error.to_string())),
                    };
                    tracing::debug!(
                        target: "inkvault::plugins",
                        plugin_id = %invocation.plugin_id,
                        command_id = %invocation.command_id,
                        input_bytes,
                        output_edits = result.as_ref().map_or(0, |output| output.edits.len()),
                        elapsed_ms = started.elapsed().as_millis() as u64,
                        success = result.is_ok(),
                        "plugin transform invocation finished"
                    );
                    if result_tx
                        .send_blocking(PluginRunResult { invocation, result })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .expect("spawn plugin worker");
        Self {
            requests: request_tx,
            results: result_rx,
        }
    }
}
