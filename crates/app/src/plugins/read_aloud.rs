use super::tts_host::{self, PluginTtsBackend};
use inkvault_core::{
    DocumentId, Revision,
    speech::{SpeechPlan, SpeechSegment},
};
use std::{
    collections::{BTreeMap, VecDeque},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TryRecvError},
    thread,
    time::Duration,
};

pub const READ_ALOUD_PREFETCH_AHEAD: usize = 2;
const MAX_SYNTHESIS_IN_FLIGHT: usize = 2;
const WORKER_QUEUE_CAPACITY: usize = 16;
const WORKER_RESULT_CAPACITY: usize = 32;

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

#[derive(Clone, Debug)]
pub enum SpeechBackend {
    System,
    Plugin(PluginTtsBackend),
}

impl Default for SpeechBackend {
    fn default() -> Self {
        Self::System
    }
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
    Started,
    Finished(Result<(), String>),
}

#[derive(Clone, Debug)]
pub struct SpeakEvent {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub segment_index: usize,
    pub kind: SpeakEventKind,
}

enum WorkerRequest {
    Queue(SpeakRequest),
    Pause,
    Resume,
    Stop,
}

struct PlayingChild {
    child: Child,
    request: SpeakRequest,
    audio_path: Option<PathBuf>,
}

struct PendingSynthesis {
    request: SpeakRequest,
    receiver: Receiver<Result<inkvault_plugin_runtime::TtsSynthesisOutput, String>>,
}

enum PreparedPayload {
    System,
    Plugin(inkvault_plugin_runtime::TtsSynthesisOutput),
}

struct PreparedSpeech {
    request: SpeakRequest,
    payload: Result<PreparedPayload, String>,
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
            .try_send(WorkerRequest::Queue(request))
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
        Some((self.generation, self.current()?.clone()))
    }

    pub fn move_paragraph(&mut self, delta: isize) -> Option<(u64, SpeechSegment)> {
        let plan = self.plan.as_ref()?;
        let current = plan.segments.get(self.index)?.paragraph;
        let target = if delta < 0 {
            current.saturating_sub(1)
        } else {
            current.saturating_add(1)
        };
        self.index = if delta < 0 {
            plan.segments.iter().rposition(|s| s.paragraph <= target)
        } else {
            plan.segments.iter().position(|s| s.paragraph >= target)
        }?;
        self.generation = self.generation.wrapping_add(1).max(1);
        self.status = PlaybackStatus::Preparing;
        self.audible = false;
        self.error = None;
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

    pub fn invalidate_if_stale(&mut self, document_id: DocumentId, revision: Revision) -> bool {
        if self
            .plan
            .as_ref()
            .is_some_and(|p| p.document_id != document_id || p.revision != revision)
        {
            self.stop();
            true
        } else {
            false
        }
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
                handle_worker_request(&mut state, request);
                continue;
            }
            Err(TryRecvError::Disconnected) => break,
            Err(TryRecvError::Empty) => {}
        }

        let mut progressed = poll_playback(&mut state, &tx);
        progressed |= poll_synthesis(&mut state);
        progressed |= launch_synthesis(&mut state);
        progressed |= start_prepared(&mut state, &tx);
        if progressed {
            continue;
        }

        match rx.recv_timeout(Duration::from_millis(20)) {
            Ok(request) => handle_worker_request(&mut state, request),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    reset_worker(&mut state);
}

fn handle_worker_request(state: &mut WorkerState, request: WorkerRequest) {
    match request {
        WorkerRequest::Queue(request) => accept_request(state, request),
        WorkerRequest::Pause => pause_worker(state),
        WorkerRequest::Resume => resume_worker(state),
        WorkerRequest::Stop => reset_worker(state),
    }
}

fn accept_request(state: &mut WorkerState, request: SpeakRequest) {
    if state.generation != Some(request.generation) {
        reset_worker(state);
        state.generation = Some(request.generation);
        state.next_segment = Some(request.segment_index);
    }
    let expected = *state.next_segment.get_or_insert(request.segment_index);
    if request.segment_index < expected || request_is_known(state, request.segment_index) {
        return;
    }
    state.waiting.push_back(request);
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
            if let Some(path) = active.audio_path.take() {
                tts_host::cleanup_audio(&path);
            }
            state.playing = None;
            if status.success() {
                state.next_segment = Some(request.segment_index.saturating_add(1));
                send_finished(tx, &request, Ok(()));
            } else {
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
            if let Some(path) = active.audio_path.take() {
                tts_host::cleanup_audio(&path);
            }
            state.playing = None;
            send_finished(tx, &request, Err(error.to_string()));
            discard_future(state);
            true
        }
        Ok(None) => false,
    }
}

fn poll_synthesis(state: &mut WorkerState) -> bool {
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
        state.prepared.insert(
            active.request.segment_index,
            PreparedSpeech {
                request: active.request,
                payload: result.map(PreparedPayload::Plugin),
            },
        );
        progressed = true;
    }
    progressed
}

fn launch_synthesis(state: &mut WorkerState) -> bool {
    let mut progressed = false;
    while state.synthesis.len() < MAX_SYNTHESIS_IN_FLIGHT {
        let Some(request) = state.waiting.pop_front() else {
            break;
        };
        match request.backend.clone() {
            SpeechBackend::System => {
                state.prepared.insert(
                    request.segment_index,
                    PreparedSpeech {
                        request,
                        payload: Ok(PreparedPayload::System),
                    },
                );
                progressed = true;
            }
            SpeechBackend::Plugin(backend) => {
                let (result_tx, result_rx) = mpsc::sync_channel(1);
                let text = request.text.clone();
                let voice = request.voice.clone();
                let model = request.model.clone();
                let style = request.style.clone();
                let speed = request.speed;
                let spawn_result = thread::Builder::new()
                    .name("inkvault-tts-synthesis".into())
                    .spawn(move || {
                        let result =
                            tts_host::synthesize(&backend, text, voice, model, speed, style)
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
    let request = prepared.request;
    let playback = match prepared.payload {
        Err(error) => Err(error),
        Ok(PreparedPayload::System) => spawn_system_speech(&request).map(|child| (child, None)),
        Ok(PreparedPayload::Plugin(output)) => tts_host::spawn_audio(output)
            .map(|(child, path)| (child, Some(path)))
            .map_err(|error| error.to_string()),
    };
    match playback {
        Ok((child, audio_path)) => {
            let _ = tx.send(SpeakEvent {
                generation: request.generation,
                document_id: request.document_id,
                revision: request.revision,
                segment_index: request.segment_index,
                kind: SpeakEventKind::Started,
            });
            state.playing = Some(PlayingChild {
                child,
                request,
                audio_path,
            });
        }
        Err(error) => {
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
    let _ = tx.send(SpeakEvent {
        generation: request.generation,
        document_id: request.document_id,
        revision: request.revision,
        segment_index: request.segment_index,
        kind: SpeakEventKind::Finished(outcome),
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
        if let Some(path) = active.audio_path.take() {
            tts_host::cleanup_audio(&path);
        }
    }
    state.generation = None;
    state.next_segment = None;
    state.paused = false;
    state.waiting.clear();
    // Dropping synthesis receivers makes late bounded network results unpublishable. The helper
    // threads may still run until their transport timeout, but they cannot start audio afterward.
    state.synthesis.clear();
    state.prepared.clear();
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
                    paragraph: 0,
                    kind: SpeechSegmentKind::Sentence,
                },
                SpeechSegment {
                    text: "b".into(),
                    source: SourceOffset(2)..SourceOffset(3),
                    paragraph: 1,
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
