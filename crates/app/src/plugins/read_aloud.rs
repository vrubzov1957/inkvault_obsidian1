use super::tts_host::{self, PluginTtsBackend};
use crate::render_telemetry;
use inkvault_core::{
    DocumentId, Revision,
    session::TtsRequestMode,
    speech::{SpeechPlan, SpeechSegment},
};
use std::{
    collections::{BTreeMap, VecDeque},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError},
    },
    thread,
    time::{Duration, Instant},
};

pub const READ_ALOUD_BASE_PREFETCH_AHEAD: usize = 2;
pub const READ_ALOUD_SLOW_PREFETCH_AHEAD: usize = 3;
const MAX_SYNTHESIS_IN_FLIGHT: usize = 3;
const PREFETCH_RETRY_ATTEMPTS: u8 = 2;
const READ_ALOUD_CACHE_MAX_ITEMS: usize = 24;
const READ_ALOUD_CACHE_MAX_BYTES: u64 = 64 * 1024 * 1024;
// A 20 ms worker sleep used to sit directly on every segment boundary: the child could finish
// immediately after a poll and the prepared successor would not be launched until the next
// timeout. Poll an active process tightly enough that stitching latency stays below an audible
// scheduling gap while retaining the coarse idle wait when nothing is playing.
const PLAYBACK_POLL_INTERVAL: Duration = Duration::from_millis(2);
const SYNTHESIS_POLL_INTERVAL: Duration = Duration::from_millis(5);
const IDLE_WORKER_WAIT: Duration = Duration::from_millis(20);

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
    pub request_mode: TtsRequestMode,
}

#[derive(Clone, Debug)]
pub enum SpeakEventKind {
    Queued,
    Synthesizing,
    Retrying {
        next_attempt: u8,
        delay: Duration,
        foreground_only: bool,
    },
    Prepared(SynthesisMetrics),
    Cached,
    CacheEvicted,
    Cleared,
    /// The chunk is now audible, starting `offset` seconds into its own audio.
    ///
    /// The offset is not always zero: a resume replays a chunk the pause interrupted, and the
    /// platform player has no seek, so the worker hands it a file trimmed to the paused position.
    /// The worker is therefore the authority on where the audio starts, and the UI seeds its
    /// in-chunk clock from this number rather than assuming a fresh chunk.
    Started {
        offset: Duration,
    },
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
    Empty,
    Waiting,
    Rendering,
    Retrying,
    Ready,
    Cached,
    Playing,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetryDebug {
    pub next_attempt: u8,
    pub delay: Duration,
    pub foreground_only: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BufferItemDebug {
    pub state: BufferItemState,
    pub metrics: Option<SynthesisMetrics>,
    pub cached: bool,
    pub retry: Option<RetryDebug>,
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

/// The chunk a pause took off the player, and how far into it the audio had already got.
///
/// The offset is the only thing that survives a pause: the player itself is killed (it cannot be
/// frozen in place without the audio device draining the samples it had already queued), so a resume
/// has to rebuild playback from a number rather than from a suspended process.
struct PausedChunk {
    request: SpeakRequest,
    offset: Duration,
}

/// A platform player we started and have **not** killed.
///
/// That "not killed" part is the whole of the completion rule. Pause takes the player away (see
/// `pause_worker`), and `Stop`/`SkipTo` take it away too, so a child that is still here has never
/// been signalled by us: if it exits with success it reached the end of its own input, and the chunk
/// was spoken. No duration, no tolerance, no inference.
struct PlayingChild {
    child: Child,
    request: SpeakRequest,
    started_at: Instant,
    /// How far into the chunk this player's own input begins.
    ///
    /// Zero for a chunk played from its start, and the paused position for a player handed a file
    /// the resume trimmed. Without it a second pause in the same chunk would measure its offset
    /// from the trimmed player's start and quietly rewind the position by everything the earlier
    /// pauses had already covered.
    started_offset: Duration,
    deadline: Instant,
    /// Keeps the private prepared file alive until the platform player has finished.
    _prepared_audio: Option<tts_host::PreparedAudio>,
}

struct PreparedSynthesis {
    payload: PreparedPayload,
    audio_seconds: Option<f64>,
    trailing_silence_seconds: Option<f64>,
}

struct QueuedSynthesis {
    request: SpeakRequest,
    attempt: u8,
    first_started: Option<Instant>,
    not_before: Instant,
    foreground_only: bool,
}

impl QueuedSynthesis {
    fn initial(request: SpeakRequest) -> Self {
        Self {
            request,
            attempt: 1,
            first_started: None,
            not_before: Instant::now(),
            foreground_only: false,
        }
    }
}

struct PendingSynthesis {
    request: SpeakRequest,
    receiver: Receiver<Result<PreparedSynthesis, tts_host::TtsHostError>>,
    cancellation: tts_host::TtsCancellation,
    attempt: u8,
    first_started: Instant,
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
    audio_seconds: Option<f64>,
}

#[derive(Clone, Copy)]
struct PlaybackBoundary {
    generation: u64,
    segment_index: usize,
    observed_at: Instant,
}

struct CachedPreparedAudio {
    request: SpeakRequest,
    audio: tts_host::PreparedAudio,
    metrics: SynthesisMetrics,
    last_used: u64,
}

#[derive(Default)]
struct WorkerState {
    generation: Option<u64>,
    next_segment: Option<usize>,
    paused: bool,
    /// The chunk a pause took off the player, kept so a resume can start it again at the position it
    /// had reached. Pause *kills* the player rather than stopping it, so nothing survives on the
    /// process side to continue.
    paused_chunk: Option<PausedChunk>,
    /// Where the next start of this segment should begin, as `(segment_index, offset)`.
    ///
    /// Set by `resume_worker` and consumed by the `start_prepared` that follows, which is the single
    /// place a chunk becomes audible. It is keyed by segment so a seek landing between the pause and
    /// the resume cannot apply a stale position to a different chunk.
    resume_offset: Option<(usize, Duration)>,
    waiting: VecDeque<QueuedSynthesis>,
    synthesis: Vec<PendingSynthesis>,
    prepared: BTreeMap<usize, PreparedSpeech>,
    cache: BTreeMap<usize, CachedPreparedAudio>,
    cache_bytes: u64,
    cache_tick: u64,
    playing: Option<PlayingChild>,
    last_boundary: Option<PlaybackBoundary>,
}

#[derive(Clone, Copy, Debug)]
enum RequestAcceptance {
    Ignored,
    Queued,
    Cached(SynthesisMetrics),
}

fn same_render_request(left: &SpeakRequest, right: &SpeakRequest) -> bool {
    if left.generation != right.generation
        || left.document_id != right.document_id
        || left.revision != right.revision
        || left.segment_index != right.segment_index
        || left.text != right.text
        || left.voice != right.voice
        || left.model != right.model
        || left.speed.to_bits() != right.speed.to_bits()
        || left.style != right.style
    {
        return false;
    }
    match (&left.backend, &right.backend) {
        (SpeechBackend::System, SpeechBackend::System) => true,
        (SpeechBackend::Plugin(left), SpeechBackend::Plugin(right)) => {
            left.plugin_id == right.plugin_id
                && left.component_path == right.component_path
                && left.provider.id == right.provider.id
                && left
                    .origin
                    .as_ref()
                    .map(|origin| (&origin.id, &origin.origin))
                    == right
                        .origin
                        .as_ref()
                        .map(|origin| (&origin.id, &origin.origin))
        }
        _ => false,
    }
}

fn cache_prepared_audio(
    state: &mut WorkerState,
    request: &SpeakRequest,
    audio: &tts_host::PreparedAudio,
    metrics: SynthesisMetrics,
    tx: &Sender<SpeakEvent>,
) {
    let bytes = audio.byte_len();
    if bytes == 0 || bytes > READ_ALOUD_CACHE_MAX_BYTES {
        return;
    }
    if let Some(previous) = state.cache.remove(&request.segment_index) {
        state.cache_bytes = state.cache_bytes.saturating_sub(previous.audio.byte_len());
        send_event(tx, &previous.request, SpeakEventKind::CacheEvicted);
    }
    state.cache_tick = state.cache_tick.wrapping_add(1).max(1);
    state.cache_bytes = state.cache_bytes.saturating_add(bytes);
    state.cache.insert(
        request.segment_index,
        CachedPreparedAudio {
            request: request.clone(),
            audio: audio.clone(),
            metrics,
            last_used: state.cache_tick,
        },
    );
    send_event(tx, request, SpeakEventKind::Cached);

    while state.cache.len() > READ_ALOUD_CACHE_MAX_ITEMS
        || state.cache_bytes > READ_ALOUD_CACHE_MAX_BYTES
    {
        let Some((&evict_index, _)) = state
            .cache
            .iter()
            .min_by_key(|(_, cached)| cached.last_used)
        else {
            break;
        };
        let Some(evicted) = state.cache.remove(&evict_index) else {
            break;
        };
        state.cache_bytes = state.cache_bytes.saturating_sub(evicted.audio.byte_len());
        send_event(tx, &evicted.request, SpeakEventKind::CacheEvicted);
    }
}

fn materialize_cached_request(
    state: &mut WorkerState,
    request: &SpeakRequest,
) -> Option<SynthesisMetrics> {
    let (audio, metrics) = {
        let cached = state.cache.get(&request.segment_index)?;
        if !same_render_request(&cached.request, request) {
            return None;
        }
        (cached.audio.clone(), cached.metrics)
    };
    state.cache_tick = state.cache_tick.wrapping_add(1).max(1);
    if let Some(cached) = state.cache.get_mut(&request.segment_index) {
        cached.last_used = state.cache_tick;
    }
    state.prepared.insert(
        request.segment_index,
        PreparedSpeech {
            request: request.clone(),
            payload: Ok(PreparedPayload::Audio(audio)),
            prepared_at: Instant::now(),
            audio_seconds: metrics.audio_seconds,
        },
    );
    Some(metrics)
}

/// Playback scheduler mailbox.
///
/// Both directions are deliberately unbounded. A bounded `sync_channel` makes `send` block, and the
/// worker publishes several events per segment. Because the consumer is the GPUI `tick` loop, a
/// single stalled or throttled frame (occluded window, App Nap, a slow tick) used to fill the
/// buffer and wedge the worker thread *inside* `send_event`: playback froze mid-chunk, no further
/// provider request was ever launched, the finished player process was never reaped, and the
/// session silently resumed minutes later when frames started again. Producer-side backpressure
/// belongs to the explicit prefetch window (`READ_ALOUD_*_PREFETCH_AHEAD`), not to the event pipe.
pub struct ReadAloudWorker {
    requests: Sender<WorkerRequest>,
    pub results: Receiver<SpeakEvent>,
}

impl ReadAloudWorker {
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::channel();
        let (result_tx, result_rx) = mpsc::channel();
        thread::Builder::new()
            .name("inkvault-read-aloud".into())
            .spawn(move || worker(rx, result_tx))
            .expect("spawn read aloud worker");
        Self {
            requests: tx,
            results: result_rx,
        }
    }

    /// Queue one segment. `false` only means the scheduler thread is gone.
    pub fn speak(&self, request: SpeakRequest) -> bool {
        self.requests
            .send(WorkerRequest::Queue(Box::new(request)))
            .is_ok()
    }

    pub fn pause(&self) {
        let _ = self.requests.send(WorkerRequest::Pause);
    }

    pub fn resume(&self) {
        let _ = self.requests.send(WorkerRequest::Resume);
    }

    pub fn stop(&self) {
        let _ = self.requests.send(WorkerRequest::Stop);
    }

    pub fn skip_to(&self, generation: u64, segment_index: usize) {
        let _ = self.requests.send(WorkerRequest::SkipTo {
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
    /// A player can exit in the tiny window between the UI accepting Pause and the worker
    /// processing it. Hold that already-produced terminal event until Resume so Pause never
    /// advances the visible/logical chunk index.
    deferred_finished: Option<SpeakEvent>,
    /// A plan restored from the per-file store has no worker queue behind it: it is paused so the
    /// reader can come back to it, but pressing Play must queue the chunk rather than send `Resume`
    /// to a worker that never saw it (iteration 119, item 2).
    restored_without_player: bool,
}

/// What [`ReadAloudState::started`] decided about a worker `Started` event.
///
/// Three outcomes because the caller's duties differ: only [`StartedDecision::Adopted`] anchors
/// the audible clock; only [`StartedDecision::StrayWhilePaused`] obliges the caller to re-assert
/// the pause so the stray playback is actually killed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StartedDecision {
    /// The chunk is now the audible one.
    Adopted,
    /// Audio began behind a pause. The state did not adopt it; the caller must send the pause
    /// again so the worker kills the player it should never have started.
    StrayWhilePaused,
    /// The event names another generation, plan, revision or chunk; nothing to do.
    Ignored,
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
        self.deferred_finished = None;
        self.restored_without_player = false;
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
            BufferItemState::Ready | BufferItemState::Cached | BufferItemState::Playing
        );
        let next_ready = matches!(
            self.buffer_item(self.index.saturating_add(1)).state,
            BufferItemState::Ready | BufferItemState::Cached
        );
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
            SpeakEventKind::Queued => {
                item.state = BufferItemState::Waiting;
                item.retry = None;
            }
            SpeakEventKind::Synthesizing => {
                item.state = BufferItemState::Rendering;
                item.retry = None;
            }
            SpeakEventKind::Retrying {
                next_attempt,
                delay,
                foreground_only,
            } => {
                item.state = BufferItemState::Retrying;
                item.retry = Some(RetryDebug {
                    next_attempt: *next_attempt,
                    delay: *delay,
                    foreground_only: *foreground_only,
                });
            }
            SpeakEventKind::Prepared(metrics) => {
                item.state = BufferItemState::Ready;
                item.metrics = Some(*metrics);
                item.retry = None;
                if metrics
                    .audio_realtime_factor()
                    .is_some_and(|factor| factor <= 1.0)
                {
                    self.slow_prefetch = true;
                }
            }
            SpeakEventKind::Cached => {
                item.cached = true;
                if matches!(
                    item.state,
                    BufferItemState::Empty | BufferItemState::Waiting
                ) {
                    item.state = BufferItemState::Cached;
                }
            }
            SpeakEventKind::CacheEvicted => {
                item.cached = false;
                if item.state == BufferItemState::Cached {
                    item.state = BufferItemState::Empty;
                }
            }
            SpeakEventKind::Cleared => {
                item.retry = None;
                if item.cached {
                    item.state = BufferItemState::Cached;
                } else if item.state != BufferItemState::Playing {
                    item.state = BufferItemState::Empty;
                }
            }
            SpeakEventKind::Started { .. } => {
                item.state = BufferItemState::Playing;
                item.retry = None;
            }
            SpeakEventKind::Finished(Ok(())) => item.retry = None,
            SpeakEventKind::Finished(Err(_)) => {
                item.state = BufferItemState::Failed;
                item.retry = None;
            }
        }
        true
    }

    pub fn started(&mut self, event: &SpeakEvent) -> StartedDecision {
        let Some(plan) = self.plan.as_ref() else {
            return StartedDecision::Ignored;
        };
        if event.generation != self.generation
            || !matches!(&event.kind, SpeakEventKind::Started { .. })
        {
            return StartedDecision::Ignored;
        }
        // A start that arrives behind a pause is a stray, not a resume: the reader pressed pause,
        // the pause was already delivered to the worker, so audio that begins anyway lost a race
        // (a worker reset that cleared the paused flag, a player that outlived its kill). The
        // iteration-87 report measured the old behaviour — `audible` set while the status stayed
        // `Paused`, which is the reader's "the plan starts playing by itself" — so the state
        // refuses to adopt it and the caller re-asserts the pause instead. A real resume re-queues
        // the chunk itself and its `Started` arrives after that, with the status long since
        // `Preparing`. The refusal covers any chunk of this generation: audio the reader never
        // asked for is stray wherever in the plan it claims to be.
        if self.status == PlaybackStatus::Paused {
            return StartedDecision::StrayWhilePaused;
        }
        if event.document_id != plan.document_id
            || event.revision != plan.revision
            || event.segment_index != self.index
        {
            return StartedDecision::Ignored;
        }
        self.audible = true;
        self.status = PlaybackStatus::Playing;
        StartedDecision::Adopted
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
            if let Some(event) = self.deferred_finished.take() {
                let _ = self.completed(&event);
            }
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
        self.deferred_finished = None;
        self.restored_without_player = false;
    }

    /// Take the live plan out of the worker's hands and return it for per-file storage.
    ///
    /// The worker is stopped by the caller, which is what makes "only one plan plays" true by
    /// construction: the plan that leaves the active slot has no player left. The returned index is
    /// the chunk the reader was on, so a later restore resumes the same place rather than the top.
    pub fn suspend(&mut self) -> Option<(SpeechPlan, usize)> {
        let plan = self.plan.take()?;
        let index = self.index;
        self.stop();
        Some((plan, index))
    }

    /// Put a suspended plan back in the active slot, paused and silent.
    ///
    /// No worker request is sent: the plan is visible to the reader and its transport says "paused",
    /// and [`Self::take_restored`] tells the Play handler that it must queue the chunk instead of
    /// asking a worker to resume audio it has never prepared.
    pub fn restore(&mut self, plan: SpeechPlan, index: usize) -> bool {
        if index >= plan.segments.len() {
            return false;
        }
        self.generation = self.generation.wrapping_add(1).max(1);
        self.index = index;
        self.status = PlaybackStatus::Paused;
        self.audible = false;
        self.error = None;
        self.buffer.clear();
        self.slow_prefetch = false;
        self.deferred_finished = None;
        self.restored_without_player = true;
        self.plan = Some(plan);
        true
    }

    /// Whether the paused plan came from the per-file store and has no worker queue behind it.
    ///
    /// Consumed by the Play handler when it has decided to queue the chunk; a restored plan that is
    /// simply left paused keeps the flag.
    pub fn take_restored_without_player(&mut self) -> bool {
        std::mem::take(&mut self.restored_without_player)
    }

    /// Seek within the immutable speech plan without changing generation. The worker can reuse
    /// prepared session audio for backward/forward seeks and cancels only transient work that is
    /// no longer useful.
    pub fn seek_preserving_buffer(&mut self, segment_index: usize) -> Option<(u64, SpeechSegment)> {
        let segment = self.plan.as_ref()?.segments.get(segment_index)?.clone();
        self.index = segment_index;
        self.status = PlaybackStatus::Preparing;
        self.audible = false;
        self.error = None;
        self.deferred_finished = None;
        self.restored_without_player = false;
        Some((self.generation, segment))
    }

    pub fn retry_current_preserving_buffer(&mut self) -> Option<(u64, SpeechSegment)> {
        if self.status != PlaybackStatus::Error {
            return None;
        }
        self.seek_preserving_buffer(self.index)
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
        if self.status == PlaybackStatus::Paused {
            self.audible = false;
            self.deferred_finished = Some(event.clone());
            return true;
        }
        self.audible = false;
        match outcome {
            Err(error) => {
                self.status = PlaybackStatus::Error;
                self.error = Some(error.clone());
            }
            Ok(()) => {
                self.error = None;
                if let Some(item) = self.buffer.get_mut(&event.segment_index) {
                    item.state = if item.cached {
                        BufferItemState::Cached
                    } else {
                        BufferItemState::Empty
                    };
                }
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

fn worker(rx: Receiver<WorkerRequest>, tx: Sender<SpeakEvent>) {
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

fn handle_worker_request(state: &mut WorkerState, request: WorkerRequest, tx: &Sender<SpeakEvent>) {
    match request {
        WorkerRequest::Queue(request) => match accept_request(state, (*request).clone()) {
            RequestAcceptance::Ignored => {}
            RequestAcceptance::Queued => send_event(tx, &request, SpeakEventKind::Queued),
            RequestAcceptance::Cached(metrics) => {
                send_event(tx, &request, SpeakEventKind::Cached);
                send_event(tx, &request, SpeakEventKind::Prepared(metrics));
            }
        },
        WorkerRequest::SkipTo {
            generation,
            segment_index,
        } => skip_worker_to(state, generation, segment_index, tx),
        WorkerRequest::Pause => pause_worker(state),
        WorkerRequest::Resume => resume_worker(state, tx),
        WorkerRequest::Stop => reset_worker(state),
    }
}

fn skip_worker_to(
    state: &mut WorkerState,
    generation: u64,
    segment_index: usize,
    tx: &Sender<SpeakEvent>,
) {
    if state.generation != Some(generation) {
        return;
    }
    let previous = state.next_segment;
    let moving_backward = previous.is_some_and(|current| segment_index < current);
    let prepared_hit = state.prepared.contains_key(&segment_index);
    let cache_hit = state.cache.contains_key(&segment_index);
    let synthesis_hit = state
        .synthesis
        .iter()
        .any(|pending| pending.request.segment_index == segment_index);
    let waiting_hit = state
        .waiting
        .iter()
        .any(|queued| queued.request.segment_index == segment_index);

    if let Some(mut active) = state.playing.take() {
        if active.request.generation == generation && active.request.segment_index != segment_index
        {
            let _ = active.child.kill();
            let _ = active.child.wait();
            #[cfg(target_os = "windows")]
            if active._prepared_audio.is_some() {
                tts_host::cleanup_prepared_audio_control(&active.child);
            }
            send_event(tx, &active.request, SpeakEventKind::Cleared);
        } else {
            state.playing = Some(active);
        }
    }

    if moving_backward {
        for pending in state.synthesis.drain(..) {
            pending.cancellation.cancel();
            send_event(tx, &pending.request, SpeakEventKind::Cleared);
        }
        for queued in state.waiting.drain(..) {
            send_event(tx, &queued.request, SpeakEventKind::Cleared);
        }
        for (_, prepared) in std::mem::take(&mut state.prepared) {
            send_event(tx, &prepared.request, SpeakEventKind::Cleared);
        }
    } else {
        state.waiting.retain(|queued| {
            let keep = queued.request.generation == generation
                && queued.request.segment_index >= segment_index;
            if !keep {
                send_event(tx, &queued.request, SpeakEventKind::Cleared);
            }
            keep
        });
        let mut retained = Vec::with_capacity(state.synthesis.len());
        for pending in state.synthesis.drain(..) {
            if pending.request.generation == generation
                && pending.request.segment_index >= segment_index
            {
                retained.push(pending);
            } else {
                pending.cancellation.cancel();
                send_event(tx, &pending.request, SpeakEventKind::Cleared);
            }
        }
        state.synthesis = retained;
        state.prepared.retain(|index, prepared| {
            let keep = *index >= segment_index && prepared.request.generation == generation;
            if !keep {
                send_event(tx, &prepared.request, SpeakEventKind::Cleared);
            }
            keep
        });
    }

    if let Some(queued) = state
        .waiting
        .iter_mut()
        .find(|queued| queued.request.segment_index == segment_index)
    {
        queued.foreground_only = false;
    }
    state.next_segment = Some(segment_index);
    state.paused = false;
    // A seek is an explicit "play this chunk", so any paused position is dropped: the target starts
    // at its beginning even if the pause happened to be inside that same segment.
    state.paused_chunk = None;
    state.resume_offset = None;
    state.last_boundary = None;
    if render_telemetry::enabled() {
        eprintln!(
            "[tts-telemetry] skip-to generation={} segment={} cache=prepared:{} session:{} synthesis:{} waiting:{} backward:{}",
            generation,
            segment_index,
            prepared_hit,
            cache_hit,
            synthesis_hit,
            waiting_hit,
            moving_backward,
        );
    }
}

fn accept_request(state: &mut WorkerState, request: SpeakRequest) -> RequestAcceptance {
    if state.generation != Some(request.generation) {
        reset_worker(state);
        state.generation = Some(request.generation);
        state.next_segment = Some(request.segment_index);
    }
    let expected = *state.next_segment.get_or_insert(request.segment_index);
    if request.segment_index < expected || request_is_known(state, request.segment_index) {
        return RequestAcceptance::Ignored;
    }
    if let Some(metrics) = materialize_cached_request(state, &request) {
        return RequestAcceptance::Cached(metrics);
    }
    state.waiting.push_back(QueuedSynthesis::initial(request));
    RequestAcceptance::Queued
}

fn request_is_known(state: &WorkerState, segment_index: usize) -> bool {
    state
        .playing
        .as_ref()
        .is_some_and(|active| active.request.segment_index == segment_index)
        || state
            .waiting
            .iter()
            .any(|queued| queued.request.segment_index == segment_index)
        || state
            .synthesis
            .iter()
            .any(|active| active.request.segment_index == segment_index)
        || state.prepared.contains_key(&segment_index)
}

fn poll_playback(state: &mut WorkerState, tx: &Sender<SpeakEvent>) -> bool {
    // Pausing owns the logical chunk boundary as well as the player process. Even if a platform
    // player races to terminal state at the same moment as Pause, do not publish `Finished` or
    // advance `next_segment` until Resume makes progress legal again.
    if state.paused {
        return false;
    }
    let Some(active) = state.playing.as_mut() else {
        return false;
    };
    if Instant::now() >= active.deadline {
        let request = active.request.clone();
        let _ = active.child.kill();
        let _ = active.child.wait();
        state.playing = None;
        state.last_boundary = None;
        send_finished(
            tx,
            &request,
            Err("audio player exceeded the bounded playback deadline".into()),
        );
        clear_transient_after_error(state, tx);
        return true;
    }
    match active.child.try_wait() {
        Ok(Some(status)) => {
            let request = active.request.clone();
            let process_elapsed = active.started_at.elapsed();
            #[cfg(target_os = "windows")]
            if active._prepared_audio.is_some() {
                tts_host::cleanup_prepared_audio_control(&active.child);
            }
            // Dropping `PlayingChild` releases its playback reference; the bounded session cache may keep the file alive.
            state.playing = None;
            // A clean exit is a finished chunk, with nothing to qualify it: this child was never
            // killed by us (pause, stop and skip all take it away), so reaching the end of its input
            // is the only way it can exit successfully. Iteration 52 tried to infer "the pause
            // drained it" from the measured duration instead; that guess fired on genuine
            // completions and replayed the same chunk forever.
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
                    .any(|queued| queued.request.segment_index == next_index)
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
                clear_transient_after_error(state, tx);
            }
            true
        }
        Err(error) => {
            let request = active.request.clone();
            state.playing = None;
            state.last_boundary = None;
            send_finished(tx, &request, Err(error.to_string()));
            clear_transient_after_error(state, tx);
            true
        }
        Ok(None) => false,
    }
}

fn preempt_future_synthesis(state: &mut WorkerState, expected: usize, tx: &Sender<SpeakEvent>) {
    let mut retained = Vec::with_capacity(state.synthesis.len());
    let mut requeue = Vec::new();
    for pending in state.synthesis.drain(..) {
        if pending.request.segment_index == expected {
            retained.push(pending);
            continue;
        }
        pending.cancellation.cancel();
        send_event(tx, &pending.request, SpeakEventKind::Cleared);
        requeue.push(QueuedSynthesis {
            request: pending.request,
            attempt: pending.attempt,
            first_started: Some(pending.first_started),
            not_before: Instant::now(),
            foreground_only: false,
        });
    }
    state.synthesis = retained;
    for queued in requeue {
        send_event(tx, &queued.request, SpeakEventKind::Queued);
        state.waiting.push_back(queued);
    }
}

fn poll_synthesis(state: &mut WorkerState, tx: &Sender<SpeakEvent>) -> bool {
    let mut progressed = false;
    let mut index = 0usize;
    while index < state.synthesis.len() {
        let result = match state.synthesis[index].receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(tts_host::TtsHostError::Runtime(
                "TTS synthesis worker disconnected".into(),
            ))),
        };
        let Some(result) = result else {
            index += 1;
            continue;
        };
        let active = state.synthesis.swap_remove(index);
        match result {
            Ok(rendered) => {
                let metrics = SynthesisMetrics {
                    characters: active.request.text.chars().count(),
                    render_seconds: active.first_started.elapsed().as_secs_f64(),
                    audio_seconds: rendered.audio_seconds,
                    trailing_silence_seconds: rendered.trailing_silence_seconds,
                    attempts: active.attempt,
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
                if let PreparedPayload::Audio(audio) = &rendered.payload {
                    cache_prepared_audio(state, &active.request, audio, metrics, tx);
                }
                send_event(tx, &active.request, SpeakEventKind::Prepared(metrics));
                state.prepared.insert(
                    active.request.segment_index,
                    PreparedSpeech {
                        request: active.request,
                        payload: Ok(rendered.payload),
                        prepared_at: Instant::now(),
                        audio_seconds: metrics.audio_seconds,
                    },
                );
            }
            Err(error) if error.is_cancelled() => {
                send_event(tx, &active.request, SpeakEventKind::Cleared);
            }
            Err(error) if active.attempt < tts_host::TTS_MAX_ATTEMPTS && error.is_retryable() => {
                let expected = state.next_segment == Some(active.request.segment_index);
                let next_attempt = active.attempt.saturating_add(1);
                let delay = tts_host::retry_delay_for_error(&error, active.attempt);
                let foreground_only = !expected && next_attempt > PREFETCH_RETRY_ATTEMPTS;
                if expected {
                    // The server is FIFO. Once the needed chunk fails transiently, disconnect
                    // speculative future requests before retrying it so the retry reaches the
                    // front instead of sitting behind chunks the listener cannot consume yet.
                    preempt_future_synthesis(state, active.request.segment_index, tx);
                }
                if render_telemetry::enabled() {
                    eprintln!(
                        "[tts-telemetry] segment-retry generation={} segment={} failed_attempt={} next_attempt={} delay_ms={} foreground_only={} error={}",
                        active.request.generation,
                        active.request.segment_index,
                        active.attempt,
                        next_attempt,
                        delay.as_millis(),
                        foreground_only,
                        error,
                    );
                }
                send_event(
                    tx,
                    &active.request,
                    SpeakEventKind::Retrying {
                        next_attempt,
                        delay,
                        foreground_only,
                    },
                );
                let queued = QueuedSynthesis {
                    request: active.request,
                    attempt: next_attempt,
                    first_started: Some(active.first_started),
                    not_before: Instant::now() + delay,
                    foreground_only,
                };
                if expected {
                    state.waiting.push_front(queued);
                } else {
                    state.waiting.push_back(queued);
                }
            }
            Err(error) => {
                state.prepared.insert(
                    active.request.segment_index,
                    PreparedSpeech {
                        request: active.request,
                        payload: Err(error.to_string()),
                        prepared_at: Instant::now(),
                        audio_seconds: None,
                    },
                );
            }
        }
        progressed = true;
    }
    progressed
}

fn take_next_synthesis(state: &mut WorkerState) -> Option<QueuedSynthesis> {
    let now = Instant::now();
    if let Some(expected) = state.next_segment
        && let Some(position) = state
            .waiting
            .iter()
            .position(|queued| queued.request.segment_index == expected)
    {
        if state.waiting[position].not_before > now {
            return None;
        }
        return state.waiting.remove(position);
    }

    let position = state
        .waiting
        .iter()
        .position(|queued| !queued.foreground_only && queued.not_before <= now)?;
    state.waiting.remove(position)
}

fn launch_synthesis(state: &mut WorkerState, tx: &Sender<SpeakEvent>) -> bool {
    // Pause freezes admission as well as playback. An already-running HTTP render may finish and
    // become reusable prepared audio, but no speculative next render starts while the user is
    // deciding how to handle an edited document (or has manually paused playback).
    if state.paused {
        return false;
    }
    let mut progressed = false;
    while state.synthesis.len() < MAX_SYNTHESIS_IN_FLIGHT {
        let Some(queued) = take_next_synthesis(state) else {
            break;
        };
        let max_in_flight = request_concurrency_limit(&queued.request);
        if state.synthesis.len() >= max_in_flight {
            // `take_next_synthesis` gives the audible chunk priority. Put it back at the front so
            // a sequential local provider never lets a speculative item jump ahead while the
            // previous response is still downloading/preparing.
            state.waiting.push_front(queued);
            break;
        }
        let request = queued.request;
        let attempt = queued.attempt;
        let first_started = queued.first_started.unwrap_or_else(Instant::now);
        match request.backend.clone() {
            SpeechBackend::System => {
                send_event(tx, &request, SpeakEventKind::Synthesizing);
                let (result_tx, result_rx) = mpsc::sync_channel(1);
                let text = request.text.clone();
                let voice = request.voice.clone();
                let speed = request.speed;
                let cancellation = tts_host::TtsCancellation::default();
                let spawn_result = thread::Builder::new()
                    .name("inkvault-system-tts-synthesis".into())
                    .spawn(move || {
                        let result =
                            tts_host::prepare_system_audio(&text, &voice, speed).map(|audio| {
                                PreparedSynthesis {
                                    payload: audio
                                        .map(PreparedPayload::Audio)
                                        .unwrap_or(PreparedPayload::System),
                                    audio_seconds: None,
                                    trailing_silence_seconds: None,
                                }
                            });
                        let _ = result_tx.send(result);
                    });
                match spawn_result {
                    Ok(_) => state.synthesis.push(PendingSynthesis {
                        request,
                        receiver: result_rx,
                        cancellation,
                        attempt,
                        first_started,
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
                                audio_seconds: None,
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
                let cancellation = tts_host::TtsCancellation::default();
                let thread_cancellation = cancellation.clone();
                let spawn_result = thread::Builder::new()
                    .name("inkvault-tts-synthesis".into())
                    .spawn(move || {
                        let result = tts_host::synthesize_cancellable(
                            &backend,
                            text,
                            voice,
                            model,
                            speed,
                            style,
                            &thread_cancellation,
                        )
                        .and_then(|output| {
                            // Conversion and private temp I/O stay off the audible boundary.
                            let audio_seconds = tts_host::audio_duration_seconds(&output);
                            let trailing_silence_seconds =
                                tts_host::trailing_silence_seconds(&output);
                            let audio = tts_host::prepare_audio(output)?;
                            Ok(PreparedSynthesis {
                                payload: PreparedPayload::Audio(audio),
                                audio_seconds,
                                trailing_silence_seconds,
                            })
                        });
                        let _ = result_tx.send(result);
                    });
                match spawn_result {
                    Ok(_) => state.synthesis.push(PendingSynthesis {
                        request,
                        receiver: result_rx,
                        cancellation,
                        attempt,
                        first_started,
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
                                audio_seconds: None,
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

fn request_concurrency_limit(request: &SpeakRequest) -> usize {
    match request.request_mode {
        TtsRequestMode::Sequential => 1,
        TtsRequestMode::Parallel => MAX_SYNTHESIS_IN_FLIGHT,
        TtsRequestMode::Auto => match &request.backend {
            SpeechBackend::Plugin(backend) if backend.provider.id == "loopback-openai" => 1,
            _ => MAX_SYNTHESIS_IN_FLIGHT,
        },
    }
}

fn start_prepared(state: &mut WorkerState, tx: &Sender<SpeakEvent>) -> bool {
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
    let audio_seconds = prepared.audio_seconds;
    let request = prepared.request;
    let backend_name = request.backend.display_name().to_owned();
    let boundary = state.last_boundary.filter(|boundary| {
        boundary.generation == request.generation
            && boundary.segment_index.saturating_add(1) == request.segment_index
    });
    // A resume leaves its position here; anything else means the chunk starts at its beginning.
    let resume_offset = match state.resume_offset {
        Some((index, offset)) if index == expected => offset,
        _ => Duration::ZERO,
    };
    state.resume_offset = None;
    let spawn_started = Instant::now();
    let playback = match prepared.payload {
        Err(error) => Err(error),
        // The live `say`/`PowerShell` process plays from the text, so it has nothing to slice; a
        // resume on that path is the restart it always was.
        Ok(PreparedPayload::System) => spawn_system_speech(&request)
            .map(|child| (child, None, Duration::ZERO, "live-system-process"))
            .map_err(|error| error.to_string()),
        Ok(PreparedPayload::Audio(audio)) => {
            // The player cannot seek, so a resume plays a file trimmed to the paused offset.
            // `trimmed_from` answers `None` for a payload it cannot cut exactly (a compressed
            // AIFF-C render, a free-format MPEG stream), and the chunk then replays from its
            // beginning — and reports a zero offset, so the clock and the band follow the audio
            // rather than the intent.
            let (audio, started_offset) = match audio.trimmed_from(resume_offset) {
                Some(trimmed) => (trimmed, resume_offset),
                None => (audio, Duration::ZERO),
            };
            tts_host::spawn_prepared_audio(&audio)
                .map(|child| (child, Some(audio), started_offset, "prepared-audio"))
                .map_err(|error| error.to_string())
        }
    };
    let spawn_elapsed = spawn_started.elapsed();
    match playback {
        Ok((child, prepared_audio, started_offset, playback_mode)) => {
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
            send_event(
                tx,
                &request,
                SpeakEventKind::Started {
                    offset: started_offset,
                },
            );
            // The deadline bounds a *resumed* player by the audio that is left, not by the whole
            // chunk: a chunk resumed near its end must not be allowed to sit for the full duration
            // again before the pipeline decides the player is stuck.
            let remaining_seconds =
                audio_seconds.map(|seconds| (seconds - started_offset.as_secs_f64()).max(0.0));
            state.playing = Some(PlayingChild {
                child,
                request,
                started_at: Instant::now(),
                started_offset,
                // WAV/PCM gives us an exact duration. Compressed providers (notably Edge MP3)
                // may not, but they still need a liveness boundary: one stuck platform player
                // must not pin the whole sequential playback pipeline for 20–30 minutes.
                deadline: Instant::now()
                    + Duration::from_secs_f64(remaining_seconds.map_or(300.0, |seconds| {
                        (seconds * 2.0 + 30.0).clamp(120.0, 7_200.0)
                    })),
                _prepared_audio: prepared_audio,
            });
        }
        Err(error) => {
            state.last_boundary = None;
            send_finished(tx, &request, Err(error));
            clear_transient_after_error(state, tx);
        }
    }
    true
}

/// Stop the audio **now**, by taking the player away.
///
/// This used to send `SIGSTOP`, which freezes the process and not the audio device: the samples
/// afplay had already handed to CoreAudio kept playing, so the voice ran on while the app-side clock
/// froze — the highlight drifted behind the voice by however much of the device queue drained, and a
/// pause long enough to drain that queue left a player that exited with success, indistinguishable
/// from a finished chunk. Both of those are consequences of the same wrong idea (that a stopped
/// process is a stopped sound), so both go away with it.
///
/// Killing has one cost, and it is the platform's: `afplay` cannot seek. The chunk is therefore kept
/// here together with **how far into it the audio had got**, measured from the player's own start
/// instant — the same instant the UI anchored its in-chunk clock to — so the resume can rebuild
/// playback at that position instead of at the beginning.
///
/// The position is the player's own start offset **plus** the time it has been running, because a
/// player the previous resume trimmed already begins partway into the chunk. Measuring only the
/// elapsed time would rewind the chunk by everything the earlier pauses covered, so a user who
/// pauses twice would hear the same passage three times.
fn pause_worker(state: &mut WorkerState) {
    state.paused = true;
    if let Some(mut active) = state.playing.take() {
        let offset = active.started_offset + active.started_at.elapsed();
        let _ = active.child.kill();
        let _ = active.child.wait();
        #[cfg(target_os = "windows")]
        if active._prepared_audio.is_some() {
            tts_host::cleanup_prepared_audio_control(&active.child);
        }
        // `_prepared_audio`'s RAII drops the private file here; the bounded session cache owns the
        // reusable copy that the restart below slices.
        state.paused_chunk = Some(PausedChunk {
            request: active.request,
            offset,
        });
    }
}

/// Start the paused chunk again, from the position the pause interrupted it at.
///
/// The re-queued request goes through the ordinary admission path, so a cached render is reused
/// without re-synthesising and a miss falls back to synthesis; `resume_offset` rides alongside and
/// is consumed by `start_prepared`, which is where the offset can actually be applied. The `Started`
/// that follows carries the same offset, so the app-side clock seeds the resumed position rather
/// than zero and the band stays where the voice is.
fn resume_worker(state: &mut WorkerState, tx: &Sender<SpeakEvent>) {
    state.paused = false;
    let Some(paused) = state.paused_chunk.take() else {
        return;
    };
    let segment_index = paused.request.segment_index;
    let offset = paused.offset;
    state.next_segment = Some(segment_index);
    state.last_boundary = None;
    handle_worker_request(state, WorkerRequest::Queue(Box::new(paused.request)), tx);
    // Recorded *after* the admission path, not before it: a request whose generation differs from
    // the worker's own makes that path reset the worker, and a position recorded first would be
    // discarded along with the rest of the stale state.
    state.resume_offset = Some((segment_index, offset));
}

fn send_finished(tx: &Sender<SpeakEvent>, request: &SpeakRequest, outcome: Result<(), String>) {
    send_event(tx, request, SpeakEventKind::Finished(outcome));
}

fn send_event(tx: &Sender<SpeakEvent>, request: &SpeakRequest, kind: SpeakEventKind) {
    let _ = tx.send(SpeakEvent {
        generation: request.generation,
        document_id: request.document_id,
        revision: request.revision,
        segment_index: request.segment_index,
        kind,
    });
}

fn clear_transient_after_error(state: &mut WorkerState, tx: &Sender<SpeakEvent>) {
    state.next_segment = None;
    for queued in state.waiting.drain(..) {
        send_event(tx, &queued.request, SpeakEventKind::Cleared);
    }
    for pending in state.synthesis.drain(..) {
        pending.cancellation.cancel();
        send_event(tx, &pending.request, SpeakEventKind::Cleared);
    }
    // Already prepared audio is intentionally retained. It is cheap to reuse after an explicit
    // retry/seek and avoids recreating the exact "current failed while future chunks are green"
    // work the user already paid for. The bounded session cache owns the lifetime.
}

fn reset_worker(state: &mut WorkerState) {
    if let Some(mut active) = state.playing.take() {
        let _ = active.child.kill();
        let _ = active.child.wait();
        #[cfg(target_os = "windows")]
        if active._prepared_audio.is_some() {
            tts_host::cleanup_prepared_audio_control(&active.child);
        }
        // PreparedAudio cleanup is RAII and also covers buffered-but-never-played chunks.
    }
    state.generation = None;
    state.next_segment = None;
    state.paused = false;
    state.paused_chunk = None;
    state.resume_offset = None;
    state.waiting.clear();
    for pending in state.synthesis.drain(..) {
        pending.cancellation.cancel();
    }
    state.prepared.clear();
    state.cache.clear();
    state.cache_bytes = 0;
    state.cache_tick = 0;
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
        // The synthesizer runs for the whole utterance; hidden, or the user reads it in a terminal.
        crate::platform::hide_console_window(&mut c);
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

/// Render-to-file lane. One job is active at a time; the UI owns the pending queue.
///
/// The event channel is unbounded for the same reason as [`ReadAloudWorker`]: a bounded
/// `sync_channel` turns a slow `tick` into a permanently wedged render worker, which is what
/// "rendering silently stopped asking the server for more chunks" looked like from the outside.
pub struct ReadAloudRecorder {
    generation: Arc<AtomicU64>,
    active_cancellation: Arc<Mutex<Option<tts_host::TtsCancellation>>>,
    results_tx: Sender<RecordingEvent>,
    pub results: Receiver<RecordingEvent>,
}

impl ReadAloudRecorder {
    #[must_use]
    pub fn spawn() -> Self {
        let (results_tx, results) = mpsc::channel();
        Self {
            generation: Arc::new(AtomicU64::new(0)),
            active_cancellation: Arc::new(Mutex::new(None)),
            results_tx,
            results,
        }
    }

    pub fn start(&self, request: RecordingRequest) -> Result<u64, String> {
        if request.segments.is_empty() {
            return Err("there is no readable text to record".into());
        }
        let generation = self.advance_generation();
        let cancellation = tts_host::TtsCancellation::default();
        *self.active_cancellation.lock().unwrap() = Some(cancellation.clone());
        let generation_guard = self.generation.clone();
        let tx = self.results_tx.clone();
        let active_cancellation = self.active_cancellation.clone();
        thread::Builder::new()
            .name("inkvault-tts-recording".into())
            .spawn(move || {
                record_worker(
                    generation,
                    generation_guard,
                    request,
                    tx,
                    cancellation,
                    active_cancellation,
                )
            })
            .map_err(|error| format!("could not start TTS recording worker: {error}"))?;
        Ok(generation)
    }

    /// Stop the active render and return the generation that supersedes it.
    ///
    /// Cancellation is two-layered on purpose. Bumping the shared generation makes the worker
    /// abandon the job at its next boundary and suppresses the file it would otherwise still write
    /// into Downloads, while the token closes the in-flight curl/WebSocket immediately. Without the
    /// token a cancel during a slow render could not take effect until the provider answered.
    pub fn cancel(&self) -> Option<u64> {
        let active = self.active_cancellation.lock().unwrap().take()?;
        let generation = self.advance_generation();
        active.cancel();
        Some(generation)
    }

    /// Bump the shared generation so any running worker observes a mismatch at its next boundary.
    fn advance_generation(&self) -> u64 {
        let generation = self
            .generation
            .fetch_add(1, Ordering::AcqRel)
            .wrapping_add(1)
            .max(1);
        self.generation.store(generation, Ordering::Release);
        if let Some(previous) = self.active_cancellation.lock().unwrap().take() {
            previous.cancel();
        }
        generation
    }
}

fn record_worker(
    generation: u64,
    generation_guard: Arc<AtomicU64>,
    request: RecordingRequest,
    tx: Sender<RecordingEvent>,
    cancellation: tts_host::TtsCancellation,
    active_cancellation: Arc<Mutex<Option<tts_host::TtsCancellation>>>,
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
        let rendered = tts_host::synthesize_with_retry_cancellable(
            &request.backend,
            text,
            request.voice.clone(),
            request.model.clone(),
            request.speed,
            request.style.clone(),
            &cancellation,
        );
        let rendered = match rendered {
            Ok(rendered) => rendered,
            // A user cancel reaches the transport as a cancellation, not as a provider fault. Report
            // it as `Canceled` so the UI never shows "render failed" for a deliberate Stop.
            Err(error) if error.is_cancelled() => {
                let _ = tx.send(RecordingEvent {
                    generation,
                    kind: RecordingEventKind::Canceled,
                });
                return;
            }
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
    // The render is over, so the slot must not keep a live-looking token: `cancel()` uses the slot
    // to decide whether anything is actually running, and a stale handle would let an idle UI
    // "cancel" nothing and still advance the generation.
    if let Ok(mut active) = active_cancellation.lock() {
        active.take();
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

    /// Adopt a superseding generation and drop the visible progress of the cancelled render.
    ///
    /// The generation is supplied by [`ReadAloudRecorder::cancel`] rather than derived here, so the
    /// UI and the recorder always agree on which job is current. Inventing a local value would make
    /// a late `Canceled` event from the still-unwinding worker look like it belonged to the next
    /// render.
    pub fn cancel_at(&mut self, generation: u64) {
        self.generation = generation;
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
            RecordingEventKind::Canceled => self.cancel_at(event.generation),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::manifest::PluginTtsProvider;
    use inkvault_core::{
        SourceOffset,
        speech::{SpeechScope, SpeechSegmentKind},
    };
    use inkvault_plugin_runtime::{TtsAudioFormat, TtsPcmInfo, TtsSynthesisOutput};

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
                    spoken_source: vec![SourceOffset(0)],
                    paragraph: 0,
                    paragraph_end: 0,
                    kind: SpeechSegmentKind::Sentence,
                },
                SpeechSegment {
                    text: "b".into(),
                    source: SourceOffset(2)..SourceOffset(3),
                    source_ranges: vec![SourceOffset(2)..SourceOffset(3)],
                    spoken_source: vec![SourceOffset(2)],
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
            request_mode: TtsRequestMode::Auto,
        }
    }

    fn plugin_request(provider_id: &str, mode: TtsRequestMode) -> SpeakRequest {
        let mut request = request(1, 0);
        request.request_mode = mode;
        request.backend = SpeechBackend::Plugin(Box::new(PluginTtsBackend {
            plugin_id: "dev.inkvault.read-aloud".into(),
            component_path: PathBuf::from("read-aloud.wasm"),
            provider: PluginTtsProvider {
                id: provider_id.into(),
                name: provider_id.into(),
                default_voice: "default".into(),
                voices: vec!["default".into()],
                default_model: "default".into(),
                models: vec!["default".into()],
                requires_network: true,
                origin_id: None,
                secret_slot: None,
                supports_language: false,
                supports_speed: true,
                supports_style: true,
            },
            origin: None,
            secret: None,
            proxy: None,
        }));
        request
    }

    fn tiny_prepared_audio() -> tts_host::PreparedAudio {
        tts_host::prepare_audio(TtsSynthesisOutput {
            format: TtsAudioFormat::PcmS16Le,
            pcm: Some(TtsPcmInfo {
                sample_rate_hz: 24_000,
                channels: 1,
            }),
            audio: vec![0, 0],
        })
        .expect("prepare tiny cache fixture")
    }

    #[test]
    fn state_constructor_keeps_private_audible_invariant() {
        let state = ReadAloudState::with_follow(false);
        assert!(!state.follow);
        assert!(!state.is_audible());
        assert_eq!(state.status, PlaybackStatus::Idle);
    }

    /// A suspended plan leaves the active slot completely, and a restore brings the same document,
    /// revision and chunk back as paused with no worker queue behind it (iteration 119, item 2).
    #[test]
    fn a_suspended_plan_round_trips_without_playing() {
        let mut state = ReadAloudState::default();
        let first = plan();
        let (generation, _) = state.start(first.clone()).expect("plan starts");
        state.index = 1;

        let (suspended, index) = state.suspend().expect("a live plan suspends");
        assert_eq!(index, 1);
        assert_eq!(state.status, PlaybackStatus::Idle);
        assert!(state.plan.is_none());
        assert!(state.generation > generation);

        assert!(state.restore(suspended.clone(), index));
        assert_eq!(state.status, PlaybackStatus::Paused);
        assert_eq!(state.plan.as_ref(), Some(&first));
        assert_eq!(state.index, 1);
        assert!(!state.is_audible());
        assert!(state.take_restored_without_player());
        assert!(!state.take_restored_without_player());
    }

    /// A stored index that no longer exists in the plan is refused instead of producing a paused
    /// session whose Play would panic on a missing segment.
    #[test]
    fn restoring_past_the_last_segment_is_refused() {
        let mut state = ReadAloudState::default();
        assert!(!state.restore(plan(), 2));
        assert_eq!(state.status, PlaybackStatus::Idle);
        assert!(state.plan.is_none());
    }

    #[test]
    fn retry_event_exposes_scheduler_metadata_to_buffer_debug() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).expect("plan starts");
        let delay = Duration::from_millis(750);

        assert!(state.observe_worker_event(&SpeakEvent {
            generation,
            document_id: DocumentId(1),
            revision: Revision(2),
            segment_index: 0,
            kind: SpeakEventKind::Retrying {
                next_attempt: 3,
                delay,
                foreground_only: true,
            },
        }));

        let item = state.buffer_item(0);
        assert_eq!(item.state, BufferItemState::Retrying);
        assert_eq!(
            item.retry,
            Some(RetryDebug {
                next_attempt: 3,
                delay,
                foreground_only: true,
            })
        );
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
    fn finished_race_during_pause_does_not_advance_until_resume() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).expect("plan starts");
        assert_eq!(
            state.started(&SpeakEvent {
                generation,
                document_id: DocumentId(1),
                revision: Revision(2),
                segment_index: 0,
                kind: SpeakEventKind::Started {
                    offset: Duration::ZERO,
                },
            }),
            StartedDecision::Adopted
        );
        assert!(state.pause());

        assert!(state.completed(&SpeakEvent {
            generation,
            document_id: DocumentId(1),
            revision: Revision(2),
            segment_index: 0,
            kind: SpeakEventKind::Finished(Ok(())),
        }));
        assert_eq!(state.index, 0);
        assert_eq!(state.status, PlaybackStatus::Paused);

        assert!(state.resume());
        assert_eq!(state.index, 1);
        assert_eq!(state.status, PlaybackStatus::Preparing);
    }

    #[test]
    fn paused_worker_does_not_admit_another_synthesis() {
        let (tx, _rx) = mpsc::channel();
        let mut worker = WorkerState {
            generation: Some(1),
            next_segment: Some(0),
            paused: true,
            ..WorkerState::default()
        };
        worker
            .waiting
            .push_back(QueuedSynthesis::initial(request(1, 0)));

        assert!(!launch_synthesis(&mut worker, &tx));
        assert_eq!(worker.waiting.len(), 1);
        assert!(worker.synthesis.is_empty());
    }

    #[test]
    fn auto_serializes_local_openai_but_keeps_remote_lookahead_parallel() {
        assert_eq!(
            request_concurrency_limit(&plugin_request("loopback-openai", TtsRequestMode::Auto)),
            1
        );
        assert_eq!(
            request_concurrency_limit(&plugin_request("edge-tts", TtsRequestMode::Auto)),
            MAX_SYNTHESIS_IN_FLIGHT
        );
    }

    #[test]
    fn explicit_request_mode_overrides_provider_admission_policy() {
        assert_eq!(
            request_concurrency_limit(&plugin_request("edge-tts", TtsRequestMode::Sequential)),
            1
        );
        assert_eq!(
            request_concurrency_limit(&plugin_request("loopback-openai", TtsRequestMode::Parallel)),
            MAX_SYNTHESIS_IN_FLIGHT
        );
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
        assert_eq!(
            state.started(&SpeakEvent {
                generation,
                document_id: DocumentId(1),
                revision: Revision(2),
                segment_index: 0,
                kind: SpeakEventKind::Started {
                    offset: Duration::ZERO,
                },
            }),
            StartedDecision::Adopted
        );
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
        // The recorder hands the superseding generation to the state rather than deriving one, so a
        // late event from the still-unwinding worker (generation 7) is already stale here.
        state.cancel_at(8);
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

    /// A real child process to stand in for the platform player.
    ///
    /// `pause_worker` is defined by what it does to a process, so a test that hand-writes
    /// `state.playing` instead of holding a live child would assert the shape of the state rather
    /// than the behaviour the pause is named for — and would not notice a pause that stopped
    /// remembering the process it took away.
    fn idle_child() -> Child {
        #[cfg(windows)]
        let mut command = {
            let mut command = Command::new("cmd");
            command.args(["/C", "ping -n 30 127.0.0.1 > NUL"]);
            command
        };
        #[cfg(not(windows))]
        let mut command = {
            let mut command = Command::new("sleep");
            command.arg("30");
            command
        };
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn a stand-in player")
    }

    fn playing_child(
        generation: u64,
        segment_index: usize,
        started_offset: Duration,
    ) -> PlayingChild {
        PlayingChild {
            child: idle_child(),
            request: request(generation, segment_index),
            started_at: Instant::now(),
            started_offset,
            deadline: Instant::now() + Duration::from_secs(300),
            _prepared_audio: None,
        }
    }

    /// The auto-advance defect, on its structural part. A clean exit is a finished chunk *because*
    /// the only player the worker holds is one it has never killed — so pause takes the player away
    /// and remembers its chunk, and a resume queues that chunk again. Nothing infers anything from a
    /// duration, which is what the previous iteration got wrong: its guess fired on genuine
    /// completions and replayed the same chunk forever.
    #[test]
    fn a_pause_takes_the_chunk_and_a_resume_queues_it_again() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut state = WorkerState {
            generation: Some(1),
            next_segment: Some(4),
            ..WorkerState::default()
        };

        // A pause with no player has nothing to restart: the chunk had already finished and been
        // handed on, so a resume must not resurrect it.
        pause_worker(&mut state);
        assert!(state.paused);
        assert!(state.paused_chunk.is_none());

        // A pause that took a player remembers exactly that chunk, and the resume queues it again.
        state.paused = false;
        state.playing = Some(playing_child(1, 4, Duration::ZERO));
        pause_worker(&mut state);
        assert!(state.playing.is_none(), "the player must be taken away");
        let paused = state
            .paused_chunk
            .as_ref()
            .expect("a pause remembers the chunk");
        assert_eq!(paused.request.segment_index, 4);
        state.next_segment = None;
        resume_worker(&mut state, &tx);
        assert!(!state.paused);
        assert!(state.paused_chunk.is_none());
        assert_eq!(state.next_segment, Some(4));
        assert_eq!(state.waiting.len(), 1, "the paused chunk is queued again");
        assert_eq!(state.waiting[0].request.segment_index, 4);
        assert!(
            rx.try_iter()
                .all(|event| !matches!(event.kind, SpeakEventKind::Finished(_))),
            "a restart must not publish a completion"
        );
    }

    /// The position a pause records is the position *in the chunk*, not the running time of the
    /// player that happened to be holding it.
    ///
    /// A resume hands the platform player a file trimmed to the paused offset, so the next pause is
    /// looking at a player that already begins partway in. Measuring only `started_at.elapsed()`
    /// would drop that part, and every pause in a chunk would rewind the position by the offset the
    /// previous resume had trimmed to — three pauses would replay the passage three times.
    #[test]
    fn a_second_pause_keeps_the_position_the_first_resume_trimmed_to() {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut state = WorkerState::default();
        let mut active = playing_child(1, 4, Duration::from_secs_f64(2.5));
        active.started_at = Instant::now() - Duration::from_secs(1);
        state.playing = Some(active);

        pause_worker(&mut state);

        let paused = state
            .paused_chunk
            .as_ref()
            .expect("a pause remembers the chunk");
        assert!(
            paused.offset >= Duration::from_secs_f64(3.5),
            "the trimmed position must survive: {:?}",
            paused.offset
        );
        // The resume carries that position to `start_prepared`, keyed by the segment it belongs to
        // so a seek landing in between cannot apply it to a different chunk.
        resume_worker(&mut state, &tx);
        let (index, offset) = state
            .resume_offset
            .expect("the resume publishes its position");
        assert_eq!(index, 4);
        assert!(offset >= Duration::from_secs_f64(3.5));
    }

    /// A four-second cuttable artifact, as the host's own PCM→WAV path builds one.
    ///
    /// Gated with the test that uses it: `a_resume_hands_the_player_a_file_trimmed_to_the_paused_position`
    /// spawns a real platform player, so it runs on macOS only. Left ungated the helper is dead code
    /// everywhere else, which `just clippy` (which denies warnings) turns into a Windows and Linux
    /// build failure.
    #[cfg(target_os = "macos")]
    fn four_second_wav() -> tts_host::PreparedAudio {
        tts_host::prepare_audio(TtsSynthesisOutput {
            format: TtsAudioFormat::PcmS16Le,
            pcm: Some(TtsPcmInfo {
                sample_rate_hz: 8_000,
                channels: 1,
            }),
            audio: vec![0u8; 8_000 * 2 * 4],
        })
        .expect("a PCM render becomes a prepared artifact")
    }

    /// The whole point of the pause: the chunk is not replayed from its beginning.
    ///
    /// The two tests above stop at the state a resume *records*. This one carries that record all
    /// the way through `start_prepared` — the single place a chunk becomes audible — and checks the
    /// player it produces: the artifact it was handed is shorter than the original by the paused
    /// offset, and the `Started` it publishes carries the same offset so the app-side clock follows
    /// the audio instead of snapping back to zero.
    #[test]
    #[cfg(target_os = "macos")]
    fn a_resume_hands_the_player_a_file_trimmed_to_the_paused_position() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut state = WorkerState {
            generation: Some(1),
            next_segment: Some(4),
            ..WorkerState::default()
        };
        let audio = four_second_wav();
        let original_bytes = audio.byte_len();
        state.cache.insert(
            4,
            CachedPreparedAudio {
                request: request(1, 4),
                audio: audio.clone(),
                metrics: SynthesisMetrics {
                    audio_seconds: Some(4.0),
                    ..SynthesisMetrics::default()
                },
                last_used: 0,
            },
        );

        // Play the chunk, let 1.5 s of it elapse, then pause from the transport control.
        let mut active = playing_child(1, 4, Duration::ZERO);
        active.started_at = Instant::now() - Duration::from_secs_f64(1.5);
        state.playing = Some(active);
        pause_worker(&mut state);

        resume_worker(&mut state, &tx);
        assert!(
            start_prepared(&mut state, &tx),
            "the resume must start the chunk again"
        );

        let active = state
            .playing
            .as_ref()
            .expect("the resumed chunk is playing");
        assert_eq!(active.request.segment_index, 4);
        assert!(
            active.started_offset >= Duration::from_secs_f64(1.5),
            "the resumed player must begin where the pause stopped it, not at the start: {:?}",
            active.started_offset
        );
        let handed = active
            ._prepared_audio
            .as_ref()
            .expect("the resumed player is handed a file");
        assert!(
            handed.byte_len() < original_bytes,
            "the artifact must be cut: {} vs {original_bytes}",
            handed.byte_len()
        );
        assert!(
            rx.try_iter().any(|event| matches!(
                event.kind,
                SpeakEventKind::Started { offset } if offset >= Duration::from_secs_f64(1.5)
            )),
            "the Started event must publish the resumed offset"
        );
        // Take the stand-in player away before the test ends.
        state.playing = None;
    }

    #[test]
    fn highlight_becomes_audible_only_after_worker_started_event() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).unwrap();
        assert!(!state.is_audible());
        assert_eq!(
            state.started(&SpeakEvent {
                generation,
                document_id: DocumentId(1),
                revision: Revision(2),
                segment_index: 0,
                kind: SpeakEventKind::Started {
                    offset: Duration::ZERO,
                },
            }),
            StartedDecision::Adopted
        );
        assert!(state.is_audible());
        assert_eq!(state.status, PlaybackStatus::Playing);
    }

    #[test]
    fn a_start_behind_a_pause_is_refused_not_adopted() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).unwrap();
        assert!(state.pause());
        assert_eq!(state.status, PlaybackStatus::Paused);

        // The stray the iteration-87 report measured: audio begins again while the UI still says
        // Paused. The state must not adopt it — the old behaviour set `audible` here, which is
        // the reader's "the paused plan starts playing by itself".
        assert!(!state.is_audible());
        let decision = state.started(&SpeakEvent {
            generation,
            document_id: DocumentId(1),
            revision: Revision(2),
            segment_index: 0,
            kind: SpeakEventKind::Started {
                offset: Duration::ZERO,
            },
        });
        assert_eq!(decision, StartedDecision::StrayWhilePaused);
        assert!(!state.is_audible());
        assert_eq!(state.status, PlaybackStatus::Paused);

        // The refusal must not have armed a silent resume either: the next resume is the
        // reader's, and it goes through Preparing because nothing is audible yet.
        assert!(state.resume());
        assert_eq!(state.status, PlaybackStatus::Preparing);
        assert!(!state.is_audible());
    }

    #[test]
    fn a_stray_start_of_any_chunk_behind_a_pause_is_refused() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).unwrap();
        assert!(state.pause());

        // The stray need not name the paused chunk to be stray: audio of this generation playing
        // at all is audio the reader never asked for.
        let decision = state.started(&SpeakEvent {
            generation,
            document_id: DocumentId(1),
            revision: Revision(2),
            segment_index: 2,
            kind: SpeakEventKind::Started {
                offset: Duration::ZERO,
            },
        });
        assert_eq!(decision, StartedDecision::StrayWhilePaused);
        assert!(!state.is_audible());
        assert_eq!(state.status, PlaybackStatus::Paused);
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
            cancellation: tts_host::TtsCancellation::default(),
            attempt: 1,
            first_started: Instant::now(),
        });
        assert_eq!(worker_wait_timeout(&state), SYNTHESIS_POLL_INTERVAL);
        drop(tx);
    }

    #[test]
    fn seek_keeps_generation_and_buffer_entries() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).expect("plan starts");
        state.buffer.insert(
            0,
            BufferItemDebug {
                state: BufferItemState::Playing,
                cached: true,
                ..Default::default()
            },
        );
        state.buffer.insert(
            1,
            BufferItemDebug {
                state: BufferItemState::Ready,
                cached: true,
                ..Default::default()
            },
        );

        let (same_generation, segment) = state
            .seek_preserving_buffer(1)
            .expect("second segment exists");

        assert_eq!(same_generation, generation);
        assert_eq!(state.generation, generation);
        assert_eq!(state.index, 1);
        assert_eq!(segment.text, "b");
        assert!(state.buffer.contains_key(&0));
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
        state
            .waiting
            .push_back(QueuedSynthesis::initial(request(7, 0)));
        state
            .waiting
            .push_back(QueuedSynthesis::initial(request(7, 2)));
        state.prepared.insert(
            1,
            PreparedSpeech {
                request: request(7, 1),
                payload: Ok(PreparedPayload::System),
                prepared_at: Instant::now(),
                audio_seconds: None,
            },
        );
        let (event_tx, _event_rx) = mpsc::channel();

        skip_worker_to(&mut state, 7, 1, &event_tx);

        assert_eq!(state.generation, Some(7));
        assert_eq!(state.next_segment, Some(1));
        assert!(state.prepared.contains_key(&1));
        assert_eq!(state.waiting.len(), 1);
        assert_eq!(state.waiting[0].request.segment_index, 2);
    }

    #[test]
    fn worker_queue_deduplicates_prefetched_segment_indices() {
        let mut state = WorkerState::default();
        let _ = accept_request(&mut state, request(7, 3));
        let _ = accept_request(&mut state, request(7, 4));
        let _ = accept_request(&mut state, request(7, 4));
        let _ = accept_request(&mut state, request(7, 5));
        assert_eq!(state.next_segment, Some(3));
        assert_eq!(state.waiting.len(), 3);
        assert_eq!(state.waiting[0].request.segment_index, 3);
        assert_eq!(state.waiting[1].request.segment_index, 4);
        assert_eq!(state.waiting[2].request.segment_index, 5);
    }

    #[test]
    fn new_generation_drops_old_prefetch_window() {
        let mut state = WorkerState::default();
        let _ = accept_request(&mut state, request(7, 3));
        let _ = accept_request(&mut state, request(7, 4));
        let _ = accept_request(&mut state, request(8, 1));
        assert_eq!(state.generation, Some(8));
        assert_eq!(state.next_segment, Some(1));
        assert_eq!(state.waiting.len(), 1);
        assert_eq!(state.waiting[0].request.segment_index, 1);
    }

    #[test]
    fn expected_retry_backoff_blocks_speculative_future_launch() {
        let mut state = WorkerState {
            generation: Some(7),
            next_segment: Some(3),
            ..Default::default()
        };
        state.waiting.push_back(QueuedSynthesis {
            request: request(7, 3),
            attempt: 2,
            first_started: Some(Instant::now()),
            not_before: Instant::now() + Duration::from_secs(30),
            foreground_only: false,
        });
        state
            .waiting
            .push_back(QueuedSynthesis::initial(request(7, 4)));

        assert!(take_next_synthesis(&mut state).is_none());
        assert_eq!(state.waiting.len(), 2);
    }

    #[test]
    fn exhausted_prefetch_waits_for_foreground_before_more_attempts() {
        let mut state = WorkerState {
            generation: Some(7),
            next_segment: Some(3),
            ..Default::default()
        };
        state.waiting.push_back(QueuedSynthesis {
            request: request(7, 4),
            attempt: PREFETCH_RETRY_ATTEMPTS + 1,
            first_started: Some(Instant::now()),
            not_before: Instant::now(),
            foreground_only: true,
        });
        state
            .waiting
            .push_back(QueuedSynthesis::initial(request(7, 5)));

        let speculative = take_next_synthesis(&mut state).expect("later prefetch can progress");
        assert_eq!(speculative.request.segment_index, 5);
        state.next_segment = Some(4);
        let foreground = take_next_synthesis(&mut state).expect("needed chunk is promoted");
        assert_eq!(foreground.request.segment_index, 4);
    }

    #[test]
    fn current_retry_preempts_speculative_network_work_and_requeues_it() {
        let mut state = WorkerState {
            generation: Some(7),
            next_segment: Some(3),
            ..Default::default()
        };
        let (result_tx_4, result_rx_4) = mpsc::sync_channel(1);
        let (result_tx_5, result_rx_5) = mpsc::sync_channel(1);
        let cancel_4 = tts_host::TtsCancellation::default();
        let cancel_5 = tts_host::TtsCancellation::default();
        let first_started = Instant::now();
        state.synthesis.push(PendingSynthesis {
            request: request(7, 4),
            receiver: result_rx_4,
            cancellation: cancel_4.clone(),
            attempt: 2,
            first_started,
        });
        state.synthesis.push(PendingSynthesis {
            request: request(7, 5),
            receiver: result_rx_5,
            cancellation: cancel_5.clone(),
            attempt: 1,
            first_started,
        });
        let (event_tx, _event_rx) = mpsc::channel();

        preempt_future_synthesis(&mut state, 3, &event_tx);

        assert!(cancel_4.is_cancelled());
        assert!(cancel_5.is_cancelled());
        assert!(state.synthesis.is_empty());
        assert_eq!(state.waiting.len(), 2);
        assert_eq!(state.waiting[0].request.segment_index, 4);
        assert_eq!(state.waiting[0].attempt, 2);
        assert_eq!(state.waiting[1].request.segment_index, 5);
        assert_eq!(state.waiting[1].attempt, 1);
        drop((result_tx_4, result_tx_5));
    }

    #[test]
    fn session_audio_cache_is_exact_identity_and_lru_bounded() {
        let mut state = WorkerState {
            generation: Some(7),
            next_segment: Some(0),
            ..Default::default()
        };
        let (event_tx, _event_rx) = mpsc::channel();
        let metrics = SynthesisMetrics {
            characters: 9,
            render_seconds: 0.1,
            audio_seconds: Some(0.01),
            trailing_silence_seconds: Some(0.0),
            attempts: 1,
        };

        let exact = request(7, 3);
        let audio = tiny_prepared_audio();
        cache_prepared_audio(&mut state, &exact, &audio, metrics, &event_tx);
        let mut different_style = exact.clone();
        different_style.style = "calm".into();
        assert!(materialize_cached_request(&mut state, &different_style).is_none());
        let cached_metrics =
            materialize_cached_request(&mut state, &exact).expect("exact cache hit");
        assert_eq!(cached_metrics.characters, metrics.characters);
        assert_eq!(cached_metrics.attempts, metrics.attempts);
        assert!(state.prepared.contains_key(&3));
        state.prepared.clear();

        for segment_index in 100..100 + READ_ALOUD_CACHE_MAX_ITEMS + 1 {
            let request = request(7, segment_index);
            let audio = tiny_prepared_audio();
            cache_prepared_audio(&mut state, &request, &audio, metrics, &event_tx);
        }

        assert_eq!(state.cache.len(), READ_ALOUD_CACHE_MAX_ITEMS);
        assert!(state.cache_bytes <= READ_ALOUD_CACHE_MAX_BYTES);
        assert!(!state.cache.contains_key(&3));
        assert!(!state.cache.contains_key(&100));
        assert!(
            state
                .cache
                .contains_key(&(100 + READ_ALOUD_CACHE_MAX_ITEMS))
        );
    }

    #[test]
    fn backward_seek_cancels_stale_network_work_without_changing_generation() {
        let mut state = WorkerState {
            generation: Some(7),
            next_segment: Some(5),
            ..Default::default()
        };
        let (_result_tx, result_rx) = mpsc::sync_channel(1);
        let cancellation = tts_host::TtsCancellation::default();
        state.synthesis.push(PendingSynthesis {
            request: request(7, 6),
            receiver: result_rx,
            cancellation: cancellation.clone(),
            attempt: 1,
            first_started: Instant::now(),
        });
        let (event_tx, _event_rx) = mpsc::channel();

        skip_worker_to(&mut state, 7, 2, &event_tx);

        assert!(cancellation.is_cancelled());
        assert!(state.synthesis.is_empty());
        assert_eq!(state.generation, Some(7));
        assert_eq!(state.next_segment, Some(2));
    }

    #[test]
    fn retry_current_keeps_generation_and_future_buffer() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).expect("plan starts");
        state.status = PlaybackStatus::Error;
        state.error = Some("temporary failure".into());
        state.buffer.insert(
            1,
            BufferItemDebug {
                state: BufferItemState::Cached,
                cached: true,
                ..Default::default()
            },
        );

        let (same_generation, segment) = state
            .retry_current_preserving_buffer()
            .expect("error can retry exact chunk");

        assert_eq!(same_generation, generation);
        assert_eq!(segment.text, "a");
        assert_eq!(state.status, PlaybackStatus::Preparing);
        assert!(state.error.is_none());
        assert_eq!(state.buffer_item(1).state, BufferItemState::Cached);
    }
}
