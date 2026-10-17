//! A feature slice of `impl WorkspaceWindow`, moved out of `window.rs` in iteration 69 (plan phase 3).
//!
//! The methods are moved verbatim. Inherent methods resolve by type, so a method left in
//! `mod.rs` is still callable from here; only what the parent calls back carries `pub(super)`.

use super::*;

impl WorkspaceWindow {
    fn plugin_tts_backend(&self, plugin_id: &str, provider_id: &str) -> Option<PluginTtsBackend> {
        let (plugin, provider) = self
            .plugin_catalog
            .enabled_tts_provider(plugin_id, provider_id)?;
        let origin = provider
            .origin_id
            .as_deref()
            .and_then(|id| plugin.manifest.origin(id))
            .cloned();
        let secret = provider
            .secret_slot
            .as_deref()
            .and_then(|id| plugin.manifest.secret(id))
            .cloned();
        // The reader's proxy address is resolved here, once, into the thing the network edge
        // dials. An empty or unusable address resolves to `None` — a direct connection — so no
        // call site downstream has to know the difference between "no proxy" and "a bad proxy".
        let proxy = crate::plugins::resolve_proxy(&self.app.settings.read_aloud.network_proxy)
            .configured()
            .cloned();
        Some(PluginTtsBackend {
            plugin_id: plugin.manifest.id.clone(),
            component_path: plugin.component_path.clone(),
            provider: provider.clone(),
            origin,
            secret,
            proxy,
        })
    }

    pub(super) fn read_aloud_backend_from_settings(&self) -> Result<SpeechBackend, String> {
        let settings = &self.app.settings.read_aloud;
        if settings.provider == "system" || settings.plugin_id.is_empty() {
            return Ok(SpeechBackend::System);
        }
        self.plugin_tts_backend(&settings.plugin_id, &settings.provider)
            .map(|backend| SpeechBackend::Plugin(Box::new(backend)))
            .ok_or_else(|| {
                format!(
                    "TTS provider `{}:{}` is not enabled or installed",
                    settings.plugin_id, settings.provider
                )
            })
    }

    pub(super) fn select_read_aloud_provider(
        &mut self,
        plugin_id: &str,
        provider_id: &str,
    ) -> bool {
        if plugin_id.is_empty() || provider_id == "system" {
            self.read_aloud_backend = SpeechBackend::System;
            self.app.settings.read_aloud.plugin_id.clear();
            self.app.settings.read_aloud.provider = "system".into();
            self.app.settings.read_aloud.voice.clear();
            self.app.settings.read_aloud.model.clear();
            self.persist_app_settings();
            return true;
        }
        let Some(backend) = self.plugin_tts_backend(plugin_id, provider_id) else {
            return false;
        };
        self.app.settings.read_aloud.plugin_id = plugin_id.to_owned();
        self.app.settings.read_aloud.provider = provider_id.to_owned();
        self.app.settings.read_aloud.voice = backend.provider.default_voice.clone();
        self.app.settings.read_aloud.model = backend.provider.default_model.clone();
        self.read_aloud_backend = SpeechBackend::Plugin(Box::new(backend));
        self.persist_app_settings();
        true
    }

    fn cycle_read_aloud_provider(&mut self, cx: &mut Context<Self>) {
        let mut choices = vec![(String::new(), "system".to_owned())];
        choices.extend(
            self.plugin_catalog
                .enabled_tts_providers()
                .map(|(plugin, provider)| (plugin.manifest.id.clone(), provider.id.clone())),
        );
        let current = choices
            .iter()
            .position(|(plugin_id, provider_id)| {
                plugin_id == &self.app.settings.read_aloud.plugin_id
                    && provider_id == &self.app.settings.read_aloud.provider
            })
            .unwrap_or(0);
        let (plugin_id, provider_id) = choices[(current + 1) % choices.len()].clone();
        if !matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished
        ) {
            self.stop_read_aloud(cx);
        }
        if self.select_read_aloud_provider(&plugin_id, &provider_id) {
            self.pending_tts_consent = None;
        }
        cx.notify();
    }

    fn cycle_read_aloud_voice(&mut self, cx: &mut Context<Self>) {
        let Ok(SpeechBackend::Plugin(backend)) = self.read_aloud_backend_from_settings() else {
            return;
        };
        let voices = backend.provider.voices;
        if voices.is_empty() {
            return;
        }
        let current = voices
            .iter()
            .position(|voice| voice == &self.app.settings.read_aloud.voice)
            .unwrap_or(0);
        self.app.settings.read_aloud.voice = voices[(current + 1) % voices.len()].clone();
        self.persist_app_settings();
        cx.notify();
    }

    fn cycle_read_aloud_model(&mut self, cx: &mut Context<Self>) {
        let Ok(SpeechBackend::Plugin(backend)) = self.read_aloud_backend_from_settings() else {
            return;
        };
        let models = backend.provider.models;
        if models.is_empty() {
            return;
        }
        let current = models
            .iter()
            .position(|model| model == &self.app.settings.read_aloud.model)
            .unwrap_or(0);
        self.app.settings.read_aloud.model = models[(current + 1) % models.len()].clone();
        self.persist_app_settings();
        cx.notify();
    }

    fn adjust_read_aloud_speed(&mut self, delta: f32, cx: &mut Context<Self>) {
        self.app.settings.read_aloud.speed =
            (self.app.settings.read_aloud.speed + delta).clamp(0.5, 2.0);
        self.persist_app_settings();
        cx.notify();
    }

    fn cycle_read_aloud_style(&mut self, cx: &mut Context<Self>) {
        if !matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished
        ) {
            // Prepared/prefetched audio already contains the old instruction. Reset the active
            // generation instead of allowing one playback session to cross a style boundary.
            self.stop_read_aloud(cx);
        }
        self.app.settings.read_aloud.style =
            next_read_aloud_style(&self.app.settings.read_aloud.style).into();
        self.persist_app_settings();
        cx.notify();
    }

    fn cycle_read_aloud_request_mode(&mut self, cx: &mut Context<Self>) {
        if !matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished
        ) {
            // Admission changes apply to a whole generation. Do not leave already-queued work
            // running under the old concurrency contract while new chunks use another one.
            self.stop_read_aloud(cx);
        }
        self.app.settings.read_aloud.request_mode =
            self.app.settings.read_aloud.request_mode.next();
        self.persist_app_settings();
        cx.notify();
    }

    fn adjust_read_aloud_chunk_target(&mut self, delta: isize, cx: &mut Context<Self>) {
        let target = self
            .app
            .settings
            .read_aloud
            .chunk_target_chars
            .saturating_add_signed(delta);
        self.app.settings.read_aloud.chunk_target_chars =
            SpeechChunkPolicy::from_target(target).target;
        self.persist_app_settings();
        cx.notify();
    }

    /// Start or resume without turning an already playing session into Pause. The central launch
    /// palette exposes Start and Stop as explicit actions; pause/resume remains on the transport.
    fn start_read_aloud_from_ui(&mut self, cx: &mut Context<Self>) {
        if matches!(
            self.read_aloud.status,
            PlaybackStatus::Preparing | PlaybackStatus::Playing
        ) {
            return;
        }
        self.toggle_read_aloud(cx);
    }

    fn set_read_aloud_follow(&mut self, follow: bool, cx: &mut Context<Self>) {
        let reveal_current = follow
            && !self.read_aloud.follow
            && !matches!(
                self.read_aloud.status,
                PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error
            );
        self.read_aloud.follow = follow;
        self.app.settings.read_aloud.follow = follow;
        // Any previously placed caret belongs to the session that just ended. Clearing it here means
        // the next comparison is against a placement this session actually made.
        self.read_aloud_follow_caret = None;
        if reveal_current {
            // Follow is a promise to keep the reader in front of the note being read, so turning
            // it on is the same navigation request the speaker and "To file" make: resolve and
            // focus the file, *then* let the position follow from it. Scrolling alone scrolled
            // whichever note happened to be on screen to a line that belongs to the spoken one,
            // which is the reported "pressing follow does nothing".
            self.reveal_spoken_document();
            self.ensure_current_read_aloud_visible();
        }
        self.persist_app_settings();
        cx.notify();
    }

    pub(super) fn disable_read_aloud_follow_for_manual_scroll(&mut self) {
        // A user-owned scroll must win over a deferred edit reveal. Otherwise a post-layout
        // callback from an earlier Enter/soft-wrap can snap the viewport back after the user has
        // already moved it manually.
        self.cancel_pending_caret_reveal();
        // The same argument applies to an in-flight scroll tween: a find hit or a search jump may
        // still be easing towards its target when the user takes over, and an animation that kept
        // pulling the list would read as the viewport fighting the wheel.
        self.cancel_editor_scroll_tween();
        let active = !matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error
        );
        if active && self.read_aloud.follow {
            self.read_aloud.follow = false;
            self.app.settings.read_aloud.follow = false;
            self.read_aloud_follow_caret = None;
            self.persist_app_settings();
        }
    }

    /// A caret the user moved by hand ends follow, exactly like a manual scroll does.
    ///
    /// Follow writes the caret itself at every chunk boundary, so the rule is a comparison against
    /// the offset follow last placed: any other position means the user took the caret back. The
    /// comparison lives here, in the pump, rather than at each input site, so keyboard motion, mouse
    /// clicks, IME commits, navigation commands and plugin edits are all covered by one rule — and it
    /// cannot fire from follow's own placement, because that placement records what it wrote.
    ///
    /// Returns whether follow was turned off, so the caller can request a repaint.
    pub(super) fn disable_read_aloud_follow_for_manual_caret(&mut self) -> bool {
        if !self.read_aloud.follow {
            return false;
        }
        let active = !matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error
        );
        if !active {
            // Nothing is playing, so no placement is pending. Drop the stale reference rather than
            // letting it disable follow the moment playback restarts.
            self.read_aloud_follow_caret = None;
            return false;
        }
        let Some(placed) = self.read_aloud_follow_caret else {
            return false;
        };
        let Some(plan) = self.read_aloud.plan.as_ref() else {
            return false;
        };
        let moved = self
            .vault
            .documents
            .get(&plan.document_id)
            .is_some_and(|document| document.editor.cursor_offset() != placed);
        if !moved {
            return false;
        }
        self.read_aloud.follow = false;
        self.app.settings.read_aloud.follow = false;
        self.read_aloud_follow_caret = None;
        self.persist_app_settings();
        true
    }

    /// Audible time already spent inside the chunk being spoken.
    ///
    /// This is the "position inside the chunk" the rest of Read Aloud is written against: the
    /// spoken-line estimate, and the elapsed the OS media session is told. It advances only while
    /// the session is actually audible — `pause_read_aloud_clock` moves the running anchor into
    /// `read_aloud_chunk_elapsed`, so a pause freezes the value instead of letting it race ahead of
    /// the suspended audio.
    pub(super) fn read_aloud_elapsed_in_chunk(&self) -> Duration {
        read_aloud_position(
            self.read_aloud_chunk_elapsed,
            self.read_aloud_running_anchor(),
        )
    }

    /// The still-growing part of the in-chunk position, or `None` while the session is paused.
    fn read_aloud_running_anchor(&self) -> Option<Duration> {
        self.read_aloud_chunk_started_at
            .filter(|_| self.read_aloud_pause_started_at.is_none())
            .map(|started| started.elapsed())
    }

    /// Freeze the in-chunk clock at the moment the user pauses.
    pub(super) fn pause_read_aloud_clock(&mut self) {
        self.read_aloud_chunk_elapsed = read_aloud_position(
            self.read_aloud_chunk_elapsed,
            self.read_aloud_running_anchor(),
        );
        self.read_aloud_chunk_started_at = None;
        self.read_aloud_pause_started_at = Some(Instant::now());
    }

    /// Drop the in-chunk position. Chunk transitions, completion, stop, seeks **and a resume** all
    /// start a fresh position; carrying a stale one across them is exactly the state leak this clock
    /// exists to avoid. A resume belongs on that list because the platform player cannot seek: the
    /// pause takes the player away, so the resumed chunk is a new playback of the same text, and the
    /// `Started` that follows anchors the clock at the offset the worker actually restarted from —
    /// which is the paused position, not zero, whenever the artifact could be cut.
    fn reset_read_aloud_clock(&mut self) {
        self.read_aloud_chunk_started_at = None;
        self.read_aloud_chunk_elapsed = Duration::ZERO;
        self.read_aloud_pause_started_at = None;
        self.read_aloud_started_index = None;
    }

    /// The source offset Read Aloud is most likely speaking right now.
    ///
    /// The provider publishes no word-level timings, so the estimate uses the one number that is
    /// real: the chunk's measured audio duration, which arrives with `SpeakEventKind::Prepared` and
    /// is kept per segment in the buffer. Elapsed audible seconds over that duration gives a
    /// fraction, and the fraction selects a position inside the chunk. It is a hint for the reader,
    /// not an authority — the whole spoken chunk is already highlighted, and this only marks the
    /// band inside it.
    ///
    /// The fraction is applied to the chunk's *spoken* characters, not to its source bytes. The
    /// two differ by exactly the Markdown the planner strips before the text reaches the
    /// synthesizer, and counting those characters as speech is what made the band run ahead of the
    /// voice. `segment.spoken_source` is the planner's own per-character projection, so the count
    /// and the position come from the same place rather than from a second, weaker copy of the
    /// stripping rules.
    ///
    /// The offset is snapped to a character boundary here, because the projection names the byte a
    /// character *starts* at and the caller's layout indexes by byte.
    fn estimate_read_aloud_offset(&self) -> Option<(DocumentId, Revision, SourceOffset)> {
        if !self.read_aloud.is_audible() {
            return None;
        }
        let plan = self.read_aloud.plan.as_ref()?;
        // No running anchor: the session is paused, or the chunk has not become audible yet.
        self.read_aloud_chunk_started_at?;
        if self.read_aloud_started_index != Some(self.read_aloud.index) {
            // The logical index moved on without a fresh `Started` (a seek, or a completion the
            // pump has not seen yet), so the anchored clock no longer describes this chunk.
            return None;
        }
        let segment = self.read_aloud.current()?;
        let audio_seconds = self
            .read_aloud
            .buffer_item(self.read_aloud.index)
            .metrics
            .and_then(|metrics| metrics.audio_seconds)?;
        if !audio_seconds.is_finite() || audio_seconds <= 0.0 {
            return None;
        }
        let fraction = self.read_aloud_elapsed_in_chunk().as_secs_f64() / audio_seconds;
        let byte = read_aloud_offset_in_chunk(&segment.spoken_source, fraction)?;
        let document = self.vault.documents.get(&plan.document_id)?;
        let source = document.editor.source();
        let byte = clamp_char_boundary(&source, byte.min(source.len()));
        Some((plan.document_id, plan.revision, SourceOffset(byte)))
    }

    /// Refresh the cached estimate and report whether the highlighted *offset* changed.
    ///
    /// Reporting a change only when the offset moves is the entire cost control: a ten-second chunk
    /// costs one comparison per event pump instead of a repaint per frame, and no glyph is re-shaped
    /// until the band actually lands on a different row.
    pub(super) fn update_read_aloud_offset(&mut self) -> bool {
        let estimate = self.estimate_read_aloud_offset();
        if estimate == self.read_aloud_offset {
            return false;
        }
        self.read_aloud_offset = estimate;
        true
    }

    fn open_read_aloud_panel(&mut self, cx: &mut Context<Self>) {
        self.search.mode = SearchMode::None;
        self.read_aloud_panel_open = true;
        self.read_aloud_settings_open = false;
        cx.notify();
    }

    fn toggle_read_aloud_panel(&mut self, cx: &mut Context<Self>) {
        // The Activity Rail action is an opener, not a destructive toggle. Closing is explicit
        // from the floating panel so an accidental rail click cannot stop/hide an active session.
        self.open_read_aloud_panel(cx);
    }

    fn close_read_aloud_panel(&mut self, cx: &mut Context<Self>) {
        self.pending_read_aloud_document_change = None;
        self.read_aloud_accepted_stale_revision = None;
        self.read_aloud.stop();
        self.read_aloud_worker.stop();
        self.reset_read_aloud_clock();
        self.read_aloud_panel_open = false;
        self.read_aloud_settings_open = false;
        self.release_read_aloud_proxy_field();
        cx.notify();
    }

    fn minimize_read_aloud_panel(&mut self, cx: &mut Context<Self>) {
        // Minimize owns presentation only. Playback/render jobs, generation, buffer and provider
        // state keep running so the Activity Rail opener can restore the exact live session.
        self.read_aloud_panel_open = false;
        self.read_aloud_settings_open = false;
        self.release_read_aloud_proxy_field();
        cx.notify();
    }

    fn jump_to_current_read_aloud_chunk(&mut self, cx: &mut Context<Self>) {
        // "To file" is a request to be put in front of the spoken note, so it takes the same route
        // the status-bar speaker takes. One helper, so the doors cannot disagree about what "go to
        // the file being read" means — and so the follow toggle, which is the third door, cannot
        // stay behind on a route of its own.
        self.reveal_spoken_document();
        if self.read_aloud.current().is_some() {
            self.ensure_current_read_aloud_visible();
            cx.notify();
        }
    }

    fn open_read_aloud_settings(&mut self, cx: &mut Context<Self>) {
        self.search.mode = SearchMode::None;
        self.read_aloud_panel_open = true;
        self.read_aloud_settings_open = true;
        self.set_sidebar_visible(true, cx);
    }

    fn close_read_aloud_settings(&mut self, cx: &mut Context<Self>) {
        self.read_aloud_settings_open = false;
        // The proxy row is the only text surface that just stopped being painted, so it is the only
        // one that gives up the keyboard here.
        self.release_read_aloud_proxy_field();
        cx.notify();
    }

    pub(super) fn configure_read_aloud_plugin(
        &mut self,
        plugin_id: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((provider_id, _)) = self
            .plugin_catalog
            .enabled_tts_providers()
            .find(|(plugin, _)| plugin.manifest.id == plugin_id)
            .map(|(_, provider)| (provider.id.clone(), provider.name.clone()))
        else {
            self.show_notice("Enable the TTS plugin before configuring it");
            return false;
        };
        if !matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished
        ) {
            self.stop_read_aloud(cx);
        }
        if !self.select_read_aloud_provider(plugin_id, &provider_id) {
            return false;
        }
        self.open_read_aloud_settings(cx);
        true
    }

    fn read_aloud_status_label(&self) -> String {
        match self.read_aloud.status {
            PlaybackStatus::Idle => "Ready".into(),
            PlaybackStatus::Preparing => match &self.read_aloud_backend {
                SpeechBackend::Plugin(backend) => {
                    format!(
                        "TTS request in progress · waiting for {} synthesis…",
                        backend.display_name()
                    )
                }
                SpeechBackend::System => "Starting system voice…".into(),
            },
            PlaybackStatus::Playing => "Playing".into(),
            PlaybackStatus::Paused => "Paused".into(),
            PlaybackStatus::Error => "Error".into(),
            PlaybackStatus::Finished => "Finished".into(),
        }
    }

    fn read_aloud_buffer_debug_line(&self, offset: usize) -> String {
        let slot = match offset {
            0 => "NOW",
            1 => "NEXT",
            _ => "+2",
        };
        let Some(plan) = self.read_aloud.plan.as_ref() else {
            return format!("{slot} · empty");
        };
        let segment_index = self.read_aloud.index.saturating_add(offset);
        let Some(segment) = plan.segments.get(segment_index) else {
            return format!("{slot} · end");
        };
        let debug = self.read_aloud.buffer_item(segment_index);
        let state = match debug.state {
            BufferItemState::Empty => "empty",
            BufferItemState::Waiting => "waiting",
            BufferItemState::Rendering => "rendering",
            BufferItemState::Retrying => "retrying",
            BufferItemState::Ready => "ready",
            BufferItemState::Cached => "cached",
            BufferItemState::Playing => "playing",
            BufferItemState::Failed => "failed",
        };
        let characters = debug.metrics.map_or_else(
            || segment.text.chars().count(),
            |metrics| metrics.characters,
        );
        let retry_suffix = debug.retry.map_or_else(String::new, |retry| {
            let scope = if retry.foreground_only {
                " · foreground only"
            } else {
                ""
            };
            format!(
                " · attempt {} in {}ms{}",
                retry.next_attempt,
                retry.delay.as_millis(),
                scope
            )
        });
        let Some(metrics) = debug.metrics else {
            return format!("{slot} · {state} · {characters} chars{retry_suffix}");
        };
        if metrics.render_seconds <= f64::EPSILON {
            return format!("{slot} · {state} · {characters} chars · system voice");
        }
        let mut line = format!(
            "{slot} · {state} · {characters} chars · {:.2}s render",
            metrics.render_seconds
        );
        if let Some(chars_per_second) = metrics.chars_per_second() {
            line.push_str(&format!(" · {chars_per_second:.0} char/s"));
        }
        if let Some(audio_seconds) = metrics.audio_seconds {
            line.push_str(&format!(" · {audio_seconds:.2}s audio"));
        }
        if let Some(trailing_silence) = metrics.trailing_silence_seconds {
            line.push_str(&format!(" · {trailing_silence:.3}s tail-silence"));
        }
        if let Some(factor) = metrics.audio_realtime_factor() {
            line.push_str(&format!(" · {factor:.2}× audio/render"));
        }
        if metrics.attempts > 1 {
            line.push_str(&format!(" · {} attempts", metrics.attempts));
        }
        line.push_str(&retry_suffix);
        line
    }

    fn read_aloud_buffer_state_color(&self, offset: usize) -> Hsla {
        let Some(plan) = self.read_aloud.plan.as_ref() else {
            return TEXT_MUTED.into();
        };
        let segment_index = self.read_aloud.index.saturating_add(offset);
        if segment_index >= plan.segments.len() {
            return BORDER.into();
        }
        self.read_aloud_segment_state_color(segment_index)
    }

    fn read_aloud_segment_state_color(&self, segment_index: usize) -> Hsla {
        match self.read_aloud.buffer_item(segment_index).state {
            BufferItemState::Empty => BORDER.into(),
            BufferItemState::Waiting | BufferItemState::Failed => ERROR.into(),
            BufferItemState::Rendering => WARNING.into(),
            BufferItemState::Retrying => WARNING.into(),
            BufferItemState::Ready | BufferItemState::Playing => SUCCESS.into(),
            BufferItemState::Cached => LINK.into(),
        }
    }

    fn read_aloud_timeline_bucket_color(&self, start: usize, end: usize) -> Hsla {
        if start <= self.read_aloud.index && self.read_aloud.index < end {
            return self.read_aloud_segment_state_color(self.read_aloud.index);
        }
        let mut best = BufferItemState::Empty;
        let rank = |state: BufferItemState| match state {
            BufferItemState::Failed => 7,
            BufferItemState::Playing => 6,
            BufferItemState::Rendering | BufferItemState::Retrying => 5,
            BufferItemState::Ready => 4,
            BufferItemState::Cached => 3,
            BufferItemState::Waiting => 2,
            BufferItemState::Empty => 1,
        };
        for segment_index in start..end {
            let state = self.read_aloud.buffer_item(segment_index).state;
            if rank(state) > rank(best) {
                best = state;
            }
        }
        match best {
            BufferItemState::Empty => BORDER.into(),
            BufferItemState::Waiting => TEXT_MUTED.into(),
            BufferItemState::Rendering | BufferItemState::Retrying => WARNING.into(),
            BufferItemState::Ready | BufferItemState::Playing => SUCCESS.into(),
            BufferItemState::Cached => LINK.into(),
            BufferItemState::Failed => ERROR.into(),
        }
    }

    fn read_aloud_recording_debug_line(&self) -> String {
        match self.read_aloud_recording.status {
            RecordingStatus::Idle => {
                "Idle · provider output is rendered independently from playback".into()
            }
            RecordingStatus::Rendering => {
                let mut line = format!(
                    "Rendering {} / {} chunks",
                    self.read_aloud_recording.rendered, self.read_aloud_recording.total
                );
                if let Some(metrics) = self.read_aloud_recording.last_metrics {
                    line.push_str(&format!(
                        " · {} chars in {:.2}s",
                        metrics.characters, metrics.render_seconds
                    ));
                    if let Some(trailing_silence) = metrics.trailing_silence_seconds {
                        line.push_str(&format!(" · {trailing_silence:.3}s tail-silence"));
                    }
                    if let Some(factor) = metrics.audio_realtime_factor() {
                        line.push_str(&format!(" · {factor:.2}× audio/render"));
                    }
                    if metrics.attempts > 1 {
                        line.push_str(&format!(" · {} attempts", metrics.attempts));
                    }
                }
                line
            }
            RecordingStatus::Finished => self
                .read_aloud_recording
                .output_path
                .as_ref()
                .map(|path| {
                    format!(
                        "Finished · {} / {} chunks · {}",
                        self.read_aloud_recording.rendered,
                        self.read_aloud_recording.total,
                        path.display()
                    )
                })
                .unwrap_or_else(|| "Finished".into()),
            RecordingStatus::Error => format!(
                "Failed after {} / {} chunks · {}",
                self.read_aloud_recording.rendered,
                self.read_aloud_recording.total,
                self.read_aloud_recording
                    .error
                    .as_deref()
                    .unwrap_or("unknown recording error")
            ),
        }
    }

    fn start_read_aloud_plan(
        &mut self,
        plan: inkvault_core::speech::SpeechPlan,
        backend: SpeechBackend,
    ) -> bool {
        self.pending_read_aloud_document_change = None;
        self.read_aloud_accepted_stale_revision = None;
        self.read_aloud_backend = backend;
        if let Some((generation, _)) = self.read_aloud.start(plan) {
            // A new plan is a new chunk sequence: the position from whatever was spoken before must
            // not leak into the first chunk of this one.
            self.reset_read_aloud_clock();
            self.queue_read_aloud_window(generation);
            true
        } else {
            false
        }
    }

    fn approve_pending_tts_consent(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_tts_consent.take() else {
            return;
        };
        if let Some(key) = pending.backend.approval_key()
            && !self.app.settings.read_aloud.approved_origins.contains(&key)
        {
            self.app.settings.read_aloud.approved_origins.push(key);
            self.persist_app_settings();
        }
        match pending.action {
            PendingTtsAction::Playback(plan) => {
                let backend = SpeechBackend::Plugin(Box::new(pending.backend));
                if !self.start_read_aloud_plan(plan, backend) {
                    self.show_notice("No readable text at the caret");
                }
            }
            PendingTtsAction::Recording { plan, file_name } => {
                if let Err(error) =
                    self.enqueue_read_aloud_recording(plan, pending.backend, file_name)
                {
                    self.show_notice(error);
                }
            }
        }
        cx.notify();
    }

    fn cancel_pending_tts_consent(&mut self, cx: &mut Context<Self>) {
        self.pending_tts_consent = None;
        cx.notify();
    }

    pub(super) fn ensure_current_read_aloud_visible(&mut self) {
        let Some(plan) = self.read_aloud.plan.as_ref() else {
            return;
        };
        let document_id = plan.document_id;
        let Some(segment) = self.read_aloud.current() else {
            return;
        };
        let chunk_start = segment.source.start;
        // A live session always has its note in memory: `tick` ends a session whose document the
        // vault has pruned, because a plan is `(document_id, revision)`-bound (ADR-0035) and a plan
        // that names a document nobody holds cannot paint its band, cannot be navigated to, and
        // cannot have its position restored. The early return therefore only covers a plan the pump
        // has not looked at yet, and it deliberately leaves no state behind: there is nothing to
        // scroll and no caret to place in a note that does not exist.
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let source = document.editor.source();
        let byte = chunk_start.0.min(source.len());
        let line = source[..byte]
            .bytes()
            .filter(|value| *value == b'\n')
            .count();
        self.editor.pending_scroll_source_line = Some(line);
        if !self.read_aloud.follow {
            return;
        }
        // Follow owns the caret while it is on: each chunk boundary puts the caret at the start of
        // the chunk about to be spoken, so the next keystroke lands where the user is listening.
        // `modify: false` keeps it a plain caret — a selection would swallow the next keystroke and
        // would also read as an edit intent the user never expressed.
        //
        // The offset is recorded so the pump can tell follow's own placement apart from a caret the
        // user moved by hand, and it is only recorded when the editor actually accepted it: a plan
        // pinned to a superseded revision can name an offset the live document no longer has, and
        // claiming a placement that did not happen would disable follow on the next pump.
        let placed = SourceOffset(byte);
        let accepted = self
            .vault
            .documents
            .get_mut(&document_id)
            .is_some_and(|document| document.editor.set_cursor(placed, false).is_ok());
        if accepted {
            self.read_aloud_follow_caret = Some(placed);
        }
    }

    /// Whether Read Aloud is engaged on the note on screen.
    ///
    /// Engaged means a plan exists and the session has not ended: `Preparing`, `Playing` and
    /// `Paused` all count, because a pause is a session the reader has not stopped. `Idle`,
    /// `Finished` and `Error` do not, because there is no queue left to report. The plan carries the
    /// document it was built for, so the answer is a statement about *this* note rather than about
    /// Read Aloud in general.
    pub(super) fn read_aloud_targets_active_document(&self) -> bool {
        self.read_aloud
            .plan
            .as_ref()
            .is_some_and(|plan| self.vault.active_document == Some(plan.document_id))
            && !matches!(
                self.read_aloud.status,
                PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error
            )
    }

    /// Whether the voice is coming out of the speakers right now.
    ///
    /// The player's own "a chunk is playing" answer, **and** a status that says the chunk is running.
    /// The player's flag on its own is not enough: it records that the current chunk has *started*,
    /// and a pause deliberately preserves that so a resume can return straight to `Playing` instead
    /// of re-preparing — so the flag stays true through a pause, while the pause has silenced the
    /// audio. A pause produces no sound, so the status has to agree before this is true. `Preparing`
    /// is silent for the same reason, and a finished session is silent because the flag is cleared.
    ///
    /// It is deliberately stricter than [`Self::read_aloud_targets_active_document`], because the two
    /// indicators answer different questions — "is this note being read" against "is sound playing".
    fn read_aloud_is_audible(&self) -> bool {
        self.read_aloud.is_audible() && self.read_aloud.status == PlaybackStatus::Playing
    }

    /// Whether a Read Aloud session is live at all, on any note.
    ///
    /// A plan exists and the session has not ended: `Preparing`, `Playing` and `Paused` all count,
    /// `Idle` has no plan (it is cleared by `stop()`), and `Finished`/`Error` leave no queue to
    /// report. This is the same shape as [`Self::read_aloud_targets_active_document`] with the
    /// document term dropped, and deliberately so: that predicate asks "is the voice on *this*
    /// note", this one asks "is there a player to go back to".
    ///
    /// It gates the **presence** of the status-bar speaker; [`Self::read_aloud_is_audible`] gates its
    /// colour. The two are different questions and are meant to disagree: a paused or preparing
    /// session has a live player and no sound.
    pub(super) fn read_aloud_session_active(&self) -> bool {
        self.read_aloud.plan.is_some()
            && !matches!(
                self.read_aloud.status,
                PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error
            )
    }

    /// Go to the position the voice is reading, opening the spoken note if it is not on screen.
    ///
    /// The click is a navigation request, so the caret is placed at the start of the chunk being
    /// spoken even when follow is off: follow is a *mode* that keeps the caret there chunk after
    /// chunk, and a reader who asks to be taken to the voice once has asked for a move, not for the
    /// mode.
    fn follow_read_aloud_position(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Resolve and focus the note first, and only then place the reader inside it: a caret
        // written before the reveal would land in whatever note happened to be on screen, at an
        // offset that belongs to another document.
        let on_screen = self.reveal_spoken_document();
        // Scrolls to the spoken line, and moves the caret itself only when follow is on.
        self.ensure_current_read_aloud_visible();
        if on_screen
            && let Some(document_id) = self.read_aloud.plan.as_ref().map(|plan| plan.document_id)
            && let Some(placed) = self
                .read_aloud
                .current()
                .map(|segment| segment.source.start)
        {
            let _ = self
                .vault
                .documents
                .get_mut(&document_id)
                .is_some_and(|document| document.editor.set_cursor(placed, false).is_ok());
            self.reset_caret_blink();
        }
        window.focus(&self.focus_handle);
        cx.notify();
    }

    /// Put the reader in front of a note Read Aloud is speaking, without destroying a tab.
    ///
    /// Three outcomes, in this order:
    ///
    /// 1. **A tab already shows the file** → focus that tab. The file is on screen; replacing the
    ///    tab in front of the reader would close a place they were in for no reason.
    /// 2. **The current tab can take it** (a tab exists and is not pinned) → open the file in it.
    /// 3. **Neither** — the current tab is locked to another file, or there is no tab at all → open
    ///    a new tab.
    ///
    /// The third case is why this cannot simply be [`NavigationDisposition::CurrentTab`]: that
    /// request is *refused* for a pinned tab (`navigate_to_file` shows "Tab is locked"), and a click
    /// that visibly does nothing is exactly the defect this exists to fix. The lock is a statement
    /// about the current tab's content, and honouring it means going somewhere else — not staying
    /// put.
    pub(super) fn reveal_read_aloud_file(&mut self, file_id: FileId) {
        if let Some(tab_id) = self.vault.tab_showing_file(file_id) {
            if self.vault.active_tab != Some(tab_id) {
                self.activate_tab_flow(tab_id);
            }
            return;
        }
        let disposition = if self.vault.active_tab.is_some() && !self.vault.active_tab_is_locked() {
            NavigationDisposition::CurrentTab
        } else {
            NavigationDisposition::NewTab
        };
        self.navigate_to_file(file_id, disposition);
    }

    fn queue_read_aloud_window(&mut self, generation: u64) {
        let current = self.read_aloud.index;
        let Some(segment) = self
            .read_aloud
            .plan
            .as_ref()
            .and_then(|plan| plan.segments.get(current))
            .cloned()
        else {
            return;
        };
        self.dispatch_read_aloud_segment(generation, current, segment);
    }

    pub(super) fn prefetch_read_aloud_following(&mut self, generation: u64) {
        let Some(plan) = self.read_aloud.plan.as_ref() else {
            return;
        };
        let start = self.read_aloud.index.saturating_add(1);
        let prefetch_ahead = if self.read_aloud.should_prefetch_third() {
            READ_ALOUD_SLOW_PREFETCH_AHEAD
        } else {
            READ_ALOUD_BASE_PREFETCH_AHEAD
        };
        let end = start
            .saturating_add(prefetch_ahead)
            .min(plan.segments.len());
        let segments = (start..end)
            .filter_map(|index| {
                plan.segments
                    .get(index)
                    .cloned()
                    .map(|segment| (index, segment))
            })
            .collect::<Vec<_>>();
        for (index, segment) in segments {
            self.dispatch_read_aloud_segment(generation, index, segment);
        }
    }

    fn dispatch_read_aloud_segment(
        &mut self,
        generation: u64,
        segment_index: usize,
        segment: inkvault_core::speech::SpeechSegment,
    ) {
        let Some((plan_document_id, plan_revision)) = self
            .read_aloud
            .plan
            .as_ref()
            .map(|plan| (plan.document_id, plan.revision))
        else {
            return;
        };
        let (voice, model) = match &self.read_aloud_backend {
            SpeechBackend::System => (String::new(), String::new()),
            SpeechBackend::Plugin(backend) => (
                if self.app.settings.read_aloud.voice.is_empty() {
                    backend.provider.default_voice.clone()
                } else {
                    self.app.settings.read_aloud.voice.clone()
                },
                if self.app.settings.read_aloud.model.is_empty() {
                    backend.provider.default_model.clone()
                } else {
                    self.app.settings.read_aloud.model.clone()
                },
            ),
        };
        let request = SpeakRequest {
            generation,
            document_id: plan_document_id,
            revision: plan_revision,
            segment_index,
            text: segment.text,
            backend: self.read_aloud_backend.clone(),
            voice,
            model,
            speed: self.app.settings.read_aloud.speed,
            style: self.app.settings.read_aloud.style.clone(),
            request_mode: self.app.settings.read_aloud.request_mode,
        };
        if self.read_aloud_worker.speak(request) {
            if segment_index == self.read_aloud.index
                && !self.read_aloud.is_audible()
                && self.read_aloud.status != PlaybackStatus::Paused
            {
                // Stay Preparing until the worker reports that audio actually started. Future
                // segments are queued for bounded synthesis without changing current playback UI.
                self.read_aloud.status = PlaybackStatus::Preparing;
            }
        } else if segment_index == self.read_aloud.index {
            self.read_aloud.status = PlaybackStatus::Error;
            self.read_aloud.error = Some("speech worker queue is busy".into());
        }
    }

    pub(super) fn toggle_read_aloud(&mut self, cx: &mut Context<Self>) {
        match self.read_aloud.status {
            PlaybackStatus::Preparing | PlaybackStatus::Playing => {
                if self.read_aloud.pause() {
                    // Freeze the in-chunk position *before* the worker is told, so the estimate and
                    // the media session stop advancing at the same instant the audio does.
                    self.pause_read_aloud_clock();
                    self.read_aloud_worker.pause();
                }
            }
            PlaybackStatus::Paused => {
                if self.read_aloud.resume() {
                    // The platform player cannot seek, so the pause took the player away rather than
                    // freezing it, and the resume rebuilds playback from the position the pause
                    // recorded. Dropping the in-chunk estimate here is still right — the worker is
                    // the authority on where the audio actually restarts, and the `Started` that
                    // follows carries the offset it cut to (zero when the artifact could not be cut)
                    // and anchors the clock there.
                    self.reset_read_aloud_clock();
                    self.read_aloud_worker.resume();
                }
            }
            PlaybackStatus::Error => {
                if let Some((generation, _)) = self.read_aloud.retry_current_preserving_buffer() {
                    // A retry replays the chunk from its start, so the recorded position goes too.
                    self.reset_read_aloud_clock();
                    self.read_aloud_worker
                        .skip_to(generation, self.read_aloud.index);
                    self.queue_read_aloud_window(generation);
                }
            }
            _ => {
                let Some(document_id) = self.vault.active_document else {
                    self.show_notice("Open a note before Read Aloud");
                    return;
                };
                let Some(document) = self.vault.documents.get(&document_id) else {
                    return;
                };
                let snapshot = document.snapshot();
                let plan = build_speech_plan_with_policy(
                    &snapshot,
                    document.editor.cursor_offset(),
                    document.editor.selection(),
                    SpeechChunkPolicy::from_target(self.app.settings.read_aloud.chunk_target_chars),
                );
                if plan.segments.is_empty() {
                    self.show_notice("No readable text at the caret");
                    return;
                }
                let backend = match self.read_aloud_backend_from_settings() {
                    Ok(backend) => backend,
                    Err(error) => {
                        self.show_notice(error);
                        return;
                    }
                };
                if let SpeechBackend::Plugin(plugin_backend) = &backend
                    && let Some(key) = plugin_backend.approval_key()
                    && !self.app.settings.read_aloud.approved_origins.contains(&key)
                {
                    self.pending_tts_consent = Some(PendingTtsConsent {
                        backend: (**plugin_backend).clone(),
                        action: PendingTtsAction::Playback(plan),
                    });
                    self.open_read_aloud_panel(cx);
                    self.show_notice(
                        "Read Aloud needs permission to send the current speech segments to the selected provider",
                    );
                    return;
                }
                if !self.start_read_aloud_plan(plan, backend) {
                    self.show_notice("No readable text at the caret");
                }
            }
        }
        cx.notify();
    }

    fn build_read_aloud_recording_request(
        &self,
        plan: inkvault_core::speech::SpeechPlan,
        backend: PluginTtsBackend,
        file_name: &str,
    ) -> Result<QueuedTtsRender, String> {
        let total = plan.segments.len();
        if total == 0 {
            return Err("No readable text to render".into());
        }
        let voice = if self.app.settings.read_aloud.voice.is_empty() {
            backend.provider.default_voice.clone()
        } else {
            self.app.settings.read_aloud.voice.clone()
        };
        let model = if self.app.settings.read_aloud.model.is_empty() {
            backend.provider.default_model.clone()
        } else {
            self.app.settings.read_aloud.model.clone()
        };
        let provider_suffix = backend.provider.id.clone();
        let output_stem = std::path::Path::new(file_name)
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or(file_name)
            .to_owned();
        Ok(QueuedTtsRender {
            file_name: file_name.to_owned(),
            total,
            request: RecordingRequest {
                segments: plan
                    .segments
                    .into_iter()
                    .map(|segment| segment.text)
                    .collect(),
                output_stem,
                provider_suffix,
                backend,
                voice,
                model,
                speed: self.app.settings.read_aloud.speed,
                style: self.app.settings.read_aloud.style.clone(),
            },
        })
    }

    fn start_read_aloud_render_job(&mut self, job: QueuedTtsRender) -> Result<(), String> {
        let generation = self.read_aloud_recorder.start(job.request)?;
        self.read_aloud_recording.begin(generation, job.total);
        self.read_aloud_recording_name = Some(job.file_name);
        Ok(())
    }

    pub(super) fn start_next_read_aloud_render(&mut self) {
        while let Some(job) = self.read_aloud_render_queue.pop_front() {
            match self.start_read_aloud_render_job(job) {
                Ok(()) => break,
                Err(error) => {
                    self.show_notice(format!("TTS render queue item failed to start: {error}"));
                }
            }
        }
    }

    fn enqueue_read_aloud_recording(
        &mut self,
        plan: inkvault_core::speech::SpeechPlan,
        backend: PluginTtsBackend,
        file_name: String,
    ) -> Result<(), String> {
        let job = self.build_read_aloud_recording_request(plan, backend, &file_name)?;
        if self.read_aloud_recording.status == RecordingStatus::Rendering {
            self.read_aloud_render_queue.push_back(job);
            return Ok(());
        }
        self.start_read_aloud_render_job(job)
    }

    fn read_aloud_render_count(&self) -> usize {
        usize::from(self.read_aloud_recording.status == RecordingStatus::Rendering)
            + self.read_aloud_render_queue.len()
    }

    fn read_aloud_render_queue_lines(&self) -> Vec<SharedString> {
        let mut lines = Vec::new();
        if let Some(name) = self.read_aloud_recording_name.as_ref()
            && self.read_aloud_recording.status == RecordingStatus::Rendering
        {
            lines.push(SharedString::from(format!(
                "{}  {}/{}",
                middle_ellipsis(name, 34),
                self.read_aloud_recording.rendered,
                self.read_aloud_recording.total
            )));
        }
        for job in self.read_aloud_render_queue.iter().take(7) {
            lines.push(SharedString::from(format!(
                "{}  0/{}",
                middle_ellipsis(&job.file_name, 34),
                job.total
            )));
        }
        if self.read_aloud_render_queue.len() > 7 {
            lines.push(SharedString::from(format!(
                "+{} more",
                self.read_aloud_render_queue.len() - 7
            )));
        }
        if lines.is_empty() {
            lines.push(SharedString::from("Render queue is empty"));
        }
        lines
    }

    fn toggle_read_aloud_recording(&mut self, cx: &mut Context<Self>) {
        let Some(document_id) = self.vault.active_document else {
            self.show_notice("Open a note before rendering TTS");
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return;
        };
        let file_name = document
            .relative_path
            .0
            .file_name()
            .unwrap_or("note.md")
            .to_owned();
        let snapshot = document.snapshot();
        let plan = build_speech_plan_with_policy(
            &snapshot,
            SourceOffset(0),
            None,
            SpeechChunkPolicy::from_target(self.app.settings.read_aloud.chunk_target_chars),
        );
        if plan.segments.is_empty() {
            self.show_notice("No readable text to render");
            return;
        }
        let backend = match self.read_aloud_backend_from_settings() {
            Ok(SpeechBackend::Plugin(backend)) => *backend,
            Ok(SpeechBackend::System) => {
                self.show_notice("Render file requires an enabled TTS provider (MP3/WAV output)");
                return;
            }
            Err(error) => {
                self.show_notice(error);
                return;
            }
        };
        if let Some(key) = backend.approval_key()
            && !self.app.settings.read_aloud.approved_origins.contains(&key)
        {
            self.pending_tts_consent = Some(PendingTtsConsent {
                backend,
                action: PendingTtsAction::Recording { plan, file_name },
            });
            self.open_read_aloud_panel(cx);
            self.show_notice(
                "TTS rendering needs permission to send the note to the selected provider",
            );
            return;
        }
        match self.enqueue_read_aloud_recording(plan, backend, file_name) {
            Ok(()) => {
                let count = self.read_aloud_render_count();
                self.show_notice(format!("TTS render queued ({count})"));
            }
            Err(error) => self.show_notice(error),
        }
        cx.notify();
    }

    /// Stop the active render-to-file job.
    ///
    /// The recorder owns cancellation because only it can invalidate the running worker's
    /// generation *and* close the in-flight provider request. Resetting only the visible
    /// [`RecordingState`] would leave the render running and still let it write a file into
    /// Downloads, which is what made the old cancel gesture a no-op.
    fn cancel_read_aloud_render(&mut self, cx: &mut Context<Self>) {
        let Some(generation) = self.read_aloud_recorder.cancel() else {
            self.show_notice("No TTS render is running");
            cx.notify();
            return;
        };
        self.read_aloud_recording.cancel_at(generation);
        self.read_aloud_recording_name = None;
        self.show_notice("TTS render cancelled");
        // Cancelling the active job must not stall the lane behind it.
        self.start_next_read_aloud_render();
        cx.notify();
    }

    fn clear_read_aloud_render_queue(&mut self, cx: &mut Context<Self>) {
        let cleared = self.read_aloud_render_queue.len();
        self.read_aloud_render_queue.clear();
        if cleared == 0 {
            self.show_notice("TTS render queue is empty");
        } else {
            self.show_notice(format!("Cleared {cleared} queued TTS render(s)"));
        }
        cx.notify();
    }

    fn seek_read_aloud_to(&mut self, segment_index: usize, cx: &mut Context<Self>) {
        if segment_index == self.read_aloud.index
            && matches!(
                self.read_aloud.status,
                PlaybackStatus::Preparing | PlaybackStatus::Playing | PlaybackStatus::Paused
            )
        {
            return;
        }
        let Some((generation, _)) = self.read_aloud.seek_preserving_buffer(segment_index) else {
            return;
        };
        // A seek lands on a different chunk, so the position from the previous one is meaningless.
        self.reset_read_aloud_clock();
        self.read_aloud_worker.skip_to(generation, segment_index);
        self.queue_read_aloud_window(generation);
        if self.read_aloud.follow {
            self.ensure_current_read_aloud_visible();
        }
        cx.notify();
    }

    pub(super) fn move_read_aloud(
        &mut self,
        delta: isize,
        paragraph: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(plan) = self.read_aloud.plan.as_ref() else {
            return;
        };
        let Some(current) = plan.segments.get(self.read_aloud.index) else {
            return;
        };
        let target_index = if paragraph {
            let target = if delta < 0 {
                current.paragraph.saturating_sub(1)
            } else {
                current.paragraph_end.saturating_add(1)
            };
            if delta < 0 {
                plan.segments.iter().rposition(|segment| {
                    segment.paragraph <= target && segment.paragraph_end >= target
                })
            } else {
                plan.segments.iter().position(|segment| {
                    (segment.paragraph <= target && segment.paragraph_end >= target)
                        || segment.paragraph >= target
                })
            }
        } else {
            (!plan.segments.is_empty()).then(|| {
                self.read_aloud
                    .index
                    .saturating_add_signed(delta)
                    .min(plan.segments.len().saturating_sub(1))
            })
        };
        if let Some(target_index) = target_index {
            self.seek_read_aloud_to(target_index, cx);
        }
    }

    pub(super) fn stop_read_aloud(&mut self, cx: &mut Context<Self>) {
        self.pending_read_aloud_document_change = None;
        self.read_aloud_accepted_stale_revision = None;
        self.read_aloud.stop();
        self.read_aloud_worker.stop();
        self.reset_read_aloud_clock();
        cx.notify();
    }

    fn refresh_read_aloud_after_document_change(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_read_aloud_document_change.take() else {
            return;
        };
        let Some(document) = self.vault.documents.get(&pending.document_id) else {
            self.stop_read_aloud(cx);
            self.show_notice("Read Aloud stopped because the note is no longer loaded");
            return;
        };
        let snapshot = document.snapshot();
        let plan = build_speech_plan_with_policy(
            &snapshot,
            pending.resume_source,
            None,
            SpeechChunkPolicy::from_target(self.app.settings.read_aloud.chunk_target_chars),
        );
        if plan.segments.is_empty() {
            self.stop_read_aloud(cx);
            self.show_notice(
                "Read Aloud stopped because there is no readable text at that position",
            );
            return;
        }
        let backend = self.read_aloud_backend.clone();
        self.read_aloud.stop();
        self.read_aloud_worker.stop();
        self.reset_read_aloud_clock();
        self.read_aloud_accepted_stale_revision = None;
        if self.start_read_aloud_plan(plan, backend) {
            self.show_notice(
                "Read Aloud updated to the edited note and restored the current chunk position",
            );
        } else {
            self.show_notice("Read Aloud could not restore the edited note position");
        }
        cx.notify();
    }

    /// Whether the editor should paint the Read Aloud highlight for `document_id` at `revision`.
    ///
    /// The active plan is revision-bound on purpose (ADR-0035: speech plans stay immutable after
    /// edits), so an exact revision match is the ordinary case. The second accepted case is the
    /// "Keep Old Text" answer to the edit-continuity prompt: the user explicitly chose to keep
    /// listening to the immutable plan, so the highlight must keep following that plan's segments
    /// even though the live document has moved on. Without it the highlight went dark for the rest
    /// of the session — the worker kept playing and `current()` kept naming the right segment, but
    /// this paint gate stayed false, which is exactly the reported "yellow background sometimes
    /// disappears until the app is restarted".
    pub(super) fn read_aloud_highlights(
        &self,
        document_id: DocumentId,
        revision: Revision,
    ) -> bool {
        read_aloud_highlight_for_revision(
            self.read_aloud
                .plan
                .as_ref()
                .map(|plan| (plan.document_id, plan.revision)),
            self.read_aloud_accepted_stale_revision,
            document_id,
            revision,
        )
    }

    fn keep_read_aloud_plan_after_document_change(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_read_aloud_document_change.take() else {
            return;
        };
        let accepted_revision = self
            .vault
            .documents
            .get(&pending.document_id)
            .map(|document| document.editor.revision())
            .unwrap_or(pending.observed_revision);
        self.read_aloud_accepted_stale_revision = Some((pending.document_id, accepted_revision));
        if pending.resume_after_keep && self.read_aloud.resume() {
            self.reset_read_aloud_clock();
            self.read_aloud_worker.resume();
        }
        self.show_notice("Read Aloud kept the existing immutable speech plan");
        cx.notify();
    }

    fn stop_read_aloud_after_document_change(&mut self, cx: &mut Context<Self>) {
        self.stop_read_aloud(cx);
        self.show_notice("Read Aloud stopped after the note changed");
    }

    pub(super) fn on_toggle_read_aloud(
        &mut self,
        _: &ToggleReadAloud,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toggle_read_aloud(cx);
    }

    /// Show or hide the player without touching playback.
    ///
    /// The distinction matters: `Cmd+Alt+Space` starts or stops speaking, which is a different
    /// question from "let me see the player". A session that is paused, or one that has not started
    /// because the reader wants to choose a voice first, needs the panel and would be *restarted* by
    /// the transport chord (iteration 80, item 7).
    pub(super) fn on_toggle_read_aloud_panel(
        &mut self,
        _: &ToggleReadAloudPanel,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.read_aloud_panel_open {
            self.minimize_read_aloud_panel(cx);
        } else {
            self.open_read_aloud_panel(cx);
        }
        cx.notify();
    }

    pub(super) fn on_read_aloud_previous(
        &mut self,
        _: &ReadAloudPrevious,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_read_aloud(-1, false, cx);
    }

    pub(super) fn on_read_aloud_next(
        &mut self,
        _: &ReadAloudNext,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_read_aloud(1, false, cx);
    }

    pub(super) fn on_read_aloud_previous_paragraph(
        &mut self,
        _: &ReadAloudPreviousParagraph,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_read_aloud(-1, true, cx);
    }

    pub(super) fn on_read_aloud_next_paragraph(
        &mut self,
        _: &ReadAloudNextParagraph,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_read_aloud(1, true, cx);
    }

    pub(super) fn on_stop_read_aloud(
        &mut self,
        _: &StopReadAloud,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.stop_read_aloud(cx);
    }

    pub(super) fn on_toggle_read_aloud_follow(
        &mut self,
        _: &ToggleReadAloudFollow,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_read_aloud_follow(!self.read_aloud.follow, cx);
    }

    pub(super) fn rail_read_aloud_button(
        &self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let item = ActivityRailItem {
            section: ActivityRailSection::System,
            key: "read-aloud".into(),
        };
        let active = self.read_aloud_panel_open;
        self.rail_button(
            "rail-read-aloud",
            active,
            item,
            cx,
            |color| icons::icon(icons::TTS_SPEAKER, RAIL_ICON_SIZE, color),
            |this, _, cx| this.toggle_read_aloud_panel(cx),
        )
    }

    pub(super) fn render_read_aloud_sidebar(&self, cx: &mut Context<Self>) -> gpui::Div {
        let backend = self
            .read_aloud_backend_from_settings()
            .unwrap_or(SpeechBackend::System);
        let backend_name = backend.display_name().to_owned();
        let plugin_backend = match &backend {
            SpeechBackend::Plugin(backend) => Some((**backend).clone()),
            SpeechBackend::System => None,
        };
        let voice = if self.app.settings.read_aloud.voice.is_empty() {
            plugin_backend
                .as_ref()
                .map(|backend| backend.provider.default_voice.as_str())
                .unwrap_or("OS default")
                .to_owned()
        } else {
            self.app.settings.read_aloud.voice.clone()
        };
        let model = if self.app.settings.read_aloud.model.is_empty() {
            plugin_backend
                .as_ref()
                .map(|backend| backend.provider.default_model.as_str())
                .unwrap_or("System")
                .to_owned()
        } else {
            self.app.settings.read_aloud.model.clone()
        };
        let runtime_status = self.read_aloud_status_label();
        let control = |id: &'static str, label: String| {
            div()
                .id(id)
                .h(rems(30.0 / 16.0))
                .px_3()
                .rounded_md()
                .border_1()
                .border_color(BORDER)
                .bg(BG_TAB)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .text_size(ui_text_px(&self.app.settings, 10.5))
                .text_color(TEXT)
                .child(label)
        };
        let setting = |title: &'static str, description: String, value: String| {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(ui_text_px(&self.app.settings, 10.0))
                        .text_color(TEXT_MUTED)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(ui_text_px(&self.app.settings, 11.5))
                        .text_color(TEXT)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(value),
                )
                .child(
                    div()
                        .text_size(ui_text_px(&self.app.settings, 9.5))
                        .line_height(rems(1.0))
                        .text_color(TEXT_MUTED)
                        .child(description),
                )
        };
        let provider_origin = plugin_backend
            .as_ref()
            .and_then(|backend| backend.origin.as_ref())
            .map(|origin| origin.origin.clone())
            .unwrap_or_else(|| "No remote origin".into());
        let mut settings = div()
            .px_3()
            .py_3()
            .flex()
            .flex_col()
            .gap_4()
            .child(setting(
                "STATUS",
                concat!(
                    "Provider synthesis runs off the UI thread. One following chunk is prefetched ",
                    "normally; a third buffer slot is activated when measured synthesis throughput ",
                    "falls to real-time or slower."
                )
                .into(),
                runtime_status,
            ))
            .child(
                setting(
                    "SOURCE",
                    "Click to cycle System and enabled TTS providers.".into(),
                    backend_name,
                )
                .id("read-aloud-provider-setting")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.cycle_read_aloud_provider(cx))),
            );
        if plugin_backend.is_some() {
            settings = settings
                .child(
                    setting(
                        "VOICE",
                        "Click to cycle voices declared by the selected provider.".into(),
                        voice,
                    )
                    .id("read-aloud-voice-setting")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.cycle_read_aloud_voice(cx))),
                )
                .child(
                    setting(
                        "MODEL",
                        "Click to cycle models declared by the selected provider.".into(),
                        model,
                    )
                    .id("read-aloud-model-setting")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.cycle_read_aloud_model(cx))),
                )
                .child(setting(
                    "NETWORK",
                    "The host enforces the plugin manifest origin; consent is requested before first \
                     transmission."
                        .into(),
                    provider_origin,
                ))
                .child(
                    setting(
                        "REQUEST MODE",
                        "Auto serializes Local OpenAI-compatible/Vox requests and keeps bounded parallel lookahead for remote providers. Sequential and Parallel are explicit overrides.".into(),
                        self.app.settings.read_aloud.request_mode.label().into(),
                    )
                    .id("read-aloud-request-mode-setting")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.cycle_read_aloud_request_mode(cx)
                    })),
                )
                .child(self.render_read_aloud_proxy_setting(cx));
        }
        if plugin_backend
            .as_ref()
            .is_some_and(|backend| backend.provider.supports_style)
        {
            settings = settings.child(
                setting(
                    "READING STYLE",
                    "Click to cycle provider instructions. Auto is the default and sends no instruction at all, so each engine uses its own voice conditioning. Narrator, Neutral, Calm and Expressive are explicit OpenAI-style narration instructions.".into(),
                    read_aloud_style_label(&self.app.settings.read_aloud.style).into(),
                )
                .id("read-aloud-style-setting")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.cycle_read_aloud_style(cx))),
            );
        }
        settings = settings
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(setting(
                        "SPEED",
                        "Provider capability is applied when supported.".into(),
                        format!("{:.2}×", self.app.settings.read_aloud.speed),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(control("read-aloud-speed-down", "−".into()).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.adjust_read_aloud_speed(-0.10, cx)
                                }),
                            ))
                            .child(control("read-aloud-speed-up", "+".into()).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.adjust_read_aloud_speed(0.10, cx)
                                }),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(setting(
                        "CHUNK TARGET",
                        "Shared playback/recording target; safe min/max and provider cap are derived automatically.".into(),
                        format!("{} chars", self.app.settings.read_aloud.chunk_target_chars),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(control("read-aloud-chunk-down", "−".into()).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.adjust_read_aloud_chunk_target(-100, cx)
                                }),
                            ))
                            .child(control("read-aloud-chunk-up", "+".into()).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.adjust_read_aloud_chunk_target(100, cx)
                                }),
                            )),
                    ),
            )
            .child(
                setting(
                    "FOLLOW",
                    "Manual editor scrolling disables follow while playback is active.".into(),
                    if self.read_aloud.follow {
                        "On".into()
                    } else {
                        "Off".into()
                    },
                )
                .id("read-aloud-follow-setting")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set_read_aloud_follow(!this.read_aloud.follow, cx)
                })),
            );

        let mut buffer_debug = div()
            .w_full()
            .border_t_1()
            .border_color(BORDER)
            .pt_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(ui_text_px(&self.app.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child("BUFFER DEBUG"),
            );
        for offset in 0..3 {
            buffer_debug = buffer_debug.child(
                div()
                    .flex()
                    .items_start()
                    .gap_2()
                    .child(
                        div()
                            .mt(rems(5.0 / 16.0))
                            .size(rems(7.0 / 16.0))
                            .rounded_full()
                            .flex_none()
                            .bg(self.read_aloud_buffer_state_color(offset)),
                    )
                    .child(
                        div()
                            .min_w(rems(0.0 / 16.0))
                            .text_size(ui_text_px(&self.app.settings, 9.5))
                            .line_height(rems(1.0))
                            .text_color(TEXT_MUTED)
                            .child(self.read_aloud_buffer_debug_line(offset)),
                    ),
            );
        }
        buffer_debug = buffer_debug.child(
            div()
                .mt_2()
                .pt_3()
                .border_t_1()
                .border_color(BORDER.with_alpha(0.55))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(ui_text_px(&self.app.settings, 10.0))
                        .text_color(TEXT_MUTED)
                        .child("BACKGROUND RECORD"),
                )
                .child(
                    div()
                        .text_size(ui_text_px(&self.app.settings, 9.5))
                        .line_height(rems(1.0))
                        .text_color(match self.read_aloud_recording.status {
                            RecordingStatus::Error => ERROR,
                            RecordingStatus::Finished => SUCCESS,
                            RecordingStatus::Rendering => ACCENT,
                            RecordingStatus::Idle => TEXT_MUTED,
                        })
                        .child(self.read_aloud_recording_debug_line()),
                ),
        );
        settings = settings.child(buffer_debug);

        div()
            .size_full()
            .bg(BG_SIDEBAR)
            .flex()
            .flex_col()
            .child(
                div()
                    .h(rems(SIDEBAR_TOOLBAR_HEIGHT / 16.0))
                    .flex_none()
                    .px_3()
                    .border_b_1()
                    .border_color(BORDER)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 12.5))
                            .text_color(TEXT)
                            .child("Read Aloud"),
                    )
                    .child(
                        div()
                            .id("read-aloud-sidebar-close")
                            .size(rems(26.0 / 16.0))
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|style| style.bg(BG_HOVER))
                            .on_click(
                                cx.listener(|this, _, _, cx| this.close_read_aloud_settings(cx)),
                            )
                            .child("×"),
                    ),
            )
            .child(
                div()
                    .id("read-aloud-settings-scroll")
                    .flex_1()
                    .min_h(rems(0.0 / 16.0))
                    .overflow_y_scroll()
                    .child(settings),
            )
    }

    /// The proxy row: the shell's single-line field over `network_proxy`, and the line that says
    /// what the host will actually do with the address.
    ///
    /// The hint is not decoration. A proxy that is not being used looks exactly like one that is
    /// being used and slow, so the row names which of the three states it is in — nothing typed,
    /// something unusable, or an address in force — and only the middle one is a warning. The
    /// address is never repaired and never rejected: what the reader typed is what is stored, and a
    /// value the host cannot use simply means a direct connection.
    fn render_read_aloud_proxy_setting(&self, cx: &mut Context<Self>) -> gpui::Div {
        let state = crate::plugins::resolve_proxy(&self.app.settings.read_aloud.network_proxy);
        let hint = state.hint();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(ui_text_px(&self.app.settings, 10.0))
                    .text_color(TEXT_MUTED)
                    .child("PROXY"),
            )
            .child(
                div()
                    .text_size(ui_text_px(&self.app.settings, 9.5))
                    .line_height(rems(1.0))
                    .text_color(TEXT_MUTED)
                    .child(
                        "Optional proxy for every network TTS request. Accepts socks5h://host:port, \
                         socks5://host:port, http://host:port or a bare host:port.",
                    ),
            )
            .child(self.render_filter_field(
                FilterTarget::ReadAloudProxy,
                SIDEBAR_FILTER_HEIGHT,
                cx,
            ))
            .child(
                div()
                    .text_size(ui_text_px(&self.app.settings, 9.5))
                    .line_height(rems(1.15))
                    .text_color(if hint.warning { WARNING } else { TEXT_MUTED })
                    .child(hint.text),
            )
    }

    pub(super) fn render_read_aloud_launch_panel(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        if !self.read_aloud_panel_open {
            return div();
        }
        let provider_name = self
            .read_aloud_backend_from_settings()
            .unwrap_or(SpeechBackend::System)
            .display_name()
            .to_owned();
        let active = !matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished
        );
        let preparing = self.read_aloud.status == PlaybackStatus::Preparing;
        if preparing {
            // The loading glyph is time-derived; request another frame while synthesis is pending
            // so it remains visibly animated even when no worker event arrives for several seconds.
            window.request_animation_frame();
        }
        let start_label = if preparing {
            format!("{} Loading", loading_spinner_glyph())
        } else if active {
            "Running".into()
        } else {
            "Start".into()
        };
        let has_current = active && self.read_aloud.current().is_some();
        let status = self.read_aloud_status_label();
        let preview = self
            .read_aloud
            .current()
            .map(|segment| compact_single_line_preview(&segment.text, 220))
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| {
                "Start reads the current selection or continues from the caret.".into()
            });
        let action = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .h(rems(28.0 / 16.0))
                .px_2()
                .rounded_sm()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .text_size(ui_text_px(&self.app.settings, 10.5))
                .text_color(TEXT_CHROME)
                .child(label)
        };
        let icon_button = |id: &'static str, path: &'static str, tooltip: &'static str| {
            div()
                .id(id)
                .size(rems(28.0 / 16.0))
                .rounded_sm()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .tooltip(move |_, app| {
                    app.new(|_| ControlTooltip {
                        text: SharedString::from(tooltip),
                    })
                    .into()
                })
                .child(icons::icon(path, 16.0, ICON_MUTED))
        };
        let render_jobs = self.read_aloud_render_count();
        let render_label = if render_jobs == 0 {
            "Render file".to_owned()
        } else {
            format!("Render file ({render_jobs})")
        };
        let render_queue_lines = self.read_aloud_render_queue_lines();
        // Render-to-file is a long, GPU-backed lane that used to be visible only through a hover
        // tooltip: no way to see what was pending, and no way to stop what was running.
        let render_active = self.read_aloud_recording.status == RecordingStatus::Rendering;
        let render_queued = self.read_aloud_render_queue.len();
        let render_status = self.read_aloud_recording_debug_line();
        let render_active_name = self
            .read_aloud_recording_name
            .as_ref()
            .map(|name| middle_ellipsis(name, 42));
        let render_queue_detail: Vec<SharedString> = {
            const RENDER_QUEUE_DETAIL_LIMIT: usize = 6;
            let mut lines: Vec<SharedString> = self
                .read_aloud_render_queue
                .iter()
                .take(RENDER_QUEUE_DETAIL_LIMIT)
                .map(|job| {
                    SharedString::from(format!(
                        "Queued: {}  0/{}",
                        middle_ellipsis(&job.file_name, 42),
                        job.total
                    ))
                })
                .collect();
            if self.read_aloud_render_queue.len() > RENDER_QUEUE_DETAIL_LIMIT {
                lines.push(SharedString::from(format!(
                    "+{} more",
                    self.read_aloud_render_queue.len() - RENDER_QUEUE_DETAIL_LIMIT
                )));
            }
            lines
        };
        let start_action = div()
            .id("read-aloud-launch-start")
            .h(rems(28.0 / 16.0))
            .px_2()
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .text_size(ui_text_px(&self.app.settings, 10.5))
            // The active state is carried by the label colour alone. An accent-tinted fill behind
            // the blue "Running" label read as a red error background rather than a status, so the
            // control keeps the panel surface and only the text changes.
            .text_color(if active { LINK } else { TEXT_CHROME })
            .child(start_label);
        let start_action = if active {
            // Active playback/preparation owns this control. Keeping it non-clickable prevents a
            // second session from being queued while the first request is still in flight.
            start_action
        } else {
            start_action
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .on_click(cx.listener(|this, _, _, cx| this.start_read_aloud_from_ui(cx)))
        };
        let spoken_doc_mismatch = self
            .read_aloud
            .plan
            .as_ref()
            .is_some_and(|plan| self.vault.active_document != Some(plan.document_id));
        let count = self
            .read_aloud
            .plan
            .as_ref()
            .map_or(0, |plan| plan.segments.len());
        let index = self.read_aloud.index.saturating_add(1).min(count);
        let spoken_file = self.read_aloud.plan.as_ref().and_then(|plan| {
            self.vault.documents.get(&plan.document_id).map(|document| {
                let fallback = document.relative_path.file_name();
                let name = self.display_name_for_path(&document.relative_path, fallback);
                let display = trailing_ellipsis_to_width(
                    window,
                    &name,
                    190.0 * self.app.settings.ui_zoom,
                    &self.app.settings.ui_font_family,
                    f32::from(ui_text_px(&self.app.settings, 10.0)),
                );
                (display, document.relative_path.0.to_string())
            })
        });
        let mut buffer_health = div().flex().items_center().gap(rems(5.0 / 16.0));
        for offset in 0..4 {
            buffer_health = buffer_health.child(
                div()
                    .size(rems(7.0 / 16.0))
                    .rounded_full()
                    .bg(self.read_aloud_buffer_state_color(offset)),
            );
        }

        const READ_ALOUD_TIMELINE_BUCKETS: usize = 120;
        let bucket_count = count.clamp(1, READ_ALOUD_TIMELINE_BUCKETS);
        let mut timeline = div()
            .min_w(rems(80.0 / 16.0))
            .flex_1()
            .h(rems(18.0 / 16.0))
            .flex()
            .items_center()
            .gap(rems(1.0 / 16.0));
        if count > 0 {
            for bucket_index in 0..bucket_count {
                let start = bucket_index.saturating_mul(count) / bucket_count;
                let end = (bucket_index + 1)
                    .saturating_mul(count)
                    .div_ceil(bucket_count);
                let end = end.max(start.saturating_add(1)).min(count);
                let contains_current =
                    start <= self.read_aloud.index && self.read_aloud.index < end;
                let target = if contains_current {
                    self.read_aloud.index
                } else {
                    start
                };
                let color = self.read_aloud_timeline_bucket_color(start, end);
                let tooltip = if end == start + 1 {
                    format!(
                        "Chunk {} of {} · click to seek · green/blue = buffered",
                        start + 1,
                        count
                    )
                } else {
                    format!(
                        "Chunks {}–{} of {} · click to seek · green/blue = buffered",
                        start + 1,
                        end,
                        count
                    )
                };
                timeline = timeline.child(
                    div()
                        .id(("read-aloud-timeline-bucket", bucket_index))
                        .min_w(rems(1.0 / 16.0))
                        .flex_1()
                        .h(rems(8.0 / 16.0))
                        .rounded_sm()
                        .bg(color)
                        .when(contains_current, |cell| {
                            cell.border_1().border_color(ACCENT)
                        })
                        .cursor_pointer()
                        .tooltip(move |_, app| {
                            app.new(|_| ControlTooltip {
                                text: SharedString::from(tooltip.clone()),
                            })
                            .into()
                        })
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.seek_read_aloud_to(target, cx)),
                        ),
                );
            }
        }

        div()
            .absolute()
            .left(rems(24.0 / 16.0))
            .right(rems(24.0 / 16.0))
            .bottom(rems(38.0 / 16.0))
            .flex()
            .justify_center()
            .child(
                div()
                    .w(rems(720.0 / 16.0))
                    .max_w_full()
                    .rounded_lg()
                    .border_1()
                    .border_color(BORDER)
                    .bg(BG_TAB)
                    .shadow_lg()
                    .occlude()
                    .px_3()
                    .py_2()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("read-aloud-launch-provider")
                                    .min_w(rems(0.0 / 16.0))
                                    .flex_1()
                                    .h(rems(30.0 / 16.0))
                                    .px_2()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(BORDER)
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cycle_read_aloud_provider(cx)
                                    }))
                                    .child(
                                        div()
                                            .text_size(ui_text_px(&self.app.settings, 9.5))
                                            .text_color(TEXT_MUTED)
                                            .child("Provider"),
                                    )
                                    .child(
                                        div()
                                            .min_w(rems(0.0 / 16.0))
                                            .flex_1()
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_size(ui_text_px(&self.app.settings, 11.0))
                                            .text_color(TEXT)
                                            .child(provider_name),
                                    )
                                    .child(div().flex_none().text_color(TEXT_MUTED).child("⌄")),
                            )
                            .child(start_action)
                            .when(active, |row| {
                                row.child(action("read-aloud-launch-stop", "Stop").on_click(
                                    cx.listener(|this, _, _, cx| this.stop_read_aloud(cx)),
                                ))
                            })
                            .child(
                                div()
                                    .id("read-aloud-launch-render")
                                    .h(rems(28.0 / 16.0))
                                    .px_2()
                                    .rounded_sm()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .text_size(ui_text_px(&self.app.settings, 10.5))
                                    .text_color(if render_jobs > 0 { LINK } else { TEXT_CHROME })
                                    .child(render_label)
                                    .tooltip(move |_, app| {
                                        app.new(|_| TtsRenderQueueTooltip {
                                            lines: render_queue_lines.clone(),
                                        })
                                        .into()
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_read_aloud_recording(cx)
                                    })),
                            )
                            .when(has_current, |row| {
                                row.child(
                                    div()
                                        .id("read-aloud-to-file")
                                        .h(rems(28.0 / 16.0))
                                        .px_2()
                                        .rounded_sm()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .hover(|style| style.bg(BG_HOVER))
                                        .text_size(ui_text_px(&self.app.settings, 10.5))
                                        .text_color(if spoken_doc_mismatch {
                                            LINK
                                        } else {
                                            TEXT_CHROME
                                        })
                                        .child("To file")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.jump_to_current_read_aloud_chunk(cx)
                                        })),
                                )
                            })
                            .child(
                                icon_button(
                                    "read-aloud-launch-settings",
                                    icons::SETTINGS,
                                    "Read Aloud settings",
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.open_read_aloud_settings(cx)),
                                ),
                            )
                            .child(
                                icon_button(
                                    "read-aloud-minimize",
                                    icons::READ_ALOUD_MINIMIZE,
                                    "Minimize Read Aloud",
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.minimize_read_aloud_panel(cx)
                                    }),
                                ),
                            )
                            .child(
                                icon_button(
                                    "read-aloud-close",
                                    icons::CLOSE,
                                    "Close and stop Read Aloud",
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.close_read_aloud_panel(cx)),
                                ),
                            ),
                    )
                    .when(render_active || render_queued > 0, |panel| {
                        panel.child(
                            div()
                                .w_full()
                                .rounded_md()
                                .border_1()
                                .border_color(BORDER)
                                .px_2()
                                .py_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .w_full()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .flex_none()
                                                .text_size(ui_text_px(&self.app.settings, 10.0))
                                                .text_color(if render_active {
                                                    LINK
                                                } else {
                                                    TEXT_MUTED
                                                })
                                                .child(if render_active {
                                                    "Rendering to file"
                                                } else {
                                                    "Render queue"
                                                }),
                                        )
                                        .child(
                                            div()
                                                .min_w(rems(0.0 / 16.0))
                                                .flex_1()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_size(ui_text_px(&self.app.settings, 10.0))
                                                .text_color(TEXT_MUTED)
                                                .child(render_status.clone()),
                                        )
                                        .when(render_active, |row| {
                                            row.child(
                                                action("read-aloud-render-cancel", "Cancel render")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.cancel_read_aloud_render(cx)
                                                    })),
                                            )
                                        })
                                        .when(render_queued > 0, |row| {
                                            row.child(
                                                action("read-aloud-render-clear", "Clear queue")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.clear_read_aloud_render_queue(cx)
                                                    })),
                                            )
                                        }),
                                )
                                .when_some(render_active_name, |column, name| {
                                    column.child(
                                        div()
                                            .w_full()
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_size(ui_text_px(&self.app.settings, 9.5))
                                            .text_color(TEXT_MUTED)
                                            .child(format!("Active: {name}")),
                                    )
                                })
                                .children(render_queue_detail.iter().cloned().map(|line| {
                                    div()
                                        .w_full()
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_size(ui_text_px(&self.app.settings, 9.5))
                                        .text_color(TEXT_MUTED)
                                        .child(line)
                                })),
                        )
                    })
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(ui_text_px(&self.app.settings, 10.0))
                            .text_color(TEXT_MUTED)
                            .child(status)
                            .when(active, |row| {
                                row.child(format!("{index}/{count}"))
                                    .child(buffer_health)
                                    .child(if self.read_aloud.follow {
                                        "Follow on"
                                    } else {
                                        "Follow off"
                                    })
                            })
                            .child(format!(
                                "Chunk target {} chars",
                                self.app.settings.read_aloud.chunk_target_chars
                            ))
                            .when_some(spoken_file, |row, (file_name, full_path)| {
                                row.child("—").child(
                                    div()
                                        .id("read-aloud-spoken-file")
                                        .min_w(rems(0.0 / 16.0))
                                        .max_w(rems(190.0 / 16.0))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(file_name)
                                        .tooltip(move |_, app| {
                                            app.new(|_| ControlTooltip {
                                                text: SharedString::from(full_path.clone()),
                                            })
                                            .into()
                                        }),
                                )
                            }),
                    )
                    .child(
                        div()
                            .w_full()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(BG_CODE)
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_size(ui_text_px(&self.app.settings, 11.5))
                            .text_color(TEXT)
                            .child(preview),
                    )
                    .when(active, |panel| {
                        panel.child(
                            div()
                                .w_full()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(timeline)
                                .child(
                                    div()
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .child(
                                            icon_button(
                                                "read-aloud-previous-paragraph",
                                                icons::TTS_PREVIOUS_PARAGRAPH,
                                                "Previous paragraph",
                                            )
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.move_read_aloud(-1, true, cx)
                                                }),
                                            ),
                                        )
                                        .child(
                                            icon_button(
                                                "read-aloud-previous",
                                                icons::TTS_PREVIOUS,
                                                "Previous chunk",
                                            )
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.move_read_aloud(-1, false, cx)
                                                }),
                                            ),
                                        )
                                        .child(
                                            icon_button(
                                                "read-aloud-toggle",
                                                if self.read_aloud.status == PlaybackStatus::Paused
                                                {
                                                    icons::TTS_PLAY
                                                } else if self.read_aloud.status
                                                    == PlaybackStatus::Error
                                                {
                                                    icons::TTS_RETRY
                                                } else {
                                                    icons::TTS_PAUSE
                                                },
                                                if self.read_aloud.status == PlaybackStatus::Paused
                                                {
                                                    "Resume"
                                                } else if self.read_aloud.status
                                                    == PlaybackStatus::Error
                                                {
                                                    "Retry current chunk"
                                                } else {
                                                    "Pause"
                                                },
                                            )
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.toggle_read_aloud(cx)
                                                }),
                                            ),
                                        )
                                        .child(
                                            icon_button(
                                                "read-aloud-next",
                                                icons::TTS_NEXT,
                                                "Next chunk",
                                            )
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.move_read_aloud(1, false, cx)
                                                }),
                                            ),
                                        )
                                        .child(
                                            icon_button(
                                                "read-aloud-next-paragraph",
                                                icons::TTS_NEXT_PARAGRAPH,
                                                "Next paragraph",
                                            )
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.move_read_aloud(1, true, cx)
                                                }),
                                            ),
                                        )
                                        .child(
                                            div()
                                                .id("read-aloud-follow")
                                                .size(rems(28.0 / 16.0))
                                                .rounded_sm()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .cursor_pointer()
                                                .hover(|style| style.bg(BG_HOVER))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.set_read_aloud_follow(
                                                        !this.read_aloud.follow,
                                                        cx,
                                                    )
                                                }))
                                                .child(icons::icon(
                                                    icons::TTS_FOLLOW,
                                                    16.0,
                                                    if self.read_aloud.follow {
                                                        ACCENT
                                                    } else {
                                                        ICON_MUTED
                                                    },
                                                )),
                                        ),
                                ),
                        )
                    }),
            )
    }

    pub(super) fn render_tts_consent_overlay(&self, cx: &mut Context<Self>) -> gpui::Div {
        let Some(pending) = self.pending_tts_consent.as_ref() else {
            return div();
        };
        let origin = pending
            .backend
            .origin
            .as_ref()
            .map(|origin| origin.origin.clone())
            .unwrap_or_else(|| "the configured provider".into());
        let disclosure = match &pending.action {
            PendingTtsAction::Playback(_) => "the queued speech chunks for playback",
            PendingTtsAction::Recording { .. } => {
                "the complete readable note for background rendering"
            }
        };
        div()
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            .bg(BG_ROOT.with_alpha(0.56))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(rems(500.0 / 16.0))
                    .max_w_full()
                    .rounded_lg()
                    .border_1()
                    .border_color(BORDER)
                    .bg(BG_TAB)
                    .shadow_lg()
                    .px_5()
                    .py_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 13.5))
                            .text_color(TEXT)
                            .child("Allow Read Aloud network access?"),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 11.0))
                            .line_height(rems(1.15))
                            .text_color(TEXT_MUTED)
                            .child(format!(
                                "{} wants to send {disclosure} to {origin}. The host enforces this manifest origin and keeps configured credentials in the OS credential store.",
                                pending.backend.display_name()
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(
                                div()
                                    .id("tts-consent-cancel")
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(BORDER)
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .text_size(ui_text_px(&self.app.settings, 10.5))
                                    .child("Cancel")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cancel_pending_tts_consent(cx)
                                    })),
                            )
                            .child(
                                div()
                                    .id("tts-consent-allow")
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(ACCENT.with_alpha(0.22))
                                    .border_1()
                                    .border_color(ACCENT)
                                    .cursor_pointer()
                                    .hover(|style| style.bg(ACCENT.with_alpha(0.30)))
                                    .text_size(ui_text_px(&self.app.settings, 10.5))
                                    .text_color(TEXT)
                                    .child("Allow for this provider")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.approve_pending_tts_consent(cx)
                                    })),
                            ),
                    ),
            )
    }

    pub(super) fn render_read_aloud_document_change_prompt(
        &self,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let Some(pending) = self.pending_read_aloud_document_change.as_ref() else {
            return div();
        };
        let button = |id: &'static str| {
            div()
                .id(id)
                .px_3()
                .py_2()
                .rounded_md()
                .border_1()
                .border_color(BORDER)
                .cursor_pointer()
                .hover(|style| style.bg(BG_HOVER))
                .text_size(ui_text_px(&self.app.settings, 10.5))
                .text_color(TEXT)
        };
        div()
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            .bg(BG_ROOT.with_alpha(0.62))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(rems(560.0 / 16.0))
                    .max_w_full()
                    .rounded_lg()
                    .border_1()
                    .border_color(BORDER)
                    .bg(BG_TAB)
                    .shadow_lg()
                    .px_5()
                    .py_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 13.5))
                            .text_color(TEXT)
                            .child("The note changed during Read Aloud"),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 11.0))
                            .line_height(rems(1.15))
                            .text_color(TEXT_MUTED)
                            .child(format!(
                                "Playback is paused before advancing to another chunk. Update & Continue rebuilds the speech plan from the latest revision and restores the current chunk position. Keep Old Text continues the immutable plan that was already being spoken. Changed revision: {}.",
                                pending.observed_revision.0
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(
                                button("read-aloud-change-stop")
                                    .child("Stop")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.stop_read_aloud_after_document_change(cx)
                                    })),
                            )
                            .child(
                                button("read-aloud-change-keep")
                                    .child("Keep Old Text")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.keep_read_aloud_plan_after_document_change(cx)
                                    })),
                            )
                            .child(
                                button("read-aloud-change-refresh")
                                    .bg(ACCENT.with_alpha(0.22))
                                    .border_color(ACCENT)
                                    .child("Update & Continue")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.refresh_read_aloud_after_document_change(cx)
                                    })),
                            ),
                    ),
            )
    }

    /// The speaker the bottom bar shows while Read Aloud has a live player.
    ///
    /// A control rather than a readout — it is the way back to a note being read in another tab — so
    /// it is built outside the readouts gate, like the rail and the pane toggle. It sits immediately
    /// left of the save readout, which puts the two things that are true *right now* (sound is
    /// playing, the file is saved) side by side.
    ///
    /// **Presence and colour answer two different questions.** The button is on screen whenever the
    /// player exists at all ([`Self::read_aloud_session_active`]) — a paused or still-preparing
    /// session is one the reader wants to get back to, and hiding the only route to it while it is
    /// paused made "go back to the note being read" disappear exactly when the reader had to hunt for
    /// it. The accent marks the narrower fact that sound is coming out
    /// ([`Self::read_aloud_is_audible`]), so the same control reads as "a session is live" and "a
    /// session is live *and audible*" without a second widget.
    pub(super) fn status_read_aloud_button(
        &self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let audible = self.read_aloud_is_audible();
        let spoken_file = self
            .read_aloud
            .plan
            .as_ref()
            .and_then(|plan| self.file_id_for_document(plan.document_id));
        let tooltip = SharedString::from(
            spoken_file
                .and_then(|file_id| self.vault.tree.node(file_id))
                .map(|node| {
                    let verb = if audible {
                        "is reading"
                    } else {
                        "is paused on"
                    };
                    format!("Read Aloud {verb} {} — go to the position", node.name)
                })
                .unwrap_or_else(|| {
                    "Read Aloud is playing — go to the position being read".to_owned()
                }),
        );
        div()
            .id("status-read-aloud")
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .rounded_sm()
            .hover(|style| style.bg(BG_HOVER))
            .tooltip(move |_, app| {
                app.new(|_| ControlTooltip {
                    text: tooltip.clone(),
                })
                .into()
            })
            .on_click(cx.listener(|this, _, window, cx| {
                this.follow_read_aloud_position(window, cx);
            }))
            .child(icons::icon(
                icons::TTS_SPEAKER,
                12.0,
                if audible { ACCENT } else { ICON_MUTED },
            ))
    }
}
