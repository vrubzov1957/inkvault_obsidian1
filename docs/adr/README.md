# Architecture Decision Records

Changes to the architectural rules in the implementation handbook require an ADR before implementation. Accepted bootstrap ADRs are listed here.

- [ADR-0001: Non-authoritative `.inkvault` vault metadata](0001-vault-metadata-folder.md)
- [ADR-0002: Navigation-flow tabs with per-tab history](0002-navigation-flow-tabs.md)
- [ADR-0003: Rem-based application zoom](0003-rem-based-application-zoom.md)
- [ADR-0004: Cmd/Ctrl+P becomes a sectioned Spotlight over commands, paths, and indexed content](0004-spotlight-unifies-quick-open-sources.md)

- [ADR-0005: Inline Live Preview reveals inline constructs by exact source range](0005-inline-live-preview-reveals-by-source-range.md)
- [ADR-0006: Experimental local DocumentTransform plugin runtime](0006-experimental-document-transform-plugin-runtime.md)
- [ADR-0007: Transient workspace block focus mode](0007-transient-workspace-block-focus-mode.md)
- [ADR-0008: Vault UI decorations live outside the vault](0008-vault-ui-decorations-live-outside-the-vault.md)
- [ADR-0009: App-owned native JSON color theme registry](0009-native-json-color-theme-registry.md)
- [ADR-0010: Managed external-file workspace for system-opened text files](0010-managed-external-file-workspace.md)
- [ADR-0011: Inter/JetBrains Mono are bundled defaults; PT families are system-optional](0011-default-inter-jetbrains-system-optional-pt.md)
- [ADR-0012: Top command bar with optional navigation-flow tab strip](0012-top-command-bar-optional-tab-strip.md)
- [ADR-0013: Restore bundled PT defaults and keep Inter/JetBrains as built-in alternatives](0013-restore-bundled-pt-defaults-and-editor-presets.md)
- [ADR-0014: Vault-local presentation/language/order; OS window state remains system-local](0014-vault-local-presentation-language-order-and-system-window-state.md)
- [ADR-0015: Opt-in multi-window vaults; ordinary switching stays in-window](0015-opt-in-multi-window-vaults.md)
- [ADR-0016: P2A uses bounded per-plugin execution lanes](0016-p2a-per-plugin-execution-lanes.md)
- [ADR-0017: Persistent search publishes immediate navigation candidates before FTS](0017-progressive-global-search-publication.md)
- [ADR-0018: Host-owned Read Aloud and viewport paint batching](0018-host-owned-read-aloud-and-viewport-paint-batching.md)
- [ADR-0019: Host-owned Read Aloud with bounded WASM providers](0019-read-aloud-wasm-provider-boundary.md)
- [ADR-0020: Activate bounded TTS provider transport and host-owned Read Aloud UI](0020-bounded-tts-provider-transport-and-host-ui.md)
- [ADR-0021: Adaptive Read Aloud buffering, background recording and bounded plugin visuals](0021-adaptive-read-aloud-recording-and-plugin-visuals.md)
- [ADR-0022: Content-addressed minimap atlas and bounded editor scroll hot path](0022-content-addressed-minimap-atlas-and-scroll-hot-path.md)
- [ADR-0023: Playback-ready TTS preparation and Iteration-32 editor/search corrections](0023-playback-ready-tts-and-iteration-32-editor-corrections.md)
- [ADR-0024: Iteration-33 platform boundaries and observability](0024-iteration-33-platform-boundaries-and-observability.md)
- [ADR-0025: Iteration-34 sidebar files, Git changes and playback-seam diagnostics](0025-iteration-34-sidebar-files-git-and-playback-seams.md)
- [ADR-0026: Iteration-35 profiled UI and Read Aloud boundary observability](0026-iteration-35-profiled-ui-and-read-aloud-boundary-observability.md)
- [ADR-0027: Iteration-36 continuity, search commit visibility and workspace chrome](0027-iteration-36-continuity-search-and-workspace-chrome.md)

- [ADR-0028: Iteration 37 TTS continuity, file hover and active-file state](0028-iteration-37-tts-continuity-file-hover-and-active-file.md)
- [ADR-0029: Iteration 38 editor input, macOS spellcheck and minimap gesture ownership](0029-iteration-38-editor-input-spellcheck-and-minimap-gesture.md)
- [ADR-0030: Iteration 39 editor scroll, minimap, platform spellcheck and search consistency](0030-iteration-39-editor-scroll-minimap-spellcheck-search-consistency.md)
- [ADR-0031: Iteration 40 stable scroll ownership, index health and system-language input](0031-iteration-40-stable-scroll-index-health-and-system-language-input.md)
- [ADR-0032: Iteration 41 search, editor geometry and runtime coherence](0032-iteration-41-search-editor-geometry-and-runtime-coherence.md)
- [ADR-0033: Iteration 42 Read Aloud instruction and VoxCPM continuity](0033-iteration-42-read-aloud-instruction-and-voxcpm-continuity.md)
- [ADR-0034: Iteration 43 priority-aware Read Aloud recovery and bounded session buffer](0034-iteration-43-read-aloud-priority-retry-and-session-buffer.md)
- [ADR-0035: Iteration 44 provider-aware Read Aloud admission and edit continuity](0035-iteration-44-provider-aware-read-aloud-and-edit-continuity.md)
- [ADR-0036: Iteration 45 TTS input, liveness and reviewed OmniVoice ownership](0036-iteration-45-tts-input-liveness-and-reviewed-omnivoice.md)
- [ADR-0037: Iteration 46 TTS transport liveness and render control](0037-iteration-46-tts-transport-liveness-and-render-control.md)
- [ADR-0038: In-process rich clipboard paste with a literal escape hatch](0038-in-process-rich-clipboard-paste.md)
- [ADR-0039: Iteration 47 scroll geometry, drag-selection autoscroll, Read Aloud highlight continuity and the sidebar resize dead zone](0039-iteration-47-scroll-geometry-drag-autoscroll-and-resize-dead-zone.md)
- [ADR-0040: Host-owned spoken-text preparation, and one sentence-final authority](0040-host-owned-spoken-text-preparation.md)
- [ADR-0041: Iteration 48 in-note Find & Replace, a virtualized sidebar result list, editor-scoped zoom, reload identity and the published Markdown rule set](0041-iteration-48-find-replace-virtualized-search-and-markdown-rule-set.md)
- [ADR-0042: Iteration 49 find-bar viewport ownership, a git-shaped cleanup diff, the separator command, launchable links, search progress and preview, and editor-only zoom and scroll](0042-iteration-49-find-viewport-ownership-git-shaped-cleanup-diff-and-search-preview.md)
- [ADR-0043: Iteration 50 host-owned OS media session, tab locking with a right-click menu, and spelling corrections in the editor context menu](0043-iteration-50-system-media-session-tab-locking-and-context-menu-spelling.md)
- [ADR-0044: Iteration 51 caret-scrolled inline title, scrollbar-locked minimap drift, Read Aloud panel memory across editor fullscreen, the `.md` system association with external-open routing, and the heuristic "line being spoken" highlight](0044-iteration-51-inline-title-scroll-minimap-drift-md-association-and-spoken-line.md)
- [ADR-0045: Iteration 52 a single-visual-row "line being spoken" band, an explicit in-chunk position clock, a state-named tab lock row, and the Obsidian-style right pane with an outline mode](0045-iteration-52-spoken-line-band-in-chunk-clock-and-right-pane.md)
- [ADR-0046: Iteration 52 corrections — the spoken band composites over the chunk and spans only the row's text, a drained player is not a finished chunk, and the pane toggle moves left of fullscreen](0046-iteration-52-corrections-spoken-band-over-the-chunk-and-drained-player.md)
- [ADR-0047: Iteration 53 a pause takes the player away, the in-chunk estimate counts spoken characters, and the band is bounded by the wrap boundaries of the row](0047-iteration-53-pause-takes-the-player-spoken-projection-and-row-band-extent.md)
- [ADR-0048: Iteration 53 corrections — a resume plays the paused position, and the band covers the row the character is painted on](0048-iteration-53-corrections-resume-at-position-and-the-row-the-band-covers.md)
- [ADR-0049: Iteration 53 third pass — an MPEG audio stream is cut at a frame boundary, so a pause survives on the provider this build is configured against](0049-iteration-53-third-pass-an-mpeg-audio-stream-is-cut-at-a-frame-boundary.md)
- [ADR-0050: Iteration 54 — a query edit highlights without moving the viewport, the steppers stop at the ends, the bar has two widths, and a regex replacement expands its captures](0050-iteration-54-find-bar-navigation-width-and-regex-replacement.md)
- [ADR-0051: Iteration 54 correction — the tab-lock row names the state in both halves](0051-iteration-54-correction-the-tab-lock-row-names-the-state-in-both-halves.md)
- [ADR-0052: Iteration 54 second pass — the find bar is a grid, a match is an outline, and a windowless app reopens](0052-iteration-54-second-pass-the-find-bar-is-a-grid-and-a-match-is-an-outline.md)
- [ADR-0053: Iteration 54 third pass — the strip reads from the left and cross-fades, Find stops stepping, and a match outline covers every wrapped row](0053-iteration-54-third-pass-the-strip-reads-from-the-left-and-a-match-outline-covers-every-row.md)
- [ADR-0054: Iteration 55 — the mode rail becomes a horizontal strip in a full-width bottom bar, and the spelling block is resolved before its menu opens](0054-iteration-55-horizontal-mode-rail-full-width-bar-and-a-warm-spelling-cache.md)
- [ADR-0055: Iteration 55 corrections — the rail shares the bar's ground and is bounded, indexing reports itself, and the sidebar grows a name filter](0055-iteration-55-corrections-the-rail-shares-the-bars-ground-and-the-sidebar-grows-a-name-filter.md)
- [ADR-0056: Iteration 57 — the shell toggles move to the bottom bar, the vault selector becomes text-sized, and the scroll control becomes a page pair](0056-iteration-57-shell-chrome-toggles-and-page-controls.md)
- [ADR-0057: Iteration 57 second pass — a page step is measured in the frame's content space, and a global read-only lock joins the read-only predicate](0057-iteration-57-second-pass-page-step-in-content-space-and-a-read-only-lock.md)
- [ADR-0058: Iteration 57 third pass — a page turn travels one straight pixel line, and the page history is keyed on the settings rather than on the frame](0058-iteration-57-third-pass-a-page-turn-travels-one-straight-pixel-line.md)
- [ADR-0059: Iteration 58 — the outline strip is a heading filter, the two list filters are one control, and the topbar is shorter again](0059-iteration-58-a-heading-filter-in-the-outline-strip.md)
- [ADR-0060: Iteration 58 second pass — the copy control confirms in place, and two speaker indicators answer two different questions](0060-iteration-58-second-pass-the-copy-control-confirms-in-place-and-two-speaker-indicators.md)
- [ADR-0061: Iteration 58 third pass — the speakers wear the chrome grey, a pause silences the status speaker, and the filters mark what they matched](0061-iteration-58-third-pass-chrome-grey-speakers-a-silent-pause-and-the-filter-mark.md)
- [ADR-0062: Iteration 58 fourth pass — the code block chord names a key the Command layout has no character for](0062-iteration-58-fourth-pass-the-code-block-chord-names-a-key-with-no-command-character.md)
- [ADR-0063: Iteration 59 — going to the spoken note reuses a tab, the status speaker is the live session, and follow centres and yields to the reader](0063-iteration-59-going-to-the-spoken-note-reuses-a-tab-and-follow-yields-to-the-reader.md)
- [ADR-0064: Iteration 59 correction — the sidebar scroll handler queues its persist, because it runs inside the list's own borrow](0064-iteration-59-correction-the-sidebar-scroll-handler-queues-its-persist.md)
- [ADR-0065: Iteration 60 — the minimap marker's extent is the viewport's own row count, and four UI corrections](0065-iteration-60-the-minimap-marker-extent-and-four-ui-corrections.md)
- [ADR-0066: Iteration 61 — a scrollbar track press jumps the surface, the minimap takes the editor's bottom padding and centres on the thumb, and the scroll tween is shorter](0066-iteration-61-scrollbar-track-jump-minimap-centring-and-a-shorter-tween.md)
- [ADR-0067: Iteration 61 correction — the scrollbar track pages, a drag is never smoothed, and the tween keeps its length](0067-iteration-61-correction-the-track-pages-and-a-drag-is-never-smoothed.md)
- [ADR-0068: Iteration 61 second correction — the minimap drag travels, the padding is a row count, and the marker is bounded instead of snapped](0068-iteration-61-second-correction-the-drag-travels-and-the-padding-is-rows.md)
- [ADR-0069: Iteration 61 third correction — the minimap is a miniature, not a window](0069-iteration-61-third-correction-the-minimap-is-a-miniature-not-a-window.md)
- [ADR-0070: Iteration 61 fourth correction — the band is the authority, and the minimap fits or drifts](0070-iteration-61-fourth-correction-the-band-is-the-authority.md)
- [ADR-0071: Iteration 61 fifth correction — the minimap follows the specified model](0071-iteration-61-fifth-correction-the-minimap-follows-the-specified-model.md)
- [ADR-0072: Iteration 62 — one authority for the band, an honest drift, and a click that travels](0072-iteration-62-one-authority-for-the-band-an-honest-drift-and-a-click-that-travels.md)
- [ADR-0073: Iteration 63 — a drag in pixels, a reveal before the jump, and a table that selects](0073-iteration-63-a-drag-in-pixels-a-reveal-before-the-jump-and-a-table-that-selects.md)
- [ADR-0074: Iteration 63 correction — a drag names a source-line position, and the round trip must be the identity](0074-iteration-63-correction-a-drag-names-a-source-line-position-and-the-round-trip-is-the-identity.md)
- [ADR-0075: Iteration 63 second correction — the in-block offset is a distance into the block](0075-iteration-63-second-correction-the-in-block-offset-is-a-distance-into-the-block.md)
- [ADR-0076: Iteration 63 third correction — a drag is painted where it wrote, and a block is as tall as it paints](0076-iteration-63-third-correction-a-drag-is-painted-where-it-wrote-and-a-block-is-as-tall-as-it-paints.md)
- [ADR-0077: Iteration 63 fourth correction — a locked tab and read-only mode are different states](0077-iteration-63-fourth-correction-a-locked-tab-and-read-only-mode-are-different-states.md)
- [ADR-0078: Iteration 64 — the Git surfaces and the padlock take the accent, and the read-only wash becomes a theme role](0078-iteration-64-the-git-surfaces-and-the-padlock-take-the-accent-and-the-wash-is-a-theme-role.md)
- [ADR-0079: Iteration 64 second — a rename lane measures its own width](0079-iteration-64-second-a-rename-lane-measures-its-own-width.md)
- [ADR-0080: Iteration 64 third — the filter field paints its selection](0080-iteration-64-third-the-filter-field-paints-its-selection.md)
- [ADR-0081: Iteration 64 fourth — a tab carries a persisted colour label](0081-iteration-64-fourth-a-tab-carries-a-persisted-colour-label.md)
- [ADR-0082: Iteration 64 fifth — the code-copy control is hit at a size it is not drawn at](0082-iteration-64-fifth-the-code-copy-control-is-hit-at-a-size-it-is-not-drawn-at.md)
- [ADR-0083: Iteration 64 sixth — the command chooser is measured in the unit its text is measured in](0083-iteration-64-sixth-the-command-chooser-is-measured-in-the-unit-its-text-is-measured-in.md)
- [ADR-0084: Iteration 65 — the popup hangs from its icon, the scrollbar extent is wrap-aware, the Temporary-files workspace is a flat name-only view, and a rename only moves a name forward](0084-iteration-65-the-popup-hangs-from-its-icon-the-scrollbar-extent-is-wrap-aware-and-the-temporary-workspace-is-a-flat-name-list.md)
- [ADR-0085: Iteration 66 — the find bar's match set has one live authority, an edit anchors the viewport to the content under it, a tab reveals its file in the file manager, the outline follows the caret by default, and a Git operation announces itself through the notice channel](0085-iteration-66-the-find-set-has-one-live-authority-an-edit-anchors-the-view-to-content-a-tab-reveals-its-file-and-the-outline-follows-the-caret.md)
- [ADR-0086: Iteration 66 — a mirror's status is one legend, and its mark becomes the cross of its own colour](0086-iteration-66-the-mirror-status-is-one-legend-and-its-mark-becomes-the-cross.md)
- [ADR-0087: Iteration 66 — a mirror's existence is a cheap observation, and Save never writes to a path that is not there](0087-iteration-66-a-mirrors-existence-is-a-cheap-observation-and-save-never-writes-to-a-path-that-is-not-there.md)
- [ADR-0088: Iteration 67 — the flat file list gains a two-line mode — the name in bold, a one-line preview read off the UI thread, the trailing control on the first line, and a separator between rows](0088-iteration-67-the-flat-file-list-gains-a-two-line-mode-with-a-bold-name-a-background-preview-and-a-row-separator.md)
- [ADR-0089: Iteration 72 — the spelling engine is `spellbook` behind the project's own confidence formula, a correction is one guarded transaction over the smallest span, and the vault's own words are the evidence](0089-iteration-72-the-spelling-engine-is-spellbook-behind-the-projects-own-confidence-formula.md)
- [ADR-0090: Iteration 73 — autocorrect is the system checker's plan, a plan lands on the boundary as its own undo entry, and the mark is the word and only the word](0090-iteration-73-autocorrect-is-the-system-checkers-plan-and-a-plan-lands-on-the-boundary-as-its-own-undo-entry.md)
- [ADR-0091: Iteration 73 third — the boundary apply can see its word, Tab and Enter reach the pipeline, and capitalization is a local rule](0091-iteration-73-third-the-boundary-apply-can-see-its-word-and-capitalization-is-a-local-rule.md)
- [ADR-0092: Iteration 73 fourth — a pass that answers after the boundary lands its own correction](0092-iteration-73-fourth-a-pass-that-answers-after-the-boundary-lands-its-own-correction.md)
- [ADR-0093: Iteration 73 fifth — the reader's no is one mechanism: an undo that takes a correction back out vetoes its words, and Escape dismisses the word under the caret](0093-iteration-73-fifth-the-readers-no-is-one-mechanism-undo-veto-and-escape-dismisses-the-word-under-the-caret.md)
- [ADR-0094: Iteration 74 — three built-in shell profiles, a centred reveal that addresses its landing by index, and a scrollbar that stops claiming to be editable text](0094-iteration-74-three-shell-profiles-a-centred-reveal-addressed-by-index-and-a-scrollbar-with-the-default-cursor.md)
- [ADR-0095: Iteration 75 — the correction popup is quiet type, the boundary is every character that is not a letter or a digit, and Add to Dictionary claims a word](0095-iteration-75-the-popup-is-quiet-type-the-boundary-is-every-non-word-character-and-add-to-dictionary-claims-a-word.md)
- [ADR-0096: Iteration 75 second — an undo that takes a correction back out leaves the restored word selected](0096-iteration-75-second-undo-selects-the-restored-word.md)
- [ADR-0097: Iteration 76 — the Edge token is generation 2, and a proxy that cannot be used means a direct connection](0097-iteration-76-the-edge-token-is-generation-2-and-a-proxy-that-cannot-be-used-means-a-direct-connection.md)
- [ADR-0098: Iteration 77 — the preview read asks the surface the sidebar paints, and the audit harness cannot be closed early by an apostrophe](0098-iteration-77-the-preview-read-asks-the-surface-the-sidebar-paints-and-the-audit-harness-cannot-be-closed-by-an-apostrophe.md)
- [ADR-0099: Iteration 79 — a single newline and a list marker both open a block, and the hover card is one soft row](0099-iteration-79-a-single-newline-and-a-list-marker-open-a-block-and-the-hover-card-is-one-soft-row.md)
- [ADR-0100: Iteration 80 — the find panel is a composition row, three chrome rows become writable, and the tail padding stops lying to the scrollbar](0100-iteration-80-the-find-panel-is-a-composition-row-and-the-chrome-rows-are-writable.md)
- [ADR-0101: Iteration 80 correction — the active find match is stated by every theme](0101-iteration-80-correction-the-active-find-match-is-stated-by-every-theme.md)
- [ADR-0102: Iteration 80 second — the profile chords are the initials, and the menu names them](0102-iteration-80-second-the-profile-chords-are-the-initials-and-the-menu-names-them.md)
- [ADR-0103: Iteration 80 third — the profile chords carry Control, because the OS was eating them](0103-iteration-80-third-the-profile-chords-carry-control-because-the-os-was-eating-them.md)
- [ADR-0104: Iteration 81 — the scrollbar and the minimap describe the surface that was painted: a measured extent, one width authority, and the caret's own row](0104-iteration-81-the-scrollbar-and-the-minimap-describe-the-surface-that-was-painted.md)
- [ADR-0105: Iteration 81 second — an opening quote typed over a selection wraps it](0105-iteration-81-second-an-opening-quote-typed-over-a-selection-wraps-it.md)
- [ADR-0106: Iteration 81 third — a correction underline is its own theme role, and every family ships both appearances](0106-iteration-81-third-a-correction-underline-is-its-own-theme-role.md)
- [ADR-0107: Iteration 81 fourth — a captured row is a block, the extent is held, and a width change re-models the minimap at once](0107-iteration-81-fourth-a-captured-row-is-a-block-the-extent-is-held-and-a-width-change-remodels-at-once.md)
- [ADR-0108: Iteration 81 fifth — the extent is the raw measurement, a width change re-measures the list, and the palette disarms the popup's keys](0108-iteration-81-fifth-the-extent-is-the-raw-measurement-and-a-width-change-remeasures-the-list.md)
- [ADR-0109: Iteration 81 sixth — a row the viewport cuts is not revealable by its edges, and an unrenumbered edit does not re-pin](0109-iteration-81-sixth-a-row-the-viewport-cuts-is-not-revealable-by-its-edges-and-an-unrenumbered-edit-does-not-re-pin.md)
- [ADR-0110: Iteration 82 — a delete is a commit, and the trash is a folder the repository tracks](0110-iteration-82-a-delete-is-a-commit-and-the-trash-is-a-folder-the-repository-tracks.md)
- [ADR-0111: Iteration 82 second — the reveal belongs to a hidden panel, and the overlay is its own scroll boundary](0111-iteration-82-second-the-reveal-belongs-to-a-hidden-panel-and-the-overlay-is-its-own-scroll-boundary.md)
- [ADR-0112: Iteration 82 third — the spelling pass coalesces at a floor, and a wrong-layout conversion outranks the system pass](0112-iteration-82-third-the-spelling-pass-coalesces-at-a-floor-and-a-wrong-layout-conversion-outranks-the-system-pass.md)
- [ADR-0113: Iteration 82 fourth — an image's cache identity is its resolved target, and a network image asks once per note](0113-iteration-82-fourth-an-images-cache-identity-is-its-resolved-target-and-a-network-image-asks-once.md)
- [ADR-0114: Iteration 82 fifth — the Read Aloud player is composition, not an overlay](0114-iteration-82-fifth-the-read-aloud-player-is-composition-not-an-overlay.md)
- [ADR-0115: Iteration 84 — the spell-check pass runs in this process](0115-iteration-84-the-spell-check-pass-runs-in-this-process.md)
- [ADR-0116: Iteration 84 second — a scan window and a remembered range are coordinates in different texts](0116-iteration-84-a-scan-window-and-a-remembered-range-are-coordinates-in-different-texts.md)
- [ADR-0117: Iteration 84 third — a rename never depends on Git](0117-iteration-84-a-rename-never-depends-on-git.md)
- [ADR-0118: Iteration 84 fourth — following the active file reveals, and only centres what is off screen](0118-iteration-84-following-reveals-and-only-centres-what-is-off-screen.md)
- [ADR-0119: Iteration 84 fifth — the auto-commit ladder starts at five minutes and ends at a day, named once](0119-iteration-84-the-auto-commit-ladder-ends-at-a-day-named-once.md)
- [ADR-0120: Iteration 85 — a pasted emphasis writes only what the text does not already carry](0120-iteration-85-a-pasted-emphasis-writes-only-what-is-not-already-there.md)
- [ADR-0121: Iteration 85 second — a link opens at the innermost unmatched bracket](0121-iteration-85-a-link-opens-at-the-innermost-unmatched-bracket.md)
- [ADR-0122: Iteration 85 third — the timed auto-commit commits content, and asks before it commits media](0122-iteration-85-third-the-timed-auto-commit-commits-content-not-bookkeeping.md)
- [ADR-0123: Iteration 85 fourth — media in history goes through Git LFS, configured once and locally](0123-iteration-85-fourth-media-in-history-goes-through-git-lfs.md)
- [ADR-0124: Iteration 86 — a list marker is the text the note contains, and the bullet is a compile-time constant](0124-iteration-86-a-list-marker-is-the-text-the-note-contains-and-the-bullet-is-a-compile-time-constant.md)
- [ADR-0125: Iteration 86 second — the status bar carries state, not news](0125-iteration-86-the-status-bar-carries-state-not-news.md)
- [ADR-0126: Iteration 86 third — a reader's decoration is a paint layer, never a shaped run](0126-iteration-86-a-readers-decoration-is-a-paint-layer-never-a-shaped-run.md)
- [ADR-0127: Iteration 86 fourth — a table wider than the column slides as one strip](0127-iteration-86-a-table-wider-than-the-column-slides-as-one-strip.md)
- [ADR-0128: Iteration 86 fifth — the scan window widens to the margin and then to word boundaries](0128-iteration-86-the-scan-window-widens-to-the-margin-and-then-to-word-boundaries.md)
- [ADR-0129: Iteration 86 sixth — a table claims a horizontal gesture in the capture phase, and the axis is decided by dominance](0129-iteration-86-second-a-table-claims-a-horizontal-gesture-in-the-capture-phase.md)
- [ADR-0130: Iteration 87 — an undo veto does not depend on the underline still being under the caret](0130-iteration-87-an-undo-veto-does-not-depend-on-the-underline-still-being-under-the-caret.md)
- [ADR-0131: Iteration 87 second — the active tab wears the editor's ground in every bundled family](0131-iteration-87-second-the-active-tab-wears-the-editors-ground-in-every-bundled-family.md)
- [ADR-0132: Iteration 87 third — a run of dots is one ellipsis or one period, never a longer run](0132-iteration-87-third-a-run-of-dots-is-one-ellipsis-or-one-period-never-a-longer-run.md)
- [ADR-0133: Iteration 87 fourth — vertical tabs are a mode of the right pane, not a second strip](0133-iteration-87-fourth-vertical-tabs-are-a-mode-of-the-right-pane-not-a-second-strip.md)
- [ADR-0134: Iteration 87 fifth — every spelling threshold lives in policy.rs, exactly once](0134-iteration-87-fifth-every-spelling-threshold-lives-in-policy-exactly-once.md)
- [ADR-0135: Iteration 87 sixth — the reader's abbreviation table is data, and it is consulted before the shape gate](0135-iteration-87-sixth-the-readers-abbreviation-table-is-data-and-it-is-consulted-before-the-shape-gate.md)
- [ADR-0136: Iteration 87 seventh — a deletion whose bytes survive elsewhere untracked is a rename, not a loss](0136-iteration-87-seventh-a-deletion-whose-bytes-survive-elsewhere-untracked-is-a-rename-not-a-loss.md)
- [ADR-0137: Iteration 87 eighth — a pointer outside the glyph band answers the block's edges](0137-iteration-87-eighth-a-pointer-outside-the-glyph-band-answers-the-blocks-edges.md)
- [ADR-0138: Iteration 87 ninth — a start behind a pause is a stray: killed, not adopted](0138-iteration-87-ninth-a-start-behind-a-pause-is-a-stray-killed-not-adopted.md)
- [ADR-0139: Iteration 88 — the tab strip stands on the editor, and the vertical list stands on the sidebar](0139-iteration-88-the-tab-strip-stands-on-the-editor-and-the-vertical-list-on-the-sidebar.md)
- [ADR-0140: Iteration 88 second — the last glyph's right half is the block end](0140-iteration-88-second-the-last-glyph-right-half-is-the-block-end.md)
- [ADR-0141: Iteration 89 first — the Windows spell-check host is owned by the worker](0141-iteration-89-first-the-windows-spell-check-host-is-owned-by-the-worker.md)
- [ADR-0142: Iteration 89 second — every drag region is a leaf, built by one builder](0142-iteration-89-second-every-drag-region-is-a-leaf-built-by-one-builder.md)
- [ADR-0143: Iteration 89 third — a reveal leaves room, and a scrollbar only describes what scrolls](0143-iteration-89-third-a-reveal-leaves-room-and-a-scrollbar-describes-only-what-scrolls.md)
- [ADR-0144: Iteration 89 fourth — past the glyphs, the interior hit test is the authority](0144-iteration-89-fourth-past-the-last-glyph-the-interior-hit-test-is-the-authority.md)
- [ADR-0145: Iteration 90 — every Git launch is one program that hides the console](0145-iteration-90-every-git-launch-is-one-program-that-hides-the-console.md)
- [ADR-0146: Iteration 90 second — a repository at the home directory is a container, not the vault's project](0146-iteration-90-a-repository-at-the-home-directory-is-a-container-not-the-vault.md)
- [ADR-0147: Iteration 90 third — a line break ends the correction radius](0147-iteration-90-a-line-break-ends-the-correction-radius.md)
- [ADR-0148: Iteration 90 fourth — an undo forgets the plan that names the text it restored](0148-iteration-90-an-undo-forgets-the-plan-it-restored.md)
- [ADR-0149: Iteration 90 fifth — a deferred reveal is a target with a deadline](0149-iteration-90-a-deferred-reveal-is-a-target-with-a-deadline.md)
- [ADR-0150: Iteration 90 sixth — a caret that touches a hidden run's end reveals it](0150-iteration-90-a-caret-that-touches-a-hidden-runs-end-reveals-it.md)
- [ADR-0151: Iteration 90 seventh — the header's name never shrinks, and its text moves the window](0151-iteration-90-the-header-name-never-shrinks-and-header-text-moves-the-window.md)
- [ADR-0152: Iteration 90 eighth — creation and its follow-up are two acts](0152-iteration-90-creation-and-its-follow-up-are-two-acts.md)
- [ADR-0153: Iteration 91 — a tab's colour is a stripe, and its ground answers only the active flag](0153-iteration-91-a-tabs-colour-is-a-stripe-and-its-ground-answers-only-the-active-flag.md)
- [ADR-0154: Iteration 91 second — the Git history popup's filter compares what its rows paint](0154-iteration-91-the-git-history-popups-filter-compares-what-its-rows-paint.md)
- [ADR-0155: Iteration 91 third — the last commit is Git's answer, and Settings asks for it](0155-iteration-91-the-last-commit-is-gits-answer-and-settings-asks-for-it.md)
- [ADR-0156: Iteration 91 fourth — a caret reveal lands on an index, and it travels with the tween](0156-iteration-91-a-caret-reveal-lands-on-an-index.md)
- [ADR-0157: Iteration 91 fifth — the veto is recorded where the record is consumed](0157-iteration-91-the-veto-is-recorded-where-the-record-is-consumed.md)
- [ADR-0158: Iteration 91 sixth — the sentence rule runs inside the correction, not after it](0158-iteration-91-the-sentence-rule-runs-inside-the-correction.md)
- [ADR-0159: Iteration 91 seventh — a large hunk is aligned by a diff, and the cell limit bounds the diff](0159-iteration-91-a-large-hunk-is-aligned-by-a-diff.md)
- [ADR-0160: Iteration 91 eighth — emphasis needs flanking, and a backslash escapes](0160-iteration-91-emphasis-needs-flanking-and-a-backslash-escapes.md)
- [ADR-0161](0161-iteration-91-the-line-breaker-is-vendored-and-a-closing-mark-is-glued-to-its-word.md) —
  iteration 91: the line breaker is vendored, and a closing mark is glued to its word.
- [ADR-0162](0162-iteration-91-the-veto-reads-a-stack-and-answers-the-record-the-undo-restored.md) —
  iteration 91: the veto reads a stack of departed corrections, and answers the one the undo
  restored. Supersedes the one-slot clause of ADR-0157.
- [ADR-0163](0163-iteration-91-a-reveal-is-measured-by-the-painted-window.md) — iteration 91: a
  reveal is measured by the painted window, not by an estimated row. Supersedes the row-count clause
  of ADR-0156.
- [ADR-0164](0164-iteration-91-a-tab-stripe-is-faded-and-its-grounds-are-six-lstar-apart.md) —
  iteration 91: a tab's stripe is faded, and the tab grounds are six points of L* apart. Supersedes
  the stripe clause of ADR-0153 and the 4/255 channel floor.
- [ADR-0165](0165-iteration-91-the-line-breaker-stays-upstream-and-the-closing-mark-is-left-to-upstream.md) —
  iteration 91: the line breaker stays upstream, and the vendored gpui is removed. Supersedes
  ADR-0161.
- [ADR-0166](0166-iteration-92-git-is-resolved-once-and-its-absence-is-a-sidebar-state.md) —
  iteration 92: Git is resolved once, and its absence is a sidebar state rather than an error.
- [ADR-0167](0167-iteration-92-a-width-change-keeps-the-minimap-band-until-the-rebuild.md) —
  iteration 92: a width change reconciles at paint time and keeps the old minimap band until the
  rebuild arrives. Supersedes the clearing clause of ADR-0081.
- [ADR-0168](0168-iteration-92-a-request-retires-the-correction-so-one-undo-reverts-it.md) —
  iteration 92: opening a request retires the applied correction, so one `Cmd+Z` reverts it.
- [ADR-0169](0169-iteration-92-the-debug-bridge-is-a-development-socket-not-a-release-feature.md) —
  iteration 92: the debug bridge is a closed JSON-line development socket, installed only in debug
  builds.
- [ADR-0170](0170-iteration-93-a-lock-states-a-property-so-it-is-not-the-accent.md) —
  iteration 93: the padlock takes the muted icon role; the accent means activation only.
- [ADR-0171](0171-iteration-93-a-notes-history-is-its-own-path-lineage.md) —
  iteration 93: a note's history is its own path lineage; a rename carries it and a copy starts a
  new one.
- [ADR-0172](0172-iteration-93-the-readable-column-is-a-layout-constraint.md) —
  iteration 93: the readable column is a layout constraint, not a measurement from the previous
  frame.
- [ADR-0173](0173-iteration-93-the-find-readout-lives-in-the-status-bar.md) —
  iteration 93: the find readout is a status-bar line, and `Find` means the next match below the
  screen.
- [ADR-0174](0174-iteration-93-a-vault-that-gains-a-repository-starts-with-an-hourly-auto-commit.md) —
  iteration 93: initializing a repository turns the hourly auto-commit on; the temporary workspace
  is never versioned or asked.
- [ADR-0175](0175-iteration-93-the-landing-window-reserves-a-corner-only-where-the-app-draws-over-the-system.md) —
  iteration 93: the landing window reserves the top-left corner only on windowed macOS, where the
  app draws over the system's own controls.
- [ADR-0176](0176-iteration-94-a-row-with-no-glyphs-is-still-a-row-the-selection-covers.md) —
  iteration 94: the selection marker is a property of the row, so an empty line and a rule are marked
  too, and one predicate answers for both the gate and the paint.
- [ADR-0177](0177-iteration-94-a-caret-annotates-a-position-and-may-not-occupy-layout-space.md) —
  iteration 94: a caret annotates a position and may not occupy layout space, in every single-line
  field.
- [ADR-0178](0178-iteration-94-the-default-appearance-is-a-schema-migration-not-a-first-run-flag.md) —
  iteration 94: the dark default becomes `Horizon Dark` through a schema-14 migration of exactly the
  previous default name.
- [ADR-0179](0179-iteration-94-the-top-bar-asks-one-function-what-the-systems-corner-owns.md) —
  iteration 94: one function answers what the top bar leaves in front of its first control, so macOS
  fullscreen loses the traffic-light strip.
- [ADR-0180](0180-iteration-94-the-message-id-is-the-english-text.md) —
  iteration 94: the message id is the English text, so a missing translation is a sentence rather
  than a blank label.
- [ADR-0181](0181-iteration-95-the-vault-lock-is-taken-before-the-vault-is-touched.md) —
  iteration 95: the vault lock is taken before the vault is touched, and the holder publishes a
  record naming itself, so a refused instance has written nothing and knows who to ask.
- [ADR-0182](0182-iteration-95-a-refused-window-asks-the-holder-over-a-loopback-socket.md) —
  iteration 95: a refused window asks the holder to come forward over a loopback socket with a
  per-run token, rather than adding a fourth unsafe platform module.
- [ADR-0183](0183-iteration-95-the-palette-commits-to-a-new-tab-when-locked-and-a-slash-makes-a-phrase.md) —
  iteration 95: the palette commits to a new tab when the current one is locked or absent, and a
  leading slash makes the whole query one phrase.
- [ADR-0184](0184-iteration-95-the-message-id-is-the-string-rust-produces.md) —
  iteration 95: the message id is the string Rust produces, so the catalog extractor crosses newlines
  and decodes escapes — six ids were invisible and every quoted id was unmatchable.
- [ADR-0185](0185-iteration-95-horizon-bright-surfaces-are-neutral-and-the-accent-carries-the-colour.md) —
  iteration 95: Horizon Bright's surfaces are neutral (red channel at most blue), the accent and the
  heading colour keep the family's hue, and the inactive tab keeps its 6 L\* step.
- [ADR-0186](0186-iteration-96-a-created-items-name-arrives-from-the-caller.md) —
  iteration 96: a created note or folder is named by its caller, because the core holds `Language` but
  no interface text — so a Russian interface creates `Без названия.md` and not `Untitled.md`.
- [ADR-0187](0187-iteration-96-the-spelling-pass-adopts-prose-only.md) —
  iteration 96: the spelling pass subtracts the revision's non-prose set when it is adopted, so the
  wave, the right-click menu and the autocorrect plan cannot disagree about a word inside a code block.
- [ADR-0188](0188-iteration-96-a-const-table-holds-message-ids.md) —
  iteration 96: a `const` table holds message ids and a label is translated where it is drawn, arm by
  arm; the palette's search surface carries both languages so neither query loses a command.
- [ADR-0189](0189-iteration-97-a-leading-delimiter-block-is-an-annotation.md) —
  iteration 97: a `---` block that opens the document is an annotation, and the rule is derived once
  in `markdown/frontmatter.rs` so the paint and the spelling exclusion cannot disagree.
- [ADR-0190](0190-iteration-97-an-image-row-keeps-its-picture.md) — iteration 97: an image row keeps
  its picture when its source is shown, the strip is drawn in flow above it, and the `⤢` / `</>`
  controls live on the picture's own scrim.
- [ADR-0191](0191-iteration-97-the-frame-handed-to-gpui-is-bgra.md) — iteration 97: the frame handed
  to gpui is BGRA, swapped once at decode, because `RenderImage` is documented BGRA and the atlas
  samples `bgra8unorm`.
- [ADR-0192](0192-iteration-97-a-worker-answers-with-what-happened.md) — iteration 97: a worker
  answers with what happened (`GitNotice`) and the window puts it into words, so the auto-commit
  toast is translated like every other notice.
- [ADR-0193](0193-iteration-98-the-viewport-remembers-its-top-offset.md) — iteration 98: the saved
  viewport records how far into its top block it was, so switching back to a tab lands on the exact
  pixel instead of a little above it.
- [ADR-0194](0194-iteration-98-a-collapsed-wikilink-reads-as-its-name.md) — iteration 98: a collapsed
  wikilink reads as the note's name (folder prefix and `.md` hidden), and resolves from the note *or*
  from the vault root.
- [ADR-0195](0195-iteration-98-the-vertical-tab-strip-drops-on-a-line.md) — iteration 98: a tab drop is
  a **gap** the pointer names from the rows each surface painted, in the orientation of that surface —
  so every gap is reachable, including the one after the last tab.
- [ADR-0196](0196-iteration-98-a-comment-is-hidden-and-a-formula-keeps-its-markers-hidden.md) —
  iteration 98: `%%comment%%` is hidden until touched and `$…$` hides its dollars and styles its body;
  typesetting, block math, callouts, tags and block ids are recorded as not done.
- [ADR-0197](0197-iteration-98-the-launch-hint-is-bounded-by-the-catalog.md) — iteration 98: the
  Markdown-cleanup hint fits one line and is ≤ 80 characters in every catalog, checked by a test.
- [ADR-0198](0198-iteration-98-the-context-menu-is-measured-not-estimated.md) — iteration 98: the
  context menu is measured by `anchored()` instead of clamped against a hand-written height per arm,
  which is what cut its last row off the window when the tree menu grew two rows.
- [ADR-0199](0199-iteration-99-encrypted-vault-storage-boundary-and-fail-closed-bootstrap.md) —
  iteration 99: an encrypted container is detected before any plaintext metadata write and fails
  closed until the Format 8 engine is pinned; the storage boundary is the only path to user data.
- [ADR-0200](0200-iteration-99-storage-boundary-and-editor-bridge.md) — iteration 99: the editor
  reads note bytes, images and search previews through `VaultStorage`, and a logical path never
  becomes a fabricated native path.
- [ADR-0201](0201-iteration-99-sqlcipher-cache-and-log-redaction.md) — iteration 99: the encrypted
  index is SQLCipher-only with no plaintext fallback, and encrypted queries and paths are redacted
  from diagnostics.
- [ADR-0202](0202-iteration-99-oxcrypt-provider-gate.md) — iteration 99: `oxcrypt-core` sits behind
  the provider boundary and is not release-approved until the vendored commit and the
  official-client interoperability matrix exist.
- [ADR-0203](0203-iteration-100-the-passphrase-prompt-owns-the-clipboard-and-not-the-note.md) —
  iteration 100: the modal vault dialogs own the clipboard chords, so a pasted password lands in the
  prompt and no chord edits the note behind it.
- [ADR-0204](0204-iteration-100-the-vendored-provider-is-a-path-dependency-and-scryptcostparam-is-n.md)
  — iteration 100: the vendored provider is a path dependency excluded from the workspace, and
  `scryptCostParam` is N, validated as a power of two in `1024..=262_144` with `r = 8`, `p = 1`.
- [ADR-0205](0205-iteration-100-an-encrypted-move-asks-the-tree-not-the-system-picker.md) —
  iteration 100: Move in an encrypted vault asks the decrypted tree, because the system picker can
  only name ciphertext directories.
- [ADR-0206](0206-iteration-101-the-wizard-is-a-window-sized-modal-and-create-can-say-what-is-missing.md)
  — iteration 101: the create-protected-vault wizard is a window-sized modal whose body is the only
  item that can shrink, and Create is pressable so a half-filled form can say what is missing.
- [ADR-0207](0207-iteration-101-a-link-annotation-is-a-branch-behind-one-constant.md) — iteration
  101: the link-to-annotation rewrite is one branch behind `LINK_ANNOTATIONS_ENABLED`, off, and the
  appendix starts with a generated `---` rule.
- [ADR-0208](0208-iteration-101-a-caret-is-a-quad-in-every-field.md) — iteration 101: every
  single-line field paints its caret with `caret_slot`, a zero-width quad, and the wizard splits its
  text run around it.
- [ADR-0209](0209-iteration-101-one-predicate-names-the-surface-that-owns-the-keyboard.md) —
  iteration 101: `overlay_owns_keyboard()` is the one list of surfaces above the editor, and the
  correction popup, the key routing and the platform text input all ask it.
- [ADR-0210](0210-iteration-101-a-dirty-note-commits-before-it-moves.md) — iteration 101: a note
  with uncommitted changes is offered the Git rename, and the Git path commits the current content
  before `git mv`.
- [ADR-0211](0211-iteration-101-the-dismissed-word-is-the-word-the-plan-names.md) — iteration 101:
  the dismissal and the plan share one word rule (letters and digits), so `Escape` cancels the plan
  it is looking at.
- [ADR-0212](0212-iteration-101-the-vendored-provider-carries-a-patch-register.md) — iteration 101:
  every local change to `vendor/oxcrypt-core` carries an `INKVAULT-PATCH(n)` marker and a row in
  `UPSTREAM.md`, and the audit compares the two.
- [ADR-0213](0213-iteration-101-correction-a-masked-caret-is-a-byte-offset-into-the-mask.md) —
  iteration 101 correction: a masked line's caret is a byte offset into its `•` run, and the split
  clamps to a character boundary, so focusing a non-empty password line cannot slice through a glyph.
- [ADR-0214](0214-iteration-101-correction-a-rename-names-its-destination.md) — iteration 101
  correction: the rename commit is `Rename > <to>`, and the dirty prompt says the one consequence in
  one short line instead of explaining Git.
- [ADR-0215](0215-iteration-102-a-formula-is-typeset-off-the-paint-path.md) — iteration 102: a
  block formula is named by the projection, typeset by the inline-image worker, cached by every
  input that changes a pixel, and never parsed on the paint path.
- [ADR-0216](0216-iteration-102-a-table-stays-rendered-and-edits-its-source.md) — iteration 102: a
  table stays rendered under the caret, its delimiter row accepts every GFM dash count, and its edge
  `+` controls apply one guarded source edit.
- [ADR-0217](0217-iteration-103-a-table-row-has-no-layout-of-its-own.md) — iteration 103: a table
  row has no layout of its own, so the caret belongs to the cell that owns the byte and the `+`
  controls live in a gutter outside the border box.
- [ADR-0218](0218-iteration-103-an-anchor-link-resolves-through-the-heading-slug.md) — iteration
  103: a `#fragment` link resolves through the GitHub heading slug in `inkvault-core`, asked before
  the note and URL rules, and jumps with the outline's own call.
- [ADR-0219](0219-iteration-103-the-version-is-one-string-with-the-iteration.md) — iteration 103:
  the version is `CARGO_PKG_VERSION` plus one iteration constant, `packager.json` is the checked
  duplicate, and the status bar shows it.
- [ADR-0220](0220-iteration-103-an-inline-formula-is-painted-over-its-own-span.md) — iteration 103:
  an inline `$…$` formula is typeset off the paint path and painted **over** its own span, capped at
  one line height and its source width, with its glyphs made transparent and the source revealed by
  the caret.
- [ADR-0221](0221-iteration-103-correction-the-version-is-configuration.md) — iteration 103
  correction, supersedes ADR-0219: the version and the iteration are two keys in `Cargo.toml`, the
  build script joins them into one `INKVAULT_VERSION`, `scripts/project_version.py` is the one
  resolver every recipe and packaging script asks, and only a **positive** iteration appends a
  suffix.
- [ADR-0222](0222-iteration-104-a-table-column-stops-at-a-character-ceiling.md) — the table row build
  has its own telemetry stage, a representative string is shaped only to 240 characters, and every
  column is clamped to 80 of the editor's own characters so an unbreakable token wraps instead of
  widening the table without bound.
- [ADR-0223](0223-iteration-104-the-version-lives-inside-the-program.md) — the status bar loses the
  version; one About renderer answers both the Settings section and the native macOS window, and a
  single manual release workflow gates, builds macOS/Windows/Linux and publishes a versioned release.
- [ADR-0224](0224-iteration-104-media-is-everything-that-is-not-a-note.md) — a note and the vault file
  are the only ordinary Git objects; everything else is media and travels through Git LFS, the child
  `PATH` can find `git-lfs`, the auto-commit covers media by default, and the setup ladder asks for
  Git, then Git LFS, and only then offers a repository (with an explicitly warned LFS-less option).
- [ADR-0225](0225-iteration-105-a-keystroke-costs-the-parse-not-a-scan.md) — a scan that answers
  "where is the next X" is one pass with a cursor rather than a search per candidate position, the
  caret path never copies the note, and every stage of a keystroke has a measured number; typing in a
  748 KB note goes from 68.12 ms to 9.84 ms.
- [ADR-0226](0226-iteration-105-a-tables-keys-belong-to-the-cell.md) — a table's keys belong to the
  cell (`Enter` down, `Tab` right, `Shift+Tab` left, `Shift+Enter` a `<br>` inside the cell), the
  delimiter row is never a destination, a padded cell keeps its column, and a horizontal gesture
  subtracts on both axes because the offset is a position.
- [ADR-0227](0227-iteration-105-a-collapsed-construct-is-one-unit.md) — a construct drawn as one
  glyph is one unit for every gesture: a `<br>` tag is deleted whole, stepped over whole, and is
  markup for the spelling engine rather than prose, and it is drawn in the code colour where the
  source view shows it.
- [ADR-0228](0228-iteration-105-a-table-cell-is-a-stack-of-lines.md) — a table cell is a stack of
  line boxes: the pointer answers per line, so a click reaches the second line of a cell, and an
  arrow moves one visual line and crosses into the next cell only at the cell's edge.
- [ADR-0229](0229-iteration-105-the-add-row-band-lives-below-the-border.md) — the add-row band is a
  sibling below the bordered row, so the column rules and the table's bottom border meet instead of
  leaving a gap, and the `+` reads as a control under the table.
- [ADR-0230](0230-iteration-106-a-hover-names-a-row-not-a-position.md) — the Git sidebar's hover is
  remembered as a row identity (section + path, or the section header) instead of a list index, so a
  status refresh, a stage, an unstage or a filter keystroke cannot move its `+`/`−` controls to
  another file, and a row that leaves the list drops its hover with it.
- [ADR-0231](0231-iteration-106-a-rename-is-staged-as-a-pair.md) — staging one half of a rename stages
  the other, by the same bytes-against-`HEAD` rule the trash rescue already uses, so a manual commit
  after a move records `R100` and `git log --follow` walks through it; the auto-commit path is
  measured with a test of its own instead of being assumed.
- [ADR-0232](0232-iteration-106-a-table-cell-is-the-unit-of-the-carets-gestures.md) — inside a rendered
  table row the cell is the unit: the cell that owns the caret reveals its own emphasis markers while
  its neighbours stay collapsed, and a third click selects that cell's text instead of the row's line.
- [ADR-0233](0233-iteration-107-the-plugin-trees-build-with-the-workspace-compiler.md) — the sample
  plugins and the author SDK build with the workspace's exact compiler (`1.99.1`), their `rust-version`
  is the MSRV floor rather than a second pin, CI derives the channel instead of typing it, and
  `wit-bindgen` moves to 0.63.0 admitted by validate/`component wit`/host-instantiation checks. (Index
  line added by iteration 108: the record was written but never listed here.)
- [ADR-0234](0234-iteration-108-the-index-records-the-storages-own-pair.md) — a search-index row
  records the mtime and stored length the *storage* reports, the initial index copies the tree node it
  is iterating, and the health repair writes back the pair it just audited — so the audit converges
  instead of rewriting all 550 notes forever; the repair loop is additionally capped at three
  consecutive passes.
- [ADR-0235](0235-iteration-108-the-correction-snapshot-pays-only-when-asked.md) — the correction
  snapshot keeps one sorted copy of each term (binary search replaces the duplicate `exact` map) and
  builds its symmetric-delete index on the first typo query rather than on every rebuild, and the
  reader holds at most one pending snapshot instead of an unbounded queue.
- [ADR-0236](0236-iteration-108-a-background-appkit-call-owns-a-pool-at-the-ffi-boundary.md) — the
  in-process `NSSpellChecker` pass runs inside `objc2::rc::autoreleasepool` at the FFI boundary, so a
  `std::thread` no longer keeps every autoreleased string, array and XPC client of every pass it ever
  ran.
- [ADR-0237](0237-iteration-108-a-revision-keyed-cache-drops-the-revisions-it-cannot-be-asked-for.md) —
  the prepared-block and shaped-line caches drop the active document's entries from earlier revisions
  when the revision moves, so their limits bound distinct blocks rather than how long the reader has
  been typing.
- [ADR-0238](0238-iteration-109-media-auto-commit-is-opt-in.md) — media joins automatic commits only
  when the reader turns the switch on; the iteration-104 default was opt-out only in name and pushed
  large Git LFS objects into commits made for Markdown.
- [ADR-0239](0239-iteration-109-gitignore-is-edited-from-the-tree.md) — two idempotent sidebar rows
  write a root-anchored rule through the Git worker, and `rename_history` asks `git check-ignore`
  first so an ignored file takes the plain filesystem rename.
- [ADR-0240](0240-iteration-109-cmd-k-arms-a-window-chord.md) — `Cmd/Ctrl+K` is one bit of window
  state rather than a keymap binding; a non-continuation clears it and runs normally, and the case
  transform is one undoable transaction.
- [ADR-0241](0241-iteration-109-a-pasted-image-is-a-question.md) — a clipboard image opens a centred,
  occluding four-choice card; `file://` is enabled only when the clipboard also names an existing
  file, and only formats the editor can draw are accepted.
- [ADR-0242](0242-iteration-109-the-dock-menu-holds-three-unit-actions.md) — the Dock lists three
  recent vaults as three unit actions (no payload schema) and switches the current window through
  the vault-switcher path.
- [ADR-0243](0243-iteration-109-a-pasted-file-keeps-its-name.md) — a file copied in Finder reaches
  the paste card with its original name and path, `media/` already existing is success, and
  same-name identical bytes are reused while same-name different bytes get `-2`; supersedes the
  generated-name clause of ADR-0241.
- [ADR-0244](0244-iteration-109-gitignore-state-is-loaded-not-guessed.md) — `.gitignore` is loaded
  once into an invisible per-path set, so the context menu offers exactly Add or Remove, and the Git
  panel gains a default-on "Show media" switch; supersedes the two-row clause of ADR-0239.
- [ADR-0245](0245-iteration-109-a-pasted-picture-is-embedded-as-a-preview.md) — a pasted picture is
  embedded as a preview of at most 480 px on the long side: untouched when it already fits, lossless
  WebP when it has alpha (PNG fallback), JPEG at 82 otherwise, and the 2 MB ceiling is measured on
  what really enters the note.
- [ADR-0246](0246-iteration-109-a-picture-row-answers-its-two-caret-edges.md) — a picture row
  registers its own rectangle at prepaint and answers the two edges of the construct, with an
  inclusive end, so the caret can be placed after a picture and a press on it names the edge it
  aimed at.
- [ADR-0247](0247-iteration-109-the-projection-is-arithmetic-on-the-payload.md) — the projection
  measures the payload's leading whitespace instead of searching for it again and answers "no table"
  in one pass, which is the difference between 21–25 ms and well under one frame on a 2 MB line.
- [ADR-0248](0248-iteration-109-gitignore-is-a-vault-file-and-os-junk-is-not-a-row.md) — one
  predicate marks `.gitignore`/`.gitattributes` as repository control files (committed with the
  notes, never through LFS, shown with the note-shaped half), `status_all` drops OS-junk rows, and a
  fresh repository writes the managed junk block into `.gitignore`.
- [ADR-0249](0249-iteration-109-a-picture-is-caret-independent.md) — a picture never reveals its
  Markdown because of the caret: the projection collapses every image to one run in live preview,
  `</>` is the only way to the source, full source mode is the only mode that shows the bytes, and
  the projection key is bounded by the line's markup instead of its payload. Supersedes the
  caret-reveals-images rule of ADR-0190 and retires `lone_embedded_image`.
- [ADR-0250](0250-iteration-109-the-preview-ceiling-is-960.md) — the pasted-picture preview is 960 px
  on the long side instead of 480, so a picture is stored at the size it is drawn at on a 2× display;
  the ladder, the 2 MB embed ceiling and the two messages are unchanged, and both messages read the
  constant. Amends ADR-0245's number.
- [ADR-0251](0251-iteration-110-a-path-has-one-owner.md) — a vault-relative path has at most one owner,
  and a `SaveState::Missing` document is a tombstone that owns no path: naming consults live documents
  as well as the disk, a file operation drops a tombstone instead of being refused by it, a dirty
  buffer goes into `.inkvault/trash/` before the drop, and the refusal decision becomes the pure
  `file_operation_gate`.
- [ADR-0252](0252-iteration-110-a-picture-is-one-object.md) — a collapsed picture is one object for
  `Backspace`, `Delete` and the arrow keys: the whole `VisualRun::Image` span is removed or stepped
  over, a selection that intersects it takes it whole (strictly — a selection ending at its start does
  not), and images are asked before the table rule.
- [ADR-0253](0253-iteration-111-gpui-is-the-pinned-pre-snapshot.md) — GPUI is the pinned `gpui-pre`
  0.3.9 snapshot, not the retired 0.2.2 release: the library is still `gpui`, the platform crate
  supplies the only constructor, tree-sitter pins stay, and `fxc` is still required on Windows.
  Supersedes the stay-on-0.2.2 decision of the GPUI upgrade supplement.
- [ADR-0254](0254-iteration-112-nested-inline-styles-and-a-vault-dictionary.md) — nested emphasis is
  projected recursively with a `***` split and a combined `StrongEmphasis` style, while code spans
  stay literal; the optional vault spelling dictionary is `.inkvault/spelling.txt`, merged once per
  dictionary change and never read while the option is off.
- [ADR-0255](0255-iteration-112-cross-line-emphasis-vault-git-and-media-ingest.md) — emphasis pairs
  that cross source lines are carried per paragraph (blank line/heading/fence/table end them; hard
  breaks do not); Git interval and media scope become optional per-vault `vault.json` overrides;
  media ingest re-encodes to 1536 px (lossless WebP for alpha, JPEG otherwise) and adds a per-image
  download that reuses the localisation worker. AVIF is deliberately not added.
- [ADR-0256](0256-iteration-114-a-bounded-selection-history.md) — a live cursor keeps at most 16
  selection-history entries, and undo/redo/IME snapshots drop the dependency's write-only
  `history_selections` entirely; the 256-entry undo stack therefore stores one selection per record
  instead of a copy of the whole history.
- [ADR-0257](0257-iteration-115-find-anchors-on-the-caret-and-centres-its-row.md) — find navigation
  re-anchors on the caret after it moves (Sublime Text 4's ordering) and centres the hit's own
  painted row rather than a source-line estimate, which is what brings a hit deep inside a
  soft-wrapped line into view.
- [ADR-0258](0258-iteration-115-json-is-configuration-not-media.md) — `*.json` is configuration in
  the same class as `.inkvault/vault.json`: the default auto-commit records it and the managed
  `.gitattributes` block keeps it out of Git LFS, while pictures and other attachments still follow
  the reader's media choice.
- [ADR-0259](0259-iteration-116-code-block-chrome-and-wrap-setting.md) — a fenced block's `−`/`+`
  zoom is keyed by its opening fence and resizes every row; the controls appear only while the caret
  is in the block; the code-font offset defaults to −2 pt; wrapping is a persisted setting and, when
  off, the block pans sideways with the wide table's own clamp and wheel rule.
- [ADR-0260](0260-iteration-116-a-hard-break-keeps-its-two-spaces.md) — the Markdown cleanup writes
  CommonMark's two-space hard break instead of the backslash form, including the generated Links
  appendix; reading mode's existing two-space handling is verified rather than changed.
- [ADR-0261](0261-iteration-116-an-svg-is-an-image.md) — `.svg` is `ImageKind::Svg` in every vault
  backend, and the shared decoder rasterises it with the `resvg` version gpui already pins, on the
  image worker, into the same BGRA frame as a raster.
- [ADR-0262](0262-iteration-116-the-reveal-window-counts-visible-rows.md) — the caret reveal's
  painted window is the **visible** run, not the painted overdraw band, so the first `↓` past the
  fold lands by index instead of being answered "already visible".
- [ADR-0263](0263-iteration-116-keyboard-navigation-reveals-the-caret.md) — keyboard navigation keeps
  the projection readable, retries the reveal after layout, starts its travel from the key handler and
  remembers the running landing; each crossing travels the exact measured distance that reveals the
  caret's row, animated, so every arrow press moves by its own row's overflow only.
- [ADR-0264](0264-iteration-116-the-reveal-is-a-retargeted-travel.md) — the caret reveal is one
  retargetable pixel travel: a new press adds its distance, a re-measured frame replaces the
  remainder, and an unpainted row is estimated from the nearest painted one, so a crossing animates in
  both directions at any key-repeat cadence.
- [ADR-0265](0265-iteration-116-fn-arrows-are-page-and-line-keys.md) — macOS delivers `Fn`+arrows
  as the named Page Up/Page Down/Home/End keys; the page keys reuse the viewport page turn and leave
  the caret alone, and Home/End move the caret to the source line edges.
- [ADR-0266](0266-iteration-117-decoration-caches-follow-history-moves.md) — undo, redo and every
  ordinary edit rebase the live spell-check and find ranges by the text difference, so a decoration
  survives the revision move instead of blinking until the next asynchronous pass.
- [ADR-0267](0267-iteration-117-the-cleanup-diff-has-its-own-scrollbar.md) — the plugin transform
  preview draws the app's own vertical scrollbar from the diff list's measured extent rather than a
  fixed row pitch.
- [ADR-0268](0268-iteration-117-a-code-block-pans-as-one-measured-block.md) — a wrap-off fenced block
  pans by one shared extent measured from its widest painted row, and the wheel is accepted over every
  row of the block.
- [ADR-0269](0269-iteration-117-a-context-menus-owner-keeps-the-hover-ground.md) — the tree/flat row,
  tab, document control or sort control whose context menu is open keeps the hover ground while the
  overlay owns the pointer.
- [ADR-0270](0270-iteration-117-underscore-emphasis-uses-commonmark-intraword-rule.md) — `_` and `__`
  project as emphasis and strong with CommonMark's intraword prohibition, so `snake_case` stays
  literal and the caret reveal follows the delimiters.
- [ADR-0271](0271-iteration-117-vault-selector-order-and-temporary-section.md) — the vault selector
  orders by persisted last-opened timestamps and puts the managed temporary workspace below its own
  rule, above the unchanged bottom actions.
- [ADR-0272](0272-iteration-118-the-diff-thumb-starts-at-the-files-height.md) — the cleanup diff list
  seeds unmeasured rows with the row's baseline height so the scrollbar describes the whole file from
  the first frame instead of growing while the reader scrolls.
- [ADR-0273](0273-iteration-118-a-cleanup-edit-must-change-bytes.md) — a cleanup edit whose
  replacement equals the bytes it replaces is dropped before transport, and the cleanup unifies every
  thematic break spelling to `---`.
- [ADR-0274](0274-iteration-118-one-thematic-break-rule.md) — one `is_thematic_break` accepts any run
  of three or more `-`/`*`/`_` with spaces for the display map, separator, row renderer and minimap.
- [ADR-0275](0275-iteration-118-the-formula-cover-bleeds-past-advances.md) — the inline-formula source
  cover grows a line-scaled 1–3 px on each horizontal side, where glyph ink and the spell wave reach
  past the advance rectangle.
- [ADR-0276](0276-iteration-118-typed-emphasis-markers-toggle-the-selection.md) — typing `*` or `_`
  over a Markdown selection uses the existing emphasis toggle instead of replacing the words.
- [ADR-0277](0277-iteration-118-the-file-view-can-belong-to-the-vault.md) — the tree-or-flat choice
  can be stored in the vault session behind an opt-in setting, with the app-wide flag as the
  fallback.
- [ADR-0278](0278-iteration-119-the-version-patch-is-the-iteration.md) — the version's patch number is
  the iteration (`0.1.119`), the build and scripts refuse a mismatch, and no suffix or `v` prefix is
  added.
- [ADR-0279](0279-iteration-119-the-release-body-is-the-changelog.md) — the manual release publishes
  tag `<version>` and uses the iteration's CHANGELOG section as its body, after the three-platform
  gates and builds.
- [ADR-0280](0280-iteration-119-transform-notices-are-host-text.md) — transform notices are host
  message ids plus the edit count; guest free text and the “one Undo step” tail leave the UI.
- [ADR-0281](0281-iteration-119-per-file-read-aloud-plans.md) — one active plan per window plus a
  per-document store of paused plans, with a file-change guard and tab speakers.
- [ADR-0282](0282-iteration-119-the-dependency-policy-names-its-accepted-risks.md) — the dependency
  gate takes its compatible updates, versions internal path edges and names every accepted
  advisory with the pinned dependency that owns it.
- [ADR-0283](0283-iteration-119-correction-the-formula-cover-bleeds-only-into-whitespace.md) — the
  inline-formula source cover bleeds only into whitespace, so a bracket written flush against
  `$…$` is not clipped by the cover.
- [ADR-0284](0284-iteration-119-actions-stay-manual-on-the-temporary-repository.md) — every workflow
  is `workflow_dispatch`-only and Dependabot stays off while this is the temporary repository; the
  event triggers are commented with the permanent repository as their home.
- [ADR-0285](0285-iteration-120-the-read-aloud-row-is-dismissed-per-note.md) — the Read Aloud row
  was first made per note; superseded by ADR-0286, which keys the row and the plan by tab.
- [ADR-0286](0286-iteration-120-read-aloud-plans-and-rows-belong-to-tabs.md) — Read Aloud plans, rows,
  chunk positions and highlights belong to tabs; one shared audio pipeline follows the tab that
  started it, and starting audio elsewhere pauses the previous plan.
- [ADR-0287](0287-iteration-120-tab-state-glyphs-are-decoration.md) — a tab's speaker and padlock
  are painted inside the label click target, so they activate the tab and pass the context menu
  through instead of leaving an inert strip.
- [ADR-0288](0288-iteration-121-the-thumb-extent-is-a-document-wide-wrap-ratio-and-a-short-minimap-names-the-row-under-the-pointer.md)
  — the thumb and every position are document-wide **visual rows**: per-block spans and a prefix
  table make the mapping continuous at block edges, the extent no longer depends on the screen, a
  track press centres the thumb, and a short minimap click names the row under the pointer.
- [ADR-0289](0289-iteration-122-huge-vaults-reconcile-linearly-index-in-batches-show-live-progress-and-free-forgotten-caches.md)
  — large vaults reconcile through O(1) snapshot lookups and cached sidebar projections, initial
  indexing audits metadata before reading bodies and batches SQLite upserts with busy timeouts, the
  save slot shows live `Indexing files {indexed}/{total}` progress while indexing, and forgetting a
  vault safely removes its derived cache directory in the background under the instance lock.
- [ADR-0290](0290-iteration-123-tab-chrome-polish-grouped-undo-unified-caret-reveal-find-fixes-and-split-panes.md)
  — tab controls share one 24 px box and labels end with `…`; popup `×` only dismisses; vertical
  tabs stay in the right pane; fenced code draws find outlines; grouped undo reveals the edit; one
  reveal rule for arrows/typing/undo; find field selects all on focus; tabs own ordered split panes
  with per-pane Read Aloud rows and a locked layout.
- [ADR-0291](0291-iteration-123-the-debug-bridge-reports-split-panes-and-screenshots-share-one-abstraction.md)
  — the debug bridge reports the painted split panes and drives open/activate/close through the
  reader's own flows, and screenshots go through one abstraction (`capture.py`) with a Windows GDI
  and a macOS CoreGraphics + `screencapture` backend behind it; supersedes the Windows-only
  screenshot clause of ADR-0169.
- [ADR-0292](0292-iteration-124-caret-reveal-distinguishes-adjacent-crossing-from-far-landing-and-spotlight-servicing-is-window-level.md)
  — one caret reveal rule: the one-row estimate is used only for an unpainted row adjacent to the
  visible window, far unpainted targets land once by index, and stale captures or an in-flight
  landing are not re-measured; search-field drag/release is serviced by a window-level mouse
  listener so Spotlight selection works through the occluding card; the debug bridge gains `paste`
  and `drag` and reports Spotlight selection/caret/bounds.
- [ADR-0293](0293-iteration-125-caret-reveal-rename-undo-links-formulas-svg-find-and-scrollbar.md)
  — wrapped blocks reveal by shaped caret geometry, all edited keys queue a reveal, and a paste
  landing owns the viewport while in flight; rename lanes drag-select through a window pointer
  listener; platform typing uses grouped undo with a 2 s cap; link insertion is `Cmd/Ctrl+Shift+K`
  so plain `Cmd+K` keeps the case-transform chord; sidebar filter changes follow the active file;
  editor scrollbar gestures freeze block heights; formula cover bleed skips delimiters and block
  formula rows take the raster height; SVG is validated and kept vector or rasterised to
  PNG/WebP/JPEG for media and base64; find fields use the focused caret side and one fixed
  `StyledText` layout.
- [ADR-0294](0294-iteration-126-inline-formula-reflow-placeholder.md)
  — inline formulas collapse to a byte-preserving, unbreakable width placeholder sized to the
  rendered picture when the caret does not touch them, so prose wraps around the rendered formula
  without side gaps or a blank second row; formula rows re-prepare when an image result lands,
  typography or column width changes; tables and raw-source mode keep the old presentation.
- [ADR-0295](0295-iteration-127-hidpi-rasterisation-logical-image-size.md)
  — `InlineImageState::Ready` stores logical CSS size while the BGRA buffer carries HiDPI samples;
  the decode worker rasterises SVG (up to 2×, bounded by a 4 MiB per-image budget) and formulas
  (144 DPI at 1×, 192 DPI at 2×) at the window's device scale published through one atomic, with
  cache invalidation and stale-result rejection on a scale change; the paint hot path adds only one
  float compare per frame.
- [ADR-0296](0296-iteration-128-formulas-reveal-i18n-themes-and-image-zoom.md)
  — leading LaTeX scripts are normalised with `{}`; formula rasters carry a baseline fraction and
  align to the text baseline; inline placeholders use byte-exact beam search; wrapped caret reveal
  uses painted line height and edit outcomes route through `platform_edit_applied`; empty tab and
  native menus are localised; code blocks stop applying emphasis; 44 Nexus/Rex themes are imported
  and adapted, Settings uses horizontal theme rails (Horizon first, rail wheel consumed without
  scrolling the page) and coloured icon tiles; the fullscreen image viewer zooms with wheel and
  corner controls and pans by left-drag with an open/closed hand cursor; Git changes/history rows
  open copy menus at the pointer.
- [ADR-0297](0297-iteration-129-locked-split-tabs-caret-free-embeds-table-find-and-ignored-dimming.md)
  — locked tabs refuse file changes in every pane while pane focus switching stays allowed;
  `![[…]]` embeds stay rendered under the caret and show raw Markdown only in Source mode; table
  find/replace navigation resolves per-cell painted geometry and find replacements cancel the
  queued caret reveal; Git-ignored folders, descendants and nested rules are dimmed from one
  `git check-ignore` batch with a derived theme-aware `text.ignored` colour.
- [ADR-0298](0298-iteration-130-display-targeted-rasters-cpu-gpu-cache-budget.md)
  — SVG rasters are display-size × DPR with a 64 px bucket and lazy, flicker-free re-rasterisation
  on wider columns; the image cache budgets 64 MiB CPU and 128 MiB CPU + estimated GPU, protects
  on-screen rasters, evicts other documents first, retries `Failed` after 30 s and keys files by
  `(mtime, len)`; raster photos over 16.78 MP decode and downscale to the display box with
  `fast_image_resize` (cross-platform) using `into_rgba8()`; worker channels shrink to 4; parsed
  `usvg::Tree` caching is deferred; `gpui-pre` moves to 0.3.16.
