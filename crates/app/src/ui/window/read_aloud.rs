//! A feature slice of `impl WorkspaceWindow`, moved out of `window.rs` in iteration 69 (plan phase 3).
//!
//! The methods are moved verbatim. Inherent methods resolve by type, so a method left in
//! `mod.rs` is still callable from here; only what the parent calls back carries `pub(super)`.

use super::*;
use crate::i18n::{tr, tr_args};

/// Which tabs currently show the Read Aloud player row.
///
/// A row is a surface of *one tab*: opening it from the plugin rail, the keyboard or the player
/// itself adds that tab to `open`, and `−`/`×` remove it. There is deliberately no window-wide
/// "enabled" bit any more — that bit was what made one tab's row appear in every other tab
/// (iteration 120 follow-up).
///
/// Editor focus mode still hides every row while the fullscreen editor is on screen. That is a
/// presentation fact about the window, so it is one independent flag (`focus_hidden`) and it never
/// forgets which tabs had their row open. Leaving focus mode therefore restores exactly the rows the
/// reader left behind, and opening focus mode cannot close a tab's row or stop its plan (ADR-0007,
/// ADR-0286).
#[derive(Default)]
pub(super) struct ReadAloudPanel {
    open: HashSet<PaneId>,
    focus_hidden: bool,
}

impl ReadAloudPanel {
    /// Whether the row belongs on screen for `tab`.
    ///
    /// An empty flow still has a `PaneId`; a window with no tab at all has no editor column to put
    /// the row in, so it is correctly invisible.
    pub(super) fn visible(&self, tab: Option<PaneId>) -> bool {
        !self.focus_hidden && tab.is_some_and(|pane_id| self.open.contains(&pane_id))
    }

    /// Show the row for one tab, without touching any other tab.
    pub(super) fn open(&mut self, tab: Option<PaneId>) {
        if let Some(pane_id) = tab {
            self.open.insert(pane_id);
        }
    }

    /// Hide the row for one tab, without touching any other tab.
    fn dismiss(&mut self, tab: Option<PaneId>) {
        if let Some(pane_id) = tab {
            self.open.remove(&pane_id);
        }
    }

    /// Editor focus mode's window-wide hide, independent of which tabs have a row.
    pub(super) fn set_focus_hidden(&mut self, hidden: bool) {
        self.focus_hidden = hidden;
    }

    #[cfg(test)]
    fn focus_hidden(&self) -> bool {
        self.focus_hidden
    }

    /// Drop rows whose tab the vault has closed or pruned.
    fn retain_panes(&mut self, mut keep: impl FnMut(PaneId) -> bool) -> bool {
        let before = self.open.len();
        self.open.retain(|pane_id| keep(*pane_id));
        self.open.len() != before
    }

    /// Forget one tab immediately when it closes.
    fn forget(&mut self, pane_id: PaneId) {
        self.open.remove(&pane_id);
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
        let live_on_active_tab = self.vault.active_pane_id().is_some_and(|pane_id| {
            self.read_aloud_pane == Some(pane_id)
                && matches!(
                    self.read_aloud.status,
                    PlaybackStatus::Preparing | PlaybackStatus::Playing
                )
        });
        if live_on_active_tab {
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
        // The in-chunk band belongs to the tab that owns the audible plan. A stored plan in another
        // tab is paused, and painting the live tab's clock over it would mix two positions.
        let pane_id = self.vault.active_pane_id()?;
        if self.read_aloud_pane != Some(pane_id) {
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
        // Opening the row is a fact about *this tab*. It neither promotes a stored plan nor pauses
        // the one that is audibly playing in another tab: the row is a view, and the shared player
        // keeps its current source until the reader presses Play here (ADR-0286).
        self.read_aloud_panel.open(self.vault.active_pane_id());
        self.read_aloud_settings_open = false;
        cx.notify();
    }

    fn close_read_aloud_panel(&mut self, cx: &mut Context<Self>) {
        let Some(pane_id) = self.vault.active_pane_id() else {
            return;
        };
        self.dismiss_read_aloud_panel();
        // `×` removes this tab's plan. If this tab is the one whose plan owns the shared player, the
        // audio stops; a plan stored by another tab is untouched. The plan and the row belong to the
        // same tab, so closing one cannot close the other tab's row (ADR-0286).
        self.drop_read_aloud_for_pane(pane_id, cx);
        self.read_aloud_settings_open = false;
        self.release_read_aloud_proxy_field();
        cx.notify();
    }

    fn minimize_read_aloud_panel(&mut self, cx: &mut Context<Self>) {
        // Minimize owns presentation only. If this tab's plan is the current audio source it keeps
        // playing in the background; if it is stored it stays stored. Every other tab is untouched.
        self.dismiss_read_aloud_panel();
        self.read_aloud_settings_open = false;
        self.release_read_aloud_proxy_field();
        cx.notify();
    }

    /// Hide one tab's row and leave every other tab exactly as it was.
    fn dismiss_read_aloud_panel(&mut self) {
        self.read_aloud_panel.dismiss(self.vault.active_pane_id());
    }

    fn open_read_aloud_settings(&mut self, cx: &mut Context<Self>) {
        self.search.mode = SearchMode::None;
        self.read_aloud_panel.open(self.vault.active_pane_id());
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
        self.read_aloud_status_label_for(self.read_aloud.status)
    }

    /// The human label for one row's transport state.
    fn read_aloud_status_label_for(&self, status: PlaybackStatus) -> String {
        match status {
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
        pane_id: PaneId,
        plan: inkvault_core::speech::SpeechPlan,
        backend: SpeechBackend,
    ) -> bool {
        // Validate before suspending another tab's plan: a failed start must not cost the reader the
        // background plan they already had (ADR-0286).
        if plan.segments.get(plan.start_index).is_none() {
            return false;
        }
        // A new plan in this tab replaces the plan this tab had stored and leaves the shared player
        // alone only if this tab already owns it. A plan belonging to another tab is stored first,
        // because the one player can speak one plan at a time (ADR-0286).
        self.suspended_read_aloud.remove(&pane_id);
        if self
            .read_aloud_pane
            .is_some_and(|current_tab| current_tab != pane_id)
        {
            self.suspend_active_read_aloud();
        }
        self.pending_read_aloud_document_change = None;
        self.read_aloud_accepted_stale_revision = None;
        self.read_aloud_backend = backend;
        if let Some((generation, _)) = self.read_aloud.start(plan) {
            // A new plan is a new chunk sequence: the position from whatever was spoken before must
            // not leak into the first chunk of this one.
            self.read_aloud_pane = Some(pane_id);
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
            PendingTtsAction::Playback { plan, pane_id } => {
                let backend = SpeechBackend::Plugin(Box::new(pending.backend));
                if !self.start_read_aloud_plan(pane_id, plan, backend) {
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
    /// The note on screen is the active tab's plan, live or stored. A plan in another tab is a
    /// different session and never marks this note (ADR-0286).
    pub(super) fn read_aloud_targets_active_document(&self) -> bool {
        self.vault
            .active_pane_id()
            .is_some_and(|pane_id| self.read_aloud_pane_plan(pane_id).is_some())
    }

    /// The plan one tab owns, whether the shared player is speaking it or it is paused.
    pub(super) fn read_aloud_pane_plan(
        &self,
        pane_id: PaneId,
    ) -> Option<&inkvault_core::speech::SpeechPlan> {
        if self.read_aloud_pane == Some(pane_id) {
            self.read_aloud.plan.as_ref()
        } else {
            self.suspended_read_aloud
                .get(&pane_id)
                .map(|stored| &stored.plan)
        }
    }

    /// The chunk one tab's plan is on. This is the tab's own position, not the player's.
    pub(super) fn read_aloud_pane_index(&self, pane_id: PaneId) -> usize {
        read_aloud_row_index(
            (self.read_aloud_pane == Some(pane_id)).then_some(self.read_aloud.index),
            self.suspended_read_aloud
                .get(&pane_id)
                .map(|stored| stored.index),
        )
    }

    /// The transport state one tab's row describes.
    ///
    /// Only the tab that owns the shared player has a real `PlaybackStatus`; every stored plan is
    /// paused and silent by definition. A tab with no plan is `Idle` (a blank row ready to start).
    pub(super) fn read_aloud_pane_status(&self, pane_id: PaneId) -> PlaybackStatus {
        read_aloud_row_status(
            self.read_aloud_pane == Some(pane_id),
            self.suspended_read_aloud.contains_key(&pane_id),
            self.read_aloud.status,
        )
        .unwrap_or(PlaybackStatus::Idle)
    }

    /// Whether this tab currently owns the shared audio pipeline.
    pub(super) fn read_aloud_pane_is_live(&self, pane_id: PaneId) -> bool {
        self.read_aloud_pane == Some(pane_id) && self.read_aloud.plan.is_some()
    }

    /// The chunk the active tab's row and text highlight are about.
    pub(super) fn read_aloud_active_segment(
        &self,
    ) -> Option<&inkvault_core::speech::SpeechSegment> {
        let pane_id = self.vault.active_pane_id()?;
        let plan = self.read_aloud_pane_plan(pane_id)?;
        plan.segments.get(self.read_aloud_pane_index(pane_id))
    }

    /// What the tab strip should mark on `pane_id`, if anything (ADR-0286).
    ///
    /// `None` is "no plan in this tab"; `Some(false)` is a plan that is silent right now (stored,
    /// `Preparing` or `Paused`); `Some(true)` is this tab owning the player while sound is actually
    /// coming out. The question is about the tab's own plan, never about another tab's.
    pub(super) fn read_aloud_tab_marker(&self, tab_id: TabId) -> Option<bool> {
        let panes = self.vault.panes_of_tab(tab_id)?;
        let mut any = false;
        let mut audible = false;
        for pane in panes {
            if let Some(is_audible) = read_aloud_tab_marker(
                self.read_aloud_pane == Some(pane.id),
                self.read_aloud.status,
                self.read_aloud_is_audible(),
                self.suspended_read_aloud.contains_key(&pane.id),
            ) {
                any = true;
                audible |= is_audible;
            }
        }
        any.then_some(audible)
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
        // The speaker belongs to the tab that owns the shared player, which may not be the tab in
        // front of the reader. Opening that tab's row (rather than the active tab's) is what makes
        // the control take the reader to the voice rather than to whichever note happens to be
        // visible (ADR-0286).
        let owner = self.read_aloud_pane.or(self.vault.active_pane_id());
        self.read_aloud_panel.open(owner);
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
        if let Some((tab_id, pane_id)) = self.vault.pane_showing_file(file_id) {
            if self.vault.active_tab != Some(tab_id) {
                self.activate_tab_flow(tab_id);
            }
            if self.vault.active_pane_id() != Some(pane_id) {
                self.activate_pane_flow(pane_id);
            }
            return;
        }
        let disposition = if self.vault.active_tab.is_some() {
            NavigationDisposition::CurrentTab
        } else {
            NavigationDisposition::NewTab
        };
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
        let Some(pane_id) = self.vault.active_pane_id() else {
            self.show_notice(tr("Open a note before Read Aloud"));
            return;
        };
        self.toggle_read_aloud_for_pane(pane_id, cx);
    }

    /// The OS media transport acts on the plan that owns the shared player.
    ///
    /// Keyboard transport and the on-screen row act on the tab in front of the reader. The media
    /// keys are different: they are the system's controls for whatever sound is audible *now*, so
    /// they must keep working when the reader has switched to another tab (ADR-0286).
    pub(super) fn toggle_read_aloud_live(&mut self, cx: &mut Context<Self>) {
        let Some(pane_id) = self.read_aloud_pane.or(self.vault.active_pane_id()) else {
            self.show_notice(tr("Open a note before Read Aloud"));
            return;
        };
        self.toggle_read_aloud_for_pane(pane_id, cx);
    }

    /// Start, pause, resume or retry one tab's plan.
    ///
    /// The shared player can hold only one plan at a time, so making another tab's plan the source
    /// stores the current one first. That is the *only* interaction between tab plans: switching
    /// tabs never calls this path and therefore never pauses the background audio (ADR-0286).
    fn toggle_read_aloud_for_pane(&mut self, pane_id: PaneId, cx: &mut Context<Self>) {
        if self.read_aloud_pane != Some(pane_id) {
            if self.suspended_read_aloud.contains_key(&pane_id) {
                // Pause the current source before giving the player to this tab's stored plan. The
                // restore is paused and silent; the arms below then either resume it or leave it
                // paused, depending on the transport gesture.
                self.suspend_active_read_aloud();
                self.restore_suspended_read_aloud(pane_id);
            } else if self.read_aloud.plan.is_some() {
                // This tab has no stored plan, but another tab may be audible. Pressing Play here
                // means "speak this tab", so the other plan is stored before a new one starts.
                self.suspend_active_read_aloud();
            }
        }
        if self.read_aloud_pane != Some(pane_id) {
            self.start_read_aloud_for_pane(pane_id, cx);
            cx.notify();
            return;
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
                self.start_read_aloud_for_pane(pane_id, cx);
            }
        }
        cx.notify();
    }

    /// Build a new speech plan for `pane_id` and make it the shared player's source.
    fn start_read_aloud_for_pane(&mut self, pane_id: PaneId, _cx: &mut Context<Self>) -> bool {
        let Some(document_id) = self.document_for_pane(pane_id) else {
            self.show_notice(tr("Open a note before Read Aloud"));
            return false;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            return false;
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
            return false;
        }
        let backend = match self.read_aloud_backend_from_settings() {
            Ok(backend) => backend,
            Err(error) => {
                self.show_notice(error);
                return false;
            }
        };
        if let SpeechBackend::Plugin(plugin_backend) = &backend
            && let Some(key) = plugin_backend.approval_key()
            && !self.app.settings.read_aloud.approved_origins.contains(&key)
        {
            self.pending_tts_consent = Some(PendingTtsConsent {
                backend: (**plugin_backend).clone(),
                action: PendingTtsAction::Playback { plan, pane_id },
            });
            self.read_aloud_panel.open(Some(pane_id));
            self.show_notice(
                tr("Read Aloud needs permission to send the current speech segments to the selected provider"),
            );
            return false;
        }
        if !self.start_read_aloud_plan(pane_id, plan, backend) {
            self.show_notice(tr("No readable text at the caret"));
            return false;
        }
        true
    }

    /// The document a tab is showing, resolved from the tab rather than from `active_document`.
    ///
    /// The two agree whenever the row is on screen, but the player's source of truth is the tab: a
    /// plan must be built for the tab it belongs to, not for whichever tab happens to be active at
    /// the instant the consent overlay is answered (ADR-0286).
    pub(super) fn document_for_pane(&self, pane_id: PaneId) -> Option<DocumentId> {
        self.vault
            .pane_by_id(pane_id)
            .and_then(|pane| pane.current_file)
            .and_then(|file_id| self.vault.file_to_document.get(&file_id).copied())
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
        let Some(pane_id) = self.vault.active_pane_id() else {
            return;
        };
        if self.read_aloud_pane != Some(pane_id) {
            if let Some(stored) = self.suspended_read_aloud.get_mut(&pane_id)
                && segment_index < stored.plan.segments.len()
            {
                stored.index = segment_index;
                cx.notify();
            }
            return;
        }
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
        let Some(pane_id) = self.vault.active_pane_id() else {
            return;
        };
        self.move_read_aloud_for_pane(pane_id, delta, paragraph, cx);
    }

    /// Move the source plan the shared player is actually speaking, for the OS media keys.
    pub(super) fn move_read_aloud_live(
        &mut self,
        delta: isize,
        paragraph: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(pane_id) = self.read_aloud_pane else {
            return;
        };
        self.move_read_aloud_for_pane(pane_id, delta, paragraph, cx);
    }

    fn move_read_aloud_for_pane(
        &mut self,
        pane_id: PaneId,
        delta: isize,
        paragraph: bool,
        cx: &mut Context<Self>,
    ) {
        let target_index = {
            let Some(plan) = self.read_aloud_pane_plan(pane_id) else {
                return;
            };
            let Some(current) = plan.segments.get(self.read_aloud_pane_index(pane_id)) else {
                return;
            };
            if paragraph {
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
                    self.read_aloud_pane_index(pane_id)
                        .saturating_add_signed(delta)
                        .min(plan.segments.len().saturating_sub(1))
                })
            }
        };
        let Some(target_index) = target_index else {
            return;
        };
        if self.read_aloud_pane == Some(pane_id) {
            self.seek_read_aloud_to(target_index, cx);
        } else if let Some(stored) = self.suspended_read_aloud.get_mut(&pane_id)
            && target_index < stored.plan.segments.len()
        {
            stored.index = target_index;
            cx.notify();
        }
    }

    pub(super) fn stop_read_aloud(&mut self, cx: &mut Context<Self>) {
        self.stop_read_aloud_state();
        cx.notify();
    }

    /// Stop the shared player without asking for a repaint; used where the caller already does.
    fn stop_read_aloud_state(&mut self) {
        self.pending_read_aloud_document_change = None;
        self.read_aloud_accepted_stale_revision = None;
        self.read_aloud.stop();
        self.read_aloud_worker.stop();
        self.read_aloud_pane = None;
        self.reset_read_aloud_clock();
    }

    /// Stop or remove only the tab in front of the reader.
    ///
    /// A stored plan is simply forgotten; if this tab owns the shared player its audio stops. A plan
    /// in another tab is never touched, which is what makes the keyboard's Stop per-tab (ADR-0286).
    fn stop_read_aloud_for_active_pane(&mut self, cx: &mut Context<Self>) {
        let Some(pane_id) = self.vault.active_pane_id() else {
            return;
        };
        self.suspended_read_aloud.remove(&pane_id);
        if self.read_aloud_pane == Some(pane_id) {
            self.stop_read_aloud_state();
        }
        cx.notify();
    }

    /// Move the shared player's plan into its tab's store, stopping its audio.
    ///
    /// Returns whether a live plan was stored. `Idle`, `Finished` and `Error` sessions have no queue
    /// worth keeping, so they are dropped instead of appearing as a plan the reader could resume.
    /// The key is the tab, not the document: two tabs may show the same note and must keep two
    /// independent plans (ADR-0286).
    fn suspend_active_read_aloud(&mut self) -> bool {
        let Some(pane_id) = self.read_aloud_pane.take() else {
            return false;
        };
        if self.read_aloud.plan.is_none() {
            return false;
        }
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
            .insert(pane_id, SuspendedReadAloudPlan { plan, index });
        true
    }

    /// Put one tab's stored plan back in the shared slot, paused.
    fn restore_suspended_read_aloud(&mut self, pane_id: PaneId) -> bool {
        let Some(suspended) = self.suspended_read_aloud.remove(&pane_id) else {
            return false;
        };
        let restored = self.read_aloud.restore(suspended.plan, suspended.index);
        if restored {
            self.pending_read_aloud_document_change = None;
            self.read_aloud_accepted_stale_revision = None;
            self.read_aloud_pane = Some(pane_id);
        }
        restored
    }

    /// Whether the tab in front of the reader has a Read Aloud plan, live or stored.
    pub(super) fn read_aloud_plan_for_document(&self, document_id: DocumentId) -> bool {
        let Some(pane_id) = self.vault.active_pane_id() else {
            return false;
        };
        if self.read_aloud_pane == Some(pane_id) {
            return self
                .read_aloud
                .plan
                .as_ref()
                .is_some_and(|plan| plan.document_id == document_id);
        }
        self.suspended_read_aloud
            .get(&pane_id)
            .is_some_and(|stored| stored.plan.document_id == document_id)
    }

    /// Documents a stored or active plan still speaks for. Their tabs are still open.
    pub(super) fn read_aloud_pinned_documents(&self) -> HashSet<DocumentId> {
        let mut pinned = self
            .suspended_read_aloud
            .values()
            .map(|stored| stored.plan.document_id)
            .collect::<HashSet<_>>();
        if self.read_aloud_session_active()
            && let Some(plan) = self.read_aloud.plan.as_ref()
        {
            pinned.insert(plan.document_id);
        }
        pinned
    }

    /// Forget plans and rows whose tab or document the vault has closed.
    ///
    /// This replaces the old "sync the player to the active tab" pass. A tab switch must not change
    /// the shared player's source, so this function deliberately has no notion of the active tab: it
    /// only drops state that can no longer be reached (ADR-0286).
    pub(super) fn prune_read_aloud_panes(&mut self) -> bool {
        let panes = self
            .vault
            .tabs
            .iter()
            .flat_map(|tab| tab.panes.iter().map(|pane| pane.id))
            .collect::<HashSet<_>>();
        let documents = &self.vault.documents;
        let mut changed = self
            .read_aloud_panel
            .retain_panes(|pane_id| panes.contains(&pane_id));
        let before = self.suspended_read_aloud.len();
        self.suspended_read_aloud.retain(|pane_id, stored| {
            panes.contains(pane_id) && documents.contains_key(&stored.plan.document_id)
        });
        changed |= self.suspended_read_aloud.len() != before;
        if let Some(pane_id) = self.read_aloud_pane
            && (!panes.contains(&pane_id)
                || self
                    .read_aloud
                    .plan
                    .as_ref()
                    .is_some_and(|plan| !documents.contains_key(&plan.document_id)))
        {
            self.stop_read_aloud_state();
            changed = true;
        }
        if self.vault.active_pane_id() != self.read_aloud_pane && self.read_aloud_offset.is_some() {
            self.read_aloud_offset = None;
            changed = true;
        }
        changed
    }

    /// Forget one tab's row and plan when that tab closes.
    pub(super) fn forget_read_aloud_pane(&mut self, pane_id: PaneId) {
        self.read_aloud_panel.forget(pane_id);
        self.suspended_read_aloud.remove(&pane_id);
        if self.read_aloud_pane == Some(pane_id) {
            self.stop_read_aloud_state();
        }
    }

    /// Forget one tab's plan, stopping it if it owns the shared player.
    fn drop_read_aloud_for_pane(&mut self, pane_id: PaneId, cx: &mut Context<Self>) {
        self.suspended_read_aloud.remove(&pane_id);
        if self.read_aloud_pane == Some(pane_id) {
            self.stop_read_aloud_state();
        }
        cx.notify();
    }

    /// Answer the guard's "change file" button: remove the tab note's plan, then navigate.
    pub(super) fn confirm_read_aloud_file_change(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_read_aloud_navigation.take() else {
            return;
        };
        if let Some(pane_id) = self.vault.active_pane_id() {
            self.drop_read_aloud_for_pane(pane_id, cx);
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
        let Some(pane_id) = self.read_aloud_pane else {
            self.stop_read_aloud(cx);
            return;
        };
        let backend = self.read_aloud_backend.clone();
        self.read_aloud.stop();
        self.read_aloud_worker.stop();
        self.reset_read_aloud_clock();
        self.read_aloud_accepted_stale_revision = None;
        if self.start_read_aloud_plan(pane_id, plan, backend) {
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
            self.vault
                .active_pane_id()
                .and_then(|pane_id| self.read_aloud_pane_plan(pane_id))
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
        // The keyboard stops the plan of the tab in front of the reader, not a background tab's
        // plan. The shared player stops only when that tab is the one that owns it (ADR-0286).
        self.stop_read_aloud_for_active_pane(cx);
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

    /// Whether the row is showing for the tab in front of the reader.
    ///
    /// The panel is per tab: opening it in one tab never shows it in another. Focus mode hides all
    /// rows temporarily without changing which tabs have one (ADR-0286).
    pub(super) fn read_aloud_panel_visible(&self) -> bool {
        self.read_aloud_panel_visible_for(self.vault.active_pane_id())
    }

    /// Whether the row is open for one specific pane (iteration 123, item 9).
    pub(super) fn read_aloud_panel_visible_for(&self, pane_id: Option<PaneId>) -> bool {
        self.read_aloud_panel.visible(pane_id)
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
        self.render_read_aloud_player_for(self.vault.active_pane_id(), window, cx)
    }

    /// The Read Aloud player row for one pane (iteration 123, item 9): a split pane shows its own
    /// row only when that pane has a plan, at that pane's width.
    pub(super) fn render_read_aloud_player_for(
        &self,
        pane_id: Option<PaneId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        if !self.read_aloud_panel_visible_for(pane_id) {
            return div().into_any_element();
        }
        let provider_name = self
            .read_aloud_backend_from_settings()
            .unwrap_or(SpeechBackend::System)
            .display_name()
            .to_owned();
        // The row is a view of the active tab's plan. It is deliberately not the shared player's
        // state: the player may be speaking another tab while this tab keeps its own paused plan
        // and its own chunk position (ADR-0286).
        let row_plan = pane_id.and_then(|pane_id| self.read_aloud_pane_plan(pane_id));
        let row_index = pane_id.map_or(0, |pane_id| self.read_aloud_pane_index(pane_id));
        let row_status = pane_id.map_or(PlaybackStatus::Idle, |pane_id| {
            self.read_aloud_pane_status(pane_id)
        });
        let owns_player = pane_id.is_some_and(|pane_id| self.read_aloud_pane_is_live(pane_id));
        let active = !matches!(row_status, PlaybackStatus::Idle | PlaybackStatus::Finished);
        let preparing = owns_player && row_status == PlaybackStatus::Preparing;
        if preparing {
            // The loading glyph is time-derived; ask for the next frame while synthesis is pending
            // so it keeps turning even when no worker event arrives for several seconds.
            window.request_animation_frame();
        }
        let transport_icon = match row_status {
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
        let transport_color = match row_status {
            PlaybackStatus::Playing | PlaybackStatus::Preparing => ACCENT,
            PlaybackStatus::Paused => TEXT_MUTED,
            _ => TEXT,
        };
        let status = self.read_aloud_status_label_for(row_status);
        let count: usize = row_plan.map_or(0, |plan| plan.segments.len());
        let index = row_index.saturating_add(1).min(count.max(1));
        let preview = row_plan
            .and_then(|plan| plan.segments.get(row_index))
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
        let spoken_doc_mismatch =
            row_plan.is_some_and(|plan| self.vault.active_document != Some(plan.document_id));
        // Which note this row is reading (iteration 82, item J). The floating card said it in words
        // and the row must too: the player is tied to one document, and a reader who switched tabs
        // needs to see *whose* audio is still playing before they decide to stop it. The name is
        // read from the plan rather than from the active document, because those are exactly the
        // two that can disagree.
        let spoken_file = row_plan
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
        let bucket_count: usize = count.clamp(1, PLAYER_TIMELINE_BUCKETS);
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
                let contains_current = start <= row_index && row_index < end;
                let target = if contains_current { row_index } else { start };
                let color = if owns_player {
                    self.read_aloud_timeline_bucket_color(start, end)
                } else if contains_current {
                    TEXT_MUTED.into()
                } else {
                    BORDER.into()
                };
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
            buffer_health = buffer_health.child(div().size(rems(5.0 / 16.0)).rounded_full().bg(
                if owns_player {
                    self.read_aloud_buffer_state_color(offset)
                } else {
                    BORDER.into()
                },
            ));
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
            PendingTtsAction::Playback { .. } => "the queued speech chunks for playback",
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
                    tab.and_then(|tab| tab.active_pane())
                        .and_then(|pane| pane.back.last().copied())
                } else {
                    tab.and_then(|tab| tab.active_pane())
                        .and_then(|pane| pane.forward.last().copied())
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

/// The tab strip's speaker, as a rule over one tab's facts.
///
/// Free rather than a method so the rule can be driven without a live window. `owns_player` is the
/// tab whose plan the shared pipeline is currently speaking; `stored` is a tab with a paused plan;
/// neither is a tab with no plan at all. Only the owning tab can ever be accented, and only while
/// sound is actually coming out (ADR-0286).
#[must_use]
pub(super) fn read_aloud_tab_marker(
    owns_player: bool,
    status: PlaybackStatus,
    audible: bool,
    stored: bool,
) -> Option<bool> {
    if owns_player {
        let engaged = !matches!(
            status,
            PlaybackStatus::Idle | PlaybackStatus::Finished | PlaybackStatus::Error
        );
        return engaged.then_some(audible);
    }
    stored.then_some(false)
}

/// The row's transport state, derived only from ownership and whether a stored plan exists.
#[must_use]
pub(super) fn read_aloud_row_status(
    owns_player: bool,
    stored: bool,
    live_status: PlaybackStatus,
) -> Option<PlaybackStatus> {
    if owns_player {
        Some(live_status)
    } else if stored {
        Some(PlaybackStatus::Paused)
    } else {
        None
    }
}

/// The row's chunk position: the owning tab's live index, else the stored index, else zero.
#[must_use]
pub(super) fn read_aloud_row_index(live: Option<usize>, stored: Option<usize>) -> usize {
    live.or(stored).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One tab's plan says one of three things, and never anything about another tab.
    #[test]
    fn the_tab_speaker_marks_stored_plans_grey_and_only_the_audible_one_accented() {
        // The tab that owns the shared player: accented only while sound is actually playing.
        assert_eq!(
            read_aloud_tab_marker(true, PlaybackStatus::Playing, true, false),
            Some(true)
        );
        assert_eq!(
            read_aloud_tab_marker(true, PlaybackStatus::Paused, false, true),
            Some(false)
        );
        assert_eq!(
            read_aloud_tab_marker(true, PlaybackStatus::Preparing, false, false),
            Some(false)
        );
        // A finished/errored/IDLE plan is not a session the tab should still advertise.
        for ended in [
            PlaybackStatus::Idle,
            PlaybackStatus::Finished,
            PlaybackStatus::Error,
        ] {
            assert_eq!(
                read_aloud_tab_marker(true, ended, false, false),
                None,
                "{ended:?} is not a live session"
            );
        }
        // A stored plan in a *different* tab keeps a grey speaker, never an accent.
        assert_eq!(
            read_aloud_tab_marker(false, PlaybackStatus::Playing, true, true),
            Some(false)
        );
        // A tab with no plan says nothing.
        assert_eq!(
            read_aloud_tab_marker(false, PlaybackStatus::Playing, true, false),
            None
        );
    }

    /// Opening the row in one tab must not show it in any other tab (iteration 120 follow-up).
    #[test]
    fn opening_the_read_aloud_row_is_per_tab() {
        let first = PaneId(1);
        let second = PaneId(2);
        let mut panel = ReadAloudPanel::default();
        assert!(!panel.visible(Some(first)), "nothing was opened yet");
        panel.open(Some(first));
        assert!(panel.visible(Some(first)));
        assert!(
            !panel.visible(Some(second)),
            "opening one tab's row showed it in another"
        );
        panel.open(Some(second));
        assert!(panel.visible(Some(first)) && panel.visible(Some(second)));
    }

    /// Closing or minimising one tab's row leaves every other tab's row alone.
    #[test]
    fn closing_the_read_aloud_row_dismisses_only_its_own_tab() {
        let first = PaneId(1);
        let second = PaneId(2);
        let mut panel = ReadAloudPanel::default();
        panel.open(Some(first));
        panel.open(Some(second));

        panel.dismiss(Some(first));
        assert!(
            !panel.visible(Some(first)),
            "the clicked tab keeps its close"
        );
        assert!(panel.visible(Some(second)), "another tab lost its row");

        panel.open(Some(first));
        assert!(panel.visible(Some(first)));
        assert!(panel.visible(Some(second)));
    }

    /// A window with no tab has no editor column to paint a row in.
    #[test]
    fn an_empty_window_has_no_read_aloud_row() {
        let mut panel = ReadAloudPanel::default();
        panel.open(None);
        assert!(!panel.visible(None));
        assert!(panel.open.is_empty());
    }

    /// Editor focus mode hides every row and restores exactly the tabs that had one.
    #[test]
    fn focus_mode_hides_the_rows_without_forgetting_which_tabs_had_them() {
        let first = PaneId(1);
        let second = PaneId(2);
        let mut panel = ReadAloudPanel::default();
        panel.open(Some(first));
        panel.open(Some(second));
        panel.dismiss(Some(second));

        panel.set_focus_hidden(true);
        assert!(panel.focus_hidden());
        assert!(!panel.visible(Some(first)));
        assert!(!panel.visible(Some(second)));

        panel.set_focus_hidden(false);
        assert!(panel.visible(Some(first)), "focus mode forgot an open tab");
        assert!(
            !panel.visible(Some(second)),
            "focus mode resurrected a closed tab"
        );
    }

    /// A closed tab must not leave its row behind for a later tab to reuse its id.
    #[test]
    fn pruned_tabs_lose_their_rows() {
        let kept = PaneId(1);
        let pruned = PaneId(2);
        let mut panel = ReadAloudPanel::default();
        panel.open(Some(kept));
        panel.open(Some(pruned));
        let changed = panel.retain_panes(|pane_id| pane_id == kept);
        assert!(changed);
        assert!(panel.visible(Some(kept)));
        assert!(!panel.visible(Some(pruned)));
        assert!(!panel.retain_panes(|pane_id| pane_id == kept));
    }

    /// The row's own position helpers answer about the requested tab, not the active one.
    #[test]
    fn a_stored_plan_reports_a_paused_blank_row_position() {
        // The pure ownership rule used by `read_aloud_pane_status` / `read_aloud_pane_index`: a tab
        // that does not own the player is paused at its stored index, and a tab with no entry is a
        // blank row at zero.
        assert_eq!(
            read_aloud_row_status(false, true, PlaybackStatus::Playing),
            Some(PlaybackStatus::Paused)
        );
        assert_eq!(
            read_aloud_row_status(false, false, PlaybackStatus::Playing),
            None
        );
        assert_eq!(
            read_aloud_row_status(true, false, PlaybackStatus::Playing),
            Some(PlaybackStatus::Playing)
        );
        assert_eq!(read_aloud_row_index(None, None), 0);
        assert_eq!(read_aloud_row_index(Some(7), None), 7);
        assert_eq!(read_aloud_row_index(None, Some(3)), 3);
    }
    /// Iteration 123, item 9: rows and plans are per pane. In a three-pane tab, opening rows on
    /// two panes shows the player row under exactly those two panes and not under the third.
    #[test]
    fn read_aloud_rows_are_per_pane_not_per_tab() {
        let first = PaneId(1);
        let second = PaneId(2);
        let third = PaneId(3);
        let mut panel = ReadAloudPanel::default();
        panel.open(Some(first));
        panel.open(Some(second));
        assert!(panel.visible(Some(first)));
        assert!(panel.visible(Some(second)));
        assert!(
            !panel.visible(Some(third)),
            "a pane without a plan must not show a player row"
        );
        panel.dismiss(Some(second));
        assert!(panel.visible(Some(first)));
        assert!(!panel.visible(Some(second)));
    }
}
