use super::transform::TransformInvocation;
use async_channel::{Receiver, Sender};
use inkvault_plugin_runtime::{
    LineEnding as RuntimeLineEnding, PluginRuntime, PluginRuntimeFactory, RuntimeEngine,
    RuntimeError, TransformInput, TransformOutput,
};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::mpsc::{Receiver as LaneReceiver, SyncSender, TrySendError, sync_channel},
    thread,
    time::Instant,
};

#[derive(Clone, Debug)]
pub struct PluginRunRequest {
    pub invocation: TransformInvocation,
}

#[derive(Debug)]
pub struct PluginRunResult {
    pub invocation: TransformInvocation,
    pub result: Result<TransformOutput, RuntimeError>,
}

#[derive(Clone, Debug)]
enum PluginWorkerRequest {
    Run(PluginRunRequest),
    Warm {
        plugin_id: String,
        component_path: PathBuf,
    },
}

impl PluginWorkerRequest {
    fn plugin_id(&self) -> &str {
        match self {
            Self::Run(request) => &request.invocation.plugin_id,
            Self::Warm { plugin_id, .. } => plugin_id,
        }
    }
}

pub struct PluginWorker {
    requests: Sender<PluginWorkerRequest>,
    pub results: Receiver<PluginRunResult>,
}

impl PluginWorker {
    #[must_use]
    pub fn spawn(queue_capacity: usize) -> Self {
        let queue_capacity = queue_capacity.max(1);
        // The dispatcher is deliberately separate from execution lanes. Each plugin keeps its
        // own serialized runtime/cache, while a slow or future user-waiting plugin can no longer
        // head-of-line block unrelated plugins. All channels remain bounded and GPUI never runs
        // Wasmtime or guest code on the foreground thread.
        let (request_tx, request_rx) =
            async_channel::bounded::<PluginWorkerRequest>(queue_capacity);
        let (result_tx, result_rx) = async_channel::bounded::<PluginRunResult>(queue_capacity);
        thread::Builder::new()
            .name("inkvault-plugin-dispatch".into())
            .spawn(move || {
                let factory = PluginRuntimeFactory::new(RuntimeEngine::Pulley)
                    .map_err(|error| error.to_string());
                let mut lanes = HashMap::<String, SyncSender<PluginWorkerRequest>>::new();
                while let Ok(request) = request_rx.recv_blocking() {
                    let plugin_id = request.plugin_id().to_owned();
                    let send_result = {
                        let lane = lanes.entry(plugin_id.clone()).or_insert_with(|| {
                            spawn_plugin_lane(
                                plugin_id.clone(),
                                factory.clone(),
                                queue_capacity,
                                result_tx.clone(),
                            )
                        });
                        lane.try_send(request)
                    };
                    match send_result {
                        Ok(()) => {}
                        Err(TrySendError::Full(request)) => {
                            finish_overloaded_request(request, &result_tx);
                        }
                        Err(TrySendError::Disconnected(request)) => {
                            tracing::warn!(
                                target: "inkvault::plugins",
                                plugin_id = %plugin_id,
                                "plugin execution lane stopped unexpectedly"
                            );
                            finish_overloaded_request(request, &result_tx);
                            lanes.remove(&plugin_id);
                        }
                    }
                }
                lanes.clear();
            })
            .expect("spawn plugin dispatcher");
        Self {
            requests: request_tx,
            results: result_rx,
        }
    }

    pub fn warm_component(&self, plugin_id: String, component_path: PathBuf) {
        if self
            .requests
            .try_send(PluginWorkerRequest::Warm {
                plugin_id: plugin_id.clone(),
                component_path,
            })
            .is_err()
        {
            tracing::debug!(
                target: "inkvault::plugins",
                plugin_id = %plugin_id,
                "plugin warm-up queue is full; first run will compile on the plugin lane"
            );
        }
    }

    #[must_use]
    pub fn try_run(&self, request: PluginRunRequest) -> bool {
        self.requests
            .try_send(PluginWorkerRequest::Run(request))
            .is_ok()
    }
}

fn spawn_plugin_lane(
    plugin_id: String,
    factory: Result<PluginRuntimeFactory, String>,
    queue_capacity: usize,
    result_tx: Sender<PluginRunResult>,
) -> SyncSender<PluginWorkerRequest> {
    let (tx, rx) = sync_channel(queue_capacity.max(1));
    thread::Builder::new()
        .name("inkvault-plugin-lane".into())
        .spawn(move || plugin_lane_loop(plugin_id, factory, rx, result_tx))
        .expect("spawn plugin execution lane");
    tx
}

fn plugin_lane_loop(
    plugin_id: String,
    factory: Result<PluginRuntimeFactory, String>,
    rx: LaneReceiver<PluginWorkerRequest>,
    result_tx: Sender<PluginRunResult>,
) {
    let mut runtime = match factory {
        Ok(factory) => factory.create(),
        Err(message) => Err(RuntimeError::Configuration(message)),
    };
    while let Ok(request) = rx.recv() {
        match request {
            PluginWorkerRequest::Warm { component_path, .. } => {
                let started = Instant::now();
                let result = match runtime.as_mut() {
                    Ok(runtime) => runtime.preload_component(&component_path),
                    Err(error) => Err(RuntimeError::Configuration(error.to_string())),
                };
                tracing::debug!(
                    target: "inkvault::plugins",
                    plugin_id = %plugin_id,
                    elapsed_ms = started.elapsed().as_millis() as u64,
                    success = result.is_ok(),
                    "plugin component warm-up finished"
                );
                if let Err(error) = result {
                    tracing::warn!(
                        target: "inkvault::plugins",
                        plugin_id = %plugin_id,
                        %error,
                        "plugin component warm-up failed"
                    );
                }
            }
            PluginWorkerRequest::Run(request) => {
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
                                inkvault_core::document::LineEnding::Lf => RuntimeLineEnding::Lf,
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
        }
    }
}

fn finish_overloaded_request(request: PluginWorkerRequest, result_tx: &Sender<PluginRunResult>) {
    match request {
        PluginWorkerRequest::Run(request) => {
            let invocation = request.invocation;
            let plugin_id = invocation.plugin_id.clone();
            let _ = result_tx.send_blocking(PluginRunResult {
                invocation,
                result: Err(RuntimeError::Busy(format!(
                    "lane for {plugin_id} reached its bounded queue limit"
                ))),
            });
        }
        PluginWorkerRequest::Warm { plugin_id, .. } => {
            tracing::debug!(
                target: "inkvault::plugins",
                plugin_id = %plugin_id,
                "plugin warm-up skipped because its execution lane is busy"
            );
        }
    }
}
