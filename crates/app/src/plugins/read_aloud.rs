use super::tts_host::{self, PluginTtsBackend};
use crate::render_telemetry;
use inkvault_core::{
    DocumentId, Revision,
    speech::{SpeechPlan, SpeechSegment},
};
use std::{
    collections::{BTreeMap, VecDeque},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TryRecvError},
    },
    thread,
    time::{Duration, Instant},
};

pub const READ_ALOUD_BASE_PREFETCH_AHEAD: usize = 2;
pub const READ_ALOUD_SLOW_PREFETCH_AHEAD: usize = 3;
const MAX_SYNTHESIS_IN_FLIGHT: usize = 3;
// A 20 ms worker sleep used to sit directly on every segment boundary: the child could finish
// immediately after a poll and the prepared successor would not be launched until the next
// timeout. Poll an active process tightly enough that stitching latency stays below an audible
// scheduling gap while retaining the coarse idle wait when nothing is playing.
const PLAYBACK_POLL_INTERVAL: Duration = Duration::from_millis(2);
const SYNTHESIS_POLL_INTERVAL: Duration = Duration::from_millis(5);
const IDLE_WORKER_WAIT: Duration = Duration::from_millis(20);
const WORKER_QUEUE_CAPACITY: usize = 16;
const WORKER_RESULT_CAPACITY: usize = 64;
const RECORD_RESULT_CAPACITY: usize = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlaybackStatus {
    #[default]
    Idle,
    Preparing,
    Playing,
    Paused,
    Error,
    Finished,
}

/// Which speech engine a playback request is routed to.
///
/// The plugin variant owns a full provider descriptor (voices, models, origins), which is hundreds
/// of bytes. Boxing it keeps `SpeechBackend` cheap to store and clone on the playback path.
#[derive(Clone, Debug, Default)]
pub enum SpeechBackend {
    #[default]
    System,
    Plugin(Box<PluginTtsBackend>),
}

impl SpeechBackend {
    #[must_use]
    pub fn display_name(&self) -> &str {
        match self {
            Self::System => "System voice",
            Self::Plugin(backend) => backend.display_name(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct SpeakRequest {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub segment_index: usize,
    pub text: String,
    pub backend: SpeechBackend,
    pub voice: String,
    pub model: String,
    pub speed: f32,
    pub style: String,
}

#[derive(Clone, Debug)]
pub enum SpeakEventKind {
    Queued,
    Synthesizing,
    Prepared(SynthesisMetrics),
    Started,
    Finished(Result<(), String>),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SynthesisMetrics {
    pub characters: usize,
    pub render_seconds: f64,
    pub audio_seconds: Option<f64>,
    /// Host-side estimate for inspectable PCM/WAV payloads. MP3 remains `None` until a decoder is
    /// introduced; the diagnostic never trims provider audio by itself.
    pub trailing_silence_seconds: Option<f64>,
    pub attempts: u8,
}

impl SynthesisMetrics {
    #[must_use]
    pub fn chars_per_second(self) -> Option<f64> {
        (self.render_seconds > f64::EPSILON).then(|| self.characters as f64 / self.render_seconds)
    }

    #[must_use]
    pub fn audio_realtime_factor(self) -> Option<f64> {
        let audio = self.audio_seconds?;
        (self.render_seconds > f64::EPSILON).then(|| audio / self.render_seconds)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BufferItemState {
    #[default]
    Waiting,
    Rendering,
    Ready,
    Playing,
    Failed,
}

#[derive(Clone, Debug, Default)]
pub struct BufferItemDebug {
    pub state: BufferItemState,
    pub metrics: Option<SynthesisMetrics>,
}

#[derive(Clone, Debug)]
pub struct SpeakEvent {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub segment_index: usize,
    pub kind: SpeakEventKind,
}

/// Worker mailbox message. `Queue` carries a full speak request; boxing it keeps the message small
/// so the control messages (`Pause`/`Resume`/`Stop`) stay cheap to send.
enum WorkerRequest {
    Queue(Box<SpeakRequest>),
    SkipTo {
        generation: u64,
        segment_index: usize,
    },
    Pause,
    Resume,
    Stop,
}

struct PlayingChild {
    child: Child,
    request: SpeakRequest,
    started_at: Instant,
    /// Keeps the private prepared file alive until the platform player has finished.
    _prepared_audio: Option<tts_host::PreparedAudio>,
}

struct PreparedSynthesis {
    payload: PreparedPayload,
    attempts: u8,
    render_duration: Duration,
    audio_seconds: Option<f64>,
    trailing_silence_seconds: Option<f64>,
}

struct PendingSynthesis {
    request: SpeakRequest,
    receiver: Receiver<Result<PreparedSynthesis, String>>,
}

enum PreparedPayload {
    /// Platforms without a host-side render-to-file path keep the legacy direct speech process.
    System,
    /// Playback-ready audio prepared while the preceding chunk is still playing.
    Audio(tts_host::PreparedAudio),
}

struct PreparedSpeech {
    request: SpeakRequest,
    payload: Result<PreparedPayload, String>,
    prepared_at: Instant,
}

#[derive(Clone, Copy)]
struct PlaybackBoundary {
    generation: u64,
    segment_index: usize,
    observed_at: Instant,
}

#[derive(Default)]
struct WorkerState {
    generation: Option<u64>,
    next_segment: Option<usize>,
    paused: bool,
    waiting: VecDeque<SpeakRequest>,
    synthesis: Vec<PendingSynthesis>,
    prepared: BTreeMap<usize, PreparedSpeech>,
    playing: Option<PlayingChild>,
    last_boundary: Option<PlaybackBoundary>,
}

pub struct ReadAloudWorker {
    requests: SyncSender<WorkerRequest>,
    pub results: Receiver<SpeakEvent>,
}

impl ReadAloudWorker {
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::sync_channel(WORKER_QUEUE_CAPACITY);
        let (result_tx, result_rx) = mpsc::sync_channel(WORKER_RESULT_CAPACITY);
        thread::Builder::new()
            .name("inkvault-read-aloud".into())
            .spawn(move || worker(rx, result_tx))
            .expect("spawn read aloud worker");
        Self {
            requests: tx,
            results: result_rx,
        }
    }

    pub fn speak(&self, request: SpeakRequest) -> bool {
        self.requests
            .try_send(WorkerRequest::Queue(Box::new(request)))
            .is_ok()
    }

    pub fn pause(&self) {
        let _ = self.requests.try_send(WorkerRequest::Pause);
    }

    pub fn resume(&self) {
        let _ = self.requests.try_send(WorkerRequest::Resume);
    }

    pub fn stop(&self) {
        let _ = self.requests.try_send(WorkerRequest::Stop);
    }

    pub fn skip_to(&self, generation: u64, segment_index: usize) {
        let _ = self.requests.try_send(WorkerRequest::SkipTo {
            generation,
            segment_index,
        });
    }
}

#[derive(Default)]
pub struct ReadAloudState {
    pub status: PlaybackStatus,
    pub plan: Option<SpeechPlan>,
    pub index: usize,
    pub generation: u64,
    pub error: Option<String>,
    pub follow: bool,
    audible: bool,
    buffer: BTreeMap<usize, BufferItemDebug>,
    slow_prefetch: bool,
}

impl ReadAloudState {
    #[must_use]
    pub fn with_follow(follow: bool) -> Self {
        Self {
            follow,
            ..Self::default()
        }
    }

    pub fn start(&mut self, plan: SpeechPlan) -> Option<(u64, SpeechSegment)> {
        // Validate the requested start point before mutating the live session. This keeps a failed
        // restart (for example an empty selection/projection) from leaving the previous plan in a
        // misleading `Preparing` state.
        let index = plan.start_index;
        let segment = plan.segments.get(index)?.clone();
        self.generation = self.generation.wrapping_add(1).max(1);
        self.index = index;
        self.status = PlaybackStatus::Preparing;
        self.audible = false;
        self.error = None;
        self.buffer.clear();
        self.slow_prefetch = false;
        self.plan = Some(plan);
        Some((self.generation, segment))
    }

    pub fn current(&self) -> Option<&SpeechSegment> {
        self.plan.as_ref()?.segments.get(self.index)
    }

    #[must_use]
    pub fn is_audible(&self) -> bool {
        self.audible
    }

    #[must_use]
    pub fn should_prefetch_third(&self) -> bool {
        if !self.slow_prefetch {
            return false;
        }
        let current_ready = matches!(
            self.buffer_item(self.index).state,
            BufferItemState::Ready | BufferItemState::Playing
        );
        let next_ready =
            self.buffer_item(self.index.saturating_add(1)).state == BufferItemState::Ready;
        current_ready && next_ready
    }

    #[must_use]
    pub fn buffer_item(&self, segment_index: usize) -> BufferItemDebug {
        self.buffer.get(&segment_index).cloned().unwrap_or_default()
    }

    /// Consume process-local worker diagnostics. These metrics are intentionally not persisted or
    /// telemetered; they exist solely to expose buffer health and to make the third lookahead slot
    /// adaptive when provider throughput is at or below real time.
    pub fn observe_worker_event(&mut self, event: &SpeakEvent) -> bool {
        let Some(plan) = self.plan.as_ref() else {
            return false;
        };
        if event.generation != self.generation
            || event.document_id != plan.document_id
            || event.revision != plan.revision
            || event.segment_index >= plan.segments.len()
        {
            return false;
        }
        let item = self.buffer.entry(event.segment_index).or_default();
        match &event.kind {
            SpeakEventKind::Queued => item.state = BufferItemState::Waiting,
            SpeakEventKind::Synthesizing => item.state = BufferItemState::Rendering,
            SpeakEventKind::Prepared(metrics) => {
                item.state = BufferItemState::Ready;
                item.metrics = Some(*metrics);
                if metrics
                    .audio_realtime_factor()
                    .is_some_and(|factor| factor <= 1.0)
                {
                    self.slow_prefetch = true;
                }
            }
            SpeakEventKind::Started => item.state = BufferItemState::Playing,
            SpeakEventKind::Finished(Ok(())) => {}
            SpeakEventKind::Finished(Err(_)) => item.state = BufferItemState::Failed,
        }
        true
    }

    pub fn started(&mut self, event: &SpeakEvent) -> bool {
        let Some(plan) = self.plan.as_ref() else {
            return false;
        };
        if event.generation != self.generation
            || event.document_id != plan.document_id
            || event.revision != plan.revision
            || event.segment_index != self.index
            || !matches!(&event.kind, SpeakEventKind::Started)
        {
            return false;
        }
        self.audible = true;
        if self.status != PlaybackStatus::Paused {
            self.status = PlaybackStatus::Playing;
        }
        true
    }

    pub fn pause(&mut self) -> bool {
        if matches!(
            self.status,
            PlaybackStatus::Preparing | PlaybackStatus::Playing
        ) {
            self.status = PlaybackStatus::Paused;
            true
        } else {
            false
        }
    }

    pub fn resume(&mut self) -> bool {
        if self.status == PlaybackStatus::Paused {
            self.status = if self.audible {
                PlaybackStatus::Playing
            } else {
                PlaybackStatus::Preparing
            };
            true
        } else {
            false
        }
    }

    pub fn stop(&mut self) {
        self.generation = self.generation.wrapping_add(1).max(1);
        self.status = PlaybackStatus::Idle;
        self.audible = false;
        self.plan = None;
        self.error = None;
        self.buffer.clear();
        self.slow_prefetch = false;
    }

    pub fn move_sentence(&mut self, delta: isize) -> Option<(u64, SpeechSegment)> {
        let len = self.plan.as_ref()?.segments.len();
        self.index = self
            .index
            .saturating_add_signed(delta)
            .min(len.saturating_sub(1));
        self.generation = self.generation.wrapping_add(1).max(1);
        self.status = PlaybackStatus::Preparing;
        self.audible = false;
        self.error = None;
        self.buffer.clear();
        self.slow_prefetch = false;
        Some((self.generation, self.current()?.clone()))
    }

    /// Advance exactly one chunk without invalidating the current generation or future buffer.
    /// The worker receives the matching `SkipTo` control message and retains waiting/synthesized/
    /// prepared entries at and after the new index.
    pub fn move_next_preserving_buffer(&mut self) -> Option<(u64, SpeechSegment)> {
        let plan = self.plan.as_ref()?;
        let next = self.index.checked_add(1)?;
        let segment = plan.segments.get(next)?.clone();
        self.index = next;
        self.status = PlaybackStatus::Preparing;
        self.audible = false;
        self.error = None;
        self.buffer.retain(|index, _| *index >= next);
        Some((self.generation, segment))
    }

    pub fn move_paragraph(&mut self, delta: isize) -> Option<(u64, SpeechSegment)> {
        let plan = self.plan.as_ref()?;
        let current = plan.segments.get(self.index)?;
        let target = if delta < 0 {
            current.paragraph.saturating_sub(1)
        } else {
            current.paragraph_end.saturating_add(1)
        };
        self.index = if delta < 0 {
            plan.segments
                .iter()
                .rposition(|segment| segment.paragraph <= target && segment.paragraph_end >= target)
        } else {
            plan.segments.iter().position(|segment| {
                (segment.paragraph <= target && segment.paragraph_end >= target)
                    || segment.paragraph >= target
            })
        }?;
        self.generation = self.generation.wrapping_add(1).max(1);
        self.status = PlaybackStatus::Preparing;
        self.audible = false;
        self.error = None;
        self.buffer.clear();
        self.slow_prefetch = false;
        Some((self.generation, self.current()?.clone()))
    }

    /// Apply a terminal event for the current segment. Automatic completion advances the logical
    /// segment immediately; the worker may already have the next segment synthesized and can emit
    /// its `Started` event in the same event-pump tick.
    pub fn completed(&mut self, event: &SpeakEvent) -> bool {
        let Some(plan) = self.plan.as_ref() else {
            return false;
        };
        if event.generation != self.generation
            || event.document_id != plan.document_id
            || event.revision != plan.revision
            || event.segment_index != self.index
        {
            return false;
        }
        let SpeakEventKind::Finished(outcome) = &event.kind else {
            return false;
        };
        self.audible = false;
        match outcome {
            Err(error) => {
                self.status = PlaybackStatus::Error;
                self.error = Some(error.clone());
            }
            Ok(()) => {
                self.error = None;
                self.buffer.remove(&event.segment_index);
                if self.index + 1 >= plan.segments.len() {
                    self.status = PlaybackStatus::Finished;
                } else {
                    self.index += 1;
                    self.status = PlaybackStatus::Preparing;
                }
            }
        }
        true
    }
}

fn worker(rx: Receiver<WorkerRequest>, tx: SyncSender<SpeakEvent>) {
    let mut state = WorkerState::default();

    loop {
        // Give Stop/Pause/new-generation queue messages priority over late synthesis publication.
        // This keeps a completed provider request from starting stale audio in the small window
        // between a user control gesture and the worker's next timed receive.
        match rx.try_recv() {
            Ok(request) => {
                handle_worker_request(&mut state, request, &tx);
                continue;
            }
            Err(TryRecvError::Disconnected) => break,
            Err(TryRecvError::Empty) => {}
        }

        let mut progressed = poll_playback(&mut state, &tx);
        progressed |= poll_synthesis(&mut state, &tx);
        progressed |= launch_synthesis(&mut state, &tx);
        progressed |= start_prepared(&mut state, &tx);
        if progressed {
            continue;
        }

        match rx.recv_timeout(worker_wait_timeout(&state)) {
            Ok(request) => handle_worker_request(&mut state, request, &tx),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    reset_worker(&mut state);
}

fn worker_wait_timeout(state: &WorkerState) -> Duration {
    if state.playing.is_some() {
        PLAYBACK_POLL_INTERVAL
    } else if !state.synthesis.is_empty() {
        SYNTHESIS_POLL_INTERVAL
    } else {
        IDLE_WORKER_WAIT
    }
}

fn handle_worker_request(
    state: &mut WorkerState,
    request: WorkerRequest,
    tx: &SyncSender<SpeakEvent>,
) {
    match request {
        WorkerRequest::Queue(request) => {
            if accept_request(state, (*request).clone()) {
                send_event(tx, &request, SpeakEventKind::Queued);
            }
        }
        WorkerRequest::SkipTo {
            generation,
            segment_index,
        } => skip_worker_to(state, generation, segment_index),
        WorkerRequest::Pause => pause_worker(state),
        WorkerRequest::Resume => resume_worker(state),
        WorkerRequest::Stop => reset_worker(state),
    }
}

fn skip_worker_to(state: &mut WorkerState, generation: u64, segment_index: usize) {
    if state.generation != Some(generation) {
        return;
    }
    let prepared_hit = state.prepared.contains_key(&segment_index);
    let synthesis_hit = state
        .synthesis
        .iter()
        .any(|pending| pending.request.segment_index == segment_index);
    let waiting_hit = state
        .waiting
        .iter()
        .any(|queued| queued.segment_index == segment_index);

    if let Some(mut active) = state.playing.take() {
        if active.request.generation == generation && active.request.segment_index < segment_index {
            let _ = active.child.kill();
            let _ = active.child.wait();
        } else {
            state.playing = Some(active);
        }
    }
    state.waiting.retain(|request| {
        request.generation == generation && request.segment_index >= segment_index
    });
    state.synthesis.retain(|pending| {
        pending.request.generation == generation && pending.request.segment_index >= segment_index
    });
    state.prepared.retain(|index, prepared| {
        *index >= segment_index && prepared.request.generation == generation
    });
    state.next_segment = Some(segment_index);
    state.paused = false;
    state.last_boundary = None;
    if render_telemetry::enabled() {
        eprintln!(
            "[tts-telemetry] skip-to generation={} segment={} cache=prepared:{} synthesis:{} waiting:{}",
            generation, segment_index, prepared_hit, synthesis_hit, waiting_hit
        );
    }
}

fn accept_request(state: &mut WorkerState, request: SpeakRequest) -> bool {
    if state.generation != Some(request.generation) {
        reset_worker(state);
        state.generation = Some(request.generation);
        state.next_segment = Some(request.segment_index);
    }
    let expected = *state.next_segment.get_or_insert(request.segment_index);
    if request.segment_index < expected || request_is_known(state, request.segment_index) {
        return false;
    }
    state.waiting.push_back(request);
    true
}

fn request_is_known(state: &WorkerState, segment_index: usize) -> bool {
    state
        .playing
        .as_ref()
        .is_some_and(|active| active.request.segment_index == segment_index)
        || state
            .waiting
            .iter()
            .any(|request| request.segment_index == segment_index)
        || state
            .synthesis
            .iter()
            .any(|active| active.request.segment_index == segment_index)
        || state.prepared.contains_key(&segment_index)
}

fn poll_playback(state: &mut WorkerState, tx: &SyncSender<SpeakEvent>) -> bool {
    let Some(active) = state.playing.as_mut() else {
        return false;
    };
    match active.child.try_wait() {
        Ok(Some(status)) => {
            let request = active.request.clone();
            let process_elapsed = active.started_at.elapsed();
            // Dropping `PlayingChild` drops its PreparedAudio and removes the private temp file.
            state.playing = None;
            if status.success() {
                let next_index = request.segment_index.saturating_add(1);
                let next_state = if state.prepared.contains_key(&next_index) {
                    "ready"
                } else if state
                    .synthesis
                    .iter()
                    .any(|pending| pending.request.segment_index == next_index)
                {
                    "synthesizing"
                } else if state
                    .waiting
                    .iter()
                    .any(|queued| queued.segment_index == next_index)
                {
                    "queued"
                } else {
                    "not-queued"
                };
                let observed_at = Instant::now();
                if render_telemetry::enabled() {
                    eprintln!(
                        "[tts-telemetry] segment-finished generation={} segment={} process_ms={:.2} next={} next_state={}",
                        request.generation,
                        request.segment_index,
                        process_elapsed.as_secs_f64() * 1_000.0,
                        next_index,
                        next_state,
                    );
                }
                state.last_boundary = Some(PlaybackBoundary {
                    generation: request.generation,
                    segment_index: request.segment_index,
                    observed_at,
                });
                state.next_segment = Some(next_index);
                send_finished(tx, &request, Ok(()));
            } else {
                state.last_boundary = None;
                send_finished(
                    tx,
                    &request,
                    Err(format!("speech process exited with {status}")),
                );
                discard_future(state);
            }
            true
        }
        Err(error) => {
            let request = active.request.clone();
            state.playing = None;
            state.last_boundary = None;
            send_finished(tx, &request, Err(error.to_string()));
            discard_future(state);
            true
        }
        Ok(None) => false,
    }
}

fn poll_synthesis(state: &mut WorkerState, tx: &SyncSender<SpeakEvent>) -> bool {
    let mut progressed = false;
    let mut index = 0usize;
    while index < state.synthesis.len() {
        let result = match state.synthesis[index].receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                Some(Err("TTS synthesis worker disconnected".into()))
            }
        };
        let Some(result) = result else {
            index += 1;
            continue;
        };
        let active = state.synthesis.swap_remove(index);
        let payload = match result {
            Ok(rendered) => {
                let metrics = SynthesisMetrics {
                    characters: active.request.text.chars().count(),
                    render_seconds: rendered.render_duration.as_secs_f64(),
                    audio_seconds: rendered.audio_seconds,
                    trailing_silence_seconds: rendered.trailing_silence_seconds,
                    attempts: rendered.attempts,
                };
                if render_telemetry::enabled() {
                    eprintln!(
                        "[tts-telemetry] segment-prepared generation={} segment={} render_ms={:.2} audio_ms={} tail_silence_ms={} attempts={}",
                        active.request.generation,
                        active.request.segment_index,
                        metrics.render_seconds * 1_000.0,
                        metrics
                            .audio_seconds
                            .map(|value| format!("{:.2}", value * 1_000.0))
                            .unwrap_or_else(|| "unknown".into()),
                        metrics
                            .trailing_silence_seconds
                            .map(|value| format!("{:.2}", value * 1_000.0))
                            .unwrap_or_else(|| "unknown".into()),
                        metrics.attempts,
                    );
                }
                send_event(tx, &active.request, SpeakEventKind::Prepared(metrics));
                Ok(rendered.payload)
            }
            Err(error) => Err(error),
        };
        state.prepared.insert(
            active.request.segment_index,
            PreparedSpeech {
                request: active.request,
                payload,
                prepared_at: Instant::now(),
            },
        );
        progressed = true;
    }
    progressed
}

fn launch_synthesis(state: &mut WorkerState, tx: &SyncSender<SpeakEvent>) -> bool {
    let mut progressed = false;
    while state.synthesis.len() < MAX_SYNTHESIS_IN_FLIGHT {
        let Some(request) = state.waiting.pop_front() else {
            break;
        };
        match request.backend.clone() {
            SpeechBackend::System => {
                // macOS `say` used to be spawned only at the audible segment boundary. That means
                // Speech Synthesis Manager startup/render work was serialized with playback and
                // produced a seam even though the next logical chunk was already "prepared".
                // Render the system voice ahead to a private audio file when the platform supports
                // it; the boundary then has the same cheap player handoff as plugin audio. Other
                // platforms retain the direct system process until an equivalent native render
                // path is implemented.
                send_event(tx, &request, SpeakEventKind::Synthesizing);
                let (result_tx, result_rx) = mpsc::sync_channel(1);
                let text = request.text.clone();
                let voice = request.voice.clone();
                let speed = request.speed;
                let spawn_result = thread::Builder::new()
                    .name("inkvault-system-tts-synthesis".into())
                    .spawn(move || {
                        let started = Instant::now();
                        let result = tts_host::prepare_system_audio(&text, &voice, speed)
                            .map(|audio| PreparedSynthesis {
                                payload: audio
                                    .map(PreparedPayload::Audio)
                                    .unwrap_or(PreparedPayload::System),
                                attempts: 1,
                                render_duration: started.elapsed(),
                                audio_seconds: None,
                                trailing_silence_seconds: None,
                            })
                            .map_err(|error| error.to_string());
                        let _ = result_tx.send(result);
                    });
                match spawn_result {
                    Ok(_) => state.synthesis.push(PendingSynthesis {
                        request,
                        receiver: result_rx,
                    }),
                    Err(error) => {
                        state.prepared.insert(
                            request.segment_index,
                            PreparedSpeech {
                                request,
                                payload: Err(format!(
                                    "could not start system TTS synthesis worker: {error}"
                                )),
                                prepared_at: Instant::now(),
                            },
                        );
                    }
                }
                progressed = true;
            }
            SpeechBackend::Plugin(backend) => {
                send_event(tx, &request, SpeakEventKind::Synthesizing);
                let (result_tx, result_rx) = mpsc::sync_channel(1);
                let text = request.text.clone();
                let voice = request.voice.clone();
                let model = request.model.clone();
                let style = request.style.clone();
                let speed = request.speed;
                let spawn_result = thread::Builder::new()
                    .name("inkvault-tts-synthesis".into())
                    .spawn(move || {
                        let result = tts_host::synthesize_with_retry(
                            &backend, text, voice, model, speed, style,
                        )
                        .and_then(|rendered| {
                            // Do conversion + private temp write here, while earlier audio can
                            // still be playing. `start_prepared` must stay boundary-cheap.
                            let audio_seconds = tts_host::audio_duration_seconds(&rendered.output);
                            let trailing_silence_seconds =
                                tts_host::trailing_silence_seconds(&rendered.output);
                            let audio = tts_host::prepare_audio(rendered.output)?;
                            Ok(PreparedSynthesis {
                                payload: PreparedPayload::Audio(audio),
                                attempts: rendered.attempts,
                                render_duration: rendered.render_duration,
                                audio_seconds,
                                trailing_silence_seconds,
                            })
                        })
                        .map_err(|error| error.to_string());
                        let _ = result_tx.send(result);
                    });
                match spawn_result {
                    Ok(_) => state.synthesis.push(PendingSynthesis {
                        request,
                        receiver: result_rx,
                    }),
                    Err(error) => {
                        state.prepared.insert(
                            request.segment_index,
                            PreparedSpeech {
                                request,
                                payload: Err(format!(
                                    "could not start TTS synthesis worker: {error}"
                                )),
                                prepared_at: Instant::now(),
                            },
                        );
                    }
                }
                progressed = true;
            }
        }
    }
    progressed
}

fn start_prepared(state: &mut WorkerState, tx: &SyncSender<SpeakEvent>) -> bool {
    if state.paused || state.playing.is_some() {
        return false;
    }
    let Some(expected) = state.next_segment else {
        return false;
    };
    let Some(prepared) = state.prepared.remove(&expected) else {
        return false;
    };
    let prepared_age = prepared.prepared_at.elapsed();
    let request = prepared.request;
    let backend_name = request.backend.display_name().to_owned();
    let boundary = state.last_boundary.filter(|boundary| {
        boundary.generation == request.generation
            && boundary.segment_index.saturating_add(1) == request.segment_index
    });
    let spawn_started = Instant::now();
    let playback = match prepared.payload {
        Err(error) => Err(error),
        Ok(PreparedPayload::System) => spawn_system_speech(&request)
            .map(|child| (child, None, "live-system-process"))
            .map_err(|error| error.to_string()),
        Ok(PreparedPayload::Audio(audio)) => tts_host::spawn_prepared_audio(&audio)
            .map(|child| (child, Some(audio), "prepared-audio"))
            .map_err(|error| error.to_string()),
    };
    let spawn_elapsed = spawn_started.elapsed();
    match playback {
        Ok((child, prepared_audio, playback_mode)) => {
            if render_telemetry::enabled() {
                let boundary_ms =
                    boundary.map(|boundary| boundary.observed_at.elapsed().as_secs_f64() * 1_000.0);
                eprintln!(
                    "[tts-telemetry] segment-start generation={} segment={} backend={} mode={} host_handoff_ms={} spawn_ms={:.2} prepared_age_ms={:.2}",
                    request.generation,
                    request.segment_index,
                    backend_name,
                    playback_mode,
                    boundary_ms
                        .map(|value| format!("{value:.2}"))
                        .unwrap_or_else(|| "first".into()),
                    spawn_elapsed.as_secs_f64() * 1_000.0,
                    prepared_age.as_secs_f64() * 1_000.0,
                );
            }
            state.last_boundary = None;
            send_event(tx, &request, SpeakEventKind::Started);
            state.playing = Some(PlayingChild {
                child,
                request,
                started_at: Instant::now(),
                _prepared_audio: prepared_audio,
            });
        }
        Err(error) => {
            state.last_boundary = None;
            send_finished(tx, &request, Err(error));
            discard_future(state);
        }
    }
    true
}

fn pause_worker(state: &mut WorkerState) {
    state.paused = true;
    if let Some(active) = state.playing.as_ref() {
        signal(&active.child, "-STOP");
    }
}

fn resume_worker(state: &mut WorkerState) {
    state.paused = false;
    if let Some(active) = state.playing.as_ref() {
        signal(&active.child, "-CONT");
    }
}

fn send_finished(tx: &SyncSender<SpeakEvent>, request: &SpeakRequest, outcome: Result<(), String>) {
    send_event(tx, request, SpeakEventKind::Finished(outcome));
}

fn send_event(tx: &SyncSender<SpeakEvent>, request: &SpeakRequest, kind: SpeakEventKind) {
    let _ = tx.send(SpeakEvent {
        generation: request.generation,
        document_id: request.document_id,
        revision: request.revision,
        segment_index: request.segment_index,
        kind,
    });
}

fn discard_future(state: &mut WorkerState) {
    state.next_segment = None;
    state.waiting.clear();
    state.synthesis.clear();
    state.prepared.clear();
}

fn reset_worker(state: &mut WorkerState) {
    if let Some(mut active) = state.playing.take() {
        let _ = active.child.kill();
        let _ = active.child.wait();
        // PreparedAudio cleanup is RAII and also covers buffered-but-never-played chunks.
    }
    state.generation = None;
    state.next_segment = None;
    state.paused = false;
    state.waiting.clear();
    // Dropping synthesis receivers makes late bounded network results unpublishable. The helper
    // threads may still run until their transport timeout, but they cannot start audio afterward.
    state.synthesis.clear();
    state.prepared.clear();
    state.last_boundary = None;
}

fn spawn_system_speech(request: &SpeakRequest) -> Result<Child, String> {
    let mut command = if cfg!(target_os = "macos") {
        let mut c = Command::new("/usr/bin/say");
        c.arg("-r").arg(format!(
            "{}",
            (request.speed.clamp(0.5, 2.0) * 190.0) as u32
        ));
        if !request.voice.trim().is_empty() {
            c.arg("-v").arg(&request.voice);
        }
        c.arg(&request.text);
        c
    } else if cfg!(target_os = "windows") {
        let mut c = Command::new("powershell.exe");
        c.args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Add-Type -AssemblyName System.Speech; $s=New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.Speak($env:INKVAULT_SPEECH_TEXT)",
        ]);
        c.env("INKVAULT_SPEECH_TEXT", &request.text);
        c
    } else {
        let mut c = Command::new("spd-say");
        c.arg("--wait").arg(&request.text);
        c
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("system speech backend unavailable: {error}"))
}

fn signal(child: &Child, signal: &str) {
    #[cfg(unix)]
    {
        let _ = Command::new("/bin/kill")
            .arg(signal)
            .arg(child.id().to_string())
            .status();
    }
    #[cfg(not(unix))]
    {
        let _ = (child, signal);
    }
}

#[derive(Clone, Debug)]
pub struct RecordingRequest {
    pub segments: Vec<String>,
    pub output_stem: String,
    pub provider_suffix: String,
    pub backend: PluginTtsBackend,
    pub voice: String,
    pub model: String,
    pub speed: f32,
    pub style: String,
}

#[derive(Clone, Debug)]
pub enum RecordingEventKind {
    Started {
        total: usize,
    },
    Progress {
        rendered: usize,
        total: usize,
        metrics: SynthesisMetrics,
    },
    Finished {
        path: PathBuf,
        total: usize,
    },
    Failed {
        rendered: usize,
        total: usize,
        error: String,
    },
    Canceled,
}

#[derive(Clone, Debug)]
pub struct RecordingEvent {
    pub generation: u64,
    pub kind: RecordingEventKind,
}

pub struct ReadAloudRecorder {
    generation: Arc<AtomicU64>,
    results_tx: SyncSender<RecordingEvent>,
    pub results: Receiver<RecordingEvent>,
}

impl ReadAloudRecorder {
    #[must_use]
    pub fn spawn() -> Self {
        let (results_tx, results) = mpsc::sync_channel(RECORD_RESULT_CAPACITY);
        Self {
            generation: Arc::new(AtomicU64::new(0)),
            results_tx,
            results,
        }
    }

    pub fn start(&self, request: RecordingRequest) -> Result<u64, String> {
        if request.segments.is_empty() {
            return Err("there is no readable text to record".into());
        }
        let generation = self
            .generation
            .fetch_add(1, Ordering::AcqRel)
            .wrapping_add(1)
            .max(1);
        self.generation.store(generation, Ordering::Release);
        let generation_guard = self.generation.clone();
        let tx = self.results_tx.clone();
        thread::Builder::new()
            .name("inkvault-tts-recording".into())
            .spawn(move || record_worker(generation, generation_guard, request, tx))
            .map_err(|error| format!("could not start TTS recording worker: {error}"))?;
        Ok(generation)
    }
}

fn record_worker(
    generation: u64,
    generation_guard: Arc<AtomicU64>,
    request: RecordingRequest,
    tx: SyncSender<RecordingEvent>,
) {
    let total = request.segments.len();
    let output_stem = request.output_stem.clone();
    let provider_suffix = request.provider_suffix.clone();
    let _ = tx.send(RecordingEvent {
        generation,
        kind: RecordingEventKind::Started { total },
    });
    let mut assembler = tts_host::RecordingAssembler::default();
    for (index, text) in request.segments.into_iter().enumerate() {
        if generation_guard.load(Ordering::Acquire) != generation {
            let _ = tx.send(RecordingEvent {
                generation,
                kind: RecordingEventKind::Canceled,
            });
            return;
        }
        let characters = text.chars().count();
        let rendered = tts_host::synthesize_with_retry(
            &request.backend,
            text,
            request.voice.clone(),
            request.model.clone(),
            request.speed,
            request.style.clone(),
        );
        let rendered = match rendered {
            Ok(rendered) => rendered,
            Err(error) => {
                let _ = tx.send(RecordingEvent {
                    generation,
                    kind: RecordingEventKind::Failed {
                        rendered: index,
                        total,
                        error: error.to_string(),
                    },
                });
                return;
            }
        };
        if generation_guard.load(Ordering::Acquire) != generation {
            let _ = tx.send(RecordingEvent {
                generation,
                kind: RecordingEventKind::Canceled,
            });
            return;
        }
        let metrics = SynthesisMetrics {
            characters,
            render_seconds: rendered.render_duration.as_secs_f64(),
            audio_seconds: tts_host::audio_duration_seconds(&rendered.output),
            trailing_silence_seconds: tts_host::trailing_silence_seconds(&rendered.output),
            attempts: rendered.attempts,
        };
        if let Err(error) = assembler.append(rendered.output) {
            let _ = tx.send(RecordingEvent {
                generation,
                kind: RecordingEventKind::Failed {
                    rendered: index,
                    total,
                    error: error.to_string(),
                },
            });
            return;
        }
        let _ = tx.send(RecordingEvent {
            generation,
            kind: RecordingEventKind::Progress {
                rendered: index + 1,
                total,
                metrics,
            },
        });
    }
    if generation_guard.load(Ordering::Acquire) != generation {
        let _ = tx.send(RecordingEvent {
            generation,
            kind: RecordingEventKind::Canceled,
        });
        return;
    }
    match assembler.finish_to_downloads_named(&output_stem, &provider_suffix) {
        Ok(path) => {
            let _ = tx.send(RecordingEvent {
                generation,
                kind: RecordingEventKind::Finished { path, total },
            });
        }
        Err(error) => {
            let _ = tx.send(RecordingEvent {
                generation,
                kind: RecordingEventKind::Failed {
                    rendered: total,
                    total,
                    error: error.to_string(),
                },
            });
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RecordingStatus {
    #[default]
    Idle,
    Rendering,
    Finished,
    Error,
}

#[derive(Clone, Debug, Default)]
pub struct RecordingState {
    pub generation: u64,
    pub status: RecordingStatus,
    pub rendered: usize,
    pub total: usize,
    pub last_metrics: Option<SynthesisMetrics>,
    pub output_path: Option<PathBuf>,
    pub error: Option<String>,
}

impl RecordingState {
    pub fn begin(&mut self, generation: u64, total: usize) {
        self.generation = generation;
        self.status = RecordingStatus::Rendering;
        self.rendered = 0;
        self.total = total;
        self.last_metrics = None;
        self.output_path = None;
        self.error = None;
    }

    pub fn cancel(&mut self) {
        // Invalidate progress that may arrive after the UI-side cancel gesture while a bounded
        // provider request is still returning. A later recording start installs the recorder's
        // fresh generation explicitly through `begin`.
        self.generation = self.generation.wrapping_add(1).max(1);
        self.status = RecordingStatus::Idle;
        self.rendered = 0;
        self.total = 0;
        self.last_metrics = None;
        self.output_path = None;
        self.error = None;
    }

    pub fn apply(&mut self, event: &RecordingEvent) -> bool {
        if event.generation != self.generation {
            return false;
        }
        match &event.kind {
            RecordingEventKind::Started { total } => {
                self.status = RecordingStatus::Rendering;
                self.total = *total;
            }
            RecordingEventKind::Progress {
                rendered,
                total,
                metrics,
            } => {
                self.status = RecordingStatus::Rendering;
                self.rendered = *rendered;
                self.total = *total;
                self.last_metrics = Some(*metrics);
            }
            RecordingEventKind::Finished { path, total } => {
                self.status = RecordingStatus::Finished;
                self.rendered = *total;
                self.total = *total;
                self.output_path = Some(path.clone());
            }
            RecordingEventKind::Failed {
                rendered,
                total,
                error,
            } => {
                self.status = RecordingStatus::Error;
                self.rendered = *rendered;
                self.total = *total;
                self.error = Some(error.clone());
            }
            RecordingEventKind::Canceled => self.cancel(),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::{
        SourceOffset,
        speech::{SpeechScope, SpeechSegmentKind},
    };

    fn plan() -> SpeechPlan {
        SpeechPlan {
            document_id: DocumentId(1),
            revision: Revision(2),
            scope: SpeechScope::FromCaret,
            start_index: 0,
            segments: vec![
                SpeechSegment {
                    text: "a".into(),
                    source: SourceOffset(0)..SourceOffset(1),
                    source_ranges: vec![SourceOffset(0)..SourceOffset(1)],
                    paragraph: 0,
                    paragraph_end: 0,
                    kind: SpeechSegmentKind::Sentence,
                },
                SpeechSegment {
                    text: "b".into(),
                    source: SourceOffset(2)..SourceOffset(3),
                    source_ranges: vec![SourceOffset(2)..SourceOffset(3)],
                    paragraph: 1,
                    paragraph_end: 1,
                    kind: SpeechSegmentKind::Sentence,
                },
            ],
        }
    }

    fn request(generation: u64, segment_index: usize) -> SpeakRequest {
        SpeakRequest {
            generation,
            document_id: DocumentId(1),
            revision: Revision(2),
            segment_index,
            text: format!("segment {segment_index}"),
            backend: SpeechBackend::System,
            voice: String::new(),
            model: String::new(),
            speed: 1.0,
            style: String::new(),
        }
    }

    #[test]
    fn state_constructor_keeps_private_audible_invariant() {
        let state = ReadAloudState::with_follow(false);
        assert!(!state.follow);
        assert!(!state.is_audible());
        assert_eq!(state.status, PlaybackStatus::Idle);
    }

    #[test]
    fn failed_start_does_not_leave_session_stuck_preparing() {
        let mut state = ReadAloudState::default();
        let mut empty = plan();
        empty.segments.clear();
        empty.start_index = 0;
        assert!(state.start(empty).is_none());
        assert_eq!(state.status, PlaybackStatus::Idle);
        assert!(state.plan.is_none());
        assert_eq!(state.generation, 0);
    }

    #[test]
    fn stale_result_checks_document_and_revision() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).unwrap();
        assert!(!state.completed(&SpeakEvent {
            generation,
            document_id: DocumentId(9),
            revision: Revision(2),
            segment_index: 0,
            kind: SpeakEventKind::Finished(Ok(())),
        }));
        assert_eq!(state.index, 0);
    }

    #[test]
    fn sentence_completion_advances_but_keeps_generation() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).unwrap();
        assert!(state.completed(&SpeakEvent {
            generation,
            document_id: DocumentId(1),
            revision: Revision(2),
            segment_index: 0,
            kind: SpeakEventKind::Finished(Ok(())),
        }));
        assert_eq!(state.generation, generation);
        assert_eq!(state.index, 1);
        assert_eq!(state.status, PlaybackStatus::Preparing);
    }

    #[test]
    fn preparing_can_be_paused_while_network_audio_is_pending() {
        let mut state = ReadAloudState::default();
        let _ = state.start(plan()).unwrap();
        assert!(state.pause());
        assert_eq!(state.status, PlaybackStatus::Paused);
        assert!(state.resume());
        assert_eq!(state.status, PlaybackStatus::Preparing);
    }

    #[test]
    fn slow_provider_unlocks_third_slot_only_after_next_chunk_is_ready() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).unwrap();
        let ready = |segment_index, audio_seconds, render_seconds| SpeakEvent {
            generation,
            document_id: DocumentId(1),
            revision: Revision(2),
            segment_index,
            kind: SpeakEventKind::Prepared(SynthesisMetrics {
                characters: 500,
                render_seconds,
                audio_seconds: Some(audio_seconds),
                trailing_silence_seconds: None,
                attempts: 1,
            }),
        };

        assert!(state.observe_worker_event(&ready(0, 1.0, 2.0)));
        assert!(!state.should_prefetch_third());
        assert!(state.started(&SpeakEvent {
            generation,
            document_id: DocumentId(1),
            revision: Revision(2),
            segment_index: 0,
            kind: SpeakEventKind::Started,
        }));
        assert!(!state.should_prefetch_third());
        assert!(state.observe_worker_event(&ready(1, 1.0, 2.0)));
        assert!(state.should_prefetch_third());
    }

    #[test]
    fn fast_provider_does_not_enable_third_prefetch_slot() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).unwrap();
        assert!(state.observe_worker_event(&SpeakEvent {
            generation,
            document_id: DocumentId(1),
            revision: Revision(2),
            segment_index: 0,
            kind: SpeakEventKind::Prepared(SynthesisMetrics {
                characters: 500,
                render_seconds: 1.0,
                audio_seconds: Some(2.0),
                trailing_silence_seconds: None,
                attempts: 1,
            }),
        }));
        assert!(!state.should_prefetch_third());
    }

    #[test]
    fn recording_state_tracks_progress_and_ignores_stale_workers() {
        let mut state = RecordingState::default();
        state.begin(7, 3);
        assert!(!state.apply(&RecordingEvent {
            generation: 6,
            kind: RecordingEventKind::Progress {
                rendered: 1,
                total: 3,
                metrics: SynthesisMetrics::default(),
            },
        }));
        assert!(state.apply(&RecordingEvent {
            generation: 7,
            kind: RecordingEventKind::Progress {
                rendered: 2,
                total: 3,
                metrics: SynthesisMetrics {
                    characters: 480,
                    render_seconds: 1.5,
                    audio_seconds: Some(2.0),
                    trailing_silence_seconds: None,
                    attempts: 2,
                },
            },
        }));
        assert_eq!(state.status, RecordingStatus::Rendering);
        assert_eq!(state.rendered, 2);
        assert_eq!(state.last_metrics.unwrap().attempts, 2);
    }

    #[test]
    fn recording_cancel_invalidates_late_progress_from_the_old_worker() {
        let mut state = RecordingState::default();
        state.begin(7, 3);
        state.cancel();
        assert_eq!(state.status, RecordingStatus::Idle);
        assert!(!state.apply(&RecordingEvent {
            generation: 7,
            kind: RecordingEventKind::Progress {
                rendered: 1,
                total: 3,
                metrics: SynthesisMetrics::default(),
            },
        }));
    }

    #[test]
    fn highlight_becomes_audible_only_after_worker_started_event() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).unwrap();
        assert!(!state.is_audible());
        assert!(state.started(&SpeakEvent {
            generation,
            document_id: DocumentId(1),
            revision: Revision(2),
            segment_index: 0,
            kind: SpeakEventKind::Started,
        }));
        assert!(state.is_audible());
        assert_eq!(state.status, PlaybackStatus::Playing);
    }

    #[test]
    fn worker_waits_are_short_only_when_work_is_active() {
        assert!(PLAYBACK_POLL_INTERVAL < SYNTHESIS_POLL_INTERVAL);
        assert!(SYNTHESIS_POLL_INTERVAL < IDLE_WORKER_WAIT);
        let mut state = WorkerState::default();
        assert_eq!(worker_wait_timeout(&state), IDLE_WORKER_WAIT);

        let (tx, rx) = mpsc::sync_channel(1);
        state.synthesis.push(PendingSynthesis {
            request: request(7, 0),
            receiver: rx,
        });
        assert_eq!(worker_wait_timeout(&state), SYNTHESIS_POLL_INTERVAL);
        drop(tx);
    }

    #[test]
    fn next_chunk_keeps_generation_and_future_buffer_entries() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).expect("plan starts");
        state.buffer.insert(
            0,
            BufferItemDebug {
                state: BufferItemState::Playing,
                metrics: None,
            },
        );
        state.buffer.insert(
            1,
            BufferItemDebug {
                state: BufferItemState::Ready,
                metrics: None,
            },
        );

        let (same_generation, segment) = state
            .move_next_preserving_buffer()
            .expect("second segment exists");

        assert_eq!(same_generation, generation);
        assert_eq!(state.generation, generation);
        assert_eq!(state.index, 1);
        assert_eq!(segment.text, "b");
        assert!(!state.buffer.contains_key(&0));
        assert_eq!(
            state.buffer.get(&1).map(|entry| entry.state),
            Some(BufferItemState::Ready)
        );
    }

    #[test]
    fn worker_skip_to_preserves_target_and_future_prefetch() {
        let mut state = WorkerState {
            generation: Some(7),
            next_segment: Some(0),
            ..Default::default()
        };
        state.waiting.push_back(request(7, 0));
        state.waiting.push_back(request(7, 2));
        state.prepared.insert(
            1,
            PreparedSpeech {
                request: request(7, 1),
                payload: Ok(PreparedPayload::System),
                prepared_at: Instant::now(),
            },
        );

        skip_worker_to(&mut state, 7, 1);

        assert_eq!(state.generation, Some(7));
        assert_eq!(state.next_segment, Some(1));
        assert!(state.prepared.contains_key(&1));
        assert_eq!(state.waiting.len(), 1);
        assert_eq!(state.waiting[0].segment_index, 2);
    }

    #[test]
    fn worker_queue_deduplicates_prefetched_segment_indices() {
        let mut state = WorkerState::default();
        accept_request(&mut state, request(7, 3));
        accept_request(&mut state, request(7, 4));
        accept_request(&mut state, request(7, 4));
        accept_request(&mut state, request(7, 5));
        assert_eq!(state.next_segment, Some(3));
        assert_eq!(state.waiting.len(), 3);
        assert_eq!(state.waiting[0].segment_index, 3);
        assert_eq!(state.waiting[1].segment_index, 4);
        assert_eq!(state.waiting[2].segment_index, 5);
    }

    #[test]
    fn new_generation_drops_old_prefetch_window() {
        let mut state = WorkerState::default();
        accept_request(&mut state, request(7, 3));
        accept_request(&mut state, request(7, 4));
        accept_request(&mut state, request(8, 1));
        assert_eq!(state.generation, Some(8));
        assert_eq!(state.next_segment, Some(1));
        assert_eq!(state.waiting.len(), 1);
        assert_eq!(state.waiting[0].segment_index, 1);
    }
}
