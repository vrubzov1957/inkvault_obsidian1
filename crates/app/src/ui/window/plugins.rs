//! A feature slice of `impl WorkspaceWindow`, moved out of `window.rs` in iteration 69 (plan phase 3).
//!
//! The methods are moved verbatim. Inherent methods resolve by type, so a method left in
//! `mod.rs` is still callable from here; only what the parent calls back carries `pub(super)`.

use super::*;
use crate::i18n::{tr, tr_args};

impl WorkspaceWindow {
    fn plugin_transform_preflight(&mut self, plugin_id: &str) -> bool {
        if self.plugin_in_flight.is_some() || self.plugin_preview_build_in_flight.is_some() {
            self.show_notice(tr("A plugin transform or preview build is already running"));
            return false;
        }
        if self.pending_transform_preview.is_some() {
            self.show_notice(tr("Apply or cancel the pending plugin preview first"));
            return false;
        }
        if self.plugin_session_blocked.contains(plugin_id) {
            self.show_notice(
                tr("Plugin is blocked for this session after repeated failures; disable and enable it to retry"),
            );
            return false;
        }
        if self.editor_is_read_only() {
            self.show_notice(tr("Plugin transforms are unavailable in read-only mode"));
            return false;
        }
        if self.vault.active_document.is_none() {
            self.show_notice(tr("Open a note before running a document transform"));
            return false;
        }
        true
    }

    pub(super) fn open_plugin_command_picker_or_run(
        &mut self,
        plugin_id: String,
        command_id: String,
        cx: &mut Context<Self>,
    ) {
        if !self.plugin_transform_preflight(&plugin_id) {
            cx.notify();
            return;
        }
        let Some((plugin, _)) = self.plugin_catalog.enabled_command(&plugin_id, &command_id) else {
            self.show_notice(tr("Plugin command is disabled or unavailable"));
            cx.notify();
            return;
        };
        if plugin.manifest.commands.len() <= 1 {
            self.run_plugin_command(plugin_id, command_id, cx);
            return;
        }
        let plugin_name = plugin.manifest.name.clone();
        let commands = plugin
            .manifest
            .commands
            .iter()
            .map(|command| PluginCommandChoice {
                id: command.id.clone(),
                title: command.title.clone(),
            })
            .collect();
        self.plugin_command_picker = Some(PluginCommandPicker {
            plugin_id,
            plugin_name,
            target_file_name: self.active_document_file_name(),
            commands,
        });
        cx.notify();
    }

    pub(super) fn reload_plugin_catalog(&mut self, catalog: PluginCatalog, cx: &mut Context<Self>) {
        let installed_ids = catalog
            .plugins
            .iter()
            .map(|plugin| plugin.manifest.id.clone())
            .collect::<HashSet<_>>();
        self.plugin_fault_counts
            .retain(|plugin_id, _| installed_ids.contains(plugin_id));
        self.plugin_session_blocked
            .retain(|plugin_id| installed_ids.contains(plugin_id));

        // Explicitly disabling then enabling a plugin is the recovery gesture for a
        // session circuit breaker. Only that user action clears repeated-fault state.
        for plugin in &catalog.plugins {
            let was_enabled = self
                .plugin_catalog
                .plugins
                .iter()
                .find(|old| old.manifest.id == plugin.manifest.id)
                .is_some_and(|old| old.enabled);
            if plugin.enabled && !was_enabled {
                self.plugin_fault_counts.remove(&plugin.manifest.id);
                self.plugin_session_blocked.remove(&plugin.manifest.id);
                self.plugin_worker
                    .warm_component(plugin.manifest.id.clone(), plugin.component_path.clone());
            }
        }
        if self.plugin_command_picker.as_ref().is_some_and(|picker| {
            !catalog
                .plugins
                .iter()
                .any(|plugin| plugin.enabled && plugin.manifest.id == picker.plugin_id)
        }) {
            self.plugin_command_picker = None;
        }
        if self
            .pending_transform_preview
            .as_ref()
            .is_some_and(|preview| {
                catalog
                    .enabled_command(
                        &preview.plan.source.plugin_id,
                        &preview.plan.source.command_id,
                    )
                    .is_none()
            })
        {
            self.pending_transform_preview = None;
            self.transform_diff_list.reset(0);
            self.show_notice(tr(
                "Plugin changed while a transform was pending; preview discarded",
            ));
        }
        self.plugin_catalog = catalog;
        if self.read_aloud_backend_from_settings().is_err()
            && self.app.settings.read_aloud.provider != "system"
        {
            if !matches!(
                self.read_aloud.status,
                PlaybackStatus::Idle | PlaybackStatus::Finished
            ) {
                self.stop_read_aloud(cx);
            }
            self.pending_tts_consent = None;
            self.select_read_aloud_provider("", "system");
            self.show_notice(tr(
                "Selected TTS provider is unavailable; Read Aloud returned to System voice",
            ));
        }
        cx.notify();
    }

    pub(super) fn run_plugin_command(
        &mut self,
        plugin_id: String,
        command_id: String,
        cx: &mut Context<Self>,
    ) {
        if !self.plugin_transform_preflight(&plugin_id) {
            return;
        }
        let Some((plugin, command)) = self.plugin_catalog.enabled_command(&plugin_id, &command_id)
        else {
            self.show_notice(tr("Plugin command is disabled or unavailable"));
            return;
        };
        let component_path = plugin.component_path.clone();
        let command_title = command.title.clone();
        let Some(document_id) = self.vault.active_document else {
            return;
        };
        let Some(document) = self.vault.documents.get(&document_id) else {
            self.show_notice(tr("The active document is not loaded yet"));
            return;
        };
        let snapshot = document.snapshot();
        let preferred_line_ending = document.disk.line_ending;
        if snapshot.source.len() > inkvault_plugin_runtime::MAX_INPUT_BYTES {
            self.show_notice(tr(
                "This note is larger than the 8 MiB plugin transform limit",
            ));
            return;
        }
        self.plugin_request_generation = self.plugin_request_generation.wrapping_add(1).max(1);
        let request_id = self.plugin_request_generation;
        let invocation = TransformInvocation {
            request_id,
            plugin_id,
            command_id,
            component_path,
            document_id: snapshot.document_id,
            expected_revision: snapshot.revision,
            source: Arc::<str>::from(snapshot.source),
            preferred_line_ending,
        };
        if self.plugin_worker.try_run(PluginRunRequest { invocation }) {
            self.plugin_in_flight = Some(request_id);
            self.show_notice(tr_args(
                "Running {command}…",
                &[("command", &command_title)],
            ));
        } else {
            self.show_notice(tr("Plugin worker queue is busy; try again"));
        }
        cx.notify();
    }

    pub(super) fn apply_plugin_result(&mut self, result: PluginRunResult, cx: &mut Context<Self>) {
        let PluginRunResult { invocation, result } = result;
        if self.plugin_in_flight != Some(invocation.request_id) {
            return;
        }
        self.plugin_in_flight = None;
        if self
            .plugin_catalog
            .enabled_command(&invocation.plugin_id, &invocation.command_id)
            .is_none()
        {
            self.show_notice(tr(
                "Plugin was disabled or removed before it finished; result discarded",
            ));
            cx.notify();
            return;
        }
        let output = match result {
            Ok(output) => output,
            Err(error) => {
                self.record_plugin_fault(&invocation.plugin_id);
                self.show_notice(tr_args(
                    "Plugin transform failed: {error}",
                    &[("error", &error.to_string())],
                ));
                cx.notify();
                return;
            }
        };
        let plan = match crate::plugins::transform::validate_output(&invocation, output) {
            Ok(plan) => plan,
            Err(error) => {
                self.record_plugin_fault(&invocation.plugin_id);
                self.show_notice(tr_args(
                    "Plugin output rejected: {error}",
                    &[("error", &error.to_string())],
                ));
                cx.notify();
                return;
            }
        };
        self.plugin_fault_counts.remove(&invocation.plugin_id);
        let is_current = self.vault.active_document == Some(plan.document_id)
            && self
                .vault
                .documents
                .get(&plan.document_id)
                .is_some_and(|document| document.editor.revision() == plan.expected_revision);
        if !is_current {
            self.show_notice(tr(
                "Document changed while plugin was running; result is stale",
            ));
            cx.notify();
            return;
        }
        if plan.edits.is_empty() {
            // The guest's summary is free text from the plugin and arrives in the plugin's own
            // language. A notice is host chrome, so it uses the host's message and ignores that
            // summary; otherwise the UI mixed two languages in one sentence (iteration 119, item 1).
            self.show_notice(tr("Plugin transform found no changes"));
            cx.notify();
            return;
        }
        let request_id = invocation.request_id;
        let source = invocation.source.clone();
        let edits = plan.edits.clone();
        self.plugin_preview_build_in_flight = Some(request_id);
        self.show_notice(tr("Preparing complete transform preview…"));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let task = cx.background_executor().spawn(async move {
                let started = Instant::now();
                let diff = crate::plugins::transform::build_preview_diff(source.as_ref(), &edits);
                (diff, started.elapsed())
            });
            let (diff, elapsed) = task.await;
            let _ = this.update(cx, move |workspace, cx| {
                if workspace.plugin_preview_build_in_flight != Some(request_id) {
                    return;
                }
                workspace.plugin_preview_build_in_flight = None;
                let still_enabled = workspace
                    .plugin_catalog
                    .enabled_command(&plan.source.plugin_id, &plan.source.command_id)
                    .is_some();
                let is_current = workspace.vault.active_document == Some(plan.document_id)
                    && workspace
                        .vault
                        .documents
                        .get(&plan.document_id)
                        .is_some_and(|document| document.editor.revision() == plan.expected_revision);
                if !still_enabled || !is_current {
                    workspace.show_notice(
                        tr("Document or plugin changed while the preview was being prepared; result discarded"),
                    );
                    cx.notify();
                    return;
                }
                tracing::debug!(
                    target: "inkvault::plugins",
                    request_id,
                    preview_rows = diff.rows.len(),
                    elapsed_ms = elapsed.as_millis() as u64,
                    "complete transform preview prepared"
                );
                // Seed every unmeasured row with the row's own baseline height. Without the hint the
                // list knows only the overdrawn rows, so the thumb starts near full height and then
                // shrinks and jumps as the reader scrolls new rows into measurement (item 1).
                workspace.transform_diff_list.reset_with_uniform_height(
                    diff.rows.len(),
                    px(TRANSFORM_PREVIEW_ROW_HINT_PX * workspace.app.settings.ui_zoom),
                );
                workspace.pending_transform_preview = Some(PendingTransformPreview {
                    plan,
                    rows: diff.rows,
                });
                workspace.show_notice(tr("Transform preview ready"));
                cx.notify();
            });
        })
        .detach();
    }

    fn record_plugin_fault(&mut self, plugin_id: &str) {
        let count = self
            .plugin_fault_counts
            .entry(plugin_id.to_owned())
            .or_insert(0);
        *count = count.saturating_add(1);
        if *count >= 3 {
            self.plugin_session_blocked.insert(plugin_id.to_owned());
        }
    }

    pub(super) fn cancel_transform_preview(&mut self, cx: &mut Context<Self>) {
        if self.pending_transform_preview.take().is_some() {
            self.transform_diff_list.reset(0);
            self.show_notice(tr("Plugin transform cancelled; note was not changed"));
        }
        cx.notify();
    }

    fn apply_transform_preview(&mut self, cx: &mut Context<Self>) {
        let Some(preview) = self.pending_transform_preview.take() else {
            return;
        };
        self.transform_diff_list.reset(0);
        if self.vault.active_document != Some(preview.plan.document_id) {
            self.show_notice(tr("Active note changed; plugin preview is stale"));
            cx.notify();
            return;
        }
        let document_id = preview.plan.document_id;
        let edits = preview.plan.edits.len();
        // The guest summary stays a diagnostic fact: it is not painted (the notice is host text),
        // but a plugin author reading the log can still see what the guest claimed.
        tracing::debug!(
            target: "inkvault::plugins",
            summary = %preview.plan.summary,
            edits,
            "applying transform plan"
        );
        let result = self.vault.documents.get_mut(&document_id).map(|document| {
            let result = document
                .editor
                .apply_batch_as_transaction(preview.plan.expected_revision, &preview.plan.edits);
            if matches!(result, Ok(Some(_))) {
                document.mark_edited();
            }
            result
        });
        match result {
            Some(Ok(Some(outcome))) => {
                self.platform_edit_applied(document_id, &outcome, cx);
                self.reset_minimap_for_navigation();
                // One host sentence: the count is host data and the wording is translated. The old
                // form pasted the plugin's English summary into a translated frame and added a
                // "one Undo step" tail the reader did not ask for (iteration 119, item 1).
                self.show_notice(crate::i18n::tr_args(
                    "Plugin transform applied · {count} edit(s)",
                    &[("count", &edits.to_string())],
                ));
            }
            Some(Ok(None)) => self.show_notice(tr("Plugin transform produced no source change")),
            Some(Err(error)) => {
                self.show_notice(tr_args(
                    "Plugin preview could not be applied: {error}",
                    &[("error", &error.to_string())],
                ));
            }
            None => self.show_notice(tr("Plugin target document is no longer loaded")),
        }
        cx.notify();
    }

    pub(super) fn render_plugin_command_picker(
        &mut self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(picker) = self.plugin_command_picker.clone() else {
            return div().id("plugin-command-picker-empty");
        };
        let mut commands = div()
            .id("plugin-command-picker-scroll")
            .w_full()
            .flex()
            .flex_col()
            .gap(ui_px(&self.app.settings, 8.0))
            // The list is a scroll viewport with a bound of its own rather than one that only appears
            // above some command count: the reported defect was the second card of a *two*-command
            // plugin running past the dialog, and a count threshold cannot see that. A bound here,
            // plus each card's `flex_none` below, is what keeps every command reachable on a short
            // window -- a fixed height alone would still overflow when the window is smaller than it.
            //
            // `flex_initial` (grow 0, shrink 1, basis auto) plus `min_h(0)` is what makes the bound
            // work. A flex item's default `min-height: auto` refuses to shrink below its content, so
            // the viewport was pushed out of the card and the card's `overflow_hidden` clipped the
            // last command instead of the viewport scrolling -- the reported "bottom item is cut
            // off". Shrinking is allowed, growing is not, so a two-command dialog still hugs its
            // content on a tall window. The cards themselves are `flex_none`, so this viewport is the
            // only child that can give way: a command card is never compressed, and a list that does
            // not fit scrolls as a whole rather than losing the height of its last row.
            //
            // This viewport is the child that pays for anything above it that turns out taller than
            // the dialog was sized for. So the header above must not be able to grow *after* the
            // dialog's height has been decided -- see the description row, whose wrap is the one
            // width-dependent thing in that header, and `ui_px`, which is how the dialog's width is
            // kept in step with the text so the wrap decision does not move with the font size.
            .flex_initial()
            .min_h(ui_px(&self.app.settings, 0.0))
            .max_h(ui_px(&self.app.settings, 400.0))
            .overflow_y_scroll();
        for command in picker.commands {
            let plugin_id = picker.plugin_id.clone();
            let command_id = command.id.clone();
            let element_id = SharedString::from(format!(
                "plugin-command-picker-{}-{}",
                picker.plugin_id, command.id
            ));
            commands = commands.child(
                div()
                    .id(element_id)
                    .w_full()
                    // `flex_none` is the rule, not a nudge: a command card's height *is* its
                    // content, so no cap anywhere above it may take a slice off it. With the default
                    // `flex_shrink: 1` the second card of a two-command plugin was compressed to
                    // 50.5 px against the first card's 68.5 px, which is the "bottom item is cut off"
                    // the user reported twice -- the card was not clipped by the dialog's
                    // `overflow_hidden`, it had *shrunk*. The only child allowed to give way is the
                    // scroll viewport, and only when the window genuinely cannot hold the content.
                    .flex_none()
                    .px(ui_px(&self.app.settings, 12.0))
                    // Two cards have to fit inside the dialog's cap along with the header and the
                    // description; `py_2` is the step that buys the second card its whole height back.
                    .py(ui_px(&self.app.settings, 8.0))
                    .rounded_lg()
                    .border_1()
                    .border_color(BORDER)
                    .bg(BG_CODE)
                    .cursor_pointer()
                    .hover(|style| style.bg(BG_HOVER).border_color(ACCENT))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.plugin_command_picker = None;
                        this.run_plugin_command(plugin_id.clone(), command_id.clone(), cx);
                    }))
                    .flex()
                    .flex_col()
                    .gap(ui_px(&self.app.settings, 4.0))
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 12.0))
                            .text_color(TEXT_CHROME)
                            .child(command.title),
                    )
                    .child(
                        div()
                            .text_size(ui_text_px(&self.app.settings, 9.5))
                            .text_color(TEXT_MUTED)
                            .child(command.id),
                    ),
            );
        }

        div()
            .id("plugin-command-picker")
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            // No fill behind the dialog. A scrim that greys the whole editor hides the note the
            // dialog is asking about, and the choice it offers is a choice about that note. The
            // dialog reads as a window over the editor from its own border and shadow. The overlay
            // still blocks the pointer, which is the part of a modal the user acts on.
            .occlude()
            // The dialog's margin lives on the overlay rather than on the dialog as `mx`/`my`,
            // because the percentage `max_h` below resolves against *this* box. Padding here is what
            // makes that bound "the window less this margin" instead of a fraction of the window
            // that leaves a slice of it unused.
            .p(ui_px(&self.app.settings, 12.0))
            .flex()
            .justify_center()
            .items_center()
            .child(
                div()
                    .w_full()
                    .max_w(ui_px(&self.app.settings, 560.0))
                    // The whole overlay, i.e. the window less one margin. A fixed fraction of the
                    // window was the defect: at 0.85 the dialog came out a few pixels shorter than
                    // its own header plus two command cards, and the last card was clipped. This
                    // bound is as tall as the content whenever the window can hold it, and the
                    // viewport below scrolls when it cannot.
                    .max_h(relative(1.0))
                    .rounded_xl()
                    .overflow_hidden()
                    .bg(BG_ROOT)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .occlude()
                    // The dialog's own chrome is written in `ui_px`, i.e. in the same unit as the text it
                    // holds. It used to be `p_4`/`gap_3`/`py_2`, i.e. rems, and the window's rem size is
                    // `BASE_REM_SIZE * ui_zoom` -- so the box scaled with the zoom alone while the text
                    // inside it scaled with the zoom *and* `ui_font_size / 13`. Every earlier attempt to
                    // fit two command cards tuned one of those constants against a hand-computed budget:
                    // "at `p_5`/`gap_4`/`py_3` the header, the description and the two cards needed
                    // 258 px inside a 240.5 px content box ... `p_4` + `gap_3` + a card's `py_2` reclaim
                    // 32 px, which puts the content at 234 px -- inside the 248.5 px box the tighter
                    // padding leaves, with 14.5 px of headroom". That arithmetic was correct and it was
                    // the defect: it silently assumed `ui_font_size = 13`, the only setting at which the
                    // constants it tuned are in the text's unit. At the reader's 15 the description is
                    // 1.1538x wider, no longer fits the box the Cancel button leaves it, wraps, and the
                    // wrapped line is taken out of the command list -- which then scrolls and cuts the
                    // last card. Scaling the chrome with the text is what removes the assumption rather
                    // than moving it.
                    .p(ui_px(&self.app.settings, 16.0))
                    .flex()
                    .flex_col()
                    .gap(ui_px(&self.app.settings, 12.0))
                    .child(
                        div()
                            .w_full()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(ui_px(&self.app.settings, 12.0))
                            .child(
                                div()
                                    .min_w(ui_px(&self.app.settings, 0.0))
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(ui_px(&self.app.settings, 4.0))
                                    .child(
                                        div()
                                            .text_size(ui_text_px(&self.app.settings, 14.0))
                                            .text_color(TEXT_CHROME)
                                            .child(tr_args(
                                                "Run {plugin}",
                                                &[("plugin", &picker.plugin_name)],
                                            )),
                                    )
                                    .when_some(picker.target_file_name.clone(), |header, name| {
                                        header.child(
                                            div()
                                                .min_w(rems(0.0 / 16.0))
                                                .flex()
                                                .items_center()
                                                .gap(ui_px(&self.app.settings, 8.0))
                                                .child(
                                                    div()
                                                        .flex_none()
                                                        .text_size(ui_text_px(
                                                            &self.app.settings,
                                                            10.0,
                                                        ))
                                                        .text_color(TEXT_MUTED)
                                                        .child(tr("Target")),
                                                )
                                                .child(
                                                    div()
                                                        .min_w(rems(0.0 / 16.0))
                                                        .overflow_hidden()
                                                        .whitespace_nowrap()
                                                        .text_size(ui_text_px(
                                                            &self.app.settings,
                                                            11.5,
                                                        ))
                                                        .text_color(TEXT)
                                                        .child(name),
                                                ),
                                        )
                                    })
                                    .child(
                                        // One line, always (iteration 98, item 5). The hint used to be
                                        // a 92-character English sentence, and the running head, the two
                                        // command cards and this line are laid out in one column whose
                                        // height is then taken out of the scrollable list below — so a
                                        // wrapped hint pushed the last card out of reach and the reader
                                        // had to scroll to find a button. The sentence is now short
                                        // enough to fit any locale on one line (the i18n audit refuses a
                                        // longer translation), and `whitespace_nowrap` makes that a
                                        // promise rather than a hope: the line cannot wrap whatever the
                                        // text system reports.
                                        div()
                                            .min_w(rems(0.0 / 16.0))
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_size(ui_text_px(&self.app.settings, 10.0))
                                            .text_color(TEXT_MUTED)
                                            .child(
                                                tr("Choose a command. The note changes only after you review and press Apply."),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("plugin-command-picker-cancel")
                                    .px(ui_px(&self.app.settings, 12.0))
                                    .py(ui_px(&self.app.settings, 8.0))
                                    .rounded_md()
                                    .border_1()
                                    .border_color(BORDER)
                                    .cursor_pointer()
                                    .hover(|style| style.bg(BG_HOVER))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.plugin_command_picker = None;
                                        cx.notify();
                                    }))
                                    .child(tr("Cancel")),
                            ),
                    )
                    .child(commands),
            )
    }

    pub(super) fn render_transform_preview(
        &mut self,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(preview) = self.pending_transform_preview.as_ref() else {
            return div().id("plugin-transform-preview-empty");
        };
        // Host chrome uses the host language: the guest summary is a plugin's free text and is not
        // translated. The source line under it still names the plugin, command and edit count.
        let summary = tr("Plugin transform preview").to_owned();
        let rows = preview.rows.clone();
        let preview_font_family = self.app.settings.editor_font_family.clone();
        let preview_font_size = ui_text_px(&self.app.settings, 10.5);
        let diff = list(
            self.transform_diff_list.clone(),
            move |index, _window, _cx| {
                // One aligned row, not two independent line vectors read at the same index: a row
                // whose `before` is `None` is an insertion and draws an empty left cell.
                let row = rows.get(index);
                let before = row.and_then(|row| row.before.as_ref());
                let after = row.and_then(|row| row.after.as_ref());

                let before_highlights = before
                    .into_iter()
                    .flat_map(|line| line.highlights.iter().cloned())
                    .map(|range| {
                        (
                            range,
                            HighlightStyle {
                                color: Some(Hsla::from(TEXT)),
                                background_color: Some(Hsla::from(ERROR.with_alpha(0.28))),
                                ..Default::default()
                            },
                        )
                    })
                    .collect::<Vec<_>>();
                let before_text =
                    StyledText::new(before.map_or_else(String::new, |line| line.text.clone()))
                        .with_highlights(before_highlights);
                let before_changed = before.is_some_and(|line| line.changed);
                let before_cell = div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .min_h(rems(17.0 / 16.0))
                    .border_r_1()
                    .border_color(BORDER)
                    .flex()
                    .items_start()
                    .when(before_changed, |row| row.bg(ERROR.with_alpha(0.11)))
                    .child(
                        div()
                            .w(rems(18.0 / 16.0))
                            .flex_none()
                            .text_center()
                            .text_color(ERROR)
                            .child(if before_changed { "−" } else { "" }),
                    )
                    .child(div().flex_1().min_w(rems(0.0 / 16.0)).child(before_text));

                let after_highlights = after
                    .into_iter()
                    .flat_map(|line| line.highlights.iter().cloned())
                    .map(|range| {
                        (
                            range,
                            HighlightStyle {
                                color: Some(Hsla::from(TEXT)),
                                background_color: Some(Hsla::from(SUCCESS.with_alpha(0.28))),
                                ..Default::default()
                            },
                        )
                    })
                    .collect::<Vec<_>>();
                let after_text =
                    StyledText::new(after.map_or_else(String::new, |line| line.text.clone()))
                        .with_highlights(after_highlights);
                let after_changed = after.is_some_and(|line| line.changed);
                let after_cell = div()
                    .flex_1()
                    .min_w(rems(0.0 / 16.0))
                    .min_h(rems(17.0 / 16.0))
                    .flex()
                    .items_start()
                    .when(after_changed, |row| row.bg(SUCCESS.with_alpha(0.11)))
                    .child(
                        div()
                            .w(rems(18.0 / 16.0))
                            .flex_none()
                            .text_center()
                            .text_color(SUCCESS)
                            .child(if after_changed { "+" } else { "" }),
                    )
                    .child(div().flex_1().min_w(rems(0.0 / 16.0)).child(after_text));

                div()
                    .w_full()
                    .flex()
                    .items_start()
                    .child(before_cell)
                    .child(after_cell)
                    .into_any_element()
            },
        )
        .w_full()
        .h_full()
        .p_3()
        .text_size(preview_font_size)
        .line_height(rems(1.0))
        .font_family(preview_font_family);
        let source_label = format!(
            "{} · {} · {} edit{}",
            preview.plan.source.plugin_id,
            preview.plan.source.command_id,
            preview.plan.edits.len(),
            if preview.plan.edits.len() == 1 {
                ""
            } else {
                "s"
            }
        );
        let warnings = preview
            .plan
            .warnings
            .iter()
            .take(4)
            .map(|warning| format!("{}: {}", warning.code, warning.message))
            .collect::<Vec<_>>()
            .join(" · ");
        // The preview's complete-file diff scrolls through a virtual list, which has no bar of its
        // own. It uses the app's shared scrollbar so the thumb geometry, the drag and the track
        // press behave exactly like the editor's and the Git panel's (iteration 117, item 3).
        let diff_scrollbar = self.render_scrollbar(ScrollbarKind::TransformDiff, cx);

        div()
            .id("plugin-transform-preview")
            .absolute()
            .top(rems(0.0 / 16.0))
            .right(rems(0.0 / 16.0))
            .bottom(rems(0.0 / 16.0))
            .left(rems(0.0 / 16.0))
            .bg(gpui::rgba(0x00000088))
            .occlude()
            .flex()
            .justify_center()
            .items_center()
            .child(
                div()
                    .w_full()
                    .h_full()
                    .max_w(rems(1050.0 / 16.0))
                    .max_h(rems(760.0 / 16.0))
                    .mx(px(34.0))
                    .my(px(32.0))
                    .rounded_xl()
                    .overflow_hidden()
                    .bg(BG_ROOT)
                    .border_1()
                    .border_color(BORDER)
                    .shadow_lg()
                    .occlude()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex_none()
                            .px_5()
                            .py_4()
                            .border_b_1()
                            .border_color(BORDER)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_4()
                            .child(
                                div()
                                    .min_w(rems(0.0 / 16.0))
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(ui_text_px(&self.app.settings, 14.0))
                                            .text_color(TEXT_CHROME)
                                            .child(summary),
                                    )
                                    .child(
                                        div()
                                            .text_size(ui_text_px(&self.app.settings, 10.0))
                                            .text_color(TEXT_MUTED)
                                            .child(source_label),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id("plugin-transform-cancel")
                                            .px_3()
                                            .py_2()
                                            .rounded_md()
                                            .border_1()
                                            .border_color(BORDER)
                                            .cursor_pointer()
                                            .hover(|style| style.bg(BG_HOVER))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.cancel_transform_preview(cx)
                                            }))
                                            .child(tr("Cancel")),
                                    )
                                    .child(
                                        div()
                                            .id("plugin-transform-apply")
                                            .px_3()
                                            .py_2()
                                            .rounded_md()
                                            .bg(ACCENT)
                                            .text_color(BG_ROOT)
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.apply_transform_preview(cx)
                                            }))
                                            .child(tr("Apply")),
                                    ),
                            ),
                    )
                    .when(!warnings.is_empty(), |panel| {
                        panel.child(
                            div()
                                .flex_none()
                                .px_5()
                                .py_2()
                                .border_b_1()
                                .border_color(BORDER)
                                .text_size(ui_text_px(&self.app.settings, 10.0))
                                .text_color(WARNING)
                                .child(warnings),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_h(rems(0.0 / 16.0))
                            .p_4()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex_none()
                                    .w_full()
                                    .flex()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(rems(0.0 / 16.0))
                                            .text_size(ui_text_px(&self.app.settings, 10.0))
                                            .text_color(TEXT_MUTED)
                                            .child(tr("BEFORE")),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(rems(0.0 / 16.0))
                                            .pl_3()
                                            .text_size(ui_text_px(&self.app.settings, 10.0))
                                            .text_color(TEXT_MUTED)
                                            .child(tr("AFTER")),
                                    ),
                            )
                            .child(
                                div()
                                    .id("plugin-transform-diff-scroll")
                                    .relative()
                                    .flex_1()
                                    .min_h(rems(0.0 / 16.0))
                                    .overflow_hidden()
                                    .rounded_lg()
                                    .bg(BG_CODE)
                                    .child(diff)
                                    .child(diff_scrollbar),
                            ),
                    ),
            )
    }
}
