use inkvault_core::{
    DocumentId, Revision,
    speech::{SpeechPlan, SpeechSegment},
};
use std::{
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender, TryRecvError},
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
pub struct SpeakRequest {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub segment_index: usize,
    pub text: String,
    pub voice: String,
    pub speed: f32,
}

#[derive(Clone, Debug)]
pub struct SpeakResult {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub segment_index: usize,
    pub outcome: Result<(), String>,
}

enum WorkerRequest {
    Speak(SpeakRequest),
    Pause,
    Resume,
    Stop,
}

pub struct ReadAloudWorker {
    requests: SyncSender<WorkerRequest>,
    pub results: Receiver<SpeakResult>,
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
}

impl ReadAloudState {
    pub fn start(&mut self, plan: SpeechPlan) -> Option<(u64, SpeechSegment)> {
        self.generation = self.generation.wrapping_add(1).max(1);
        self.index = plan.start_index;
        self.status = PlaybackStatus::Preparing;
        self.error = None;
        let segment = plan.segments.get(self.index)?.clone();
        self.plan = Some(plan);
        Some((self.generation, segment))
    }

    pub fn current(&self) -> Option<&SpeechSegment> {
        self.plan.as_ref()?.segments.get(self.index)
    }

    pub fn pause(&mut self) -> bool {
        if self.status == PlaybackStatus::Playing {
            self.status = PlaybackStatus::Paused;
            true
        } else {
            false
        }
    }

    pub fn resume(&mut self) -> bool {
        if self.status == PlaybackStatus::Paused {
            self.status = PlaybackStatus::Playing;
            true
        } else {
            false
        }
    }

    pub fn stop(&mut self) {
        self.generation = self.generation.wrapping_add(1).max(1);
        self.status = PlaybackStatus::Idle;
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
        Some((self.generation, self.current()?.clone()))
    }

    pub fn completed(&mut self, result: &SpeakResult) -> Option<(u64, SpeechSegment)> {
        let plan = self.plan.as_ref()?;
        if result.generation != self.generation
            || result.document_id != plan.document_id
            || result.revision != plan.revision
            || result.segment_index != self.index
        {
            return None;
        }
        match &result.outcome {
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

fn worker(rx: Receiver<WorkerRequest>, tx: SyncSender<SpeakResult>) {
    let mut child: Option<(Child, SpeakRequest)> = None;
    loop {
        if let Some((process, request)) = child.as_mut() {
            match process.try_wait() {
                Ok(Some(status)) => {
                    let result = SpeakResult {
                        generation: request.generation,
                        document_id: request.document_id,
                        revision: request.revision,
                        segment_index: request.segment_index,
                        outcome: if status.success() {
                            Ok(())
                        } else {
                            Err(format!("speech process exited with {status}"))
                        },
                    };
                    child = None;
                    let _ = tx.send(result);
                    continue;
                }
                Err(error) => {
                    let result = SpeakResult {
                        generation: request.generation,
                        document_id: request.document_id,
                        revision: request.revision,
                        segment_index: request.segment_index,
                        outcome: Err(error.to_string()),
                    };
                    child = None;
                    let _ = tx.send(result);
                    continue;
                }
                Ok(None) => {}
            }
            match rx.try_recv() {
                Ok(WorkerRequest::Pause) => signal(process, "-STOP"),
                Ok(WorkerRequest::Resume) => signal(process, "-CONT"),
                Ok(WorkerRequest::Stop) => {
                    let _ = process.kill();
                    child = None;
                }
                Ok(WorkerRequest::Speak(next)) => {
                    let _ = process.kill();
                    child = spawn_speech(next);
                }
                Err(TryRecvError::Disconnected) => break,
                Err(TryRecvError::Empty) => thread::sleep(Duration::from_millis(20)),
            }
        } else {
            match rx.recv() {
                Ok(WorkerRequest::Speak(request)) => child = spawn_speech(request),
                Ok(WorkerRequest::Stop | WorkerRequest::Pause | WorkerRequest::Resume) => {}
                Err(_) => break,
            }
        }
    }
}

fn spawn_speech(request: SpeakRequest) -> Option<(Child, SpeakRequest)> {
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
        .ok()
        .map(|child| (child, request))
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
        let mut s = ReadAloudState::default();
        let (g, _) = s.start(plan()).unwrap();
        assert!(
            s.completed(&SpeakResult {
                generation: g,
                document_id: DocumentId(9),
                revision: Revision(2),
                segment_index: 0,
                outcome: Ok(()),
            })
            .is_none()
        );
        assert_eq!(s.index, 0);
    }
}
