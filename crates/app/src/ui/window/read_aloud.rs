//! A feature slice of `impl WorkspaceWindow`, moved out of `window.rs` in iteration 69 (plan phase 3).
//!
//! The methods are moved verbatim. Inherent methods resolve by type, so a method left in
//! `mod.rs` is still callable from here; only what the parent calls back carries `pub(super)`.

use super::*;
use crate::i18n::{tr, tr_args};

/// The window's Read Aloud player row, and the notes that individually hid it.
///
/// The row is one surface, but it belongs to the note in front of the reader: the same state has to
/// answer "does this window want a row at all" and "which notes have the reader dismissed it". The
/// first half is `enabled` — it is what editor focus mode temporarily clears (ADR-0007) — and the
/// second is `dismissed`, where `×` and `−` land. Closing the row in one tab therefore hides it and
/// stops that tab's plan, while every other tab keeps the row it was already showing (iteration
/// 120).
#[derive(Default)]
pub(super) struct ReadAloudPanel {
    enabled: bool,
    dismissed: HashSet<DocumentId>,
}

impl ReadAloudPanel {
    /// Whether the row belongs on screen for `active`.
    ///
    /// With no document in front of the reader there is no per-note answer, so the window-wide flag
    /// alone decides; that is the blank row opened from an empty flow.
    pub(super) fn visible(&self, active: Option<DocumentId>) -> bool {
        self.enabled && active.is_none_or(|document_id| !self.dismissed.contains(&document_id))
    }

    /// Enable the row and forget a previous dismissal for the note in front of the reader.
    pub(super) fn open(&mut self, active: Option<DocumentId>) {
        self.enabled = true;
        if let Some(document_id) = active {
            self.dismissed.remove(&document_id);
        }
    }

    /// Hide the row for one note, or for the whole window when no note exists.
    fn dismiss(&mut self, active: Option<DocumentId>) {
        match active {
            Some(document_id) => {
                self.dismissed.insert(document_id);
            }
            None => self.enabled = false,
        }
    }

    /// The window-wide half, for editor focus mode's hide/restore pair.
    pub(super) fn enabled(&self) -> bool {
        self.enabled
    }

    pub(super) fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Forget per-note dismissals whose document the vault has pruned.
    fn retain_documents(&mut self, mut keep: impl FnMut(DocumentId) -> bool) {
        self.dismissed.retain(|document_id| keep(*document_id));
    }

    #[cfg(test)]
    fn is_dismissed(&self, document_id: DocumentId) -> bool {
        self.dismissed.contains(&document_id)
    }
}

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
                tr_args(
                    "TTS provider `{plugin}:{provider}` is not enabled or installed",
                    &[
                        ("plugin", &settings.plugin_id),
                        ("provider", &settings.provider),
                    ],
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
        self.read_aloud_panel.open(self.vault.active_document);
        self.read_aloud_settings_open = false;
        // The panel follows the note in front of the reader. A note with its own stored plan shows
        // that plan; a note with none releases the background plan so the reader can start one for
        // this note without destroying the other (iteration 119, item 2).
        if let Some(document_id) = self.vault.active_document
            && !self.promote_read_aloud_for_document(document_id)
        {
            self.suspend_active_read_aloud();
        }
        cx.notify();
    }

    fn close_read_aloud_panel(&mut self, cx: &mut Context<Self>) {
        let active = self.vault.active_document;
        self.dismiss_read_aloud_panel();
        // `×` stops the note whose row was closed, not whichever plan happens to be active in the
        // background. A row is only painted for its own note (`read_aloud_player_visible`), so the
        // two normally agree; routing through the document keeps a closed row harmless to another
        // tab's plan if they ever do not (iteration 120).
        if let Some(document_id) = active {
            self.drop_read_aloud_for_document(document_id, cx);
        } else {
            self.stop_read_aloud(cx);
        }
        self.read_aloud_settings_open = false;
        self.release_read_aloud_proxy_field();
        cx.notify();
    }

    fn minimize_read_aloud_panel(&mut self, cx: &mut Context<Self>) {
        // Minimize owns presentation only. Playback/render jobs, generation, buffer and provider
        // state keep running so the Activity Rail opener can restore the exact live session.
        self.dismiss_read_aloud_panel();
        self.read_aloud_settings_open = false;
        self.release_read_aloud_proxy_field();
        cx.notify();
    }

    /// Hide the row for the note in front of the reader and keep every other note's row as it was.
    ///
    /// When the last open tab has dismissed the row there is nothing left on screen, so the
    /// window-wide switch is cleared too. That keeps a later new tab from resurrecting a row the
    /// reader closed everywhere (iteration 120).
    fn dismiss_read_aloud_panel(&mut self) {
        let active = self.vault.active_document;
        self.read_aloud_panel.dismiss(active);
        let any_tab_shows_row = self.vault.tabs.iter().any(|tab| {
            tab.current_file
                .and_then(|file_id| self.vault.file_to_document.get(&file_id))
                .is_some_and(|document_id| self.read_aloud_panel.visible(Some(*document_id)))
        });
        if !any_tab_shows_row {
            self.read_aloud_panel.set_enabled(false);
        }
    }

    fn open_read_aloud_settings(&mut self, cx: &mut Context<Self>) {
        self.search.mode = SearchMode::None;
        self.read_aloud_panel.open(self.vault.active_document);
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
            self.show_notice(tr("Enable the TTS plugin before configuring it"));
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
            PlaybackStatus::Idle => tr("Ready").into(),
            PlaybackStatus::Preparing => match &self.read_aloud_backend {
                SpeechBackend::Plugin(backend) => tr_args(
                    "TTS request in progress · waiting for {provider} synthesis…",
                    &[("provider", backend.display_name())],
                ),
                SpeechBackend::System => tr("Starting system voice…").into(),
            },
            PlaybackStatus::Playing => tr("Playing").into(),
            PlaybackStatus::Paused => tr("Paused").into(),
            PlaybackStatus::Error => tr("Error").into(),
            PlaybackStatus::Finished => tr("Finished").into(),
        }
    }

    fn read_aloud_buffer_debug_line(&self, offset: usize) -> String {
        let slot = match offset {
            0 => tr("NOW"),
            1 => tr("NEXT"),
            _ => tr("+2"),
        };
        let Some(plan) = self.read_aloud.plan.as_ref() else {
            return tr_args("{slot} · empty", &[("slot", slot)]);
        };
        let segment_index = self.read_aloud.index.saturating_add(offset);
        let Some(segment) = plan.segments.get(segment_index) else {
            return tr_args("{slot} · end", &[("slot", slot)]);
        };
        let debug = self.read_aloud.buffer_item(segment_index);
        let state = match debug.state {
            BufferItemState::Empty => tr("empty"),
            BufferItemState::Waiting => tr("waiting"),
            BufferItemState::Rendering => tr("rendering"),
            BufferItemState::Retrying => tr("retrying"),
            BufferItemState::Ready => tr("ready"),
            BufferItemState::Cached => tr("cached"),
            BufferItemState::Playing => tr("playing"),
            BufferItemState::Failed => tr("failed"),
        };
        let characters = debug.metrics.map_or_else(
            || segment.text.chars().count(),
            |metrics| metrics.characters,
        );
        let retry_suffix = debug.retry.map_or_else(String::new, |retry| {
            let scope = if retry.foreground_only {
                tr(" · foreground only")
            } else {
                ""
            };
            tr_args(
                " · attempt {attempt} in {delay}ms{scope}",
                &[
                    ("attempt", &retry.next_attempt.to_string()),
                    ("delay", &retry.delay.as_millis().to_string()),
                    ("scope", scope),
                ],
            )
        });
        let characters = characters.to_string();
        let Some(metrics) = debug.metrics else {
            return tr_args(
                "{slot} · {state} · {characters} chars{retry}",
                &[
                    ("slot", slot),
                    ("state", state),
                    ("characters", &characters),
                    ("retry", &retry_suffix),
                ],
            );
        };
        if metrics.render_seconds <= f64::EPSILON {
            return tr_args(
                "{slot} · {state} · {characters} chars · system voice",
                &[
                    ("slot", slot),
                    ("state", state),
                    ("characters", &characters),
                ],
            );
        }
        let mut line = tr_args(
            "{slot} · {state} · {characters} chars · {render}s render",
            &[
                ("slot", slot),
                ("state", state),
                ("characters", &characters),
                ("render", &format!("{:.2}", metrics.render_seconds)),
            ],
        );
        if let Some(chars_per_second) = metrics.chars_per_second() {
            line.push_str(&tr_args(
                " · {rate} char/s",
                &[("rate", &format!("{chars_per_second:.0}"))],
            ));
        }
        if let Some(audio_seconds) = metrics.audio_seconds {
            line.push_str(&tr_args(
                " · {seconds}s audio",
                &[("seconds", &format!("{audio_seconds:.2}"))],
            ));
        }
        if let Some(trailing_silence) = metrics.trailing_silence_seconds {
            line.push_str(&tr_args(
                " · {seconds}s tail-silence",
                &[("seconds", &format!("{trailing_silence:.3}"))],
            ));
        }
        if let Some(factor) = metrics.audio_realtime_factor() {
            line.push_str(&tr_args(
                " · {factor}× audio/render",
                &[("factor", &format!("{factor:.2}"))],
            ));
        }
        if metrics.attempts > 1 {
            line.push_str(&tr_args(
                " · {count} attempts",
                &[("count", &metrics.attempts.to_string())],
            ));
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
                tr("Idle · provider output is rendered independently from playback").into()
            }
            RecordingStatus::Rendering => {
                let mut line = tr_args(
                    "Rendering {rendered} / {total} chunks",
                    &[
                        ("rendered", &self.read_aloud_recording.rendered.to_string()),
                        ("total", &self.read_aloud_recording.total.to_string()),
                    ],
                );
                if let Some(metrics) = self.read_aloud_recording.last_metrics {
                    line.push_str(&tr_args(
                        " · {characters} chars in {seconds}s",
                        &[
                            ("characters", &metrics.characters.to_string()),
                            ("seconds", &format!("{:.2}", metrics.render_seconds)),
                        ],
                    ));
                    if let Some(trailing_silence) = metrics.trailing_silence_seconds {
                        line.push_str(&tr_args(
                            " · {seconds}s tail-silence",
                            &[("seconds", &format!("{trailing_silence:.3}"))],
                        ));
                    }
                    if let Some(factor) = metrics.audio_realtime_factor() {
                        line.push_str(&tr_args(
                            " · {factor}× audio/render",
                            &[("factor", &format!("{factor:.2}"))],
                        ));
                    }
                    if metrics.attempts > 1 {
                        line.push_str(&tr_args(
                            " · {count} attempts",
                            &[("count", &metrics.attempts.to_string())],
                        ));
                    }
                }
                line
            }
            RecordingStatus::Finished => self
                .read_aloud_recording
                .output_path
                .as_ref()
                .map(|path| {
                    tr_args(
                        "Finished · {rendered} / {total} chunks · {path}",
                        &[
                            ("rendered", &self.read_aloud_recording.rendered.to_string()),
                            ("total", &self.read_aloud_recording.total.to_string()),
                            ("path", &path.display().to_string()),
                        ],
                    )
                })
                .unwrap_or_else(|| tr("Finished").into()),
            RecordingStatus::Error => tr_args(
                "Failed after {rendered} / {total} chunks · {error}",
                &[
                    ("rendered", &self.read_aloud_recording.rendered.to_string()),
                    ("total", &self.read_aloud_recording.total.to_string()),
                    (
                        "error",
                        self.read_aloud_recording
                            .error
                            .as_deref()
                            .unwrap_or_else(|| tr("unknown recording error")),
                    ),
                ],
            ),
        }
    }

    fn start_read_aloud_plan(
        &mut self,
        plan: inkvault_core::speech::SpeechPlan,
        backend: SpeechBackend,
    ) -> bool {
        let document_id = plan.document_id;
        // A new plan in this note replaces any stored plan for the same note and leaves a plan in a
        // different note suspended instead of discarding it (iteration 119, item 2).
        self.suspended_read_aloud.remove(&document_id);
        if self
            .read_aloud
            .plan
            .as_ref()
            .is_some_and(|current| current.document_id != document_id)
        {
            self.suspend_active_read_aloud();
        }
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
                    self.show_notice(tr("No readable text at the caret"));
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
        self.editor.pending_scroll_offset_px = None;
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
        self.vault
            .active_document
            .is_some_and(|document_id| self.read_aloud_targets_document(document_id))
    }

    /// Whether Read Aloud is engaged on `document_id` — the per-note form of the question above.
    ///
    /// One rule, two questions: "the note on screen" is a *document*, and the tab strip asks about
    /// each tab's own document rather than about the active one (iteration 87, item 6). Writing the
    /// active-document form in terms of this one is what keeps a speaker on the tab and a player in
    /// the pane from disagreeing about whether the same note is being read.
    pub(super) fn read_aloud_targets_document(&self, document_id: DocumentId) -> bool {
        self.read_aloud_tab_marker(document_id).is_some()
    }

    /// What the tab strip should mark on `document_id`'s tab, if anything (iteration 87, item 6).
    ///
    /// `None` is "not this tab"; `Some(false)` is a live session that is silent right now
    /// (`Preparing` or `Paused`); `Some(true)` is sound coming out of the speakers. Three states
    /// rather than a `bool` because the icon has two colours and the tab has to be able to say
    /// *nothing* — a speaker on a tab whose session has ended would be a claim about a queue that no
    /// longer exists.
    pub(super) fn read_aloud_tab_marker(&self, document_id: DocumentId) -> Option<bool> {
        read_aloud_tab_marker(
            self.read_aloud.plan.as_ref().map(|plan| plan.document_id),
            self.read_aloud.status,
            self.read_aloud_is_audible(),
            self.suspended_read_aloud.contains_key(&document_id),
            document_id,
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
        // The speaker is the player's other door (iteration 82, item J): it reveals the spoken note
        // *and* the row that describes it, because a reader who reaches for "where is that voice"
        // is asking to see the controls as much as the sentence. The spoken note is named
        // explicitly because the reveal below has not switched tabs yet, and its row must not stay
        // dismissed from an earlier close (iteration 120).
        let spoken = self.read_aloud.plan.as_ref().map(|plan| plan.document_id);
        self.read_aloud_panel.open(spoken);
        self.read_aloud_settings_open = false;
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
        window.focus(&self.focus_handle, cx);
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
        // This navigation is the way back to the note whose audio is playing; the file-change guard
        // must not ask about the note the reader is leaving (iteration 119, item 2).
        let previous = self.suppress_read_aloud_file_guard;
        self.suppress_read_aloud_file_guard = true;
        self.navigate_to_file(file_id, disposition);
        self.suppress_read_aloud_file_guard = previous;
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
        // These controls belong to the note on screen. A plan in another note may still be playing
        // in the background; pressing Play here means "speak this note", so the other plan is stored
        // and paused first (iteration 119, item 2).
        if let Some(active) = self.vault.active_document
            && !self
                .read_aloud
                .plan
                .as_ref()
                .is_some_and(|plan| plan.document_id == active)
            && !self.promote_read_aloud_for_document(active)
        {
            self.suspend_active_read_aloud();
        }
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
                    if self.read_aloud.take_restored_without_player() {
                        // A stored plan was never queued in the worker. Resume would ask it to
                        // restart audio it does not hold, so queue the paused chunk instead.
                        self.read_aloud_worker.stop();
                        let generation = self.read_aloud.generation;
                        self.queue_read_aloud_window(generation);
                        self.prefetch_read_aloud_following(generation);
                    } else {
                        self.read_aloud_worker.resume();
                    }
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
                    self.show_notice(tr("Open a note before Read Aloud"));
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
                    self.show_notice(tr("No readable text at the caret"));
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
                        tr("Read Aloud needs permission to send the current speech segments to the selected provider"),
                    );
                    return;
                }
                if !self.start_read_aloud_plan(plan, backend) {
                    self.show_notice(tr("No readable text at the caret"));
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
            return Err(tr("No readable text to render").into());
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
                    self.show_notice(tr_args(
                        "TTS render queue item failed to start: {error}",
                        &[("error", &error)],
                    ));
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
            lines.push(SharedString::from(tr_args(
                "+{count} more",
                &[(
                    "count",
                    &(self.read_aloud_render_queue.len() - 7).to_string(),
                )],
            )));
        }
        if lines.is_empty() {
            lines.push(SharedString::from(tr("Render queue is empty")));
        }
        lines
    }

    fn toggle_read_aloud_recording(&mut self, cx: &mut Context<Self>) {
        let Some(document_id) = self.vault.active_document else {
            self.show_notice(tr("Open a note before rendering TTS"));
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
            self.show_notice(tr("No readable text to render"));
            return;
        }
        let backend = match self.read_aloud_backend_from_settings() {
            Ok(SpeechBackend::Plugin(backend)) => *backend,
            Ok(SpeechBackend::System) => {
                self.show_notice(tr(
                    "Render file requires an enabled TTS provider (MP3/WAV output)",
                ));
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
            self.show_notice(tr(
                "TTS rendering needs permission to send the note to the selected provider",
            ));
            return;
        }
        match self.enqueue_read_aloud_recording(plan, backend, file_name) {
            Ok(()) => {
                let count = self.read_aloud_render_count();
                self.show_notice(tr_args(
                    "TTS render queued ({count})",
                    &[("count", &count.to_string())],
                ));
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
            self.show_notice(tr("No TTS render is running"));
            cx.notify();
            return;
        };
        self.read_aloud_recording.cancel_at(generation);
        self.read_aloud_recording_name = None;
        self.show_notice(tr("TTS render cancelled"));
        // Cancelling the active job must not stall the lane behind it.
        self.start_next_read_aloud_render();
        cx.notify();
    }

    fn clear_read_aloud_render_queue(&mut self, cx: &mut Context<Self>) {
        let cleared = self.read_aloud_render_queue.len();
        self.read_aloud_render_queue.clear();
        if cleared == 0 {
            self.show_notice(tr("TTS render queue is empty"));
        } else {
            self.show_notice(tr_args(
                "Cleared {count} queued TTS render(s)",
                &[("count", &cleared.to_string())],
            ));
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

    /// Move the active plan into the per-file store, stopping its audio.
    ///
    /// Returns whether a live plan was stored. `Idle`, `Finished` and `Error` sessions have no queue
    /// worth keeping, so they are dropped instead of appearing as a plan the reader could resume.
    fn suspend_active_read_aloud(&mut self) -> bool {
        let Some(document_id) = self.read_aloud.plan.as_ref().map(|plan| plan.document_id) else {
            return false;
        };
        if matches!(
            self.read_aloud.status,
            PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error
        ) {
            self.read_aloud.stop();
            self.read_aloud_worker.stop();
            self.reset_read_aloud_clock();
            return false;
        }
        let Some((plan, index)) = self.read_aloud.suspend() else {
            return false;
        };
        self.read_aloud_worker.stop();
        self.reset_read_aloud_clock();
        self.suspended_read_aloud
            .insert(document_id, SuspendedReadAloudPlan { plan, index });
        true
    }

    /// Put one file's stored plan back in the active slot, paused.
    fn restore_suspended_read_aloud(&mut self, document_id: DocumentId) -> bool {
        let Some(suspended) = self.suspended_read_aloud.remove(&document_id) else {
            return false;
        };
        self.read_aloud.restore(suspended.plan, suspended.index)
    }

    /// Make `document_id`'s plan the visible one, if it has one.
    fn promote_read_aloud_for_document(&mut self, document_id: DocumentId) -> bool {
        if self
            .read_aloud
            .plan
            .as_ref()
            .is_some_and(|plan| plan.document_id == document_id)
        {
            return true;
        }
        if !self.suspended_read_aloud.contains_key(&document_id) {
            return false;
        }
        self.pending_read_aloud_document_change = None;
        self.read_aloud_accepted_stale_revision = None;
        let suspended = self.suspend_active_read_aloud();
        let restored = self.restore_suspended_read_aloud(document_id);
        suspended || restored
    }

    /// Whether `document_id` has a Read Aloud plan, active or stored.
    pub(super) fn read_aloud_plan_for_document(&self, document_id: DocumentId) -> bool {
        (self.read_aloud_session_active()
            && self
                .read_aloud
                .plan
                .as_ref()
                .is_some_and(|plan| plan.document_id == document_id))
            || self.suspended_read_aloud.contains_key(&document_id)
    }

    /// Documents a stored or active plan still speaks for. Their tabs may have closed.
    pub(super) fn read_aloud_pinned_documents(&self) -> HashSet<DocumentId> {
        let mut pinned = self
            .suspended_read_aloud
            .keys()
            .copied()
            .collect::<HashSet<_>>();
        if self.read_aloud_session_active()
            && let Some(plan) = self.read_aloud.plan.as_ref()
        {
            pinned.insert(plan.document_id);
        }
        pinned
    }

    /// Follow the active tab when that tab is showing its Read Aloud row.
    ///
    /// A plan in another note keeps playing while the reader browses a note whose row is dismissed
    /// or absent; it is replaced only when the reader opens that note's row or presses Play there.
    /// With the row visible the sync restores the tab's stored plan (paused) or releases the
    /// background plan so the visible row belongs to the note in front of the reader. A dismissed
    /// tab therefore cannot pause the background plan merely because the reader switched to it
    /// (iteration 120).
    pub(super) fn sync_read_aloud_to_active_document(&mut self) -> bool {
        let documents = &self.vault.documents;
        self.suspended_read_aloud
            .retain(|document_id, _| documents.contains_key(document_id));
        self.read_aloud_panel
            .retain_documents(|document_id| documents.contains_key(&document_id));
        let Some(active) = self.vault.active_document else {
            return false;
        };
        if self
            .read_aloud
            .plan
            .as_ref()
            .is_some_and(|plan| plan.document_id == active)
        {
            return false;
        }
        if !self.read_aloud_panel.visible(Some(active)) {
            return false;
        }
        if self.suspended_read_aloud.contains_key(&active) {
            self.pending_read_aloud_document_change = None;
            self.read_aloud_accepted_stale_revision = None;
            let suspended = self.suspend_active_read_aloud();
            return self.restore_suspended_read_aloud(active) || suspended;
        }
        self.suspend_active_read_aloud()
    }

    /// Forget one file's plan, stopping it if it is the active one.
    fn drop_read_aloud_for_document(&mut self, document_id: DocumentId, cx: &mut Context<Self>) {
        self.suspended_read_aloud.remove(&document_id);
        if self
            .read_aloud
            .plan
            .as_ref()
            .is_some_and(|plan| plan.document_id == document_id)
        {
            self.stop_read_aloud(cx);
        }
    }

    /// Answer the guard's "change file" button: remove the tab note's plan, then navigate.
    pub(super) fn confirm_read_aloud_file_change(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_read_aloud_navigation.take() else {
            return;
        };
        if let Some(document_id) = self.vault.active_document {
            self.drop_read_aloud_for_document(document_id, cx);
        }
        match pending {
            PendingReadAloudNavigation::File {
                file_id,
                disposition,
            } => {
                self.navigate_to_file_now(file_id, disposition);
            }
            PendingReadAloudNavigation::History { back } => {
                self.navigate_history_now(back);
            }
        }
        cx.notify();
    }

    /// Answer the guard's "cancel" button: the tab and its plan both stay.
    pub(super) fn cancel_read_aloud_file_change(&mut self, cx: &mut Context<Self>) {
        self.pending_read_aloud_navigation = None;
        cx.notify();
    }

    fn refresh_read_aloud_after_document_change(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_read_aloud_document_change.take() else {
            return;
        };
        let Some(document) = self.vault.documents.get(&pending.document_id) else {
            self.stop_read_aloud(cx);
            self.show_notice(tr(
                "Read Aloud stopped because the note is no longer loaded",
            ));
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
            self.show_notice(tr(
                "Read Aloud stopped because there is no readable text at that position",
            ));
            return;
        }
        let backend = self.read_aloud_backend.clone();
        self.read_aloud.stop();
        self.read_aloud_worker.stop();
        self.reset_read_aloud_clock();
        self.read_aloud_accepted_stale_revision = None;
        if self.start_read_aloud_plan(plan, backend) {
            self.show_notice(tr(
                "Read Aloud updated to the edited note and restored the current chunk position",
            ));
        } else {
            self.show_notice(tr("Read Aloud could not restore the edited note position"));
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
        self.show_notice(tr("Read Aloud kept the existing immutable speech plan"));
        cx.notify();
    }

    fn stop_read_aloud_after_document_change(&mut self, cx: &mut Context<Self>) {
        self.stop_read_aloud(cx);
        self.show_notice(tr("Read Aloud stopped after the note changed"));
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
        if self.read_aloud_panel_visible() {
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
        let active = self.read_aloud_panel_visible();
        self.rail_button(
            "rail-read-aloud",
            RailEntry::new(active, tr("Read Aloud")),
            item,
            cx,
            |color| icons::icon(icons::TTS_SPEAKER, RAIL_ICON_SIZE, color),
            |this, _, _window, cx| {
                // The rail is the Read Aloud control of the **note in front of the reader**, not a
                // route to whichever note happens to be playing. Opening it promotes this note's
                // stored plan, or starts a blank panel for this note without destroying a plan in
                // another tab. The status-bar speaker is the way back to the playing note
                // (iteration 119, item 2).
                this.open_read_aloud_panel(cx);
            },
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
                    tr("Click to cycle System and enabled TTS providers.").into(),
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
                        tr("Click to cycle voices declared by the selected provider.").into(),
                        voice,
                    )
                    .id("read-aloud-voice-setting")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.cycle_read_aloud_voice(cx))),
                )
                .child(
                    setting(
                        "MODEL",
                        tr("Click to cycle models declared by the selected provider.").into(),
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
                        tr("REQUEST MODE"),
                        tr("Auto serializes Local OpenAI-compatible/Vox requests and keeps bounded parallel lookahead for remote providers. Sequential and Parallel are explicit overrides.").into(),
                        tts_request_mode_label(self.app.settings.read_aloud.request_mode).into(),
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
                    tr("READING STYLE"),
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
                        tr("Provider capability is applied when supported.").into(),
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
                        tr("CHUNK TARGET"),
                        tr("Shared playback/recording target; safe min/max and provider cap are derived automatically.").into(),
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
                    tr("Manual editor scrolling disables follow while playback is active.").into(),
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
                    .child(tr("BUFFER DEBUG")),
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
                        .child(tr("BACKGROUND RECORD")),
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
                            .child(tr("Read Aloud")),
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
                    .child(tr("PROXY")),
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
            .child(self.render_filter_field(FilterTarget::ReadAloudProxy, cx))
            .child(
                div()
                    .text_size(ui_text_px(&self.app.settings, 9.5))
                    .line_height(rems(1.15))
                    .text_color(if hint.warning { WARNING } else { TEXT_MUTED })
                    .child(hint.text),
            )
    }

    /// Whether the row is showing for the note in front of the reader.
    ///
    /// `enabled` is the window's own answer ("the reader wants a row"); `dismissed` is the note's
    /// answer ("I closed this row"). Both must agree before the row appears (iteration 120).
    pub(super) fn read_aloud_panel_visible(&self) -> bool {
        self.read_aloud_panel.visible(self.vault.active_document)
    }

    /// Whether the player belongs on screen this frame (iteration 82, item J).
    ///
    /// The visibility check is per note; the document check is the session's. The player is a view
    /// of the note that is being read, so it belongs on the frame that note is in front of the
    /// reader. A note with no plan yet is not tied to any document, so the row is visible wherever
    /// the reader opens it from. Since iteration 119 each note keeps its own plan: switching tabs
    /// restores that tab's plan rather than hiding the row or replacing the other note's plan.
    pub(super) fn read_aloud_player_visible(&self) -> bool {
        if !self.read_aloud_panel_visible() {
            return false;
        }
        self.read_aloud
            .plan
            .as_ref()
            .is_none_or(|plan| self.vault.active_document == Some(plan.document_id))
    }

    /// The Read Aloud player: a composition row of the **editor column** (iteration 82, item J).
    ///
    /// Not a floating card — that is what the previous iteration shipped and the reader rejected.
    /// The row is a sibling of the editor *inside* the editor column, which gives it the three
    /// properties the report asked for by construction rather than by arithmetic:
    ///
    /// * it is exactly the note's width, because the column is the note's width;
    /// * it lifts only the note, because the sidebars are siblings of the column, not of this row;
    /// * it sits directly above the find panel and the status bar — the find panel is a row of the
    ///   window's own column, so from the bottom the order is status bar, find, player, note.
    ///
    /// The surface and the top border are the find panel's own (`BG_TAB`, `BORDER`), so the two
    /// read as one strip of chrome rather than as two unrelated bands.
    ///
    /// The two ends are the gestures the report named: `−` minimises (the session, the buffer and
    /// the render queue keep running; only the row goes away) and `×` stops the session and removes
    /// the player. Between them: the transport, a compact timeline, and one line of the text being
    /// spoken — the one thing a reader glancing down needs to know.
    pub(super) fn render_read_aloud_player(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        if !self.read_aloud_player_visible() {
            return div().into_any_element();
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
            // The loading glyph is time-derived; ask for the next frame while synthesis is pending
            // so it keeps turning even when no worker event arrives for several seconds.
            window.request_animation_frame();
        }
        let transport_icon = match self.read_aloud.status {
            PlaybackStatus::Paused => (icons::TTS_PLAY, tr("Resume")),
            PlaybackStatus::Error => (icons::TTS_RETRY, tr("Retry the current chunk")),
            PlaybackStatus::Preparing | PlaybackStatus::Playing => (icons::TTS_PAUSE, tr("Pause")),
            _ => (icons::TTS_PLAY, tr("Read aloud from the caret")),
        };
        // Accent means *sound is being made*: red while the voice plays, and red on the spinner
        // the moment the reader presses play (the spinner only ever shows on the way into
        // playback). A paused session is grey — "paused" and "playing" must not share a colour,
        // which is what `active` used to blur. Idle, finished and failed keep the ordinary text
        // colour: those are invitations to press, not states to mute.
        let transport_color = match self.read_aloud.status {
            PlaybackStatus::Playing | PlaybackStatus::Preparing => ACCENT,
            PlaybackStatus::Paused => TEXT_MUTED,
            _ => TEXT,
        };
        let status = self.read_aloud_status_label();
        let count = self
            .read_aloud
            .plan
            .as_ref()
            .map_or(0, |plan| plan.segments.len());
        let index = self.read_aloud.index.saturating_add(1).min(count.max(1));
        let preview = self
            .read_aloud
            .current()
            // At most eight characters of the spoken text (iteration 83): the row is a transport,
            // not a transcript, and a long preview spent width the follow and close controls
            // needed. `compact_single_line_preview` appends the ellipsis itself when it cuts.
            .map(|segment| compact_single_line_preview(&segment.text, 8))
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| {
                "Start reads the selection, or continues from the caret.".to_owned()
            });
        let preview = trailing_ellipsis_to_width(
            window,
            &preview,
            460.0 * self.app.settings.ui_zoom,
            &self.app.settings.ui_font_family,
            f32::from(ui_text_px(&self.app.settings, 10.5)),
        );
        let spoken_doc_mismatch = self
            .read_aloud
            .plan
            .as_ref()
            .is_some_and(|plan| self.vault.active_document != Some(plan.document_id));
        // Which note this row is reading (iteration 82, item J). The floating card said it in words
        // and the row must too: the player is tied to one document, and a reader who switched tabs
        // needs to see *whose* audio is still playing before they decide to stop it. The name is
        // read from the plan rather than from the active document, because those are exactly the
        // two that can disagree.
        let spoken_file = self
            .read_aloud
            .plan
            .as_ref()
            .and_then(|plan| self.vault.documents.get(&plan.document_id))
            .map(|document| {
                let name = document
                    .relative_path
                    .0
                    .file_name()
                    .map(|name| name.to_owned())
                    .unwrap_or_else(|| document.relative_path.0.as_str().to_owned());
                // At most twelve characters (iteration 83): the chip hugs the preview instead of
                // owning a wide fixed slot, and a long name would push the scrubber's start half
                // the row away.
                compact_single_line_preview(&name, 12)
            });
        let render_jobs = self.read_aloud_render_count();
        let render_queue_lines = self.read_aloud_render_queue_lines();
        let render_active = self.read_aloud_recording.status == RecordingStatus::Rendering;
        // Read out here because the file chip is built inside a closure: `self` is borrowed
        // immutably there, and asking the settings for a size inside it would need a second
        // borrow of the same field while the row is being assembled.
        let file_text_size = ui_text_px(&self.app.settings, 10.0);
        // The colour is a parameter because a stateful icon has to paint its own state: the SVG
        // element sets its own `text_color`, so a colour placed on the wrapping div is never
        // inherited — `.text_color(ACCENT)` on the button would silently do nothing. The token
        // type is what the theme constants are; `icons::icon` converts it.
        let icon_button = |id: &'static str,
                           path: &'static str,
                           tooltip: &'static str,
                           color: crate::theme::ThemeColorToken| {
            div()
                .id(id)
                .size(rems(26.0 / 16.0))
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
                .child(icons::icon(path, 15.0, color))
        };
        // The follow button carries two signals at once: accent while follow is on, and the
        // spoken-document mismatch warning when the note being read is not the note in front of
        // the reader. The old jump button used to carry that warning; enabling follow is itself
        // the jump (`set_read_aloud_follow` reveals the spoken position), so iteration 83 folded
        // the jump into this toggle and retired the duplicate.
        let follow_color = if self.read_aloud.follow {
            ACCENT
        } else if spoken_doc_mismatch {
            WARNING
        } else {
            ICON_MUTED
        };
        // The transport is one cluster, and the primary control is the same button in every state:
        // an idle session starts, a playing one pauses, a paused one resumes, a failed chunk
        // retries. One control, one meaning — "carry on from here".
        let primary = div()
            .id("read-aloud-player-primary")
            .size(rems(28.0 / 16.0))
            .rounded_sm()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|style| style.bg(BG_HOVER))
            .tooltip(move |_, app| {
                app.new(|_| ControlTooltip {
                    text: SharedString::from(transport_icon.1),
                })
                .into()
            })
            .child(if preparing {
                div()
                    .text_size(ui_text_px(&self.app.settings, 11.0))
                    .text_color(ACCENT)
                    .child(loading_spinner_glyph())
                    .into_any_element()
            } else {
                icons::icon(transport_icon.0, 16.0, transport_color).into_any_element()
            })
            .on_click(cx.listener(|this, _, _, cx| {
                if matches!(
                    this.read_aloud.status,
                    PlaybackStatus::Idle | PlaybackStatus::Finished
                ) {
                    this.start_read_aloud_from_ui(cx);
                } else {
                    this.toggle_read_aloud(cx);
                }
            }));
        // A compact timeline: the same buckets the floating panel drew — **120**, not fewer
        // (iteration 83 restored the count; the row had squeezed it to 36 and a 1 000-segment
        // note lost 97 segments' worth of sections). Every bucket is a click target that seeks
        // to a chunk, and its tooltip names the chunk range so a fine aim is possible. The cells
        // fill the strip's full height: a 7 px bar inside an 18 px strip was a seek target the
        // reader's mouse kept missing — the strip *is* the scrubber.
        //
        // The strip is the row's only growing element and never shrinks; the preview and the
        // counter below are fixed widths, so within one file and one editor area the strip's
        // width is constant. Only the chip's length (capped at twelve characters) may move the
        // strip's *start* a little between files, which the reader accepted; nothing else may
        // nudge it.
        const PLAYER_TIMELINE_BUCKETS: usize = 120;
        let bucket_count = count.clamp(1, PLAYER_TIMELINE_BUCKETS);
        let mut timeline = div()
            .flex_grow_1()
            .flex_shrink_0()
            .flex_basis(rems(168.0 / 16.0))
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
                    tr_args(
                        "Chunk {index} of {total} · click to seek · green/blue = buffered",
                        &[
                            ("index", &(start + 1).to_string()),
                            ("total", &count.to_string()),
                        ],
                    )
                } else {
                    tr_args(
                        "Chunks {first}–{last} of {total} · click to seek · green/blue = buffered",
                        &[
                            ("first", &(start + 1).to_string()),
                            ("last", &end.to_string()),
                            ("total", &count.to_string()),
                        ],
                    )
                };
                timeline = timeline.child(
                    div()
                        .id(("read-aloud-player-bucket", bucket_index))
                        .min_w(rems(1.0 / 16.0))
                        .flex_1()
                        .h_full()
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
        let mut buffer_health = div()
            .flex_none()
            .flex()
            .items_center()
            .gap(rems(3.0 / 16.0));
        for offset in 0..4 {
            buffer_health = buffer_health.child(
                div()
                    .size(rems(5.0 / 16.0))
                    .rounded_full()
                    .bg(self.read_aloud_buffer_state_color(offset)),
            );
        }
        let render_strip =
            (render_active || render_jobs > 0).then(|| {
                let render_status = self.read_aloud_recording_debug_line();
                div()
                    .w_full()
                    .h(rems(22.0 / 16.0))
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(ui_text_px(&self.app.settings, 9.5))
                    .text_color(if render_active { LINK } else { TEXT_MUTED })
                    .child(if render_active {
                        tr("Rendering to file")
                    } else {
                        tr("Render queue")
                    })
                    .child(
                        div()
                            .min_w(rems(0.0 / 16.0))
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(render_status),
                    )
                    .when(render_active, |row| {
                        row.child(
                            div()
                                .id("read-aloud-render-cancel")
                                .px_2()
                                .rounded_sm()
                                .cursor_pointer()
                                .hover(|style| style.bg(BG_HOVER))
                                .child(tr("Cancel render"))
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.cancel_read_aloud_render(cx)),
                                ),
                        )
                    })
                    .when(render_jobs > 0, |row| {
                        row.child(
                            div()
                                .id("read-aloud-render-clear")
                                .px_2()
                                .rounded_sm()
                                .cursor_pointer()
                                .hover(|style| style.bg(BG_HOVER))
                                .child(tr("Clear queue"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_read_aloud_render_queue(cx)
                                })),
                        )
                    })
            });
        div()
            .id("read-aloud-player")
            .w_full()
            .flex_none()
            .bg(BG_TAB)
            .border_t_1()
            .border_color(BORDER)
            .flex()
            .flex_col()
            .when_some(render_strip, |column, strip| column.child(strip))
            .child(
                div()
                    .w_full()
                    .h(rems(40.0 / 16.0))
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    // The row is chrome that pushes the note: a press on it must not reach the editor and
                    // drop the keyboard, which is the same rule the find panel follows.
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, app| app.stop_propagation())
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap(rems(1.0 / 16.0))
                            .child(
                                icon_button(
                                    "read-aloud-previous-paragraph",
                                    icons::TTS_PREVIOUS_PARAGRAPH,
                                    tr("Previous paragraph"),
                                    ICON_MUTED,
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
                                    tr("Previous chunk"),
                                    ICON_MUTED,
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.move_read_aloud(-1, false, cx)
                                    }),
                                ),
                            )
                            .child(primary)
                            .child(
                                icon_button(
                                    "read-aloud-next",
                                    icons::TTS_NEXT,
                                    tr("Next chunk"),
                                    ICON_MUTED,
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
                                    tr("Next paragraph"),
                                    ICON_MUTED,
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.move_read_aloud(1, true, cx)),
                                ),
                            ),
                    )
                    // The identity chip hugs the preview: the name is capped at twelve
                    // characters, so the chip is small whatever the note is called, and the
                    // reader reads "name preview" as one phrase instead of two far-apart
                    // islands. The chip is still the row's one shrinkable element — on a narrow
                    // window it collapses to zero before anything else moves (iteration 82).
                    // The reader accepted that a shorter or longer name moves the scrubber's
                    // *start* a little; the scrubber's width stays a function of the row.
                    .when_some(spoken_file.clone(), |row, name| {
                        row.child(
                            div()
                                .id("read-aloud-spoken-file")
                                .min_w(rems(0.0 / 16.0))
                                .max_w(rems(96.0 / 16.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(file_text_size)
                                .text_color(if spoken_doc_mismatch {
                                    WARNING
                                } else {
                                    TEXT_MUTED
                                })
                                .child(name),
                        )
                    })
                    // The provider chip answers "whose voice is this" and is the control that
                    // cycles it. It belongs to the *planning* stage: once the plan is running
                    // the choice is made and the width is worth more than the label, so the
                    // chip leaves the row and comes back when playback ends. It yields to the
                    // file chip, so the two never crowd the fixed-width preview.
                    .when(spoken_file.is_none() && !active, |row| {
                        row.child(
                            div()
                                .id("read-aloud-player-provider")
                                .min_w(rems(0.0 / 16.0))
                                .h(rems(24.0 / 16.0))
                                .px_2()
                                .rounded_sm()
                                .border_1()
                                .border_color(BORDER)
                                .cursor_pointer()
                                .hover(|style| style.bg(BG_HOVER))
                                .flex()
                                .items_center()
                                .gap_1()
                                .tooltip({
                                    let provider_name = provider_name.clone();
                                    move |_, app| {
                                        app.new(|_| ControlTooltip {
                                            text: SharedString::from(tr_args(
                                                "{provider} — click to cycle the TTS provider",
                                                &[("provider", &provider_name)],
                                            )),
                                        })
                                        .into()
                                    }
                                })
                                .on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.cycle_read_aloud_provider(cx)
                                    }),
                                )
                                .child(
                                    div()
                                        .max_w(rems(130.0 / 16.0))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_size(ui_text_px(&self.app.settings, 10.0))
                                        .text_color(TEXT_CHROME)
                                        .child(provider_name),
                                ),
                        )
                    })
                    // The preview is a fixed-width, deliberately pale window onto the spoken
                    // text: eight characters at the muted colour, secondary to everything the
                    // row can do, and constant in width so the scrubber holds still.
                    .child(
                        div()
                            .flex_none()
                            .w(rems(64.0 / 16.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_size(ui_text_px(&self.app.settings, 10.5))
                            .text_color(TEXT_MUTED)
                            .child(preview),
                    )
                    .child(timeline)
                    .child(
                        // The counter is fixed-width too: "9/48" and "10/48" must not rock the
                        // scrubber as the session advances.
                        div()
                            .flex_none()
                            .w(rems(48.0 / 16.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_right()
                            .text_size(ui_text_px(&self.app.settings, 10.0))
                            .text_color(TEXT_MUTED)
                            .child(if count > 0 {
                                format!("{index}/{count}")
                            } else {
                                status
                            }),
                    )
                    .child(buffer_health)
                    .child(
                        icon_button(
                            "read-aloud-player-follow",
                            icons::TTS_FOLLOW,
                            tr("Follow the voice"),
                            follow_color,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_read_aloud_follow(!this.read_aloud.follow, cx)
                        })),
                    )
                    .child(
                        icon_button(
                            "read-aloud-player-render",
                            icons::TTS_DOWNLOAD,
                            tr("Render this note to an audio file"),
                            if render_jobs > 0 || render_active {
                                LINK
                            } else {
                                ICON_MUTED
                            },
                        )
                        .tooltip(move |_, app| {
                            app.new(|_| TtsRenderQueueTooltip {
                                lines: render_queue_lines.clone(),
                            })
                            .into()
                        })
                        .on_click(
                            cx.listener(|this, _, _, cx| this.toggle_read_aloud_recording(cx)),
                        ),
                    )
                    .child(
                        icon_button(
                            "read-aloud-player-settings",
                            icons::SETTINGS,
                            tr("Read Aloud settings"),
                            ICON_MUTED,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.open_read_aloud_settings(cx))),
                    )
                    // The two ends of the row, in the order the report named them: minimise keeps the
                    // session alive, close stops it and removes the player.
                    .child(
                        icon_button(
                            "read-aloud-player-minimize",
                            icons::READ_ALOUD_MINIMIZE,
                            tr("Minimise — keep playing"),
                            ICON_MUTED,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.minimize_read_aloud_panel(cx))),
                    )
                    .child(
                        icon_button(
                            "read-aloud-player-close",
                            icons::CLOSE,
                            tr("Stop and remove the player"),
                            ICON_MUTED,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.close_read_aloud_panel(cx))),
                    ),
            )
            .into_any_element()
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
                            .child(tr("Allow Read Aloud network access?")),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 11.0))
                            .line_height(rems(1.15))
                            .text_color(TEXT_MUTED)
                            .child(tr_args(
                                "{provider} wants to send {disclosure} to {origin}. The host enforces this manifest origin and keeps configured credentials in the OS credential store.",
                                &[
                                    ("provider", pending.backend.display_name()),
                                    ("disclosure", disclosure),
                                    ("origin", &origin),
                                ],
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
                                    .child(tr("Cancel"))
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
                                    .child(tr("Allow for this provider"))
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
                            .child(tr("The note changed during Read Aloud")),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 11.0))
                            .line_height(rems(1.15))
                            .text_color(TEXT_MUTED)
                            .child(tr_args(
                                "Playback is paused before advancing to another chunk. Update & Continue rebuilds the speech plan from the latest revision and restores the current chunk position. Keep Old Text continues the immutable plan that was already being spoken. Changed revision: {revision}.",
                                &[("revision", &pending.observed_revision.0.to_string())],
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
                                    .child(tr("Stop"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.stop_read_aloud_after_document_change(cx)
                                    })),
                            )
                            .child(
                                button("read-aloud-change-keep")
                                    .child(tr("Keep Old Text"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.keep_read_aloud_plan_after_document_change(cx)
                                    })),
                            )
                            .child(
                                button("read-aloud-change-refresh")
                                    .bg(ACCENT.with_alpha(0.22))
                                    .border_color(ACCENT)
                                    .child(tr("Update & Continue"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.refresh_read_aloud_after_document_change(cx)
                                    })),
                            ),
                    ),
            )
    }

    /// The guard shown when a tab is about to replace the file whose note owns a Read Aloud plan.
    ///
    /// A tab switch is not a file change and never reaches this: each tab keeps its own plan. The
    /// question is only for replacing the file *inside* a tab, which cannot keep the old note's plan
    /// because the note is leaving the tab. A locked tab is refused before this point, so the guard
    /// never asks a question the lock already answered.
    pub(super) fn render_read_aloud_file_change_prompt(&self, cx: &mut Context<Self>) -> gpui::Div {
        let Some(pending) = self.pending_read_aloud_navigation.as_ref() else {
            return div();
        };
        let target = match pending {
            PendingReadAloudNavigation::File { file_id, .. } => Some(*file_id),
            PendingReadAloudNavigation::History { back } => {
                let tab = self.vault.active_tab();
                if *back {
                    tab.and_then(|tab| tab.back.last().copied())
                } else {
                    tab.and_then(|tab| tab.forward.last().copied())
                }
            }
        };
        let display_name = |file_id: Option<FileId>| {
            file_id
                .and_then(|file_id| self.vault.tree.node(file_id))
                .map(|node| node.name.clone())
                .unwrap_or_else(|| tr("another note").to_owned())
        };
        let outgoing = self
            .vault
            .active_document
            .and_then(|document_id| self.vault.documents.get(&document_id))
            .map(|document| {
                document
                    .relative_path
                    .0
                    .file_name()
                    .map(str::to_owned)
                    .unwrap_or_else(|| document.relative_path.0.as_str().to_owned())
            })
            .unwrap_or_else(|| tr("this note").to_owned());
        let target = display_name(target);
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
                            .child(tr_args(
                                "Read Aloud has a plan for {name}",
                                &[("name", &outgoing)],
                            )),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 11.0))
                            .line_height(rems(1.15))
                            .text_color(TEXT_MUTED)
                            .child(tr_args(
                                "Changing the file in this tab to {target} stops that plan and its audio. Plans in other tabs stay open.",
                                &[("target", &target)],
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(
                                button("read-aloud-file-change-cancel")
                                    .child(tr("Cancel"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cancel_read_aloud_file_change(cx)
                                    })),
                            )
                            .child(
                                button("read-aloud-file-change-confirm")
                                    .bg(ACCENT)
                                    .border_color(ACCENT)
                                    .text_color(BG_ROOT)
                                    .child(tr("Change file"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.confirm_read_aloud_file_change(cx)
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
        // Two whole sentences rather than one template with a `{verb}` slot (iteration 96, item 4):
        // the Russian for "is reading" and for "is paused on" agree with the file name differently,
        // so a slot in the middle would produce a sentence no translator can make correct.
        let tooltip = SharedString::from(
            spoken_file
                .and_then(|file_id| self.vault.tree.node(file_id))
                .map_or_else(
                    || tr("Read Aloud is playing — go to the position being read").to_owned(),
                    |node| {
                        if audible {
                            tr_args(
                                "Read Aloud is reading {name} — go to the position",
                                &[("name", &node.name)],
                            )
                        } else {
                            tr_args(
                                "Read Aloud is paused on {name} — go to the position",
                                &[("name", &node.name)],
                            )
                        }
                    },
                ),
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

/// The tab strip's speaker, as a rule over the session's own facts (iteration 87, item 6).
///
/// Free rather than a method so the rule can be driven without a window: the three answers are the
/// three things a tab can say, and every one of them is a statement about *this* tab's document.
///
/// The status filter is the same one [`WorkspaceWindow::read_aloud_session_active`] uses, and it has
/// to be: `Idle` has no plan at all, while `Finished` and `Error` leave a plan behind that describes
/// a queue nobody is reading. A speaker painted from the plan alone would therefore outlive the
/// session on the tab that outlived it.
#[must_use]
pub(super) fn read_aloud_tab_marker(
    plan_document: Option<DocumentId>,
    status: PlaybackStatus,
    audible: bool,
    suspended: bool,
    document_id: DocumentId,
) -> Option<bool> {
    if plan_document == Some(document_id) {
        let engaged = !matches!(
            status,
            PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error
        );
        return engaged.then_some(audible);
    }
    // A stored plan is a session the reader can return to; it is paused, so its speaker is muted.
    suspended.then_some(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tab says one of three things about the session, and never anything about another note.
    #[test]
    fn the_tab_speaker_names_only_the_spoken_note_and_only_a_live_session() {
        let spoken = DocumentId(1);
        let other = DocumentId(2);
        // The note being read: accented while sound is playing, muted while it is preparing or
        // paused, because both are a live session with nothing coming out of the speakers.
        assert_eq!(
            read_aloud_tab_marker(Some(spoken), PlaybackStatus::Playing, true, false, spoken),
            Some(true)
        );
        assert_eq!(
            read_aloud_tab_marker(Some(spoken), PlaybackStatus::Paused, false, false, spoken),
            Some(false)
        );
        assert_eq!(
            read_aloud_tab_marker(
                Some(spoken),
                PlaybackStatus::Preparing,
                false,
                false,
                spoken
            ),
            Some(false)
        );
        // Every other tab says nothing, even while the session is running.
        assert_eq!(
            read_aloud_tab_marker(Some(spoken), PlaybackStatus::Playing, true, false, other),
            None
        );
        // A session that has ended leaves its plan behind; the tab must not keep the speaker.
        for ended in [
            PlaybackStatus::Idle,
            PlaybackStatus::Finished,
            PlaybackStatus::Error,
        ] {
            assert_eq!(
                read_aloud_tab_marker(Some(spoken), ended, false, false, spoken),
                None,
                "{ended:?} is not a live session"
            );
        }
        // And a tab with no document at all (an empty flow) can never be marked.
        assert_eq!(
            read_aloud_tab_marker(
                Some(spoken),
                PlaybackStatus::Playing,
                true,
                false,
                DocumentId(9)
            ),
            None
        );
        // A stored plan is a paused session the reader can return to, so its tab keeps a muted
        // speaker even while another note's plan is the active one (iteration 119, item 2).
        assert_eq!(
            read_aloud_tab_marker(Some(other), PlaybackStatus::Playing, true, true, spoken),
            Some(false)
        );
    }

    /// Closing the row in one note must not close it in another (iteration 120).
    #[test]
    fn closing_the_read_aloud_row_dismisses_only_its_own_note() {
        let first = DocumentId(1);
        let second = DocumentId(2);
        let mut panel = ReadAloudPanel::default();
        panel.open(Some(first));
        // An enabled window shows the row for every note that has not dismissed it, which is the
        // iteration-119 "the row follows the reader" behaviour.
        assert!(panel.visible(Some(first)));
        assert!(panel.visible(Some(second)));

        panel.dismiss(Some(first));
        assert!(
            !panel.visible(Some(first)),
            "the clicked tab keeps its close"
        );
        assert!(panel.visible(Some(second)), "another tab lost its row");
        assert!(panel.enabled(), "one note's close disabled the window");

        // Opening the row again clears only that note's dismissal.
        panel.open(Some(first));
        assert!(panel.visible(Some(first)));
        assert!(panel.visible(Some(second)));
        assert!(!panel.is_dismissed(first));
    }

    /// Minimise is also per note, and must keep the window enabled for the other tabs.
    #[test]
    fn minimising_the_read_aloud_row_dismisses_only_its_own_note() {
        let first = DocumentId(1);
        let second = DocumentId(2);
        let mut panel = ReadAloudPanel::default();
        panel.open(Some(first));
        panel.dismiss(Some(first));
        assert!(panel.enabled());
        assert!(panel.visible(Some(second)));
        assert!(!panel.visible(Some(first)));
    }

    /// An empty flow has no document to key on, so closing its row is a window-wide action.
    #[test]
    fn an_empty_read_aloud_row_closes_the_window_switch() {
        let mut panel = ReadAloudPanel::default();
        panel.open(None);
        assert!(panel.visible(None));
        panel.dismiss(None);
        assert!(!panel.visible(None));
        assert!(!panel.enabled(), "the blank row left the window enabled");
    }

    /// Editor focus mode hides the whole window, and the per-note dismissals must survive it.
    #[test]
    fn focus_mode_hides_the_row_without_forgetting_note_dismissals() {
        let first = DocumentId(1);
        let second = DocumentId(2);
        let mut panel = ReadAloudPanel::default();
        panel.open(Some(first));
        panel.dismiss(Some(first));

        panel.set_enabled(false);
        assert!(
            !panel.visible(Some(second)),
            "focus mode left a row on screen"
        );
        panel.set_enabled(true);
        assert!(
            !panel.visible(Some(first)),
            "focus mode forgot a closed note"
        );
        assert!(panel.visible(Some(second)));
    }

    /// A pruned document must not leave an id behind that a later document could match.
    #[test]
    fn pruned_documents_lose_their_dismissal() {
        let kept = DocumentId(1);
        let pruned = DocumentId(2);
        let mut panel = ReadAloudPanel::default();
        panel.open(Some(kept));
        panel.dismiss(Some(pruned));
        panel.retain_documents(|document_id| document_id == kept);
        assert!(!panel.is_dismissed(pruned));
        assert!(!panel.is_dismissed(kept));
    }
}
