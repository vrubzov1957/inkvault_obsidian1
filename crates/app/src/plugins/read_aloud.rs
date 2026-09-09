use super::tts_host::{self, PluginTtsBackend};
use inkvault_core::{
    DocumentId, Revision,
    speech::{SpeechPlan, SpeechSegment},
};
use std::{
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TryRecvError},
    thread,
    time::Duration,
};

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
    Speak(SpeakRequest),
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
    paused: bool,
}

pub struct ReadAloudWorker {
    requests: SyncSender<WorkerRequest>,
    pub results: Receiver<SpeakEvent>,
}

impl ReadAloudWorker {
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::sync_channel(4);
        let (result_tx, result_rx) = mpsc::sync_channel(4);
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
            .try_send(WorkerRequest::Speak(request))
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
    pub fn start(&mut self, plan: SpeechPlan) -> Option<(u64, SpeechSegment)> {
        self.generation = self.generation.wrapping_add(1).max(1);
        self.index = plan.start_index;
        self.status = PlaybackStatus::Preparing;
        self.audible = false;
        self.error = None;
        let segment = plan.segments.get(self.index)?.clone();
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
        Some((self.generation, self.current()?.clone()))
    }

    pub fn completed(&mut self, event: &SpeakEvent) -> Option<(u64, SpeechSegment)> {
        let plan = self.plan.as_ref()?;
        if event.generation != self.generation
            || event.document_id != plan.document_id
            || event.revision != plan.revision
            || event.segment_index != self.index
        {
            return None;
        }
        let SpeakEventKind::Finished(outcome) = &event.kind else {
            return None;
        };
        self.audible = false;
        match outcome {
            Err(error) => {
                self.status = PlaybackStatus::Error;
                self.error = Some(error.clone());
                None
            }
            Ok(()) => {
                if self.index + 1 >= plan.segments.len() {
                    self.status = PlaybackStatus::Finished;
                    None
                } else {
                    self.index += 1;
                    self.status = PlaybackStatus::Preparing;
                    Some((self.generation, self.current()?.clone()))
                }
            }
        }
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
    let mut playing: Option<PlayingChild> = None;
    let mut pending: Option<PendingSynthesis> = None;

    loop {
        if poll_playback(&mut playing, &tx) {
            continue;
        }
        if poll_synthesis(&mut pending, &mut playing, &tx) {
            continue;
        }

        match rx.recv_timeout(Duration::from_millis(20)) {
            Ok(WorkerRequest::Speak(request)) => {
                stop_current(&mut playing, &mut pending);
                start_request(request, &mut playing, &mut pending, &tx);
            }
            Ok(WorkerRequest::Pause) => {
                if let Some(active) = playing.as_ref() {
                    signal(&active.child, "-STOP");
                }
                if let Some(active) = pending.as_mut() {
                    active.paused = true;
                }
            }
            Ok(WorkerRequest::Resume) => {
                if let Some(active) = playing.as_ref() {
                    signal(&active.child, "-CONT");
                }
                if let Some(active) = pending.as_mut() {
                    active.paused = false;
                }
            }
            Ok(WorkerRequest::Stop) => stop_current(&mut playing, &mut pending),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    stop_current(&mut playing, &mut pending);
}

fn poll_playback(playing: &mut Option<PlayingChild>, tx: &SyncSender<SpeakEvent>) -> bool {
    let Some(active) = playing.as_mut() else {
        return false;
    };
    match active.child.try_wait() {
        Ok(Some(status)) => {
            let result = SpeakEvent {
                generation: active.request.generation,
                document_id: active.request.document_id,
                revision: active.request.revision,
                segment_index: active.request.segment_index,
                kind: SpeakEventKind::Finished(
                    status
                        .success()
                        .then_some(())
                        .ok_or_else(|| format!("speech process exited with {status}")),
                ),
            };
            if let Some(path) = active.audio_path.take() {
                tts_host::cleanup_audio(&path);
            }
            *playing = None;
            let _ = tx.send(result);
            true
        }
        Err(error) => {
            let result = SpeakEvent {
                generation: active.request.generation,
                document_id: active.request.document_id,
                revision: active.request.revision,
                segment_index: active.request.segment_index,
                kind: SpeakEventKind::Finished(Err(error.to_string())),
            };
            if let Some(path) = active.audio_path.take() {
                tts_host::cleanup_audio(&path);
            }
            *playing = None;
            let _ = tx.send(result);
            true
        }
        Ok(None) => false,
    }
}

fn poll_synthesis(
    pending: &mut Option<PendingSynthesis>,
    playing: &mut Option<PlayingChild>,
    tx: &SyncSender<SpeakEvent>,
) -> bool {
    let Some(active) = pending.as_mut() else {
        return false;
    };
    let result = match active.receiver.try_recv() {
        Ok(result) => result,
        Err(TryRecvError::Empty) => return false,
        Err(TryRecvError::Disconnected) => Err("TTS synthesis worker disconnected".into()),
    };
    let request = active.request.clone();
    let paused = active.paused;
    *pending = None;
    match result.and_then(|output| tts_host::spawn_audio(output).map_err(|error| error.to_string()))
    {
        Ok((child, path)) => {
            if paused {
                signal(&child, "-STOP");
            }
            let _ = tx.send(SpeakEvent {
                generation: request.generation,
                document_id: request.document_id,
                revision: request.revision,
                segment_index: request.segment_index,
                kind: SpeakEventKind::Started,
            });
            *playing = Some(PlayingChild {
                child,
                request,
                audio_path: Some(path),
            });
        }
        Err(error) => {
            let _ = tx.send(SpeakEvent {
                generation: request.generation,
                document_id: request.document_id,
                revision: request.revision,
                segment_index: request.segment_index,
                kind: SpeakEventKind::Finished(Err(error)),
            });
        }
    }
    true
}

fn start_request(
    request: SpeakRequest,
    playing: &mut Option<PlayingChild>,
    pending: &mut Option<PendingSynthesis>,
    tx: &SyncSender<SpeakEvent>,
) {
    match request.backend.clone() {
        SpeechBackend::System => match spawn_system_speech(&request) {
            Ok(child) => {
                let _ = tx.send(SpeakEvent {
                    generation: request.generation,
                    document_id: request.document_id,
                    revision: request.revision,
                    segment_index: request.segment_index,
                    kind: SpeakEventKind::Started,
                });
                *playing = Some(PlayingChild {
                    child,
                    request,
                    audio_path: None,
                });
            }
            Err(error) => {
                let _ = tx.send(SpeakEvent {
                    generation: request.generation,
                    document_id: request.document_id,
                    revision: request.revision,
                    segment_index: request.segment_index,
                    kind: SpeakEventKind::Finished(Err(error)),
                });
            }
        },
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
                    let result = tts_host::synthesize(&backend, text, voice, model, speed, style)
                        .map_err(|error| error.to_string());
                    let _ = result_tx.send(result);
                });
            match spawn_result {
                Ok(_) => {
                    *pending = Some(PendingSynthesis {
                        request,
                        receiver: result_rx,
                        paused: false,
                    });
                }
                Err(error) => {
                    let _ = tx.send(SpeakEvent {
                        generation: request.generation,
                        document_id: request.document_id,
                        revision: request.revision,
                        segment_index: request.segment_index,
                        kind: SpeakEventKind::Finished(Err(format!(
                            "could not start TTS synthesis worker: {error}"
                        ))),
                    });
                }
            }
        }
    }
}

fn stop_current(playing: &mut Option<PlayingChild>, pending: &mut Option<PendingSynthesis>) {
    if let Some(mut active) = playing.take() {
        let _ = active.child.kill();
        let _ = active.child.wait();
        if let Some(path) = active.audio_path.take() {
            tts_host::cleanup_audio(&path);
        }
    }
    // Dropping the receiver makes a late synthesis result unpublishable. The bounded network call
    // may still finish in its helper thread, but it cannot start audio after Stop/replacement.
    *pending = None;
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

    #[test]
    fn stale_result_checks_document_and_revision() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).unwrap();
        assert!(
            state
                .completed(&SpeakEvent {
                    generation,
                    document_id: DocumentId(9),
                    revision: Revision(2),
                    segment_index: 0,
                    kind: SpeakEventKind::Finished(Ok(())),
                })
                .is_none()
        );
        assert_eq!(state.index, 0);
    }

    #[test]
    fn sentence_completion_advances_but_keeps_generation() {
        let mut state = ReadAloudState::default();
        let (generation, _) = state.start(plan()).unwrap();
        let next = state
            .completed(&SpeakEvent {
                generation,
                document_id: DocumentId(1),
                revision: Revision(2),
                segment_index: 0,
                kind: SpeakEventKind::Finished(Ok(())),
            })
            .unwrap();
        assert_eq!(next.0, generation);
        assert_eq!(state.index, 1);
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
}
