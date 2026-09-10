#!/usr/bin/env bash
set -euo pipefail

pass=0
fail=0

check() {
  local label="$1"
  shift
  if "$@"; then
    printf 'PASS: %s\n' "$label"
    pass=$((pass + 1))
  else
    printf 'FAIL: %s\n' "$label"
    fail=$((fail + 1))
  fi
}

not_grep() {
  local pattern="$1"
  shift
  ! grep -RInE "$pattern" "$@" >/dev/null 2>&1
}

grep_q() {
  local pattern="$1"
  shift
  grep -RInE "$pattern" "$@" >/dev/null 2>&1
}

check "workspace manifest exists" test -f Cargo.toml
check "toolchain pinned" grep_q 'channel = "1\.98\.0"' rust-toolchain.toml
check "Cargo.lock committed (handbook Gate 0)" test -f Cargo.lock
check "generated target artifacts are ignored source, not repository content" bash -c '
  grep -Eq "^/?target/?$|^target/" .gitignore &&
  if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    ! git ls-files target | grep -q .
  else
    true
  fi
'
check "no nested git directory" bash -c '! find . -mindepth 2 -type d -name .git -print -quit | grep -q .'
check "no source TODO/FIXME/unimplemented markers" not_grep 'TODO|FIXME|todo!\(|unimplemented!\(' crates
check "vault operations re-exported" grep_q 'create_folder, create_note, move_to, move_to_trash, rename, validate_rename_stem' crates/core/src/vault/mod.rs
check "reconcile APIs re-exported" bash -c 'grep -q "full_reconcile, full_reconcile_after_rename, reconcile_snapshot_after_known_rename" crates/core/src/vault/mod.rs'
check "watcher rename echo is normalized before external-delta handling" grep_q 'reconcile_snapshot_after_known_rename' crates/app/src/ui/window.rs
check "Git rename preflight checks file history" grep_q 'GitRequest::HasHistory' crates/app/src/ui/window.rs
check "Git rename is serialized through git mv" grep_q 'move_command.args\(\["mv", "--"\]\)' crates/app/src/git/command.rs
check "Git history enables rename and copy detection" bash -c 'grep -q '"'"'"--find-renames"'"'"' crates/app/src/git/command.rs && grep -q '"'"'"--find-copies"'"'"' crates/app/src/git/command.rs'
check "search FTS schema carries relative path" grep_q 'file_name, title, rel_path, body' crates/search-index/src/schema.rs
check "search final-token prefix is host generated and privileged" grep_q '\{file_name title rel_path\}' crates/search-index/src/query.rs
check "query intelligence stays inside search-index" test -f crates/search-index/src/query_intelligence.rs
check "query correction uses FTS vocabulary instead of a second tokenizer" grep_q "fts5vocab\(main, 'notes_fts', 'col'\)" crates/search-index/src/vocab.rs
check "theme constants do not call non-const gpui::rgba" not_grep '^pub const .*gpui::rgba\(' crates/app/src/ui/shell.rs
check "shell colors are semantic theme handles" grep_q 'ThemeColorToken\(ThemeColorRole::Background\)' crates/app/src/ui/shell.rs
check "portable classic theme preserves reference editor color" grep_q '"background": "#1C2127FF"' crates/app/assets/themes/inkvault-classic.json
check "portable classic theme preserves reference tab color" grep_q '"tab_bar.background": "#282C34FF"' crates/app/assets/themes/inkvault-classic.json
check "portable classic theme preserves reference selection color" grep_q '"element.selected": "#272B2FFF"' crates/app/assets/themes/inkvault-classic.json
check "portable classic theme preserves reference pink accent" grep_q '"accent": "#FF82B2FF"' crates/app/assets/themes/inkvault-classic.json
check "portable classic theme preserves reference blue accent" grep_q '"link": "#2F80F2FF"' crates/app/assets/themes/inkvault-classic.json
check "transparent custom titlebar enabled" grep_q 'appears_transparent: true' crates/app/src/bootstrap.rs
check "macOS traffic-light position explicit" grep_q 'traffic_light_position: Some\(' crates/app/src/bootstrap.rs
check "custom topbar is a native drag control area" grep_q 'window_control_area\(WindowControlArea::Drag\)' crates/app/src/ui/window.rs
check "configured UI font is applied at window roots" grep_q 'font_family\(self\.settings\.ui_font_family\.clone\(\)\)|font_family\(ui_font_family\)' crates/app/src/ui/window.rs
check "default UI font token is centralized" grep_q 'UI_FONT_FAMILY: &str = "PT Sans"' crates/app/src/ui/shell.rs
check "editor readable width uses an 83ch GPUI font metric" bash -c 'grep -q "EDITOR_READABLE_COLUMNS: f32 = 83.0" crates/app/src/ui/editor.rs && grep -q "ch_advance(editor_font_id" crates/app/src/ui/window.rs && grep -q "readable_content_width(ch_advance)" crates/app/src/ui/window.rs'
check "body text uses soft wrapping" grep_q '\.whitespace_normal\(\)' crates/app/src/ui/window.rs
check "editor and fenced code use handbook soft-wrap semantics" bash -c 'test "$(grep -c "whitespace_normal()" crates/app/src/ui/window.rs)" -ge 2'
check "editor uses GPUI ListState" grep_q 'editor_list: ListState' crates/app/src/ui/window.rs
check "editor renders via GPUI list()" grep_q 'let editor_list = list\(' crates/app/src/ui/window.rs
check "editor ListState remeasures changed rows" grep_q 'editor_list\.splice\(' crates/app/src/ui/window.rs
check "event pump redraw is conditional" grep_q 'if workspace\.tick\(cx\)' crates/app/src/ui/window.rs
check "visible new-note button uses direct entity listener" grep_q 'fn new_note_button' crates/app/src/ui/window.rs
check "visible new-folder button uses direct entity listener" grep_q 'fn new_folder_button' crates/app/src/ui/window.rs
check "new-note click invokes create flow directly" grep_q 'this\.spawn_create\(false\)' crates/app/src/ui/window.rs
check "new-folder click invokes create flow directly" grep_q 'this\.spawn_create\(true\)' crates/app/src/ui/window.rs
check "create target follows selected tree context" bash -c 'grep -q "fn spawn_create" crates/app/src/ui/window.rs && grep -A8 "fn spawn_create" crates/app/src/ui/window.rs | grep -q "self.vault.create_parent()"'
check "selected folder parent resolver exists" grep_q 'pub fn create_parent' crates/app/src/models/vault_model.rs
check "new item expands its parent folder" grep_q 'insert\(parent\.relative_path\.0\.to_string\(\)\)' crates/app/src/ui/window.rs
check "create flow reconciles immediately after filesystem create" grep_q 'full_reconcile\(&root, &baseline\)' crates/app/src/ui/window.rs
check "mock placeholder controls removed from workspace chrome" not_grep 'placeholder_(icon_)?button|not implemented yet|is deferred' crates/app/src/ui/window.rs
check "initial index reports unreadable notes instead of silently returning zero" grep_q 'initial search indexing skipped unreadable note' crates/app/src/ui/window.rs
check "external vault deltas drive incremental reindex" grep_q 'reindex_vault_deltas\(&deltas\)' crates/app/src/ui/window.rs
check "inactive code-fence markers are hidden" grep_q 'inactive_code_fence_markers_are_hidden' crates/core/tests/display_map_golden.rs
check "focused code block reveals both fences" grep_q 'focusing_code_body_reveals_both_fences_without_unstyling_body' crates/core/tests/display_map_golden.rs
check "active heading keeps semantic block style" grep_q 'active_line_is_raw_source_without_losing_semantic_style' crates/core/tests/display_map_golden.rs
check "fenced code metadata reaches renderer" grep_q 'CodeBlockPart::OpeningFence' crates/app/src/ui/window.rs
check "code block copy control writes clipboard" grep_q 'code-copy-' crates/app/src/ui/window.rs
check "tab close controls use durable close contract" grep_q 'request_close_tab\(tab_id, cx\)' crates/app/src/ui/window.rs
check "tab close waits for an in-flight save instead of queueing a conflicting duplicate" grep_q 'save_in_flight\.contains_key\(&document_id\)' crates/app/src/ui/window.rs
check "tab close flushes edits made during an in-flight save" grep_q 'flush_latest = self\.pending_tab_close\.contains_key' crates/app/src/ui/window.rs
check "conflict reload completes a pending close" grep_q 'close_pending_tabs_for_document\(document_id\)' crates/app/src/ui/window.rs
check "stale pending close cannot close a flow that navigated elsewhere" grep_q 'still_points_to_document' crates/app/src/ui/window.rs
check "rename command is keyboard-accessible" grep_q 'KeyBinding::new\("f2", RenameSelected' crates/app/src/keymap.rs
check "inline rename field renders a blinking caret" grep_q 'RenameSurface|clamp_char_boundary|caret = caret\.bg\(TEXT\)' crates/app/src/ui/window.rs
check "rename caret is scoped to the initiating surface" grep_q 'edit\.surface == RenameSurface::(Tree|Header)' crates/app/src/ui/window.rs
check "rename no longer uses focus outline geometry" not_grep 'tree-rename-|border_color\(LINK\).*rename' crates/app/src/ui/window.rs
check "blur interactions commit rename instead of silently dropping it" grep_q 'rename_edit\.is_some\(\) && !.*commit_rename\(\)' crates/app/src/ui/window.rs
check "unused set_editor_cursor helper removed" not_grep 'fn set_editor_cursor' crates/app/src/ui/window.rs
check "known rename reconcile preserves file identity" grep_q 'full_reconcile_after_rename' crates/core/src/vault/reconcile.rs
check "note rename identity regression test exists" grep_q 'app_initiated_note_rename_preserves_file_identity_and_emits_rename_delta' crates/core/tests/vault_integration.rs
check "folder rename descendant identity regression test exists" grep_q 'app_initiated_folder_rename_preserves_descendant_identities' crates/core/tests/vault_integration.rs
check "search click preserves pending jump" grep_q 'this\.search\.pending_jump = Some\(pending\.clone\(\)\)' crates/app/src/ui/window.rs
check "keyboard global-search activation preserves current match metadata" grep_q 'pending_jump = file_id\.map' crates/app/src/ui/window.rs
check "search jump defers scrolling until list sync" grep_q 'pending_scroll_line' crates/app/src/models/editor_view_state.rs crates/app/src/ui/window.rs
check "search jump chooses earliest current-source occurrence" grep_q 'locate_current_match_prefers_earliest_current_occurrence_across_terms' crates/search-index/tests/query_builder.rs
check "legacy glyph caret removed" not_grep 'CARET_GLYPH' crates/app/src/ui/editor_block.rs crates/app/src/ui/window.rs
check "editor caret uses text layout position" grep_q 'position_for_index\(caret_byte\)' crates/app/src/ui/window.rs
check "editor caret is one physical logical pixel wide" grep_q 'size\(px\(1\.0\), caret_layout\.line_height\(\)\)' crates/app/src/ui/window.rs
check "inline code paragraph regression test exists" grep_q 'inline_code_does_not_turn_the_entire_paragraph_into_a_code_block' crates/app/src/ui/editor_block.rs
check "create note/folder reconcile regression test exists" grep_q 'create_note_and_folder_are_immediately_visible_after_reconcile_scan' crates/core/tests/vault_integration.rs
check "selected-folder create regression test exists" grep_q 'create_note_uses_the_selected_folder_as_parent' crates/core/tests/vault_integration.rs
check "Markdown note extension hidden in tab chrome" grep_q 'file_stem\(\)' crates/app/src/ui/tab_bar.rs
check "old full-document editor scroll container removed" not_grep 'editor-scroll.*overflow_y_scroll' crates/app/src/ui/window.rs
check "boot-fix3 dead path warning is addressed" grep_q 'Failed to open \{\}: \{message\}' crates/app/src/ui/window.rs
check "old unused VaultModel path_item helper removed" not_grep 'pub fn path_item' crates/app/src/models/vault_model.rs
check "embedded GPUI asset source is installed" bash -c 'grep -q "Application::new()" crates/app/src/main.rs && grep -q "with_assets(assets::Assets)" crates/app/src/main.rs'
check "SVG icon asset source exists" grep_q 'impl AssetSource for Assets' crates/app/src/assets.rs
check "top/tab/sidebar controls use SVG icon helper" grep_q 'icons::icon\(' crates/app/src/ui/window.rs
check "tab labels are clipped with ellipsis" grep_q 'text_ellipsis\(\)' crates/app/src/ui/window.rs
check "tabs synchronize the tree selection" grep_q 'self\.vault\.selected_node = self\.vault\.active_file\(\)' crates/app/src/ui/window.rs
check "tree selected style has one cached source of truth" bash -c 'grep -q "let selected_node = self.vault.selected_node;" crates/app/src/ui/window.rs && grep -q "let selected = selected_node == Some(id);" crates/app/src/ui/window.rs'
check "tree rows have explicit vertical centering" grep_q '\.items_center\(\)' crates/app/src/ui/window.rs
check "tree chrome matches Obsidian-style disclosure-only rows" bash -c '! grep -q "kind_icon" crates/app/src/ui/window.rs && grep -q "tree-disclosure-placeholder" crates/app/src/ui/window.rs'
check "tree folder disclosure is independent from row click" grep_q 'tree-disclosure-' crates/app/src/ui/window.rs
check "tree double click enters rename or expands folder" grep_q 'fn on_tree_double_click' crates/app/src/ui/window.rs
check "tree left mouse dispatch separates single and double click without trailing on_click" bash -c 'grep -q "event.click_count >= 2" crates/app/src/ui/window.rs && ! grep -q "on_click(cx.listener(move |this, _, window, cx| this.on_tree_click" crates/app/src/ui/window.rs'
check "editor title enters header-scoped inline rename" grep_q 'begin_rename_on\(file_id, RenameSurface::Header\)' crates/app/src/ui/window.rs
check "pointer hit test uses GPUI shaped layout" grep_q 'index_for_position\(position\)' crates/app/src/ui/window.rs
check "pointer hit test maps visible text back to Markdown source" grep_q 'visible_byte_to_source\(block, visible\)' crates/app/src/ui/window.rs
check "mouse drag selection has a source anchor" grep_q 'mouse_selection_anchor: Option<SourceOffset>' crates/app/src/ui/window.rs
check "mouse move extends editor selection" grep_q 'extend_editor_selection' crates/app/src/ui/window.rs
check "editor context menu exists" grep_q 'ContextMenuTarget::Editor' crates/app/src/ui/window.rs
check "editor context menu exposes clipboard actions" grep_q 'context-(cut|copy|paste|select-all)' crates/app/src/ui/window.rs
check "clipboard shortcuts remain cross-platform" grep_q 'KeyBinding::new\("ctrl-c", Copy' crates/app/src/keymap.rs
check "code copy gives transient feedback" grep_q 'show_notice\("Code copied"\)' crates/app/src/ui/window.rs
check "fenced code blank-line regression test exists" grep_q 'fenced_code_keeps_blank_lines_in_one_block_and_propagates_language' crates/core/tests/display_map_golden.rs
check "fenced code close-marker regression test exists" grep_q 'fenced_code_only_closes_with_matching_marker_and_sufficient_width' crates/core/tests/display_map_golden.rs
check "fenced code accepts indented fences while rejecting invalid backtick info" grep_q 'fenced_code_accepts_indented_fences_but_rejects_backticks_in_info_string' crates/core/tests/display_map_golden.rs
check "global search has a back-to-tree control" grep_q 'search-back-to-tree' crates/app/src/ui/window.rs
check "display map propagates code language metadata" grep_q 'code_language: Option<String>' crates/core/src/display_map/model.rs
check "syntax highlighter uses existing regex workspace dependency" grep_q 'regex\.workspace = true' crates/app/Cargo.toml
check "app lock entry contains regex" bash -c "awk '/name = \\\"inkvault-app\\\"/{f=1} f&&/name = /&&NR>1&&seen{exit} f{print; seen=1}' Cargo.lock | grep -q '\\\"regex\\\"'"
check "syntax highlight aliases are tested" grep_q 'language_aliases_are_normalized' crates/app/src/ui/syntax.rs
check "syntax highlight spans are non-overlapping" grep_q 'rust_highlights_keywords_strings_numbers_and_comments_without_overlap' crates/app/src/ui/syntax.rs
check "selection and syntax compose into non-overlapping GPUI highlights" grep_q 'syntax_and_selection_highlights_form_a_non_overlapping_partition' crates/app/src/ui/editor_block.rs
check "collapsed replacement hit testing is source-addressable" grep_q 'replacement_hit_maps_to_nearest_replaced_source_edge' crates/core/src/display_map/hit_test.rs
check "hidden display runs do not consume hit-test width" grep_q 'hidden_run_does_not_consume_visible_bytes' crates/core/src/display_map/hit_test.rs

check "navigation tabs have stable flow IDs and per-flow history" grep_q 'struct NavigationTab|pub back: Vec<FileId>|pub forward: Vec<FileId>' crates/app/src/models/vault_model.rs
check "normal navigation replaces current flow instead of opening a tab" bash -c 'grep -q "NavigationDisposition::CurrentTab" crates/app/src/ui/window.rs && grep -q "self.vault.navigate_active(file_id)" crates/app/src/ui/window.rs'
check "explicit tree context action is the only new-tab entry point" grep_q 'context-open-new-tab|NavigationDisposition::NewTab' crates/app/src/ui/window.rs
check "tab-strip plus/new-tab mock removed" not_grep 'tab-add|new-tab-button|icons::PLUS' crates/app/src/ui/window.rs
check "back and forward editor controls route through flow history" bash -c 'grep -q "editor-back" crates/app/src/ui/window.rs && grep -q "editor-forward" crates/app/src/ui/window.rs && grep -q "navigate_history(back)" crates/app/src/ui/window.rs'
check "session persists navigation flows by path" grep_q 'tab_flows: Vec<SessionTab>|active_tab_index' crates/core/src/session.rs
check "navigation histories are bounded" grep_q 'NAVIGATION_HISTORY_LIMIT: usize = 100' crates/app/src/models/vault_model.rs
check "unreferenced clean documents are pruned after bounded-history eviction" grep_q 'prune_unreferenced_clean_documents' crates/app/src/models/vault_model.rs crates/app/src/ui/window.rs
check "session view-state LRU is bounded to 200" grep_q 'RECENT_FILE_VIEW_LIMIT: usize = 200' crates/core/src/session.rs
check "newer session schema is protected from overwrite" grep_q 'newer_session_schema_is_not_overwritten_by_an_older_binary' crates/core/src/session.rs
check "session writes coalesce for one second" grep_q 'SESSION_WRITE_DELAY: Duration = Duration::from_secs\(1\)' crates/app/src/ui/window.rs
check "session writes skip unchanged snapshots" grep_q 'self\.vault\.session != self\.last_persisted_session' crates/app/src/ui/window.rs
check "session writes run off the foreground thread" grep_q 'session_write_thread = Some\(thread::spawn' crates/app/src/ui/window.rs
check "clean shutdown performs final session flush" grep_q 'impl Drop for WorkspaceWindow' crates/app/src/ui/window.rs
check "scroll restore uses exact GPUI ListOffset" grep_q 'scroll_to\(ListOffset' crates/app/src/ui/window.rs
check "floating scroll-to-top control is conditional" bash -c 'grep -q "editor.scrolled_from_top" crates/app/src/ui/window.rs && grep -q "editor-scroll-top" crates/app/src/ui/window.rs'
check "scroll-to-top SVG is embedded" bash -c 'test -f crates/app/assets/icons/arrow-up.svg && grep -q "arrow-up.svg" crates/app/src/assets.rs'
check "tree sort mode persists in session" grep_q 'tree_sort: TreeSortMode' crates/core/src/session.rs
check "tree default sort keeps folders first with deterministic lowercase name order" bash -c 'grep -q "default_with_folders_first" crates/app/src/ui/file_tree.rs && grep -q "to_lowercase" crates/app/src/ui/file_tree.rs && grep -q "a.name.cmp" crates/app/src/ui/file_tree.rs'
check "tree sort control cycles real sort state" grep_q 'this\.vault\.tree_sort = this\.vault\.tree_sort\.next\(\)' crates/app/src/ui/window.rs
check "collapse-tree control clears expanded paths" grep_q 'this\.vault\.expanded\.clear\(\)' crates/app/src/ui/window.rs
check "sidebar renderer owns activity rail and tree as one shell" bash -c 'grep -q "fn render_sidebar" crates/app/src/ui/window.rs && grep -A190 "fn render_sidebar" crates/app/src/ui/window.rs | grep -q "RAIL_WIDTH" && grep -A190 "fn render_sidebar" crates/app/src/ui/window.rs | grep -q "render_tree(cx)" && grep -q "!editor_focus_active && self.app.sidebar_visible" crates/app/src/ui/window.rs'
check "tree context exposes move trash and reveal" bash -c 'grep -q "context-move" crates/app/src/ui/window.rs && grep -q "context-trash" crates/app/src/ui/window.rs && grep -q "context-reveal" crates/app/src/ui/window.rs'
check "dirty affected notes flush before file operations" grep_q 'Saving affected notes before file operation' crates/app/src/ui/window.rs
check "move uses identity-preserving known-operation reconcile" bash -c 'grep -q "move_to(&root, &from" crates/app/src/ui/window.rs && test "$(grep -c "full_reconcile_after_rename" crates/app/src/ui/window.rs)" -ge 3'
check "trash uses OS Trash domain operation" grep_q 'move_to_trash\(&root, &from\)' crates/app/src/ui/window.rs
check "move preserves note identity regression test exists" grep_q 'app_initiated_note_move_preserves_file_identity_and_emits_rename_delta' crates/core/tests/vault_integration.rs
check "folder move preserves descendant identity regression test exists" grep_q 'app_initiated_folder_move_preserves_descendant_identities' crates/core/tests/vault_integration.rs
check "global search rows are exactly two fixed visual lines" bash -c 'grep -q "SEARCH_RESULT_HEIGHT: f32 = 54.0" crates/app/src/ui/search_panel.rs && test "$(grep -c "\.h(rems(20.0 / 16.0))" crates/app/src/ui/window.rs)" -ge 2'
check "global search first line uses presentation file name" grep_q 'display_name_for_search_path\(&hit\.relative_path\)' crates/app/src/ui/window.rs
check "global search snippet is forced to one line" grep_q 'single_line_snippet\(&hit\.snippet\)' crates/app/src/ui/window.rs
check "global search match background is rendered" grep_q 'background_color: Some\(Hsla::from\(SEARCH_MATCH_BG\)\)' crates/app/src/ui/window.rs
check "search highlight ranges merge overlaps" grep_q 'overlapping_search_terms_merge_into_non_overlapping_highlights' crates/app/src/ui/search_panel.rs
check "tab-flow architecture deviation is documented" test -f docs/adr/0002-navigation-flow-tabs.md

check "iteration-5 settings are backward-compatible via serde defaults" grep_q '#\[serde\(default\)\][[:space:]]*pub struct AppSettings|#\[serde\(default\)\]' crates/core/src/session.rs
check "sidebar width handbook bounds are centralized" bash -c 'grep -q "SIDEBAR_MIN_WIDTH: f32 = 180.0" crates/core/src/session.rs && grep -q "SIDEBAR_MAX_WIDTH: f32 = 480.0" crates/core/src/session.rs && grep -q "SIDEBAR_DEFAULT_WIDTH: f32 = 280.0" crates/core/src/session.rs'
check "known vault list is deduplicated without forgetting older vaults" bash -c 'grep -q "pub fn remember_vault" crates/core/src/session.rs && grep -q "recent_vaults_are_deduplicated_newest_first_without_forgetting_known_vaults" crates/core/src/session.rs && ! grep -q "RECENT_VAULT_LIMIT" crates/core/src/session.rs'
check "successful workspace startup remembers vault" grep_q 'app\.settings\.remember_vault\(init\.root\.native\.clone\(\)\)' crates/app/src/ui/window.rs
check "vault manager launches from footer gear/name workflow" bash -c 'grep -q "vault-switcher-trigger" crates/app/src/ui/window.rs && grep -q "vault-manager-open" crates/app/src/ui/window.rs && grep -q "open_vault_manager" crates/app/src/bootstrap.rs'
check "vault switcher lists persisted recent vaults" grep_q 'self\.app\.settings\.recent_vaults\.iter\(\)\.cloned\(\)' crates/app/src/ui/window.rs
check "vault switch manager action has required Russian label" grep_q 'Управление хранилищем…' crates/app/src/ui/window.rs
check "landing manager has recent-vault pane" grep_q 'landing-recent-vault-' crates/app/src/ui/window.rs
check "landing manager exposes create/open/sync/language shell" bash -c 'grep -q "landing-create-vault" crates/app/src/ui/window.rs && grep -q "landing-open-vault" crates/app/src/ui/window.rs && grep -q "landing-sync" crates/app/src/ui/window.rs && grep -q "landing-language" crates/app/src/ui/window.rs'
check "landing replaces its own root after successful vault preparation" grep_q 'source_window\.update\(cx, move \|_, window, app\|' crates/app/src/ui/window.rs
check "manager routes switching through live workspace" grep_q 'workspace\.request_vault_switch\(path, window\.window_handle\(\), cx\)' crates/app/src/ui/window.rs
check "vault switching waits for durable saves" bash -c 'grep -q "struct PendingVaultSwitch" crates/app/src/ui/window.rs && grep -q "Saving notes before switching vaults" crates/app/src/ui/window.rs && grep -q "SaveIntent::CloseFlush" crates/app/src/ui/window.rs'
check "vault switching replaces current workspace root rather than opening a second vault window" grep_q 'window\.replace_root\(app, move \|window, cx\|' crates/app/src/ui/window.rs
check "vault switching rechecks durable state after target preparation" bash -c 'grep -q "let can_replace" crates/app/src/ui/window.rs && grep -q "New edits arrived while opening the next vault" crates/app/src/ui/window.rs'
check "folder rail button restores file-tree mode" bash -c 'grep -A55 "fn rail_open_vault_button" crates/app/src/ui/window.rs | grep -q "show_file_tree"'
check "folder top button restores file-tree mode" bash -c 'grep -A20 "fn top_open_vault_button" crates/app/src/ui/window.rs | grep -q "show_file_tree"'
check "sidebar hidden state is enforced before rail/tree rendering" bash -c 'grep -q "!editor_focus_active && self.app.sidebar_visible" crates/app/src/ui/window.rs && grep -q "when_some(sidebar" crates/app/src/ui/window.rs'
check "sidebar visibility is vault-owned with an app fallback" bash -c 'grep -q "pub sidebar_visible: bool" crates/core/src/session.rs && grep -q "pub sidebar_visible: bool" crates/core/src/vault/metadata.rs && grep -q "presentation.sidebar_visible = self.app.sidebar_visible" crates/app/src/ui/window.rs && ! grep -q "normal_sidebar_visible" crates/app/src/ui/window.rs'
check "sidebar resize handle uses horizontal resize cursor" bash -c 'grep -q "sidebar-resize-handle" crates/app/src/ui/window.rs && grep -q "CursorStyle::ResizeLeftRight" crates/app/src/ui/window.rs'
check "sidebar resize is clamped and persists on drag end" bash -c 'grep -q "clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH)" crates/app/src/ui/window.rs && grep -A10 "fn end_sidebar_resize" crates/app/src/ui/window.rs | grep -q "persist_app_settings"'
check "settings gear uses embedded svg" bash -c 'test -f crates/app/assets/icons/settings.svg && grep -q "icons/settings.svg" crates/app/src/assets.rs && grep -q "vault-settings-trigger" crates/app/src/ui/window.rs'
check "settings overlay occludes workspace hit testing" bash -c 'grep -A90 "fn render_settings_overlay" crates/app/src/ui/window.rs | grep -q "occlude()"'
check "settings interface page mutates real sidebar/status settings" bash -c 'grep -q "settings-sidebar-visible" crates/app/src/ui/window.rs && grep -q "settings-status-visible" crates/app/src/ui/window.rs'
check "settings editor page mutates persisted font size" bash -c 'grep -q "settings-font-smaller" crates/app/src/ui/window.rs && grep -q "settings-font-larger" crates/app/src/ui/window.rs && grep -q "editor_font_size" crates/app/src/ui/window.rs'
check "settings files page mutates real tree sort" grep_q 'settings-tree-sort' crates/app/src/ui/window.rs
check "status-bar setting affects actual status bar" grep_q 'if !self\.app\.settings\.show_status_bar' crates/app/src/ui/window.rs
check "context menu explicitly occludes underlying hitboxes" bash -c 'grep -A35 "fn render_context_menu" crates/app/src/ui/window.rs | grep -q "occlude()"'
check "context menu has visible hover and active states" bash -c 'grep -A25 "let item_base" crates/app/src/ui/window.rs | grep -q "hover" && grep -A25 "let item_base" crates/app/src/ui/window.rs | grep -q "active"'
check "quick-open overlay also occludes underlying hitboxes" bash -c 'grep -B5 -A12 "\.occlude()" crates/app/src/ui/window.rs | grep -q "MODAL_WIDTH"'
check "legacy app settings regression test covers additive workspace/font fields" grep_q 'legacy_settings_load_missing_font_and_workspace_fields_from_defaults' crates/core/src/session.rs
check "iteration-5 GPUI scroll surfaces are stateful before scroll behavior" bash -c 'for id in landing-recent-scroll landing-main-scroll vault-switcher-scroll settings-content-scroll; do grep -A12 "id(\"$id\")" crates/app/src/ui/window.rs | grep -q "overflow_y_scroll()" || exit 1; done'
check "context-menu active styling is attached after a stable element id" bash -c 'grep -A20 "let item_base = |id:" crates/app/src/ui/window.rs | grep -q "\.id(id)" && grep -A20 "let item_base = |id:" crates/app/src/ui/window.rs | grep -q "\.active("'
check "settings overlay return type matches its stateful root" bash -c 'grep -A5 "fn render_settings_overlay" crates/app/src/ui/window.rs | grep -q "gpui::Stateful<gpui::Div>"'
check "vault-manager action buttons render their labels" grep_q '\.child\(button_label\)' crates/app/src/ui/window.rs
check "GPUI 0.2.2 live-resize chrome avoids truncating text-overflow path" not_grep '\.text_ellipsis\(\)' crates/app/src/ui/window.rs
check "live-resize chrome uses one-line clipping workaround" bash -c 'test "$(grep -c "\.whitespace_nowrap()" crates/app/src/ui/window.rs)" -ge 12'
check "redundant UI sidebar default constant removed" not_grep 'DEFAULT_TREE_WIDTH' crates/app/src/ui/sidebar.rs
check "Cyrillic search highlight regression guards UTF-8 byte boundaries" grep_q 'cyrillic_highlights_are_utf8_byte_boundaries' crates/app/src/ui/search_panel.rs

check "global search keeps a separate logical input-focus state" grep_q 'pub input_focused: bool' crates/app/src/models/search_state.rs
check "editor click releases global-search typing focus without destroying search mode" bash -c 'grep -A14 "fn begin_editor_selection" crates/app/src/ui/window.rs | grep -q "search.input_focused = false" && grep -q "search_captures_keyboard" crates/app/src/ui/window.rs'
check "global search input can explicitly reclaim typing focus" grep_q 'global-search-input' crates/app/src/ui/window.rs
check "Markdown Enter routes through smart list continuation" grep_q 'insert_markdown_newline' crates/app/src/ui/window.rs crates/core/src/document/editor_adapter.rs
check "smart list continuation has bullet task and ordered-list regressions" bash -c 'grep -q "markdown_enter_continues_non_empty_bullets_and_clears_empty_bullets" crates/core/tests/editor_properties.rs && grep -q "markdown_enter_continues_tasks_and_ordered_lists" crates/core/tests/editor_properties.rs'
check "inactive unordered list markers project as typographic bullets" grep_q 'label: "• ".to_owned()' crates/core/src/display_map/builder.rs
check "typographic list bullet remains source-addressable" grep_q 'inactive_unordered_list_marker_is_typographic_bullet_but_source_addressable' crates/core/tests/display_map_golden.rs
check "Markdown formatting commands are centralized as actions" bash -c 'grep -q "ToggleBold" crates/app/src/commands.rs && grep -q "ToggleItalic" crates/app/src/commands.rs && grep -q "ToggleHeading3" crates/app/src/commands.rs'
check "bold and italic shortcuts are cross-platform" bash -c 'grep -q "KeyBinding::new(\"cmd-b\", ToggleBold" crates/app/src/keymap.rs && grep -q "KeyBinding::new(\"ctrl-b\", ToggleBold" crates/app/src/keymap.rs && grep -q "KeyBinding::new(\"cmd-i\", ToggleItalic" crates/app/src/keymap.rs && grep -q "KeyBinding::new(\"ctrl-i\", ToggleItalic" crates/app/src/keymap.rs'
check "formatting mutations stay in EditorAdapter" bash -c 'grep -q "toggle_markdown_wrap" crates/core/src/document/editor_adapter.rs && grep -q "toggle_markdown_heading" crates/core/src/document/editor_adapter.rs'
check "formatting has UTF-8 and heading regressions" bash -c 'grep -q "markdown_wrap_toggles_selection_without_splitting_utf8" crates/core/tests/editor_properties.rs && grep -q "markdown_heading_toggle_targets_current_line" crates/core/tests/editor_properties.rs'
check "font catalog enumerates installed fonts off the GPUI thread" bash -c 'grep -q "FontCatalogWorker::spawn" crates/app/src/ui/window.rs && grep -q "inkvault-font-catalog" crates/app/src/font_catalog.rs && ! grep -q "text_system().all_font_names()" crates/app/src/ui/window.rs'
check "app settings persist separate interface tree and editor font families" bash -c 'grep -q "pub ui_font_family: String" crates/core/src/session.rs && grep -q "pub tree_font_family: String" crates/core/src/session.rs && grep -q "pub editor_font_family: String" crates/core/src/session.rs'
check "app settings persist separate interface tree and editor sizes" bash -c 'grep -q "pub ui_font_size: f32" crates/core/src/session.rs && grep -q "pub tree_font_size: f32" crates/core/src/session.rs && grep -q "Editor font size" crates/app/src/ui/window.rs'
check "settings expose installed-font pickers for all three typography targets" bash -c 'grep -q "FontSettingTarget::Interface" crates/app/src/ui/window.rs && grep -q "FontSettingTarget::Tree" crates/app/src/ui/window.rs && grep -q "FontSettingTarget::Editor" crates/app/src/ui/window.rs && grep -q "font-choice-" crates/app/src/ui/window.rs'
check "tree rows use persisted tree typography" bash -c 'grep -q "font_family(tree_font_family.clone())" crates/app/src/ui/window.rs && grep -q "text_size(rems(tree_font_size / 16.0))" crates/app/src/ui/window.rs'
check "editor blocks select persisted editor/code family" bash -c 'grep -q "let text_font_family = if prepared.use_code_font" crates/app/src/ui/window.rs && grep -q "font_family(text_font_family.to_owned())" crates/app/src/ui/window.rs'
check "workspace chrome uses persisted interface font size" grep_q 'ui_text_px\(&self\.app\.settings' crates/app/src/ui/window.rs
check "file tree uses a virtualized GPUI ListState" bash -c 'grep -q "tree_list: ListState" crates/app/src/ui/window.rs && grep -q "list(self.tree_list.clone()" crates/app/src/ui/window.rs && ! grep -q "tree_scroll: ScrollHandle" crates/app/src/ui/window.rs'
check "tree and editor custom scroll thumbs use conditional logical metrics" bash -c 'grep -q "ScrollbarKind::Tree" crates/app/src/ui/window.rs && grep -q "ScrollbarKind::Editor" crates/app/src/ui/window.rs && grep -q "if visible_units >= total_units" crates/app/src/ui/window.rs && grep -q "if stable_visible_units >= total_units" crates/app/src/ui/window.rs'
check "editor scrollbar uses stable whole-document source units independent from minimap" bash -c 'grep -q "editor_scrollbar_units" crates/app/src/ui/window.rs && grep -q "source_line_count" crates/app/src/ui/window.rs && grep -q "scrollbar_progress_from_units" crates/app/src/ui/window.rs && grep -q "scrollbar_drag_started" crates/app/src/ui/window.rs && grep -q "scrollbar_drag_ended" crates/app/src/ui/window.rs'
check "tree projection is cached across editor scroll renders" bash -c 'grep -q "struct TreeProjectionCache" crates/app/src/ui/window.rs && grep -q "tree_projection_cache" crates/app/src/ui/window.rs'
check "plugin transform comparison uses one paired virtualized preview list" bash -c 'grep -q "transform_diff_list: ListState" crates/app/src/ui/window.rs && grep -q "let diff = list(" crates/app/src/ui/window.rs && grep -q "before_lines.get(index)" crates/app/src/ui/window.rs && grep -q "after_lines.get(index)" crates/app/src/ui/window.rs && ! grep -q "transform_before_list: ListState" crates/app/src/ui/window.rs'
check "minimap code rows preserve code surface background" bash -c 'grep -q "MinimapRowBackground::Code" crates/app/src/minimap/worker.rs && grep -q "code_background" crates/app/src/minimap/rasterizer.rs && grep -q "fenced_code_rows_keep_continuous_code_surface_background" crates/app/src/minimap/rasterizer.rs'
check "minimap wheel uses accelerated editor ListState scrolling" bash -c 'grep -q "MINIMAP_WHEEL_SCROLL_MULTIPLIER" crates/app/src/ui/window.rs && grep -q "scroll_editor_from_minimap_wheel" crates/app/src/ui/window.rs && grep -q "self.editor_list.scroll_by" crates/app/src/ui/window.rs'
check "workspace focus mode has an ADR and a transient block target" bash -c 'test -f docs/adr/0007-transient-workspace-block-focus-mode.md && grep -q "WorkspaceBlockTarget::Editor" crates/app/src/ui/window.rs && grep -q "FOCUS_EXPAND" crates/app/src/ui/icons.rs'
check "custom scrollbar thumb is rounded and vertically draggable" bash -c 'grep -q "tree-scrollbar-thumb" crates/app/src/ui/window.rs && grep -q "editor-scrollbar-thumb" crates/app/src/ui/window.rs && grep -A35 "fn render_scrollbar" crates/app/src/ui/window.rs | grep -q "rounded_full" && grep -q "CursorStyle::ResizeUpDown" crates/app/src/ui/window.rs'
check "iteration-6 Git integration research is bundled" test -f docs/architecture/inkvault-git-integration-research-v1.md
check "Git research keeps commands off the GPUI thread and uses porcelain v2" bash -c 'grep -q "serialized background worker" docs/architecture/inkvault-git-integration-research-v1.md && grep -q "porcelain=v2" docs/architecture/inkvault-git-integration-research-v1.md'
check "Git history preview research preserves live document state" grep_q 'ephemeral read-only projection' docs/architecture/inkvault-git-integration-research-v1.md
check "Git research treats vault paths literally" grep_q 'GIT_LITERAL_PATHSPECS=1' docs/architecture/inkvault-git-integration-research-v1.md
check "Git research records the command-line safety spike" grep_q 'Iteration 6 command spike' docs/architecture/inkvault-git-integration-research-v1.md


# Iteration 7: editor viewport stability, interaction polish, async search/font work, and Git MVP.
check "newline edits preserve the editor logical top anchor" bash -c 'grep -A90 "fn sync_editor_list" crates/app/src/ui/window.rs | grep -q "logical_scroll_top" && grep -A90 "fn sync_editor_list" crates/app/src/ui/window.rs | grep -q "scroll_to(anchor)"'
check "small line-count changes splice instead of resetting the whole virtual list" bash -c 'grep -A90 "fn sync_editor_list" crates/app/src/ui/window.rs | grep -q "abs_diff(block_count) > 8" && grep -A90 "fn sync_editor_list" crates/app/src/ui/window.rs | grep -q "editor_list.*splice\|\.splice"'
check "editor scrollbar avoids measure_all and uses the stable source-unit path that supersedes measured visible-row bounds" bash -c '! grep -Fq ".measure_all(" crates/app/src/ui/window.rs && grep -A45 "fn editor_scrollbar_units" crates/app/src/ui/window.rs | grep -q "logical_scroll_top" && ! grep -A45 "fn editor_scrollbar_units" crates/app/src/ui/window.rs | grep -q "bounds_for_item"'
check "double click selects words and triple click selects logical lines" bash -c 'grep -q "click_count >= 3" crates/app/src/ui/window.rs && grep -q "select_word_at" crates/core/src/document/editor_adapter.rs && grep -q "select_line_at" crates/core/src/document/editor_adapter.rs'
check "UTF-8 word and line selection regressions exist" bash -c 'grep -q "double_click_word_selection_is_utf8_safe" crates/core/tests/editor_properties.rs && grep -q "triple_click_line_selection_excludes_line_ending" crates/core/tests/editor_properties.rs'
check "code blocks have outer top and bottom breathing room" bash -c 'grep -q "is_code && round_top" crates/app/src/ui/window.rs && grep -q "content = content.mt_1" crates/app/src/ui/window.rs && grep -q "content = content.mb_1" crates/app/src/ui/window.rs'
check "font picker is virtualized and does not shape every row in its own font" bash -c 'grep -A95 "fn render_font_picker" crates/app/src/ui/window.rs | grep -q "let rows = list" && ! grep -A95 "fn render_font_picker" crates/app/src/ui/window.rs | grep -q "font_family(family.clone())"'
check "global-search editor highlighting runs on a coalescing background worker" bash -c 'grep -q "inkvault-editor-search-highlight" crates/app/src/search_highlight.rs && grep -q "while let Ok(newer) = rx.try_recv" crates/app/src/search_highlight.rs && grep -q "maybe_dispatch_search_highlights" crates/app/src/ui/window.rs'
check "search highlighting is revision and generation guarded" bash -c 'grep -A35 "fn apply_search_highlight_result" crates/app/src/ui/window.rs | grep -q "generation" && grep -A35 "fn apply_search_highlight_result" crates/app/src/ui/window.rs | grep -q "revision"'
check "search result navigation preserves global-search sidebar mode" bash -c 'grep -A130 "fn activate_search_selection" crates/app/src/ui/window.rs | grep -q "SearchMode::Global =>" && grep -A130 "fn activate_search_selection" crates/app/src/ui/window.rs | grep -q "self.search.input_focused = false" && grep -A65 "fn render_global_search" crates/app/src/ui/window.rs >/dev/null'
check "Git process execution is isolated behind a background worker" bash -c 'grep -q "inkvault-git" crates/app/src/git/worker.rs && ! grep -q "Command::new" crates/app/src/ui/window.rs'
check "Git commands use literal pathspecs and disable terminal prompts" bash -c 'grep -q "GIT_LITERAL_PATHSPECS" crates/app/src/git/command.rs && grep -q "GIT_TERMINAL_PROMPT" crates/app/src/git/command.rs'
check "Git commands have a bounded execution timeout" bash -c 'grep -q "GIT_COMMAND_TIMEOUT" crates/app/src/git/command.rs && grep -q "child.kill" crates/app/src/git/command.rs'
check "Git repo initialization is explicit and parent-repo safe" bash -c 'grep -q "InheritedRepository" crates/app/src/git/command.rs && grep -q "git-init-vault" crates/app/src/ui/window.rs'
check "Git commit remains file-scoped including untracked intent-to-add" bash -c 'grep -q -- "--intent-to-add" crates/app/src/git/command.rs && grep -q "commit.*--only\|args(\[\"commit\", \"--only\"" crates/app/src/git/command.rs'
check "Git history preview is read-only and restore is one editor transaction" bash -c 'grep -q "PREVIEW" crates/app/src/ui/window.rs && grep -q "replace_all_as_transaction" crates/app/src/ui/window.rs && grep -q "replace_all_restore_is_a_single_undo_transaction" crates/core/tests/editor_properties.rs'
check "Git history exposes date line stats preview and restore controls" bash -c 'grep -q "git-history-popup" crates/app/src/ui/window.rs && grep -q "entry.added" crates/app/src/ui/window.rs && grep -q "entry.deleted" crates/app/src/ui/window.rs && grep -q "icons::PLAY" crates/app/src/ui/window.rs'
check "Git status work is skipped during historical preview" bash -c 'grep -A12 "fn maybe_dispatch_git_status" crates/app/src/ui/window.rs | grep -q "editor_is_historical_preview"'
check "iteration-7 minimap research is bundled" test -f docs/architecture/inkvault-minimap-research-v1.md
check "minimap plan rejects a second text editor and full-list measurement" bash -c 'grep -q "source-derived block minimap" docs/architecture/inkvault-minimap-research-v1.md && grep -q "measure_all()" docs/architecture/inkvault-minimap-research-v1.md && grep -q "второй editor" docs/architecture/inkvault-minimap-research-v1.md'
check "minimap plan uses bounded async snapshots and source-line mapping" bash -c 'grep -q "coalescing worker" docs/architecture/inkvault-minimap-research-v1.md && grep -q "source-line viewport mapping" docs/architecture/inkvault-minimap-research-v1.md && grep -q "maximum 4096\|максимум 4096" docs/architecture/inkvault-minimap-research-v1.md'
check "minimap research records primary VS Code Zed and GPUI sources" bash -c 'grep -q "github.com/microsoft/vscode" docs/architecture/inkvault-minimap-research-v1.md && grep -q "github.com/zed-industries/zed" docs/architecture/inkvault-minimap-research-v1.md && grep -q "docs.rs/gpui/0.2.2" docs/architecture/inkvault-minimap-research-v1.md'

# Iteration 8: file-scoped Git hardening, global reading mode, low-priority minimap, and editor indentation.
check "Iteration-7 own dead-code warnings are consumed or removed" bash -c '! grep -q "pub fn projection(" crates/app/src/models/editor_view_state.rs && grep -A18 "GitResult::History" crates/app/src/ui/window.rs | grep -q "path" && grep -A18 "fn active_git_file_changed" crates/app/src/ui/window.rs | grep -q "document_revision" && grep -A12 "fn editor_is_historical_preview" crates/app/src/ui/window.rs | grep -q "preview.path"'
check "Git restore validates active path and closes history only after successful restore" bash -c 'grep -A65 "fn restore_git_preview" crates/app/src/ui/window.rs | grep -q "current_matches" && grep -A65 "fn restore_git_preview" crates/app/src/ui/window.rs | grep -q "history_open = false" && grep -A65 "fn restore_git_preview" crates/app/src/ui/window.rs | grep -q "Restored Git version from"'
check "Git commit message is the active filename only" bash -c 'grep -A25 "fn dispatch_git_commit" crates/app/src/ui/window.rs | grep -q "rsplit" && grep -A25 "fn dispatch_git_commit" crates/app/src/ui/window.rs | grep -q "message: file_name.to_owned"'
check "Git history follows back-forward and commit remains in history header" bash -c 'grep -q "render_git_navigation_controls(cx)" crates/app/src/ui/window.rs && grep -q "git-history-commit-now" crates/app/src/ui/window.rs && ! grep -q "git-commit-active-note" crates/app/src/ui/window.rs'
check "Git init callout uses blue outline instead of blue fill" bash -c 'grep -A55 "fn render_git_sidebar_callout" crates/app/src/ui/window.rs | grep -q "border_color(LINK)" && ! grep -A55 "fn render_git_sidebar_callout" crates/app/src/ui/window.rs | grep -q "\.bg(LINK)"'
check "Git preview badge includes selected commit date" bash -c 'grep -A70 "fn render_git_navigation_controls" crates/app/src/ui/window.rs | grep -q "PREVIEW ·" && grep -A70 "fn render_git_navigation_controls" crates/app/src/ui/window.rs | grep -q "committed_at"'
check "Git navigation resets stale preview and history generations" bash -c 'grep -A30 "fn reset_git_view_for_navigation" crates/app/src/ui/window.rs | grep -q "history_open = false" && grep -A30 "fn reset_git_view_for_navigation" crates/app/src/ui/window.rs | grep -q "preview_generation"'
check "Git command regression preserves unrelated staged files" bash -c 'grep -q "commit_history_and_historical_read_are_strictly_file_scoped" crates/app/src/git/command.rs && grep -q "unrelated staged state must survive" crates/app/src/git/command.rs'
check "global reading mode is persisted and exposed by a book SVG toggle" bash -c 'grep -q "pub reading_mode: bool" crates/core/src/session.rs && grep -q "icons::BOOK_OPEN" crates/app/src/ui/window.rs && grep -A16 "fn toggle_reading_mode" crates/app/src/ui/window.rs | grep -q "persist_app_settings"'
check "reading mode suppresses source-marker reveal and editing" bash -c 'grep -A70 "fn render_editor" crates/app/src/ui/window.rs | grep -q "reading_mode" && grep -A8 "fn editor_is_read_only" crates/app/src/ui/window.rs | grep -q "reading_mode"'
check "minimap mode and width are persisted with safe bounds" bash -c 'grep -q "pub minimap_mode: MinimapMode" crates/core/src/session.rs && grep -q "MINIMAP_WIDTH_MIN: f32 = 40.0" crates/core/src/session.rs && grep -q "MINIMAP_WIDTH_MAX: f32 = 96.0" crates/core/src/session.rs && grep -q "clamp(MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_MAX)" crates/core/src/session.rs'
check "minimap source scanning is coalesced on a dedicated worker" bash -c 'grep -q "inkvault-minimap" crates/app/src/minimap/worker.rs && grep -q "while let Ok(newer) = rx.try_recv" crates/app/src/minimap/worker.rs'
check "minimap snapshot is bounded and avoids text shaping" bash -c 'grep -q "MAX_MINIMAP_ROWS: usize = 4096" crates/app/src/minimap/model.rs && ! grep -R "StyledText\|TextLayout\|measure_all" crates/app/src/minimap crates/app/src/ui/minimap.rs >/dev/null'
check "minimap paints one cached image plus a separate viewport highlight" bash -c 'grep -q "window.paint_image" crates/app/src/ui/minimap.rs && grep -q "MinimapTextureCache" crates/app/src/ui/minimap.rs && grep -q "window.paint_quad" crates/app/src/ui/minimap.rs && grep -q "editor-minimap" crates/app/src/ui/window.rs && grep -q "minimap_width" crates/app/src/ui/window.rs'
check "minimap updates remain delayed off the typing path" bash -c 'grep -q "MINIMAP_UPDATE_DELAY: Duration = Duration::from_millis(400)" crates/app/src/ui/window.rs && grep -A90 "fn maybe_dispatch_minimap" crates/app/src/ui/window.rs | grep -q "MINIMAP_UPDATE_DELAY"'
check "minimap settings expose off auto always and width controls" bash -c 'grep -q "settings-minimap-mode" crates/app/src/ui/window.rs && grep -q "settings-minimap-narrower" crates/app/src/ui/window.rs && grep -q "settings-minimap-wider" crates/app/src/ui/window.rs'
check "Tab and Shift-Tab stay in EditorAdapter with regression coverage" bash -c 'grep -q "indent_selection_or_insert" crates/core/src/document/editor_adapter.rs && grep -q "unindent_selection_or_line" crates/core/src/document/editor_adapter.rs && grep -q "tab_indents_selected_lines_as_one_transaction" crates/core/tests/editor_properties.rs && grep -q "shift_tab_unindents_spaces_or_tab_without_normalizing_other_bytes" crates/core/tests/editor_properties.rs'

# Iteration 9: readable column, native menu/identity, whole-UI zoom, find, list wrapping,
# minimap fidelity correction, reading-position stability, and the next handbook editor slice.
check "native app identity and title are explicit" bash -c 'grep -q "app_id: Some(\"io.inkvault.app\".into())" crates/app/src/bootstrap.rs && grep -q "title: Some(\"InkVault\".into())" crates/app/src/bootstrap.rs && grep -q "set_window_title(\"InkVault\")" crates/app/src/ui/window.rs'
check "native menu exposes settings vault manager find link and zoom" bash -c 'grep -q "Settings…" crates/app/src/platform/app_menu.rs && grep -q "Vault Manager…" crates/app/src/platform/app_menu.rs && grep -q "Find in Note" crates/app/src/platform/app_menu.rs && grep -q "Open Link" crates/app/src/platform/app_menu.rs && grep -q "Zoom In" crates/app/src/platform/app_menu.rs'
check "native application menu is installed before launch" bash -c 'grep -q "platform::app_menu::install(cx)" crates/app/src/main.rs && grep -q "cx.activate(true)" crates/app/src/main.rs'
check "application zoom is persisted bounded and uses GPUI rem scaling" bash -c 'grep -q "pub ui_zoom: f32" crates/core/src/session.rs && grep -q "UI_ZOOM_MIN" crates/core/src/session.rs && grep -q "window.set_rem_size" crates/app/src/ui/window.rs && grep -q "Cmd/Ctrl+=\|cmd-=" crates/app/src/keymap.rs'
check "SVG icon sizing participates in rem zoom" grep_q 'rems\(size / 16\.0\)' crates/app/src/ui/icons.rs
check "reading mode preserves physical source-line anchor" bash -c 'grep -A24 "fn toggle_reading_mode" crates/app/src/ui/window.rs | grep -q "source_line_for_block_index" && grep -A24 "fn toggle_reading_mode" crates/app/src/ui/window.rs | grep -q "pending_scroll_source_line = Some(top_source_line)"'
check "file find has bounded worker and stale revision guards" bash -c 'grep -q "MAX_FIND_MATCHES: usize = 20_000" crates/app/src/find_in_file.rs && grep -q "inkvault-find-in-file" crates/app/src/find_in_file.rs && grep -A35 "fn apply_find_result" crates/app/src/ui/window.rs | grep -q "revision"'
check "file find exposes case word regex next previous and close controls" bash -c 'grep -q "find-case" crates/app/src/ui/window.rs && grep -q "find-word" crates/app/src/ui/window.rs && grep -q "find-regex" crates/app/src/ui/window.rs && grep -q "find-previous" crates/app/src/ui/window.rs && grep -q "find-next" crates/app/src/ui/window.rs && grep -q "find-close" crates/app/src/ui/window.rs'
check "Cmd Ctrl F is bound to in-file find" bash -c 'grep -q "KeyBinding::new(\"cmd-f\", FindInFile" crates/app/src/keymap.rs && grep -q "KeyBinding::new(\"ctrl-f\", FindInFile" crates/app/src/keymap.rs'
check "list soft-wrap uses a source-derived hanging content anchor" bash -c 'grep -q "list_content_start" crates/core/src/display_map/model.rs && grep -q "hanging_prefix_byte" crates/app/src/ui/editor_block.rs && grep -q "body_text" crates/app/src/ui/window.rs'
check "task checkbox click stays one editor transaction" bash -c 'grep -q "toggle_task_checkbox_at" crates/core/src/document/editor_adapter.rs && grep -q "task toggle is one undoable editor transaction\|task_checkbox_toggle" crates/core/tests/editor_properties.rs || grep -q "task_checkbox" crates/core/tests/editor_properties.rs'
check "internal link detection and navigation are keyboard and pointer accessible" bash -c 'grep -q "internal_link_at" crates/core/src/links.rs && grep -q "KeyBinding::new(\"cmd-enter\", OpenLink" crates/app/src/keymap.rs && grep -q "open_internal_link_at" crates/app/src/ui/window.rs'
check "minimap preserves projected whitespace texture without a paint-segment cap" bash -c 'grep -q "minimap_uses_rendered_projection_not_raw_markdown_classification" crates/app/src/minimap/worker.rs && ! grep -q "MAX_SEGMENTS_PER_ROW" crates/app/src/minimap/worker.rs && grep -q "whitespace_gaps_remain_background_pixels" crates/app/src/minimap/rasterizer.rs'
check "iteration-9 minimap follow-up records VS Code primary source" bash -c 'grep -q "github.com/microsoft/vscode" docs/architecture/inkvault-minimap-iteration-9-followup.md && grep -q "microsoft.github.io/monaco-editor" docs/architecture/inkvault-minimap-iteration-9-followup.md'
check "rem zoom architecture decision is recorded" test -f docs/adr/0003-rem-based-application-zoom.md

# Iteration 10: Git-history UX, vertical caret semantics, rich paste, indentation guides, and
# standalone settings. These are source-level structural guards; Cargo tests remain authoritative.
check "Git history cache preserves last loaded rows" bash -c 'grep -q "history_cache: HashMap" crates/app/src/models/git_state.rs && grep -A35 "GitResult::History" crates/app/src/ui/window.rs | grep -q "history_cache.insert" && grep -A45 "fn request_git_history" crates/app/src/ui/window.rs | grep -q "history_cache.get"'
check "Git history list is bounded to five visible rows" bash -c 'grep -A210 "fn render_git_history_popup" crates/app/src/ui/window.rs | grep -q "max_visible_rows = 5usize" && grep -A210 "fn render_git_history_popup" crates/app/src/ui/window.rs | grep -q "self.git_history_list.clone()"'
check "Git history has keyboard preview and read-only cancel" bash -c 'grep -q "fn step_git_history_preview" crates/app/src/ui/window.rs && grep -A80 "fn on_key_down" crates/app/src/ui/window.rs | grep -q "self.git.history_open" && grep -A250 "fn render_git_history_popup" crates/app/src/ui/window.rs | grep -q "git-history-cancel-preview"'
check "Git history icon reflects clean changed and preview states" bash -c 'grep -A70 "fn render_git_navigation_controls" crates/app/src/ui/window.rs | grep -q "WARNING" && grep -A70 "fn render_git_navigation_controls" crates/app/src/ui/window.rs | grep -q "LINK" && grep -A70 "fn render_git_navigation_controls" crates/app/src/ui/window.rs | grep -q "TEXT_MUTED"'
check "vertical editor movement preserves grapheme column" bash -c 'grep -q "pub fn move_vertical_line" crates/core/src/document/editor_adapter.rs && grep -q "vertical_line_movement_preserves_preferred_grapheme_column" crates/core/tests/editor_properties.rs && grep -q "vertical_line_movement_never_splits_emoji_graphemes" crates/core/tests/editor_properties.rs'
check "read-only typing attempts show a transient notice" bash -c 'grep -q "fn keystroke_attempts_edit" crates/app/src/ui/window.rs && grep -q "show_read_only_edit_notice" crates/app/src/ui/window.rs'
check "strong delimiters cannot degrade into single emphasis" bash -c 'grep -q "is_isolated_asterisk" crates/core/src/display_map/builder.rs && grep -q "strong_delimiters_are_never_reinterpreted_as_single_emphasis" crates/core/tests/display_map_golden.rs'
check "code-block spacing no longer depends on hidden fence state" bash -c 'python3 - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/window.rs").read_text()
start=s.index("fn render_editor_block")
chunk=s[start:start+22000]
assert chunk.index("if is_code") < chunk.index("else if is_hidden_only")
PY2'
check "tree and editor indentation guides are rendered" bash -c 'grep -q "indent_guide_count" crates/app/src/ui/editor_block.rs && grep -q "let mut indent_guides" crates/app/src/ui/window.rs && grep -q "let mut guide_layer" crates/app/src/ui/window.rs'
check "rich clipboard converts platform HTML to Markdown with plain fallback" bash -c 'grep -q "markdown_from_rich_clipboard" crates/app/src/rich_clipboard.rs && grep -q "converts_common_rich_text_to_markdown" crates/app/src/rich_clipboard.rs && grep -A25 "fn paste_editor_clipboard" crates/app/src/ui/window.rs | grep -q "unwrap_or(plain_text)"'
check "settings open in a standalone GPUI window" bash -c 'grep -q "pub struct SettingsWindow" crates/app/src/ui/window.rs && grep -q "pub fn open_settings_window" crates/app/src/bootstrap.rs && grep -A35 "fn open_settings" crates/app/src/ui/window.rs | grep -q "open_settings_window"'

# Iteration 11: Git-history polish, shaped visual-row caret movement, GPUI platform input/IME,
# source-only indentation guides, and persisted selection state.
check "Git history icon follows back and forward controls" bash -c 'python3 - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/window.rs").read_text()
start=s.index("fn render_topbar")
chunk=s[start:s.index("fn render_tabbar", start)]
assert chunk.index("editor-back") < chunk.index("editor-forward") < chunk.index("render_git_navigation_controls")
PY2'
check "Git history commit action is conditional on active-file changes" bash -c 'grep -A260 "fn render_git_history_popup" crates/app/src/ui/window.rs | grep -q "else if self.active_git_file_changed()"'
check "Git history active snapshot is visibly selected and stats are right-aligned" bash -c 'grep -A170 "fn render_git_history_popup" crates/app/src/ui/window.rs | grep -q "let active = selected || loading" && grep -A170 "fn render_git_history_popup" crates/app/src/ui/window.rs | grep -q "justify_end"'
check "Git history header collapses same-day range to one date" bash -c 'grep -A230 "fn render_git_history_popup" crates/app/src/ui/window.rs | grep -q "if oldest == newest" && grep -q "fn git_history_day_label" crates/app/src/ui/window.rs'
check "visual vertical caret movement uses exact shaped TextLayout coordinates" bash -c 'grep -q "fn move_vertical_caret_visual" crates/app/src/ui/window.rs && grep -A95 "fn move_vertical_caret_visual" crates/app/src/ui/window.rs | grep -q "position_for_index" && grep -A95 "fn move_vertical_caret_visual" crates/app/src/ui/window.rs | grep -q "index_for_position" && grep -q "editor_block_layouts" crates/app/src/ui/window.rs'
check "GPUI platform input bridge implements UTF-16 IME contract" bash -c 'grep -q "impl EntityInputHandler for WorkspaceWindow" crates/app/src/ui/window.rs && grep -q "ElementInputHandler::new" crates/app/src/ui/window.rs && grep -q "UTF16Selection" crates/app/src/ui/window.rs && grep -q "CoordinateMapper::new" crates/app/src/ui/window.rs'
check "IME marked-text edits coalesce into one undo transaction" bash -c 'grep -q "replace_composing" crates/core/src/document/editor_adapter.rs && grep -q "composition_undo" crates/core/src/document/editor_adapter.rs && grep -q "ime_composition_updates_form_one_undo_transaction" crates/core/tests/editor_properties.rs'
check "Stage-2 Unicode fixtures cover ZWJ emoji and Japanese composition" bash -c 'grep -q "utf16_roundtrip_handles_zwj_emoji_and_japanese" crates/core/tests/coordinates.rs && grep -q "japanese_ime_composition_replaces_marked_text_without_splitting_utf8" crates/core/tests/editor_properties.rs'
check "editor command keys close transient IME marked state" bash -c 'grep -A28 "let Some(document_id) = self.vault.active_document else" crates/app/src/ui/window.rs | grep -q "finish_ime_composition" || grep -q "A command key ends the current marked-text transaction" crates/app/src/ui/window.rs'
check "IME intermediate text is excluded from autosave and session snapshots" bash -c 'grep -A25 "fn maybe_autosave" crates/app/src/ui/window.rs | grep -q "self.ime_document != Some" && grep -A30 "fn capture_live_view_state_if_changed" crates/app/src/ui/window.rs | grep -q "self.ime_document == Some"'
check "editor indentation guides stop at the real source row" bash -c 'grep -A520 "fn render_editor_block" crates/app/src/ui/window.rs | grep -q "source_line" && grep -A520 "fn render_editor_block" crates/app/src/ui/window.rs | grep -q "line_height_px_for_mode(style, reading_mode).*font_scale"'
check "session view state persists selection anchor with schema-1 compatibility" bash -c 'grep -q "selection_anchor_offset: Option<usize>" crates/core/src/session.rs && grep -q "legacy_view_state_without_selection_anchor_deserializes" crates/core/src/session.rs && grep -q "editor_selection_anchor_offset" crates/app/src/ui/window.rs'
check "shaped TextLayout cache is published only after GPUI prepaint" bash -c 'python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/ui/window.rs").read_text()
start = s.index("impl Render for EditorSurface")
end = s.index("let editor_scrollbar =", start)
chunk = s[start:end]
assert "capture_layouts.borrow_mut().push(EditorBlockLayout" in chunk
assert "canvas(" in chunk
assert "EditorRowPrepaintCapture" not in s
paint = Path("crates/app/src/ui/editor_viewport_paint.rs").read_text()
assert "on_prepaint: Option<Rc<dyn Fn(Bounds<Pixels>)>>" not in paint
assert ".filter(|prefix| layout.len()" not in chunk
PY2'
check "all cached TextLayout consumers are downstream of paint-ready cache publication" bash -c 'python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/ui/window.rs").read_text()
assert "capture_layouts.borrow_mut().push(EditorBlockLayout" in s
consumer = s[s.index("fn bounds_for_range"):s.index("fn character_index_for_point", s.index("fn bounds_for_range"))]
assert ".editor_block_layouts" in consumer and ".borrow()" in consumer
assert "window.handle_input(" in s
start = s.index("if editor_accepts_platform_input")
paint = s[start:s.index("            .child(editor_scrollbar)", start)]
assert "canvas(" in paint and "move |bounds, _, window, app|" in paint and "window.handle_input(" in paint
PY2'
check "invalid IME ranges are inert before composition bookkeeping" bash -c 'grep -A30 "pub fn replace_composing" crates/core/src/document/editor_adapter.rs | grep -q "self.validate_offset(range.start)" && grep -q "rejected_ime_range_does_not_consume_redo_or_start_composition" crates/core/tests/editor_properties.rs'
check "platform UTF-16 adapter rejects stale out-of-document ranges" bash -c 'grep -A45 "fn editor_source_offset_from_utf16" crates/app/src/ui/window.rs | grep -q "if utf16 > total" && grep -q "platform_utf16_boundary_adapter_only_repairs_surrogate_split" crates/app/src/ui/window.rs'
check "keyboard caret navigation keeps shaped caret inside the editor viewport" bash -c 'grep -A70 "fn ensure_active_caret_visible" crates/app/src/ui/window.rs | grep -q "viewport_bounds" && grep -A70 "fn ensure_active_caret_visible" crates/app/src/ui/window.rs | grep -q "scroll_by" && grep -q "caret_visibility_scroll_delta_only_moves_after_crossing_viewport_edge" crates/app/src/ui/window.rs'
check "code block outer geometry is stable when fence markers toggle" bash -c 'grep -A35 "fn code_block_rounding" crates/app/src/ui/window.rs | grep -q "OpeningFence => true" && grep -A35 "fn code_block_rounding" crates/app/src/ui/window.rs | grep -q "ClosingFence => true" && grep -q "code_block_rounding_is_stable_when_fence_markers_toggle" crates/app/src/ui/window.rs'


# Iteration 12: code-block/indent fixes, image-backed minimap, and sectioned Spotlight.
check "code block language and copy controls have one opening-surface owner" bash -c 'grep -A35 "fn code_block_copy_range" crates/app/src/ui/window.rs | grep -q "CodeBlockPart::OpeningFence" && grep -q "code_block_header_controls_are_owned_only_by_opening_fence" crates/app/src/ui/window.rs'
check "editor indentation guides use measured editor-font space advance exactly once" bash -c 'grep -q "pub fn indent_guide_step(space_advance: f32)" crates/app/src/ui/editor_block.rs && grep -q "advance(editor_font_id" crates/app/src/ui/window.rs && grep -q "indent_space_advance" crates/app/src/ui/window.rs && grep -q "indent_guide_step(indent_space_advance)" crates/app/src/ui/window.rs && grep -q "indent_guide_step_is_exactly_four_measured_space_cells" crates/app/src/ui/editor_block.rs'
check "minimap v2 research is bundled" bash -c 'test -f docs/architecture/inkvault-minimap-research-v2.md && grep -q "Window::paint_image" docs/architecture/inkvault-minimap-research-v2.md && grep -q "viewport thumb" docs/architecture/inkvault-minimap-research-v2.md'
check "minimap rasterizes a revision/device-keyed bounded atlas into one retained RenderImage" bash -c 'grep -q "pub struct MinimapBitmap" crates/app/src/minimap/rasterizer.rs && grep -q "rasterize_sampled_atlas" crates/app/src/minimap/rasterizer.rs crates/app/src/ui/minimap.rs && grep -q "struct TextureIdentity" crates/app/src/ui/minimap.rs && grep -q "RenderImage::new" crates/app/src/ui/minimap.rs && grep -q "window.drop_image" crates/app/src/ui/minimap.rs && grep -q "window.paint_image" crates/app/src/ui/minimap.rs'
check "minimap viewport highlight is not baked into cached pixels" bash -c 'python3 - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/minimap.rs").read_text()
assert s.index("window.paint_image") < s.rindex("window.paint_quad")
assert "separate overlay" in s
PY2'
check "Spotlight research and ADR are bundled" bash -c 'test -f docs/architecture/inkvault-spotlight-research-v1.md && test -f docs/adr/0004-spotlight-unifies-quick-open-sources.md && grep -q "Spotlight" docs/adr/0004-spotlight-unifies-quick-open-sources.md'
check "Cmd Ctrl P Spotlight has commands paths content and frecency recents" bash -c 'grep -q "SearchMode::Spotlight" crates/app/src/models/search_state.rs && grep -q "spotlight_commands" crates/app/src/models/search_state.rs && grep -q "spotlight_paths" crates/app/src/models/search_state.rs && grep -q "spotlight_content" crates/app/src/models/search_state.rs && grep -q "spotlight_recent_files" crates/app/src/models/search_state.rs && grep -q "touch_spotlight_file" crates/core/src/session.rs'
check "Spotlight top commands expose numeric activation and Tab narrowing" bash -c 'grep -A90 "fn handle_spotlight_key" crates/app/src/ui/window.rs | grep -q "1.*2.*3.*4.*5" && grep -A90 "fn handle_spotlight_key" crates/app/src/ui/window.rs | grep -q "\"tab\"" && grep -q "enter_spotlight_scope" crates/app/src/ui/window.rs'
check "Spotlight content search reuses scoped generation-guarded FTS worker" bash -c 'grep -q "pub enum SearchScope" crates/search-index/src/model.rs && grep -q "search_scoped" crates/search-index/src/lib.rs && grep -A80 "fn maybe_dispatch_search" crates/app/src/ui/window.rs | grep -q "SearchScope::File" && grep -A80 "fn maybe_dispatch_search" crates/app/src/ui/window.rs | grep -q "SearchScope::Folder" && grep -A40 "fn apply_search_result" crates/app/src/ui/window.rs | grep -q "generation == self.search.generation"'
check "late Spotlight content preserves selection by stable item key" bash -c 'grep -q "SpotlightItemKey" crates/app/src/spotlight/model.rs && grep -q "restore_spotlight_selection" crates/app/src/models/search_state.rs && grep -q "late_content_publish_can_restore_selection_by_stable_path_key" crates/app/src/models/search_state.rs'
check "Spotlight frecency is bounded persisted and rename-aware" bash -c 'grep -q "SPOTLIGHT_FRECENCY_LIMIT" crates/core/src/session.rs && grep -q "spotlight_files: Vec<FrecencyEntry>" crates/core/src/session.rs && grep -q "rename_rewrites_spotlight_file_history" crates/core/src/session.rs'
check "Spotlight empty state bootstraps pre-frecency sessions from view-state LRU" bash -c 'grep -A120 "fn refresh_spotlight_fast" crates/app/src/ui/window.rs | grep -q "per_file_cursor_and_scroll_lru" && grep -A120 "fn refresh_spotlight_fast" crates/app/src/ui/window.rs | grep -q "recent_files.len() < 5"'
check "iteration-12 integration decisions are recorded" bash -c 'test -f docs/architecture/inkvault-spotlight-minimap-iteration-12.md && grep -q "source-space geometry" docs/architecture/inkvault-spotlight-minimap-iteration-12.md && grep -q "image-backed" docs/architecture/inkvault-spotlight-minimap-iteration-12.md && grep -q "Explicit deferrals" docs/architecture/inkvault-spotlight-minimap-iteration-12.md'
check "scoped FTS escapes SQL LIKE wildcard path characters" bash -c 'grep -q "escape_like(path" crates/search-index/src/lib.rs && grep -q "ESCAPE" crates/search-index/src/lib.rs && grep -q "folder_scope_escapes_sql_like_wildcards_in_paths" crates/search-index/tests/ranking.rs'


# Iteration 13: Git-history width, minimap geometry, rich clipboard bridge, Spotlight platform input.
check "Git history rows occupy the full list width" bash -c 'grep -A120 "fn render_git_history_popup" crates/app/src/ui/window.rs | grep -A8 "git-history-row-" | grep -q "w_full()" && ! grep -A8 "git-history-row-" crates/app/src/ui/window.rs | grep -q "mx_1()"'
check "short minimap documents keep fixed visual-row pitch from the top" bash -c 'grep -q "MINIMAP_VISUAL_ROW_PITCH_PX" crates/app/src/minimap/rasterizer.rs && grep -q "short_documents_pack_visual_rows_at_the_top_without_vertical_stretch" crates/app/src/minimap/rasterizer.rs'
check "long minimap sampling uses projected visual geometry rather than semantic prominence" bash -c 'grep -q "long_document_sampling_uses_geometric_representatives_including_blank_lines" crates/app/src/minimap/worker.rs && grep -q "visual_row_start" crates/app/src/minimap/model.rs && ! grep -q "existing_priority" crates/app/src/minimap/worker.rs'
check "macOS rich clipboard decodes AppleScript HTML data and inline styles" bash -c 'grep -q "decode_applescript_html_data" crates/app/src/rich_clipboard.rs && grep -q "decodes_macos_applescript_html_data_payload" crates/app/src/rich_clipboard.rs && grep -q "converts_inline_css_rich_text_markers" crates/app/src/rich_clipboard.rs'
check "Spotlight placeholder is presentation-only and caret is zero-width" bash -c 'python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/ui/window.rs").read_text()
start = s.index("let placeholder = match scope.as_ref().map(|scope| scope.kind)")
end = s.index("fn render_vault_switcher", start)
chunk = s[start:end]
assert "Placeholder is presentation only" in chunk
assert ".w(px(0.0))" in chunk
assert "prompt,\n                                        if self.caret_visible" not in chunk
PY2'
check "Spotlight uses GPUI platform UTF-16 input with marked-text state" bash -c 'python3 - <<"PY2"
from pathlib import Path
model = Path("crates/app/src/models/search_state.rs").read_text()
window = Path("crates/app/src/ui/window.rs").read_text()
assert "input_selection_utf16" in model and "input_marked_range_utf16" in model
handler = window[window.index("fn replace_and_mark_text_in_range"):window.index("fn bounds_for_range", window.index("fn replace_and_mark_text_in_range"))]
assert "replace_search_input_text" in handler
render = window[window.index("fn render_spotlight"):window.index("fn render_vault_switcher", window.index("fn render_spotlight"))]
assert "ElementInputHandler::new" in render and "window.handle_input" in render
PY2'
check "Spotlight and global search standard edit actions stay inside the active input" bash -c 'grep -q "copy_search_input_selection" crates/app/src/ui/window.rs && grep -q "paste_search_input_clipboard" crates/app/src/ui/window.rs && grep -A45 "fn on_select_all" crates/app/src/ui/window.rs | grep -q "select_all_search_input" && grep -q "fn search_accepts_platform_input" crates/app/src/ui/window.rs'

check "Iteration 13 integration decisions are recorded" bash -c 'test -f docs/architecture/inkvault-iteration-13-input-minimap-clipboard.md && grep -q "stable two-device-pixel pitch" docs/architecture/inkvault-iteration-13-input-minimap-clipboard.md && grep -q "EntityInputHandler" docs/architecture/inkvault-iteration-13-input-minimap-clipboard.md && grep -q "data HTML" docs/architecture/inkvault-iteration-13-input-minimap-clipboard.md'
check "Iteration 13 report is bundled" test -f docs/iteration_reports/inkvault-iteration-13-report.md

# Iteration 14: projection-faithful minimap, independent viewport/scrollbar geometry, stable thumb.
check "minimap derives visible cells from DisplayMap and the editor 83ch budget" bash -c 'grep -q "build_display_map(source, revision, usize::MAX)" crates/app/src/minimap/worker.rs && grep -q "minimap_effective_max_columns" crates/app/src/ui/window.rs && grep -q "EDITOR_READABLE_COLUMNS as usize" crates/app/src/ui/window.rs'
check "minimap represents wrapped visual rows and tiny character-cell patterns" bash -c 'grep -q "visible_text_wraps_to_the_editor_readable_column_budget" crates/app/src/minimap/worker.rs && grep -q "wrapped_single_source_line_occupies_multiple_minimap_rows" crates/app/src/minimap/rasterizer.rs && grep -q "glyph_pattern" crates/app/src/minimap/worker.rs'
check "minimap viewport highlight and editor scrollbar use separate coordinate models" bash -c 'python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/ui/window.rs").read_text()
view = s[s.index("fn minimap_viewport_rows"):s.index("fn scroll_editor_to_minimap_ratio")]
assert "editor_scrollbar_units" in view and "visual_row_for_source_units" in view
assert ".bounds_for_item(" not in view
drag = s[s.index("fn begin_minimap_drag"):s.index("fn editor_is_historical_preview")]
assert "scrollbar_drag_started" not in drag and "scrollbar_drag_ended" not in drag
ui = Path("crates/app/src/ui/minimap.rs").read_text()
assert ".max(2.0)" in ui and ".max(18.0)" not in ui
PY2'
check "editor scrollbar thumb fraction is stable across measured-row churn" bash -c 'python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/ui/window.rs").read_text()
units = s[s.index("fn editor_scrollbar_units"):s.index("/// Returns `(origin_y", s.index("fn editor_scrollbar_units"))]
assert "editor_scroll_visible_items" not in units
assert "minimap_snapshot" not in units
assert "visual_row_count" not in units
branch = s[s.index("ScrollbarKind::Editor => {", s.index("fn scrollbar_metrics")):s.index("fn begin_scrollbar_drag", s.index("fn scrollbar_metrics"))]
assert "editor_scrollbar_units" in branch
PY2'
check "reported minimap unused imports are removed" bash -c '! grep -q "pub use model::{MinimapSegmentKind" crates/app/src/minimap/mod.rs && ! grep -q "RenderImage, Rgba, Window" crates/app/src/ui/minimap.rs'
check "Iteration 14 minimap and scroll ownership decisions are recorded" bash -c 'test -f docs/architecture/inkvault-iteration-14-minimap-scroll-model.md && grep -q "visible projection, not raw Markdown classification" docs/architecture/inkvault-iteration-14-minimap-scroll-model.md && grep -q "separate systems" docs/architecture/inkvault-iteration-14-minimap-scroll-model.md'
check "Iteration 14 report is bundled" test -f docs/iteration_reports/inkvault-iteration-14-report.md


# Iteration 15: exact source-range Live Preview, Obsidian-style rich paste, independent minimap
# viewport/follow model, stable scrollbar units, and bounded embedded data-image rendering.
check "inline Live Preview reveal is scoped to exact source ranges" bash -c 'grep -q "build_display_map_with_cursor" crates/core/src/display_map/builder.rs && grep -q "inline_reveal_spans_at" crates/core/src/display_map/builder.rs && grep -q "cursor_reveals_only_the_inline_construct_it_is_inside" crates/core/tests/display_map_golden.rs && grep -q "cursor_reveal_cache_signature_changes_only_at_inline_boundaries" crates/core/tests/display_map_golden.rs'
check "Markdown highlight survives collapsed delimiters as semantic boundaries" bash -c 'grep -q "HiddenHighlight" crates/core/src/display_map/model.rs && grep -q "project_highlight" crates/core/src/display_map/builder.rs && grep -q "MARKDOWN_HIGHLIGHT_BG" crates/app/src/ui/editor_block.rs && grep -q "highlight_delimiters_hide_without_destroying_nested_strong_projection" crates/core/tests/display_map_golden.rs'
check "rich clipboard preserves Obsidian-style marks brackets and list continuation" bash -c 'grep -q "preserves_browser_citation_brackets_and_literal_stars" crates/app/src/rich_clipboard.rs && grep -q "generic_block_css_does_not_invent_semantic_bold_but_span_css_does" crates/app/src/rich_clipboard.rs && grep -q "list_line_breaks_keep_obsidian_style_continuation_indent" crates/app/src/rich_clipboard.rs && grep -q "block_content_inside_list_stays_under_the_list_item" crates/app/src/rich_clipboard.rs && grep -q "mark_tag_maps_to_obsidian_highlight_syntax" crates/app/src/rich_clipboard.rs'
check "embedded image cache identity is computed during DisplayMap projection" bash -c 'grep -q "EmbeddedImageContentKey" crates/core/src/display_map/model.rs && grep -q "content_key: embedded_image_content_key(target)" crates/core/src/display_map/builder.rs && grep -q "let key = image.content_key" crates/app/src/ui/window.rs && ! grep -q "fn inline_image_key" crates/app/src/inline_image.rs'
check "embedded data-image decoding is bounded coalesced and non-networked" bash -c 'grep -q "inkvault-inline-image" crates/app/src/inline_image.rs && grep -q "MAX_IMAGE_DIMENSION: u32 = 8192" crates/app/src/inline_image.rs && grep -q "MAX_DECODED_IMAGE_BYTES: usize = 64 \* 1024 \* 1024" crates/app/src/inline_image.rs && grep -q "INLINE_IMAGE_CACHE_MAX_BYTES: usize = 128 \* 1024 \* 1024" crates/app/src/inline_image.rs && grep -q "last_access" crates/app/src/inline_image.rs && grep -q "evict_ready_to_fit" crates/app/src/inline_image.rs && grep -q "one_content_key_coalesces_waiters_across_document_revisions" crates/app/src/inline_image.rs && grep -q "https://example.com/image.png" crates/app/src/inline_image.rs && grep -q "window.drop_image" crates/app/src/ui/window.rs'
check "minimap owns exact source-to-visual prefix and fixed-pitch sticky window" bash -c 'grep -q "source_visual_starts" crates/app/src/minimap/model.rs && grep -q "MINIMAP_VISUAL_ROW_PITCH_PX: u32 = 2" crates/app/src/minimap/model.rs && grep -q "follow_window_start" crates/app/src/ui/minimap.rs && grep -q "short_minimap_never_scrolls_into_blank_panel_space" crates/app/src/ui/minimap.rs && grep -q "long_minimap_follows_smoothly_without_quantized_texture_jumps" crates/app/src/ui/minimap.rs && grep -q "source_to_visual_mapping_remains_exact_when_raster_rows_are_sampled" crates/app/src/minimap/worker.rs'
check "scrollbar uses stable thumb extent plus fractional current-item position" bash -c 'python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/ui/window.rs").read_text()
units = s[s.index("fn editor_scrollbar_units"):s.index("/// Returns `(origin_y", s.index("fn editor_scrollbar_units"))]
assert "source_line_count" in units
assert "visible_units" in units and "within_item" in units
assert "minimap_snapshot" not in units and "visual_row_count" not in units
PY2'
check "inline range reveal refinement is recorded by accepted ADR-0005" bash -c 'test -f docs/adr/0005-inline-live-preview-reveals-by-source-range.md && grep -q "Status:\*\* Accepted" docs/adr/0005-inline-live-preview-reveals-by-source-range.md && grep -q "supersedes the handbook" docs/adr/0005-inline-live-preview-reveals-by-source-range.md'
check "Iteration 15 architecture and report are bundled" bash -c 'test -f docs/architecture/inkvault-iteration-15-minimap-rich-preview.md && test -f docs/iteration_reports/inkvault-iteration-15-report.md'


# Iteration 16: warning cleanup + narrow local WASM DocumentTransform plugin foundation.
check "Iteration 15 warning-only minimap/image leftovers are removed" bash -c '! grep -q "visual_start_ratio_for_source_line\|visual_end_ratio_for_source_line\|source_line_for_visual_ratio" crates/app/src/minimap/model.rs && ! grep -A8 "pub struct PreparedImage" crates/app/src/ui/editor_block.rs | grep -q "pub source:"'
check "plugin runtime is an isolated crate with no app/core/GPUI dependency" bash -c 'test -f crates/plugin-runtime/src/lib.rs && grep -q "wasmtime.workspace = true" crates/plugin-runtime/Cargo.toml && ! grep -Eq "inkvault-core|inkvault-app|inkvault-search-index|gpui" crates/plugin-runtime/Cargo.toml'
check "DocumentTransform WIT is one-shot value-in value-out with no live document authority" bash -c 'grep -q "run: func(input: transform-input)" wit/document-transform.wit && ! grep -q "resource document\|apply-edits\|snapshot:" wit/document-transform.wit && cmp -s wit/document-transform.wit sdk/wit/document-transform.wit'
check "host owns transform identity revision validation and one-transaction mutation" bash -c 'grep -q "pub expected_revision: Revision" crates/app/src/plugins/transform.rs && grep -q "pub document_id: DocumentId" crates/app/src/plugins/transform.rs && grep -q "apply_batch_as_transaction" crates/core/src/document/editor_adapter.rs && grep -q "stale_or_overlapping_batch_is_inert" crates/core/src/document/editor_adapter.rs'
check "local plugin install is fail-closed app-owned and supports enable disable uninstall" bash -c 'grep -q "reject_symlink(selected)" crates/app/src/plugins/store.rs && grep -q "fs::rename(&staging, &final_dir)" crates/app/src/plugins/store.rs && grep -q "pub fn set_enabled" crates/app/src/plugins/store.rs && grep -q "pub fn uninstall" crates/app/src/plugins/store.rs && grep -q "installed_bytes_are_immutable_until_the_plugin_is_removed" crates/app/src/plugins/store.rs && grep -q "install_rejects_symlinked_selected_component" crates/app/src/plugins/store.rs'
check "plugin execution stays off GPUI foreground behind bounded per-plugin lanes" bash -c 'grep -q "async_channel::bounded::<PluginWorkerRequest>" crates/app/src/plugins/worker.rs && grep -q "inkvault-plugin-dispatch" crates/app/src/plugins/worker.rs && grep -q "inkvault-plugin-lane" crates/app/src/plugins/worker.rs && grep -q "sync_channel" crates/app/src/plugins/worker.rs && grep -q "PluginWorkerRequest::Run" crates/app/src/plugins/worker.rs'
check "Settings and activity rail expose the complete local plugin lifecycle" bash -c 'grep -q "Install local plugin" crates/app/src/ui/window.rs && grep -q "set_plugin_enabled" crates/app/src/ui/window.rs && grep -q "uninstall_plugin" crates/app/src/ui/window.rs && grep -q "run_plugin_command_from_settings" crates/app/src/ui/window.rs && grep -q "rail_commands" crates/app/src/ui/window.rs && grep -q "result discarded" crates/app/src/ui/window.rs'
check "Rust SDK is dogfooded by the buildable Markdown Cleanup example" bash -c 'grep -q "inkvault-plugin-sdk" plugins/markdown-cleanup/Cargo.toml && grep -q "impl DocumentTransform for MarkdownCleanupPlugin" plugins/markdown-cleanup/src/lib.rs && grep -q "example_plugin_logic_runs_through_the_public_sdk_contract" plugins/markdown-cleanup/src/lib.rs && grep -q "wasm32-wasip2" plugins/markdown-cleanup/Justfile && test -f plugins/markdown-cleanup/README.md'
check "Markdown Cleanup keeps protected ranges and explicit lossy data URI behavior" bash -c 'grep -q "fn is_protected_start" crates/markdown-cleanup/src/lib.rs && grep -q "looks_like_base64_img_html" crates/markdown-cleanup/src/lib.rs && grep -q "both_modes_preserve_fenced_code_and_physical_line_breaks" crates/markdown-cleanup/src/lib.rs && grep -q "raw_html_base64_image_is_removed_but_other_raw_html_is_preserved" crates/markdown-cleanup/src/lib.rs'
check "Iteration 16 plugin activation boundary and implementation note are recorded" bash -c 'test -f docs/adr/0006-experimental-document-transform-plugin-runtime.md && grep -q "production/community release activation remains gated" docs/adr/0006-experimental-document-transform-plugin-runtime.md && test -f docs/architecture/inkvault-iteration-16-plugin-platform.md && test -f docs/architecture/inkvault-plugins-markdown-cleanup-supplement-v2.md'
check "Iteration 16 report is bundled" test -f docs/iteration_reports/inkvault-iteration-16-report.md


# Iteration 18 correction pass: measured scroll hot paths, minimap hit ownership/code surfaces,
# and Editor block-focus discoverability after target-host testing.
check "Iteration 18 keeps one source snapshot allocation per document revision" bash -c 'grep -q "struct SourceSnapshotCache" crates/app/src/models/editor_view_state.rs && grep -q "source_snapshot(document_id, revision" crates/app/src/ui/window.rs && grep -q "source_snapshot_is_loaded_once_per_revision" crates/app/src/models/editor_view_state.rs'
check "editor scroll root no longer rescans full document for status or source" bash -c 'python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/ui/window.rs").read_text()
prepare = s[s.index("    fn prepare_editor_surface("):s.index("    fn render_editor(", s.index("    fn prepare_editor_surface("))]
status = s[s.index("    fn render_status("):s.index("    fn render_spotlight_row(", s.index("    fn render_status("))]
assert ".source_snapshot(" in prepare
assert ".source_snapshot(" in status
assert "split_whitespace().count()" not in status
assert ".chars().count()" not in status
PY2'
check "editor and transform preview overdraw are bounded like viewport prefetch" bash -c 'grep -q "EDITOR_LIST_OVERDRAW_PX: f32 = 96.0" crates/app/src/ui/window.rs && grep -q "TRANSFORM_PREVIEW_OVERDRAW_PX: f32 = 96.0" crates/app/src/ui/window.rs && ! grep -q "px(720.0)" crates/app/src/ui/window.rs'
check "32ms session capture does not request a second repaint for every crossed line" bash -c 'grep -A55 "fn capture_live_view_state_if_changed" crates/app/src/ui/window.rs | grep -q "visual_state_changed" && ! grep -A55 "fn capture_live_view_state_if_changed" crates/app/src/ui/window.rs | grep -q "return session_changed"'
check "editor list does not deep-clone VisualBlock for every materialized row" bash -c '! grep -Fq "map_for_list.blocks[index].clone()" crates/app/src/ui/window.rs && grep -q "block_index: usize" crates/app/src/ui/window.rs && grep -q "fn block(&self) -> &VisualBlock" crates/app/src/ui/window.rs'
check "code-copy payload allocation is deferred until click" bash -c 'grep -q "fn code_block_copy_range" crates/app/src/ui/window.rs && ! grep -q "fn code_block_copy_text" crates/app/src/ui/window.rs && grep -A70 "if let Some(copy_range)" crates/app/src/ui/window.rs | grep -q "on_click" && grep -A70 "if let Some(copy_range)" crates/app/src/ui/window.rs | grep -q "to_owned()"'
check "plugin modals skip the fully occluded workspace and transform stores pre-split cached lines" bash -c 'grep -q "before_lines: Arc<\[crate::plugins::transform::TransformPreviewLine\]>" crates/app/src/ui/window.rs && grep -q "let transform_preview_open = self.pending_transform_preview.is_some()" crates/app/src/ui/window.rs && grep -q "let plugin_command_picker_open = self.plugin_command_picker.is_some()" crates/app/src/ui/window.rs && grep -A12 "let transform_preview_open" crates/app/src/ui/window.rs | grep -q "transform_preview_open || plugin_command_picker_open"'
check "minimap has foreground wheel ownership and platform input is scoped to editor text surface" bash -c 'grep -q "editor-minimap-interaction" crates/app/src/ui/window.rs && grep -A30 "editor-minimap-interaction" crates/app/src/ui/window.rs | grep -q "stop_propagation" && grep -q "editor-scroll-surface" crates/app/src/ui/window.rs && grep -A75 "if editor_accepts_platform_input" crates/app/src/ui/window.rs | grep -q "window.handle_input"'
check "minimap code gray differs from editor background and paints fenced surfaces" bash -c 'grep -q "background: bgra(BG_EDITOR)" crates/app/src/ui/minimap.rs && grep -q "code_background: bgra(MINIMAP_CODE_BG)" crates/app/src/ui/minimap.rs && grep -q "code_surface_is_visually_distinct_from_minimap_background" crates/app/src/ui/minimap.rs && grep -q "fenced_code_rows_keep_continuous_code_surface_background" crates/app/src/minimap/rasterizer.rs'
check "Editor focus control is visible beside reading mode in the top command bar and has command/menu fallbacks" bash -c 'grep -A120 "fn render_topbar" crates/app/src/ui/window.rs | grep -q "render_reading_mode_control" && grep -A120 "fn render_topbar" crates/app/src/ui/window.rs | grep -q "render_editor_focus_control" && grep -q "ToggleEditorFocus" crates/app/src/commands.rs && grep -q "cmd-shift-enter.*ToggleEditorFocus" crates/app/src/keymap.rs && grep -q "Focus Editor.*ToggleEditorFocus" crates/app/src/platform/app_menu.rs && grep -q "editor.toggle_focus" crates/app/src/spotlight/commands.rs'
check "Editor focus icon asset is bundled and registered" bash -c 'test -s crates/app/assets/icons/focus-expand.svg && grep -q "focus-expand.svg" crates/app/src/assets.rs && grep -q "FOCUS_EXPAND" crates/app/src/ui/icons.rs'
check "Iteration 18 performance note records Nexus child-view and shaping findings" bash -c 'grep -q "Entity<PaneView>" docs/architecture/inkvault-render-performance-iteration-18.md && grep -q "ShapedLine" docs/architecture/inkvault-render-performance-iteration-18.md && grep -q "occluded" docs/architecture/inkvault-render-performance-iteration-18.md'
check "original build verification documentation remains in the result" test -f docs/build/verification.md
check "Iteration 18 report is bundled" test -f docs/iteration_reports/inkvault-iteration-18-report.md

# Iteration 19: focus-shell correction, document-authoritative scrollbar, compact minimap,
# lightweight fenced syntax families, and externalized Finder-style vault labels.
check "Iteration 19 focus accessor is consumed without dead-code warning" bash -c 'grep -A6 "fn editor_focus_mode_active" crates/app/src/ui/window.rs | grep -q "is_active(WorkspaceBlockTarget::Editor)"'
check "Iteration 19 minimap raster test has an explicit pixel array type" bash -c 'grep -q "let pixel = |x: usize, y: usize| -> \[u8; 4\]" crates/app/src/minimap/rasterizer.rs'
check "focus shell keeps the top command bar while hiding tabs sidebar and hidden minimap work" bash -c 'grep -q "let topbar = self.render_topbar(cx)" crates/app/src/ui/window.rs && grep -q "!editor_focus_active && self.app.settings.show_tabs" crates/app/src/ui/window.rs && grep -q "!editor_focus_active && self.app.sidebar_visible" crates/app/src/ui/window.rs && grep -A18 "fn minimap_should_reserve" crates/app/src/ui/window.rs | grep -q "editor_focus_mode_active" && grep -A18 "fn maybe_dispatch_minimap" crates/app/src/ui/window.rs | grep -q "editor_focus_mode_active"'
check "scroll-to-top action lives in the top command bar instead of a floating overlay" bash -c 'grep -q "fn render_scroll_to_top_control" crates/app/src/ui/window.rs && grep -q "controls.child(self.render_scroll_to_top_control(cx))" crates/app/src/ui/window.rs && ! grep -q "editor-scroll-to-top-floating" crates/app/src/ui/window.rs'
check "editor scrollbar position and drag use whole-document source authority" bash -c 'grep -q "fn scrollbar_progress_from_units" crates/app/src/ui/window.rs && grep -q "block_index_for_source_line" crates/app/src/ui/window.rs && grep -q "document_scrollbar_progress_uses_stable_whole_document_units" crates/app/src/ui/window.rs && ! grep -q "\.scroll_px_offset_for_scrollbar()" crates/app/src/ui/window.rs && ! grep -q "\.max_offset_for_scrollbar()" crates/app/src/ui/window.rs'
check "reading mode applies CommonMark soft and hard line-break semantics" bash -c 'grep -q "build_reading_display_map" crates/core/src/display_map/builder.rs && grep -q "reading_hard_break_marker" crates/core/src/display_map/builder.rs && grep -q "reading_mode_collapses_commonmark_soft_line_breaks_to_spaces" crates/core/tests/display_map_golden.rs && grep -q "reading_mode_preserves_commonmark_hard_line_breaks_without_markers" crates/core/tests/display_map_golden.rs'
check "focus control uses a borderless two-diagonal-arrow icon" bash -c 'grep -q "M10 14 5.5 18.5" crates/app/assets/icons/focus-expand.svg && grep -q "M14 10 18.5 5.5" crates/app/assets/icons/focus-expand.svg && ! grep -A30 "fn render_editor_focus_control" crates/app/src/ui/window.rs | grep -q "border_1"'
check "scroll-to-top uses a short cancellable animation" bash -c 'grep -q "SCROLL_TO_TOP_FRAMES" crates/app/src/ui/window.rs && grep -q "SCROLL_TO_TOP_FRAME" crates/app/src/ui/window.rs && grep -A80 "fn scroll_editor_to_top" crates/app/src/ui/window.rs | grep -q "Timer::after" && grep -A80 "fn scroll_editor_to_top" crates/app/src/ui/window.rs | grep -q "powi(3)"'
check "minimap defaults compact with readable-column gutters and distinct code blocks" bash -c 'grep -q "MINIMAP_DEFAULT_WIDTH: f32 = 48.0" crates/core/src/session.rs && grep -q "MINIMAP_WIDTH_MIN: f32 = 40.0" crates/core/src/session.rs && grep -q "MINIMAP_CODE_BG" crates/app/src/ui/minimap.rs && grep -q "text_texture_keeps_readable_column_gutters_instead_of_stretching_edge_to_edge" crates/app/src/minimap/rasterizer.rs'
check "fenced syntax covers Rust Java Python and other aliases without a new syntax dependency" bash -c 'grep -q "Some(\"java\")" crates/app/src/ui/syntax.rs && grep -q "Some(\"python\")" crates/app/src/ui/syntax.rs && grep -q "Some(\"rust\")" crates/app/src/ui/syntax.rs && grep -q "java_python_and_sql_fences_receive_language_specific_spans" crates/app/src/ui/syntax.rs && ! grep -Eq "syntect|tree-sitter-(rust|java|python)" Cargo.toml'
check "Finder-style labels persist outside vault and follow rename delete lifecycle" bash -c 'test -f crates/core/src/vault/decorations.rs && grep -q "ProjectDirs::from(\"io\", \"inkvault\", \"InkVault\")" crates/core/src/vault/decorations.rs && grep -q "AtomicWriteFile::open" crates/core/src/vault/decorations.rs && grep -q "rewrite_path_prefix" crates/app/src/ui/window.rs && grep -q "remove_path_prefix" crates/app/src/ui/window.rs && grep -q "context-tree-label-picker" crates/app/src/ui/window.rs'
check "Iteration 19 decisions and architecture note are recorded" bash -c 'test -f docs/adr/0008-vault-ui-decorations-live-outside-the-vault.md && test -f docs/architecture/inkvault-iteration-19-focus-minimap-labels-syntax.md && grep -q "Iteration 19 shell-composition amendment" docs/adr/0007-transient-workspace-block-focus-mode.md'
check "Iteration 19 report is bundled" test -f docs/iteration_reports/inkvault-iteration-19-report.md

# Iteration 20: app-owned native Theme Family JSON, semantic GPUI tokens, safe local install/live
# preview, and focus-aware Git history anchoring.
check "Iteration 20 removes the stale lowercase point import" bash -c '! grep -Eq "canvas, div, fill, font, img, list, point," crates/app/src/ui/window.rs'
check "theme settings separate appearance mode from light and dark identities with legacy migration" bash -c 'grep -q "pub struct ThemeSelection" crates/core/src/session.rs && grep -q "pub mode: ThemeModePreference" crates/core/src/session.rs && grep -q "Compat::Legacy" crates/core/src/session.rs && grep -q "InkVault Classic Dark" crates/core/src/session.rs'
check "theme runtime is app-owned and dependency-neutral" bash -c 'test -f crates/app/src/theme/mod.rs && test -f crates/app/src/theme/registry.rs && grep -q "pub struct GlobalTheme" crates/app/src/theme/mod.rs && grep -q "pub struct ThemeRegistry" crates/app/src/theme/registry.rs && ! grep -Eq "gpui-component|gpui-themes" crates/app/Cargo.toml Cargo.toml'
check "portable Classic and Aurora theme families are bundled JSON assets" bash -c 'test -s crates/app/assets/themes/inkvault-classic.json && test -s crates/app/assets/themes/inkvault-aurora.json && grep -q "InkVault Classic Dark" crates/app/assets/themes/inkvault-classic.json && grep -q "Aurora Night" crates/app/assets/themes/inkvault-aurora.json && grep -q "themes/inkvault-classic.json" crates/app/src/assets.rs'
check "theme files use versioned hex-only refinements and safe per-file diagnostics" bash -c 'grep -q "THEME_SCHEMA: &str = \"inkvault://schemas/themes/v1\"" crates/app/src/theme/loader.rs && grep -q "MAX_THEME_FILE_BYTES" crates/app/src/theme/loader.rs && grep -q "expected #RRGGBB or #RRGGBBAA" crates/app/src/theme/color.rs && grep -q "unknown color token" crates/app/src/theme/model.rs'
check "local themes live outside vault and install/reload from Settings" bash -c 'grep -q "config_dir().map(|path| path.join(\"themes\"))" crates/app/src/theme/loader.rs && grep -q "fn install_local_theme" crates/app/src/ui/window.rs && grep -q "Install JSON" crates/app/src/ui/window.rs && grep -q "Reload themes" crates/app/src/ui/window.rs'
check "theme selector previews in memory and commits or rolls back explicitly" bash -c 'grep -q "fn preview_theme_variant" crates/app/src/ui/window.rs && grep -q "theme::preview_selection" crates/app/src/ui/window.rs && grep -q "fn commit_theme_preview" crates/app/src/ui/window.rs && grep -q "fn cancel_theme_preview" crates/app/src/ui/window.rs && grep -q "on_window_should_close" crates/app/src/bootstrap.rs'
check "semantic theme roles cover editor tab-bar syntax and icon surfaces" bash -c 'grep -q "ThemeColorRole::EditorBackground" crates/app/src/theme/mod.rs && grep -q "ThemeColorRole::TabBarBackground" crates/app/src/theme/mod.rs && grep -q "ThemeColorRole::IconMuted" crates/app/src/theme/mod.rs && grep -q "TextStyleId::Body => EDITOR_TEXT.into()" crates/app/src/ui/editor_block.rs'
check "minimap texture invalidates on theme generation without source reprojection" bash -c 'grep -q "theme_generation: u64" crates/app/src/ui/minimap.rs && grep -q "theme::generation(cx)" crates/app/src/ui/window.rs && grep -q "background: bgra(BG_EDITOR)" crates/app/src/ui/minimap.rs'
check "Git-history popup anchor derives from the top command bar and optional tab strip geometry" bash -c 'grep -q "let git_button_left = editor_left" crates/app/src/ui/window.rs && grep -q "EDITOR_TOOLBAR_HORIZONTAL_PADDING" crates/app/src/ui/window.rs && grep -q "let popup_top = NORMAL_TOPBAR_HEIGHT" crates/app/src/ui/window.rs && grep -q "TABBAR_HEIGHT" crates/app/src/ui/window.rs && grep -q "left(rems(git_button_left / 16.0))" crates/app/src/ui/window.rs'
check "Iteration 20 theme decision supplement and implementation note are recorded" bash -c 'test -f docs/adr/0009-native-json-color-theme-registry.md && test -f docs/architecture/inkvault-color-themes-supplement-v1.md && test -f docs/architecture/inkvault-iteration-20-theme-implementation-note.md && grep -q "ThemeSelection" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 20 report is bundled" test -f docs/iteration_reports/inkvault-iteration-20-report.md


# Iteration 21: configurable fenced-code typography, virtualized line numbers, normal rename text
# operations, physical Git-history anchors, and host-owned edit-plan diff for WASM transforms.
check "Iteration 21 persists a separate fenced-code font and optional line numbers" bash -c 'grep -q "pub code_font_family: String" crates/core/src/session.rs && grep -q "pub show_line_numbers: bool" crates/core/src/session.rs && grep -q "FontSettingTarget::Code" crates/app/src/ui/window.rs && grep -q "Line numbers" crates/app/src/ui/window.rs'
check "fenced-code and whole-document code rows use code font while prose can keep editor font" bash -c 'grep -q "let text_font_family = if prepared.use_code_font" crates/app/src/ui/window.rs && grep -q "font_family(code_font_family.to_owned())" crates/app/src/ui/window.rs && grep -q "font_family(text_font_family.to_owned())" crates/app/src/ui/window.rs'
check "line numbers keep physical file identity separate from fenced-code local numbering" bash -c 'grep -q "pub code_line_number: Option<usize>" crates/core/src/display_map/model.rs && ! grep -q "gutter_line_number" crates/core/src/display_map/model.rs && grep -q "line.code_line_number = Some(body_line)" crates/core/src/display_map/builder.rs && grep -q "let value = block.line_index.saturating_add(1)" crates/app/src/ui/window.rs && grep -q "block.code_line_number.map" crates/app/src/ui/window.rs && grep -q "left(px(0.0))" crates/app/src/ui/window.rs && grep -q "border_b_1" crates/app/src/ui/window.rs && ! grep -q "max_w(px(readable_width + line_number_gutter_width" crates/app/src/ui/window.rs'
check "code-block toggle is a GPUI action with section-key and ANSI physical-key bindings" bash -c 'grep -q "ToggleCodeBlock" crates/app/src/commands.rs && grep -q "cmd-§.*ToggleCodeBlock" crates/app/src/keymap.rs && grep -q "cmd-\`.*ToggleCodeBlock" crates/app/src/keymap.rs && grep -q "toggle_markdown_code_block" crates/core/src/document/editor_adapter.rs && grep -q "markdown_code_block_toggle_expands_selection_to_physical_lines_as_one_undo" crates/core/tests/editor_properties.rs'
check "rename fields support UTF-8-safe selection clipboard and shaped mouse caret" bash -c 'grep -q "selection_anchor: Option<usize>" crates/app/src/ui/window.rs && grep -q "copy_rename_selection" crates/app/src/ui/window.rs && grep -q "paste_rename_clipboard" crates/app/src/ui/window.rs && grep -q "index_for_position(event.position)" crates/app/src/ui/window.rs && grep -q "rename_selection_replacement_is_utf8_safe" crates/app/src/ui/window.rs'
check "Git history switches preserve a physical top-source-line anchor" bash -c 'grep -q "preview_source_line_anchor" crates/app/src/models/git_state.rs && grep -q "fn current_editor_top_source_line" crates/app/src/ui/window.rs && grep -q "pending_scroll_source_line = source_line_anchor" crates/app/src/ui/window.rs && grep -q "block_index_for_source_line(source_line)" crates/app/src/ui/window.rs && grep -q "block_index_for_source_line(999)" crates/core/tests/display_map_golden.rs'
check "transform diff is host-derived once paired in one ListState and absent from guest ABI" bash -c 'grep -q "pub fn build_preview_diff" crates/app/src/plugins/transform.rs && grep -q "No frame replays edits" crates/app/src/plugins/transform.rs && grep -q "before_lines: Arc" crates/app/src/ui/window.rs && grep -q "transform_diff_list: ListState" crates/app/src/ui/window.rs && grep -q "plugin-transform-diff-scroll" crates/app/src/ui/window.rs && grep -q "ThemeColorRole::Success" crates/app/src/theme/mod.rs && ! grep -RInq "diff" wit sdk/rust/inkvault-plugin-sdk/src'
check "Iteration 21 correction removes obsolete compact preview dead code" bash -c '! grep -q "fn compact_preview" crates/app/src/plugins/transform.rs'
check "line-number chrome never expands the authoritative readable editor width" bash -c 'grep -q "max_w(px(readable_width)).mx_auto()" crates/app/src/ui/window.rs && grep -q "code_local_gutter" crates/app/src/ui/window.rs && ! grep -q "max_w(px(readable_width + line_number_gutter_width" crates/app/src/ui/window.rs'
check "plugin rail opens a host-owned command picker for multi-command transforms" bash -c 'grep -q "struct PluginCommandPicker" crates/app/src/ui/window.rs && grep -q "open_plugin_command_picker_or_run" crates/app/src/ui/window.rs && grep -q "plugin-command-picker" crates/app/src/ui/window.rs && grep -q "Choose a transform mode" crates/app/src/ui/window.rs'
check "plugin execution worker warms enabled components and reuses one WASI linker" bash -c 'grep -q "pub fn preload_component" crates/plugin-runtime/src/lib.rs && grep -q "linker: Linker<HostState>" crates/plugin-runtime/src/lib.rs && grep -q "plugin component warm-up finished" crates/app/src/plugins/worker.rs && grep -q "plugin_worker.warm_component" crates/app/src/ui/window.rs'
check "editor font metrics are cached inside the isolated editor surface" bash -c 'grep -q "struct EditorFontMetricsCache" crates/app/src/ui/window.rs && grep -q "struct EditorSurface" crates/app/src/ui/window.rs && grep -q "fn editor_text_metrics" crates/app/src/ui/window.rs && grep -q "self.editor_text_metrics(workspace, window, document_code_like)" crates/app/src/ui/window.rs && ! grep -q "self.editor_text_metrics(window)" crates/app/src/ui/window.rs'
check "editor ListState scroll invalidates a child entity instead of WorkspaceWindow" bash -c 'grep -q "editor_surface: Entity<EditorSurface>" crates/app/src/ui/window.rs && grep -q "cx.observe(&workspace, |_, _, cx| cx.notify())" crates/app/src/ui/window.rs && grep -A180 "impl Render for EditorSurface" crates/app/src/ui/window.rs | grep -q "let editor_list = list(workspace.editor_list.clone()" && grep -A70 "fn render_editor(&mut self" crates/app/src/ui/window.rs | grep -q "child(editor_surface)" && ! grep -A70 "fn render_editor(&mut self" crates/app/src/ui/window.rs | grep -q "let editor_list = list"'
check "static editor row preparation uses a bounded generation-keyed cache" bash -c 'grep -q "EDITOR_PREPARED_BLOCK_CACHE_LIMIT: usize = 2048" crates/app/src/ui/window.rs && grep -q "struct EditorPreparedBlockCache" crates/app/src/ui/window.rs && grep -q "fn editor_block_has_dynamic_decorations" crates/app/src/ui/window.rs && grep -q "projection_generation" crates/app/src/ui/window.rs && grep -q "EDITOR_PREPARED_BLOCK_CACHE_LIMIT \* 4" crates/app/src/ui/window.rs && grep -q "if self.entries.len() < EDITOR_PREPARED_BLOCK_CACHE_LIMIT" crates/app/src/ui/window.rs'
check "static single-line rows reuse bounded GPUI shaped lines and direct paint" bash -c 'grep -q "EDITOR_SHAPED_LINE_CACHE_LIMIT: usize = 1024" crates/app/src/ui/window.rs && grep -q "struct EditorShapedLineCache" crates/app/src/ui/window.rs && grep -q "fn editor_block_is_shaped_line_eligible" crates/app/src/ui/window.rs && grep -q "shape_editor_static_line" crates/app/src/ui/window.rs && grep -q "text_system().shape_line" crates/app/src/ui/window.rs && grep -q "paint_line.paint_background" crates/app/src/ui/window.rs && grep -q "paint_line.paint(canvas_bounds.origin" crates/app/src/ui/window.rs && grep -q "EditorTextLayout::Rich" crates/app/src/ui/window.rs'
check "editor scroll prelude has no whole-projection sizing scan" bash -c 'python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/ui/window.rs").read_text()
start = s.index("impl Render for EditorSurface")
end = s.index("let editor_list = list(workspace.editor_list.clone()", start)
chunk = s[start:end]
assert ".blocks.iter()" not in chunk
assert "map.source_line_count.max(1).to_string().len()" in chunk
PY2'
check "line gutter preserves physical source numbers and reserves narrow-window clearance" bash -c 'grep -q "editor_gutter_uses_physical_source_lines_while_code_keeps_local_numbers" crates/core/tests/display_map_golden.rs && grep -q "reading_projection_keeps_code_local_numbers_separate_from_source_line_identity" crates/core/tests/display_map_golden.rs && grep -q "row_horizontal_padding = if show_line_numbers" crates/app/src/ui/window.rs && grep -q "EDITOR_HORIZONTAL_PADDING.max(line_number_gutter_width / ui_zoom + 24.0)" crates/app/src/ui/window.rs && ! grep -q "physical_line} · {code_line" crates/app/src/ui/window.rs'
check "Markdown Cleanup exposes partial/full behavior with annotations and protected code" bash -c 'grep -q "partial cleanup" crates/markdown-cleanup/src/lib.rs && grep -q "full cleanup" crates/markdown-cleanup/src/lib.rs && grep -q "Links:" crates/markdown-cleanup/src/lib.rs && grep -q "canonical_list_marker_edit" crates/markdown-cleanup/src/lib.rs && grep -q "full_cleanup_removes_headings_emphasis_and_strike_but_keeps_code_quotes" crates/markdown-cleanup/src/lib.rs && grep -q "both_modes_preserve_fenced_code_and_physical_line_breaks" crates/markdown-cleanup/src/lib.rs && grep -q "Clean Markdown: Partial" plugins/markdown-cleanup/plugin.toml && grep -q "Clean Markdown: Full" plugins/markdown-cleanup/plugin.toml'
check "mdformat thematic-break decision is documented and regression guarded" bash -c 'test -f docs/architecture/inkvault-iteration-21-editor-transform-note.md && grep -q "70-character underscore" docs/architecture/inkvault-iteration-21-editor-transform-note.md && grep -q "thematic_breaks_are_left_byte_identical" crates/markdown-cleanup/src/lib.rs'
check "Iteration 21 ADR clarification and handbook amendment are recorded" bash -c 'grep -q "Iteration 21 clarification — host-owned derived diff" docs/adr/0006-experimental-document-transform-plugin-runtime.md && grep -q "35.1. Iteration 21 editor/transform implementation amendment" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 21 report is bundled" test -f docs/iteration_reports/inkvault-iteration-21-report.md


# Iteration 22: viewport interaction consolidation, complete transform previews, large cleanup
# batching, corrected dual line-number gutters, and persistent/default-aware font settings.
check "Iteration 22 editor rows expose geometry but viewport owns pointer listeners" bash -c 'grep -q "struct EditorPointerRowLayout" crates/app/src/ui/window.rs && grep -q "editor_pointer_rows" crates/app/src/ui/window.rs && python3 - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/window.rs").read_text()
a=s.index("let editor_list = list(workspace.editor_list.clone()")
b=s.index("let editor_scrollbar = render_editor_surface_scrollbar", a)
chunk=s[a:b]
assert ".on_mouse_down(" not in chunk
assert ".on_mouse_move(" not in chunk
c=s.index("let mut editor_scroll_surface", b)
d=s.index(".child(editor_list.w_full().h_full())", c)
viewport=s[c:d]
assert viewport.count(".on_mouse_down(") >= 2
assert ".on_mouse_move(" in viewport
PY2'
check "Iteration 22 avoids empty guide nodes and caches direct-painted number glyphs" bash -c 'grep -q "if indent_guides > 0" crates/app/src/ui/window.rs && grep -q "EDITOR_NUMBER_SHAPE_CACHE_LIMIT: usize = 8192" crates/app/src/ui/window.rs && grep -q "struct EditorNumberShapeCache" crates/app/src/ui/window.rs && grep -q "fn shape_editor_number" crates/app/src/ui/window.rs && grep -q "fn editor_shaped_number_canvas" crates/app/src/ui/window.rs'
check "Iteration 22 coalesces durable scroll-session bookkeeping away from the 32ms pump" bash -c 'grep -q "LIVE_VIEW_STATE_CAPTURE_INTERVAL: Duration = Duration::from_millis(250)" crates/app/src/ui/window.rs && grep -q "last_live_view_state_capture: Option<Instant>" crates/app/src/ui/window.rs && grep -A70 "fn capture_live_view_state_if_changed" crates/app/src/ui/window.rs | grep -q "capture_active_view_state.*immediately" && grep -A70 "fn capture_live_view_state_if_changed" crates/app/src/ui/window.rs | grep -q "last_live_view_state_capture"'
check "Iteration 22 transform preview is complete linear and background-built" bash -c 'grep -q "pub fn build_preview_diff(source: &str, edits: &\\[SourceTextEdit\\])" crates/app/src/plugins/transform.rs && ! grep -RInq "6000\\|max_chars" crates/app/src/plugins && grep -q "preview_diff_keeps_complete_large_documents_without_character_cutoff" crates/app/src/plugins/transform.rs && grep -q "plugin_preview_build_in_flight" crates/app/src/ui/window.rs && grep -q "background_executor().spawn" crates/app/src/ui/window.rs && grep -q "complete transform preview prepared" crates/app/src/ui/window.rs'
check "Iteration 22 cleanup merges protected ranges and batches nearby edits for WIT transport" bash -c 'grep -q "fn merge_ranges" crates/markdown-cleanup/src/lib.rs && grep -q "fn coalesce_edit_batches" crates/markdown-cleanup/src/lib.rs && grep -q "CLEANUP_BATCH_MAX_REPLACEMENT_BYTES" crates/markdown-cleanup/src/lib.rs && grep -q "large_cleanup_batches_many_tiny_edits_for_component_transport" crates/markdown-cleanup/src/lib.rs && grep -q "output.edits.len() < 100" crates/markdown-cleanup/src/lib.rs'
check "Iteration 22 keeps Pulley runtime boundary explicit instead of silently enabling Cranelift" bash -c 'grep -q "PluginRuntimeFactory::new(RuntimeEngine::Pulley)" crates/app/src/plugins/worker.rs && grep -q "Cranelift is not an automatically accepted fallback" docs/adr/0006-experimental-document-transform-plugin-runtime.md'
check "Iteration 22 font-catalog contract survives the Iteration 25 PT default restoration" bash -c 'grep -q "DEFAULT_UI_FONT_FAMILY: &str = \"PT Sans\"" crates/core/src/session.rs && grep -q "DEFAULT_CODE_FONT_FAMILY: &str = \"PT Mono\"" crates/core/src/session.rs && grep -q "crate::assets::BUNDLED_FONT_FAMILIES" crates/app/src/font_catalog.rs && grep -q "schema_two_iteration24_defaults_migrate_to_pt_without_overwriting_custom_fonts" crates/core/src/session.rs'
check "Iteration 22 standalone Settings has clickable virtualized font selector and default resets" bash -c 'grep -q "fn render_standalone_font_picker" crates/app/src/ui/window.rs && grep -q "settings-font-open-" crates/app/src/ui/window.rs && grep -q "font_picker_list: ListState" crates/app/src/ui/window.rs && grep -q "reset_font_family" crates/app/src/ui/window.rs && grep -q "reset_font_size" crates/app/src/ui/window.rs && grep -q "settings-font-reset-" crates/app/src/ui/window.rs && grep -q "settings-size-reset-" crates/app/src/ui/window.rs'
check "Iteration 22 Settings remembers its last category across windows" bash -c 'grep -q "pub last_settings_section: SettingsSectionPreference" crates/core/src/session.rs && grep -q "SettingsSection::from_preference(settings.last_settings_section)" crates/app/src/ui/window.rs && grep -q "fn remember_section" crates/app/src/ui/window.rs && grep -q "this.app.settings.last_settings_section = section.preference()" crates/app/src/ui/window.rs'
check "Iteration 22 implementation note and report are bundled" bash -c 'test -f docs/architecture/inkvault-iteration-22-performance-settings-note.md && test -f docs/iteration_reports/inkvault-iteration-22-report.md && grep -q "35.2. Iteration 22" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 22 compile correction preserves weak handle after row closure and stateful picker scrolling" bash -c 'grep -q "let row_workspace_weak = workspace_weak.clone();" crates/app/src/ui/window.rs && grep -A180 "let row_workspace_weak = workspace_weak.clone();" crates/app/src/ui/window.rs | grep -q "row_workspace_weak.clone()" && grep -q "render_editor_surface_scrollbar(workspace, workspace_weak.clone())" crates/app/src/ui/window.rs && grep -A8 "let mut commands = div()" crates/app/src/ui/window.rs | grep -q "id(\"plugin-command-picker-scroll\")"'

check "Iteration 25 bundled font payloads restore PT while retaining Inter/JetBrains alternatives" bash -c 'python3 - <<"PY2"
from pathlib import Path
import hashlib, tomllib
root=Path("crates/app/assets/fonts")
manifest=tomllib.loads((root/"manifest.toml").read_text())
fonts=manifest.get("font", [])
assert len(fonts)==9, len(fonts)
for item in fonts:
    path=root/item["path"]
    data=path.read_bytes()
    assert len(data)==item["bytes"], path
    assert hashlib.sha256(data).hexdigest()==item["sha256"], path
    assert len(data)>100_000, path
assert len(list(root.rglob("*.ttf")))==9
for family in ["pt-sans", "pt-mono", "inter", "jetbrains-mono"]:
    assert (root/family/"OFL.txt").is_file()
PY2
 grep -q "pub fn register_bundled_fonts" crates/app/src/assets.rs && grep -q "text_system().add_fonts(fonts)" crates/app/src/assets.rs && grep -q "assets::register_bundled_fonts(cx);" crates/app/src/main.rs'
check "Iteration 25 bundled PT families are defaults and both editor presets are exposed" bash -c 'grep -q "BUNDLED_FONT_FAMILIES:.*PT Sans.*PT Mono.*Inter.*JetBrains Mono" crates/app/src/assets.rs && grep -q "DEFAULT_UI_FONT_FAMILY: &str = \"PT Sans\"" crates/core/src/session.rs && grep -q "DEFAULT_CODE_FONT_FAMILY: &str = \"PT Mono\"" crates/core/src/session.rs && grep -q "Font presets" crates/app/src/ui/window.rs && grep -q "apply_editor_font_preset" crates/app/src/ui/window.rs'

check "Iteration 22 wrapped continuations preserve list and leading-indent paragraph alignment" bash -c 'grep -q "leading_indent_prefix_byte" crates/app/src/ui/editor_block.rs && grep -q "plain_leading_tabs_and_spaces_form_a_hanging_wrap_prefix" crates/app/src/ui/editor_block.rs && grep -q "or_else(|| leading_indent_prefix_byte(&text))" crates/app/src/ui/editor_block.rs && grep -q "let prefix_layout = prefix.layout().clone()" crates/app/src/ui/window.rs && grep -q "plain_indented_continuations_keep_the_rendered_indent" crates/app/src/minimap/worker.rs'
check "Iteration 22 small plugin command pickers fit complete cards without scrolling" bash -c 'grep -q "let command_count = picker.commands.len()" crates/app/src/ui/window.rs && grep -q "when(command_count > 4" crates/app/src/ui/window.rs && grep -A16 "let command_count = picker.commands.len()" crates/app/src/ui/window.rs | grep -q "overflow_y_scroll"'
check "Iteration 24 titlebar drag ownership stays on intentionally blank top-command/tab-bar regions" bash -c 'python3 - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/window.rs").read_text()
a=s.index("fn render_topbar")
b=s.index("fn render_tabbar", a)
chunk=s[a:b]
assert chunk.count("window_control_area(WindowControlArea::Drag)") >= 2
assert ".child(self.history_button(" in chunk
assert ".child(self.render_document_more_control(cx))" in chunk
PY2'
check "Iteration 22 tree row hover spans full sidebar width" bash -c 'grep -A12 "format!(\"tree-{}\", id.0)" crates/app/src/ui/window.rs | grep -q "\.w_full()" && grep -A30 "format!(\"tree-{}\", id.0)" crates/app/src/ui/window.rs | grep -q "hover(|style| style.bg(BG_HOVER)"'

# Iteration 23: virtual filename title, non-navigating current-file Spotlight, robust packaging,
# pinned plugin authoring preflight, local-link cleanup and managed external-file workspace.
check "Iteration 25 inline filename title never mutates long names and rename reconciliation remaps scan-local FileIds" bash -c 'grep -q "fn render_inline_title_block" crates/app/src/ui/window.rs && ! grep -q "INLINE_TITLE_MAX_CHARS" crates/app/src/ui/window.rs && ! grep -q "Filename was truncated" crates/app/src/ui/window.rs && grep -q "pub fn remap_file_identity" crates/app/src/models/vault_model.rs && grep -A55 "AppEvent::VaultReconciled" crates/app/src/ui/window.rs | grep -q "remap_file_identity" && grep -A40 "AppEvent::ItemCreated" crates/app/src/ui/window.rs | grep -q "begin_rename_on(file_id, RenameSurface::Header)"'
check "Iteration 23 Spotlight current-file scope highlights without selectable navigation rows" bash -c 'grep -q "SearchCurrentFile" crates/app/src/spotlight/commands.rs && grep -q "CurrentFile" crates/app/src/spotlight/model.rs && grep -q "fn enter_current_file_spotlight_scope" crates/app/src/ui/window.rs && grep -q "Type text to highlight matches in yellow. Enter does not navigate." crates/app/src/ui/window.rs && grep -q "current_file_spotlight_scope_is_highlight_only_and_has_no_selectable_rows" crates/app/src/models/search_state.rs'
check "Iteration 23 macOS packaging selects config explicitly and cross-platform release workflows stay manual" bash -c 'grep -q "cargo packager --config packager.json --release" Justfile .github/workflows/manual-packages.yml .github/workflows/release-macos.yml && test -f scripts/package_portable.py && test -f scripts/install-portable.sh && test -f scripts/install-portable.ps1 && python3 - <<"PY2"
from pathlib import Path
for name in ("manual-packages.yml", "release-macos.yml"):
    path=Path(".github/workflows") / name
    text=path.read_text()
    assert "workflow_dispatch:" in text, path
    for trigger in ("push:", "pull_request:", "schedule:"):
        assert trigger not in text, (path, trigger)
PY2'
check "Iteration 23 package config keeps APP and DMG while unsafe system associations stay deferred" bash -c 'python3 - <<"PY2"
import json
from pathlib import Path
c=json.loads(Path("packager.json").read_text())
assert "dmg" in c["formats"] and "app" in c["formats"]
assert "fileAssociations" not in c
release=Path("docs/release/cross-platform-packaging.md").read_text()
research=Path("docs/architecture/inkvault-iteration-23-inline-title-external-files-research.md").read_text()
assert "Application::on_open_urls" in release
assert "association disabled" in research
PY2'
check "Iteration 23 plugin authoring preflight pins rustup toolchain and WASI target" bash -c 'grep -q "TOOLCHAIN=\"1.98.0\"" scripts/plugin-preflight.sh && grep -q "TARGET=\"wasm32-wasip2\"" scripts/plugin-preflight.sh && grep -q "PLUGIN_TOOLCHAIN={{toolchain}} bash.*scripts/plugin-cargo.sh" plugins/markdown-cleanup/Justfile && grep -q "just cargo build.*--target wasm32-wasip2" plugins/markdown-cleanup/Justfile && grep -q "plugin-sample-preflight" Justfile && grep -q "wasm32-wasip2" docs/plugins/quickstart.md'
check "Iteration 23 cleanup keeps localhost and non-routable HTTP links inline as code" bash -c 'grep -q "fn is_local_or_non_routable_url" crates/markdown-cleanup/src/lib.rs && grep -q "fn local_link_replacement" crates/markdown-cleanup/src/lib.rs && grep -q "localhost_and_private_links_stay_inline_as_code_instead_of_annotations" crates/markdown-cleanup/src/lib.rs && grep -q "special_non_routable_ranges_are_not_moved_to_links_appendix" crates/markdown-cleanup/src/lib.rs && grep -q "public_links_keep_existing_numbered_annotation_behavior" crates/markdown-cleanup/src/lib.rs'
check "Iteration 23 external workspace is marked private cached bounded and conflict checked" bash -c 'grep -q "EXTERNAL_FILE_MAX_BYTES: u64 = 64 \* 1024 \* 1024" crates/core/src/external_workspace.rs && grep -q "EXTERNAL_WORKSPACE_MARKER" crates/core/src/external_workspace.rs && grep -q "export_external_entry" crates/core/src/external_workspace.rs && grep -q "external file changed since it was imported; refusing to overwrite" crates/core/src/external_workspace.rs && grep -q "empty_dirty_cache_is_not_replaced_on_reimport" crates/core/src/external_workspace.rs && grep -q "is_external_workspace_root" crates/app/src/bootstrap.rs'
check "Iteration 23 external workspace autosaves mirrors and explicit save alone exports original" bash -c 'grep -q "mark_cache_saved" crates/app/src/ui/window.rs && grep -q "pending_external_exports" crates/app/src/ui/window.rs && grep -q "pending_external_save_targets" crates/app/src/ui/window.rs && grep -q "fn spawn_external_export" crates/app/src/ui/window.rs && grep -q "export_external_entry_to" crates/app/src/ui/window.rs && grep -q "SaveIntent::Explicit" crates/app/src/ui/window.rs && grep -q "create_unsourced_mirror" crates/app/src/ui/window.rs && grep -q "FileOperationKind::Move" crates/app/src/ui/window.rs'
check "Iteration 23 external bootstrap locks before shared-cache import and scans after import" bash -c 'python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/bootstrap.rs").read_text()
a = s.index("pub fn prepare_external_and_open")
b = s.index("pub fn prepare_and_open", a)
chunk = s[a:b]
assert chunk.index("VaultInstanceLock::acquire(&root)") < chunk.index("prepare_external_workspace(&paths)") < chunk.index("prepare_workspace_from_locked_root(root, lock, metadata, clear_cache)")
PY2'
check "Iteration 23 external cache enforces the 64 MiB guard again before outward export" bash -c 'grep -A14 "pub fn export_external_entry" crates/core/src/external_workspace.rs | grep -q "read_external_text(&cache_path)" && grep -q "oversized_cache_is_never_exported_to_the_original" crates/core/src/external_workspace.rs'
check "Iteration 23 follow-up exposes Temporary files without polluting remembered vaults" bash -c 'grep -q "vault-switcher-system-temporary" crates/app/src/ui/window.rs && grep -q "landing-open-temporary-vault" crates/app/src/ui/window.rs && grep -q "fn open_system_external_vault" crates/app/src/ui/window.rs && grep -A14 "let external_workspace = init.external_session.clone" crates/app/src/ui/window.rs | grep -q "if external_workspace.is_none()" && grep -A14 "let external_workspace = init.external_session.clone" crates/app/src/ui/window.rs | grep -q "remember_vault"'
check "Iteration 23/25 external mirrors retain stable identity through schema-3 language metadata and move repair" bash -c 'grep -q "const SESSION_VERSION: u32 = 3" crates/core/src/external_workspace.rs && grep -q "pub entry_id: String" crates/core/src/external_workspace.rs && grep -q "pub mirror_file_name: String" crates/core/src/external_workspace.rs && grep -q "pub original_path: Option<PathBuf>" crates/core/src/external_workspace.rs && grep -q "pub language: DocumentLanguage" crates/core/src/external_workspace.rs && grep -q "rewrite_cache_path_prefix" crates/core/src/external_workspace.rs && grep -q "legacy_v1_session_migrates_without_losing_original_or_mirror" crates/core/src/external_workspace.rs && grep -q "moved_mirror_repairs_path_without_losing_external_identity" crates/core/src/external_workspace.rs'
check "Iteration 23 follow-up unsourced mirrors autosave locally and Save As attaches source" bash -c 'grep -q "create_unsourced_mirror_entry" crates/core/src/external_workspace.rs crates/app/src/ui/window.rs && grep -q "display_name_from_source" crates/core/src/external_workspace.rs && grep -q "prompt_for_new_path" crates/app/src/ui/window.rs && grep -q "unsourced_mirror_gets_title_from_content_and_can_attach_source" crates/core/src/external_workspace.rs && grep -q "unsourced_save_as_never_overwrites_existing_target" crates/core/src/external_workspace.rs'
check "Iteration 23 follow-up never removes the only unsourced durable copy as history" bash -c 'python3 - <<"PY2"
from pathlib import Path
s=Path("crates/core/src/external_workspace.rs").read_text()
a=s.index("pub fn remove_external_entry_if_safe")
b=s.index("fn import_one", a)
chunk=s[a:b]
assert chunk.index("refresh_missing_entries(root, session)?") < chunk.index("status() != ExternalFileStatus::Synced")
assert "unsourced_mirror_cannot_be_removed_as_history_without_an_external_copy" in s
PY2'
check "Iteration 23 follow-up avoids stale background full-session overwrite" bash -c 'grep -q "ExternalWorkspaceEntryCreated" crates/app/src/app_events.rs crates/app/src/ui/window.rs && ! grep -q "ExternalWorkspaceSessionUpdated" crates/app/src/app_events.rs crates/app/src/ui/window.rs && grep -q "create_unsourced_mirror_entry" crates/app/src/ui/window.rs && grep -q "save_external_session(&self.vault.root.native, session)" crates/app/src/ui/window.rs'
check "Iteration 23 follow-up edit mode uses uniform text metrics while reading mode retains typography" bash -c 'grep -q "font_px_for_mode" crates/app/src/ui/editor_block.rs crates/app/src/ui/window.rs && grep -q "line_height_px_for_mode" crates/app/src/ui/editor_block.rs crates/app/src/ui/window.rs && grep -q "edit_mode_uses_one_text_metric_for_headings_code_and_body" crates/app/src/ui/editor_block.rs && grep -q "if reading_mode" crates/app/src/ui/window.rs'
check "Iteration 23 follow-up physical line gutter is viewport-left with thin row separators" bash -c 'grep -A35 "This gutter is anchored to the editor viewport itself" crates/app/src/ui/window.rs | grep -q "left(px(0.0))" && grep -A35 "This gutter is anchored to the editor viewport itself" crates/app/src/ui/window.rs | grep -q "border_b_1" && grep -A35 "This gutter is anchored to the editor viewport itself" crates/app/src/ui/window.rs | grep -q "border_color(BORDER)"'
check "Iteration 23 architecture decisions and release guide are bundled" bash -c 'test -f docs/adr/0010-managed-external-file-workspace.md && test -f docs/architecture/inkvault-iteration-23-inline-title-external-files-research.md && test -f docs/release/cross-platform-packaging.md && grep -q "35.3. Iteration 23" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && grep -q "ADR-0010" docs/adr/README.md'
check "Iteration 23 report is bundled" test -f docs/iteration_reports/inkvault-iteration-23-report.md


# Iteration 24: integrated virtual title, presentation toggles, new defaults, optional tabs,
# unified left sidebar, metadata-owned managed-file search/display, and safe hover-X discard.
check "Iteration 24 presentation toggles survive the current settings schema" bash -c 'grep -q "pub limit_editor_width: bool" crates/core/src/session.rs && grep -q "pub show_markdown_source: bool" crates/core/src/session.rs && grep -q "pub show_tabs: bool" crates/core/src/session.rs && grep -q "DEFAULT_UI_FONT_FAMILY: &str = \"PT Sans\"" crates/core/src/session.rs && grep -q "DEFAULT_CODE_FONT_FAMILY: &str = \"PT Mono\"" crates/core/src/session.rs && grep -q "APP_SETTINGS_SCHEMA: u32 = 7" crates/core/src/session.rs'
check "Iteration 24 Show source is a cached projection presentation mode" bash -c 'grep -q "build_display_map_with_source_mode" crates/core/src/display_map/builder.rs crates/core/src/display_map/mod.rs crates/app/src/models/editor_view_state.rs && grep -q "show_source" crates/app/src/models/editor_view_state.rs && grep -q "projection_cache_distinguishes_show_source_mode" crates/app/src/models/editor_view_state.rs && grep -q "show_source_projection_reuses_cache_across_caret_motion" crates/app/src/models/editor_view_state.rs && grep -q "show_source_mode_keeps_markdown_markers_and_fences_visible_without_caret_focus" crates/core/tests/display_map_golden.rs'
check "Iteration 24 width toggle reuses measured readable column and viewport" bash -c 'grep -q "limit_editor_width" crates/app/src/ui/window.rs && grep -q "available_content_width" crates/app/src/ui/window.rs && grep -q "readable_width_cap" crates/app/src/ui/window.rs'
check "Iteration 24 title lives in first virtual row and uses shaped hit testing" bash -c 'grep -q "render_inline_title_block" crates/app/src/ui/window.rs && grep -q "let inline_title = (index == 0)" crates/app/src/ui/window.rs && grep -A180 "fn render_inline_title_block" crates/app/src/ui/window.rs | grep -q "index_for_position" && ! grep -q "root.child(inline_title).child(body)" crates/app/src/ui/window.rs'
check "Iteration 25 restores PT bundles while keeping Inter and JetBrains Mono alternatives" bash -c 'grep -q "BUNDLED_FONT_FAMILIES:.*PT Sans.*PT Mono.*Inter.*JetBrains Mono" crates/app/src/assets.rs && find crates/app/assets/fonts/pt-sans -type f | grep -q "PTSans-Regular.ttf" && find crates/app/assets/fonts/pt-mono -type f | grep -q "PTMono-Regular.ttf"'
check "Iteration 24/25 left activity rail and tree share one vault-owned sidebar visibility" bash -c 'grep -q "!editor_focus_active && self.app.sidebar_visible" crates/app/src/ui/window.rs && grep -q "presentation.sidebar_visible = self.app.sidebar_visible" crates/app/src/ui/window.rs && ! grep -q "normal_sidebar_visible" crates/app/src/ui/window.rs'
check "Iteration 24 tabs are optional and top command bar owns document controls" bash -c 'grep -q "show_tabs: false" crates/core/src/session.rs && grep -q "fn render_tabbar" crates/app/src/ui/window.rs && grep -q "render_document_more_control" crates/app/src/ui/window.rs && grep -q "ContextMenuTarget::Document" crates/app/src/ui/window.rs && test -f docs/adr/0012-top-command-bar-optional-tab-strip.md'
check "Iteration 24 managed search uses metadata display names instead of opaque mirror names" bash -c 'grep -q "refresh_external_quick_open_items" crates/app/src/ui/window.rs && grep -q "external_index_names" crates/app/src/ui/window.rs && grep -q "display_name_for_search_path" crates/app/src/ui/window.rs && grep -q "title_override_is_the_match_surface_when_present" crates/core/src/quick_open.rs'
check "Iteration 24 managed status dot is left of label and explicit discard never deletes original" bash -c 'python3 - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/window.rs").read_text()
a=s.index("let external_status_control = external_status.map")
b=s.index("if selected {",a)
chunk=s[a:b]
assert chunk.index("external_status_control") < chunk.index(".child(label)") if ".child(label)" in chunk else True
assert "request_remove_external_entry" in s and "render_external_close_prompt" in s
assert ".size(rems(6.0 / 16.0))" in chunk and ".size(rems(18.0 / 16.0))" in chunk
core=Path("crates/core/src/external_workspace.rs").read_text()
assert "pub fn discard_external_entry" in core
assert "explicit_discard_removes_only_the_mirror_and_metadata" in core
PY2'
check "Iteration 24 architecture amendment and research are bundled" bash -c 'grep -q "35.4. Iteration 24" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/architecture/inkvault-iteration-24-editor-shell-search-research.md && grep -q "ADR-0011" docs/adr/README.md && grep -q "ADR-0012" docs/adr/README.md'


# Iteration 25: rename identity repair, bounded menu placement, PT defaults/presets, system window
# state, per-document languages, vault-owned presentation state and manual tree ordering.
check "Iteration 25 document menu clamps to the live window viewport" bash -c 'grep -A70 "fn render_context_menu" crates/app/src/ui/window.rs | grep -q "window.viewport_size()" && grep -A70 "fn render_context_menu" crates/app/src/ui/window.rs | grep -q "desired_left.clamp(edge, max_left)" && grep -A70 "fn render_context_menu" crates/app/src/ui/window.rs | grep -q "max_top"'
check "Iteration 25 system window database restores native fullscreen before main-window creation" bash -c 'grep -q "struct MainWindowState" crates/core/src/session.rs && grep -q "system-state.sqlite" crates/core/src/session.rs && grep -q "WindowBounds::Fullscreen" crates/app/src/bootstrap.rs && grep -q "on_window_should_close" crates/app/src/bootstrap.rs && grep -q "persist_main_window_state" crates/app/src/bootstrap.rs'
check "Iteration 25 external language metadata survives opaque mirror extensions and drives projection" bash -c 'grep -q "pub enum DocumentLanguage" crates/core/src/external_workspace.rs && grep -q "pub language: DocumentLanguage" crates/core/src/external_workspace.rs && grep -q "pub documents: Vec<VaultDocumentMetadata>" crates/core/src/vault/metadata.rs && grep -q "sync_external_document_languages(&mut init, &prepared.session)" crates/app/src/bootstrap.rs && test "$(grep -c "sync_external_document_languages(&mut init, &prepared.session)" crates/app/src/bootstrap.rs)" -eq 2 && grep -q "projection_for_language" crates/app/src/models/editor_view_state.rs crates/app/src/ui/window.rs && grep -q "build_plain_display_map" crates/core/src/display_map/builder.rs && grep -q "whole_document_code_uses_code_font_and_syntax_without_fenced_chrome" crates/app/src/ui/editor_block.rs'
check "Iteration 25 vault presentation is resolved before cold-open and in-window replacement" bash -c 'grep -q "pub struct VaultPresentationSettings" crates/core/src/vault/metadata.rs && grep -A40 "fn resolve_workspace_presentation" crates/app/src/bootstrap.rs | grep -q "presentation.apply_to_app_settings" && grep -A22 "fn open_workspace" crates/app/src/bootstrap.rs | grep -q "resolve_workspace_presentation" && grep -A22 "fn open_workspace" crates/app/src/bootstrap.rs | grep -q "theme::commit_selection" && grep -A80 "fn spawn_workspace_switch" crates/app/src/ui/window.rs | grep -q "resolve_workspace_presentation" && grep -A80 "fn spawn_workspace_switch" crates/app/src/ui/window.rs | grep -q "theme::commit_selection" && grep -q "fn persist_vault_presentation" crates/app/src/ui/window.rs && grep -A45 "fn persist_vault_presentation" crates/app/src/ui/window.rs | grep -q "editor_focus_path"'
check "Iteration 25 new vaults start from product presentation defaults and system sidebar is hidden" bash -c 'grep -A35 "fn resolve_workspace_presentation" crates/app/src/bootstrap.rs | grep -q "VaultPresentationSettings::default()" && grep -A35 "fn resolve_workspace_presentation" crates/app/src/bootstrap.rs | grep -q "!managed_external"'
check "Iteration 25 manual tree drag persists order and new items follow the active sibling" bash -c 'grep -q "Self::Manual" crates/core/src/session.rs && grep -q "manual_tree_order" crates/core/src/vault/metadata.rs crates/app/src/ui/file_tree.rs && grep -q "fn finish_tree_drag" crates/app/src/ui/window.rs && grep -q "move_manual_path_before" crates/app/src/ui/window.rs crates/app/src/ui/file_tree.rs && grep -q "Manual file order enabled" crates/app/src/ui/window.rs && grep -q "fn reconcile_manual_created_paths" crates/app/src/ui/window.rs && grep -q "visible_rows_with_manual_order" crates/app/src/ui/window.rs'
check "Iteration 25 macOS temp-path tests compare canonical spellings" bash -c 'grep -q "original.canonicalize" crates/core/src/external_workspace.rs && grep -q "legacy_v1_session_migrates_without_losing_original_or_mirror" crates/core/src/external_workspace.rs && grep -q "moved_mirror_repairs_path_without_losing_external_identity" crates/core/src/external_workspace.rs'
check "Iteration 25 architecture decisions and research are bundled" bash -c 'grep -q "ADR-0013" docs/adr/README.md && grep -q "ADR-0014" docs/adr/README.md && grep -q "35.5. Iteration 25" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/architecture/inkvault-iteration-25-state-language-tree-research.md'
check "Iteration 25 report is bundled" test -f docs/iteration_reports/inkvault-iteration-25-report.md

# Iteration 26: pre-reserved minimap geometry, stable scrollbar, empty-surface double-clicks,
# transactional Temporary close, opt-in multi-window vaults and non-blocking mirror switching.
check "Iteration 26 minimap reserves its width before async raster publication" bash -c 'grep -A28 "fn minimap_should_reserve" crates/app/src/ui/window.rs | grep -q "current_projection" && grep -A28 "fn minimap_should_reserve" crates/app/src/ui/window.rs | grep -q "source_line_count" && grep -A28 "fn minimap_should_reserve" crates/app/src/ui/window.rs | grep -q "MINIMAP_AUTO_LINE_THRESHOLD"'
check "Iteration 26 editor scrollbar thumb geometry is independent from materialized row bounds" bash -c 'python3 - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/window.rs").read_text()
a=s.index("fn editor_scrollbar_units")
b=s.index("fn editor_scrollbar_target_offset", a)
chunk=s[a:b]
assert "estimated_row" in chunk and "logical_scroll_top" in chunk
assert "bounds_for_item" not in chunk
PY2'
check "Iteration 26 virtual filename title is bold across editing states" bash -c 'grep -q "fn inline_title_styled_text" crates/app/src/ui/window.rs && grep -A55 "fn inline_title_styled_text" crates/app/src/ui/window.rs | grep -q "FontWeight::BOLD" && test "$(grep -c "inline_title_styled_text" crates/app/src/ui/window.rs)" -ge 4'
check "Iteration 26 empty tab strip and tree surfaces own double-click creation" bash -c 'grep -q "tab-strip-empty-area" crates/app/src/ui/window.rs && grep -q "file-tree-empty-surface" crates/app/src/ui/window.rs && grep -q "fn open_empty_tab" crates/app/src/models/vault_model.rs crates/app/src/ui/window.rs && test "$(grep -c "click_count >= 2" crates/app/src/ui/window.rs)" -ge 2'
check "Iteration 26 tree empty-surface renderer keeps GPUI stateful return type" grep -Fq 'fn render_tree(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div>' crates/app/src/ui/window.rs
check "Iteration 26 document menu is anchored below its topbar trigger" bash -c 'grep -A80 "fn render_context_menu" crates/app/src/ui/window.rs | grep -q "NORMAL_TOPBAR_HEIGHT + EDITOR_TOOLBAR_CONTROL_GAP" && grep -A80 "fn render_context_menu" crates/app/src/ui/window.rs | grep -q "desired_left.clamp(edge, max_left)"'
check "Iteration 26 minimap viewport highlight keeps stable source-unit extent during selection repaint" bash -c 'python3 - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/window.rs").read_text()
a=s.index("fn minimap_viewport_rows")
b=s.index("fn scroll_editor_to_minimap_ratio", a)
chunk=s[a:b]
assert "stable_viewport_visual_span" in chunk
assert ".bounds_for_item(" not in chunk
ui=Path("crates/app/src/ui/minimap.rs").read_text()
assert "pub fn stable_viewport_visual_span" in ui
assert "viewport_highlight_span_uses_stable_source_units_not_row_measurements" in ui
PY2'
check "Iteration 26 editor selection uses a dedicated persisted-theme semantic color" bash -c 'grep -q '"'"'"editor.selection.background": "#313F5CFF"'"'"' crates/app/assets/themes/inkvault-classic.json && grep -q '"'"'"editor.selection.background": "#344A68FF"'"'"' crates/app/assets/themes/inkvault-aurora.json && grep -q "EditorSelectionBackground" crates/app/src/theme/mod.rs && grep -q "EDITOR_SELECTION_BG" crates/app/src/ui/shell.rs crates/app/src/ui/editor_block.rs && grep -q "pub theme: ThemeSelection" crates/core/src/vault/metadata.rs'
check "Iteration 26 context menus use an occluding backdrop so clicking a trigger again closes first" bash -c 'python3 - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/window.rs").read_text()
a=s.index("fn render_context_menu")
b=s.index("fn render_external_close_prompt", a)
chunk=s[a:b]
assert "context-menu-backdrop" in chunk
assert ".occlude()" in chunk
assert chunk.count("context_menu.take()") >= 2
assert ".on_mouse_down(MouseButton::Left, close_left)" in chunk
PY2'
check "Iteration 26 tree rows expose the same context menu from a left-click ellipsis" bash -c 'grep -q '"'"'"tree-more-{}"'"'"' crates/app/src/ui/window.rs && test "$(grep -c "open_tree_context_menu(id, event.position, cx)" crates/app/src/ui/window.rs)" -ge 2 && grep -A30 '"'"'"tree-more-{}"'"'"' crates/app/src/ui/window.rs | grep -q "icons::MORE"'
check "Iteration 26 host-reported Rust 1.98 clippy sites are rewritten" bash -c 'python3 - <<"PY2"
from pathlib import Path
bootstrap=Path("crates/app/src/bootstrap.rs").read_text()
window=Path("crates/app/src/ui/window.rs").read_text()
state=Path("crates/app/src/models/editor_view_state.rs").read_text()
assert "let mut presentation = VaultPresentationSettings::default();" not in bootstrap
assert "source_to_visible_byte(&current.block()" not in window
assert "visible_byte_to_source(&target.block()" not in window
assert "rems(16.0 / 16.0)" not in window
assert "bold.clone()" not in window
assert "projection_with_reveal" not in state
PY2'
check "Iteration 26 Temporary close is a three-way modal and removes only after save/export success" bash -c 'grep -q "struct ExternalClosePrompt" crates/app/src/ui/window.rs && grep -q "fn render_external_close_prompt" crates/app/src/ui/window.rs && grep -q "external-close-discard" crates/app/src/ui/window.rs && grep -q "external-close-cancel" crates/app/src/ui/window.rs && grep -q "external-close-save" crates/app/src/ui/window.rs && grep -q "pending_external_remove_after_save" crates/app/src/ui/window.rs && grep -q "pending_external_discard_after_save" crates/app/src/ui/window.rs && grep -q "pending_external_remove_after_export" crates/app/src/ui/window.rs && grep -q "effective_external_status" crates/app/src/ui/window.rs && grep -q "begin_external_remove_export" crates/app/src/ui/window.rs'
check "Iteration 26 Temporary vault switching flushes mirrors without unresolved-state blocking" bash -c 'grep -q "let managed_external = self.external_workspace.is_some()" crates/app/src/ui/window.rs && grep -q "if !managed_external" crates/app/src/ui/window.rs && grep -q "queue_managed_mirror_flush" crates/app/src/ui/window.rs && grep -q "Saving Temporary mirrors before switching vaults" crates/app/src/ui/window.rs'
check "Iteration 26 repeat vault switches use bounded warm tree snapshots with eager reconcile" bash -c 'grep -q "WARM_TREE_CACHE_LIMIT" crates/app/src/bootstrap.rs && grep -q "fn remember_warm_tree" crates/app/src/bootstrap.rs && grep -q "fn take_warm_tree" crates/app/src/bootstrap.rs && grep -q "warm_tree_reconcile" crates/app/src/bootstrap.rs crates/app/src/ui/window.rs && grep -A20 "fn spawn_workspace_switch" crates/app/src/ui/window.rs | grep -q "remember_warm_tree" && grep -A40 "fn start_watcher_service" crates/app/src/ui/window.rs | grep -q "if reconcile_immediately"'
check "Iteration 26 vault manager has reveal remove-history and explicit new-window actions" bash -c 'grep -q "vault-context-open-window" crates/app/src/ui/window.rs && grep -q "vault-context-reveal" crates/app/src/ui/window.rs && grep -q "vault-context-remove" crates/app/src/ui/window.rs && grep -q "fn open_path_in_new_window" crates/app/src/ui/window.rs && grep -q "pub fn forget_vault" crates/core/src/session.rs'
check "Iteration 26 auxiliary vault windows do not own primary fullscreen state" bash -c 'grep -q "pub fn prepare_and_open_auxiliary" crates/app/src/bootstrap.rs && grep -q "owns_main_window_state: bool" crates/app/src/bootstrap.rs && grep -A35 "fn open_workspace" crates/app/src/bootstrap.rs | grep -q "if owns_main_window_state" && grep -A35 "fn open_workspace" crates/app/src/bootstrap.rs | grep -q "WindowBounds::Windowed(bounds)"'
check "Iteration 26 committed workspace colors resolve from each vault selection" bash -c 'grep -q "pub fn sync_selection_color_tokens" crates/app/src/theme/mod.rs && grep -A8 "impl Render for WorkspaceWindow" crates/app/src/ui/window.rs | grep -q "sync_selection_color_tokens(cx, &self.app.settings.theme)" && grep -A6 "active_name_for_selection(" crates/app/src/ui/window.rs | grep -q "&self.app.settings.theme"'
check "Iteration 26 architecture decisions and research are bundled" bash -c 'grep -q "ADR-0015" docs/adr/README.md && test -f docs/adr/0015-opt-in-multi-window-vaults.md && grep -q "35.6. Iteration 26" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/architecture/inkvault-iteration-26-close-scroll-window-research.md'
check "Iteration 26 report is bundled" test -f docs/iteration_reports/inkvault-iteration-26-report.md
check "Iteration 26 follow-up removes host-reported dead scroll helper and selection test uses semantic token" bash -c '! grep -Rq "editor_scroll_visible_items" crates/app/src && grep -A45 "fn search_background_is_composed_under_selection" crates/app/src/ui/editor_block.rs | grep -q "Hsla::from(EDITOR_SELECTION_BG)" && ! grep -A45 "fn search_background_is_composed_under_selection" crates/app/src/ui/editor_block.rs | grep -q "Hsla::from(BG_SELECTED)"'
check "Iteration 26 tree row ellipsis is visible only through the row hover group" bash -c 'grep -q "tree-row-hover-" crates/app/src/ui/window.rs && grep -A30 "let tree_more = div()" crates/app/src/ui/window.rs | grep -q "\.invisible()" && grep -A30 "let tree_more = div()" crates/app/src/ui/window.rs | grep -q "group_hover(hover_group.clone(), |style| style.visible())" && grep -A8 "format!(\"tree-{}\", id.0)" crates/app/src/ui/window.rs | grep -q "\.group(hover_group)"'
check "Iteration 26 status bar reports UTF-8-safe selected character count only for a non-empty selection" bash -c 'grep -q "fn selected_character_count" crates/app/src/ui/window.rs && grep -A40 "fn render_status" crates/app/src/ui/window.rs | grep -q "Selected: {count}" && grep -q "selected_character_count_is_utf8_safe_and_normalizes_reverse_selection" crates/app/src/ui/window.rs'

# Iteration 27: stable rename echo reconciliation, Git-aware rename and lexical Smart Search v2.
check "Iteration 27 long tree rename keeps caret in a clipped horizontal viewport" bash -c 'grep -q "fn rename_scroll_offset" crates/app/src/ui/window.rs && grep -q "long_tree_rename_scroll_keeps_caret_inside_viewport" crates/app/src/ui/window.rs'
check "Iteration 27 Git rename decision modal and historical paths are wired" bash -c 'grep -q "fn render_git_rename_prompt" crates/app/src/ui/window.rs && grep -q "Rename with Git" crates/app/src/ui/window.rs && grep -q "historical_path" crates/app/src/git/worker.rs crates/app/src/git/parse.rs'
check "Iteration 27 Smart Search research evaluation and report are bundled" bash -c 'test -f docs/architecture/inkvault-smart-search-research-v2.md && grep -q "35.7. Iteration 27" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f fixtures/search-eval/queries.jsonl && test -f docs/iteration_reports/inkvault-iteration-27-report.md'

# Iteration 28 follow-up: persistent Loose search, Unicode fixture cleanup and scroll-cost guard.
check "Iteration 28 loose search is persisted in settings and exposed in both settings surfaces" bash -c 'grep -q "pub loose_search: bool" crates/core/src/session.rs && grep -q "settings-window-loose-search" crates/app/src/ui/window.rs && grep -q "settings-loose-search" crates/app/src/ui/window.rs && grep -q "workspace.search.loose_search = settings.loose_search" crates/app/src/ui/window.rs'
check "Iteration 28 search fixture uses real Unicode paths and covers canonical gjhn layout recovery" bash -c 'test -f "fixtures/search-eval/corpus/русский/порт.md" && grep -q '"'"'"query": "gjhn"'"'"' fixtures/search-eval/queries.jsonl && ! find fixtures/search-eval/corpus -type f -name '"'"'*#U*'"'"' | grep -q .'
check "Iteration 28 minimap scrolling reuses retained raster content across small deltas" bash -c 'grep -q "fn image_for_snapshot" crates/app/src/ui/minimap.rs && grep -q "rasterize_sampled_atlas" crates/app/src/ui/minimap.rs && grep -q "long_minimap_follows_smoothly_without_quantized_texture_jumps" crates/app/src/ui/minimap.rs'

# Iteration 30: viewport paint boundary, typed TTS world, host-owned provider UI/transport and CI.
check "Iteration 30 editor static rows use one viewport paint boundary" bash -c 'test -f crates/app/src/ui/editor_viewport_paint.rs && grep -q "pub struct ViewportScene" crates/app/src/ui/editor_viewport_paint.rs && grep -q "editor_viewport_paint::line_placeholder" crates/app/src/ui/window.rs && grep -q "editor_viewport_paint::number_placeholder" crates/app/src/ui/window.rs && grep -q "editor_viewport_paint::overlay(viewport_scene)" crates/app/src/ui/window.rs'
check "Iteration 30 keeps rich code/dynamic editor rows outside static viewport paint" bash -c 'grep -q "editor_block_has_dynamic_decorations" crates/app/src/ui/window.rs && grep -q "editor_block_is_shaped_line_eligible" crates/app/src/ui/window.rs && grep -A60 "fn editor_block_is_shaped_line_eligible" crates/app/src/ui/window.rs | grep -q "!prepared.is_code"'
check "Iteration 30 plugin runtime binds document transform and TTS as separate WIT worlds" bash -c 'grep -q "mod document_transform_bindings" crates/plugin-runtime/src/lib.rs && grep -q "world: \"document-transform-plugin\"" crates/plugin-runtime/src/lib.rs && grep -q "mod tts_provider_bindings" crates/plugin-runtime/src/lib.rs && grep -q "world: \"tts-provider-plugin\"" crates/plugin-runtime/src/lib.rs && grep -q "pub fn validate_component_for_api" crates/plugin-runtime/src/lib.rs && grep -q "pub fn tts_prepare" crates/plugin-runtime/src/lib.rs && grep -q "pub fn tts_finish" crates/plugin-runtime/src/lib.rs'
check "Iteration 30 TTS manifest is bounded and cross-profile validated" bash -c 'grep -q "PluginNetworkOrigin" crates/app/src/plugins/manifest.rs && grep -q "PluginTtsProvider" crates/app/src/plugins/manifest.rs && grep -q "document-transform v0.1 cannot declare TTS capabilities" crates/app/src/plugins/manifest.rs && grep -q "a TTS provider plugin cannot declare document-transform commands" crates/app/src/plugins/manifest.rs'
check "Iteration 30 host owns bounded TTS transport credentials and ephemeral audio" bash -c 'test -f crates/app/src/plugins/tts_host.rs && grep -q "fn execute_http" crates/app/src/plugins/tts_host.rs && grep -q "fn execute_websocket" crates/app/src/plugins/tts_host.rs && grep -q "pub fn store_secret" crates/app/src/plugins/tts_host.rs && grep -q "pub fn prepare_audio" crates/app/src/plugins/tts_host.rs && grep -q "pub fn spawn_prepared_audio" crates/app/src/plugins/tts_host.rs && grep -q "impl Drop for PreparedAudio" crates/app/src/plugins/tts_host.rs && grep -q -- "--noproxy" crates/app/src/plugins/tts_host.rs'
check "Iteration 30 Read Aloud has host UI consent configuration and audible-start sync" bash -c 'grep -q "render_read_aloud_sidebar" crates/app/src/ui/window.rs && grep -q "render_tts_consent_overlay" crates/app/src/ui/window.rs && grep -q "Configure Read Aloud" crates/app/src/ui/window.rs && grep -q "SpeakEventKind::Started" crates/app/src/plugins/read_aloud.rs && grep -q "read_aloud.is_audible" crates/app/src/ui/window.rs'
check "Iteration 30 canonical TTS WIT is identical in SDK and sample plugin" bash -c 'cmp wit/tts-provider.wit sdk/wit/tts-provider.wit && cmp wit/tts-provider.wit plugins/read-aloud/wit/tts-provider.wit'
check "Iteration 30 compatibility review keeps Automation and search-provider gates intact" bash -c 'test -f docs/architecture/inkvault-iteration-30-plugin-api-review.md && grep -q "It was not a search plugin" docs/architecture/inkvault-iteration-30-plugin-api-review.md && grep -q "internal preview" docs/architecture/inkvault-iteration-30-plugin-api-review.md && test -f docs/adr/0020-bounded-tts-provider-transport-and-host-ui.md'
check "Iteration 30 CI validates lockfile standalone plugin components and manual packages" bash -c 'grep -q "cargo metadata --format-version 1 --locked" .github/workflows/ci.yml && grep -q "plugins/read-aloud/Cargo.toml" .github/workflows/ci.yml && grep -q "wasm32-wasip2" .github/workflows/ci.yml && test -f .github/workflows/manual-packages.yml && grep -q "workflow_dispatch:" .github/workflows/manual-packages.yml'
check "Iteration 30 foundation handbook records viewport paint and bounded TTS authority" bash -c 'grep -q "35.9. Iteration 30 viewport paint and bounded Read Aloud amendment" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && grep -q "audible-start event" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && grep -q "P2A Automation definitions.*remain preview-only" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 30 Read Aloud interactive settings are GPUI stateful elements" bash -c 'for id in read-aloud-provider-setting read-aloud-voice-setting read-aloud-model-setting read-aloud-follow-setting; do grep -q "id(\"$id\")" crates/app/src/ui/window.rs || exit 1; done'
check "Iteration 30 Read Aloud scroll surface is stateful before scroll behavior" bash -c 'grep -A5 "id(\"read-aloud-settings-scroll\")" crates/app/src/ui/window.rs | grep -q "overflow_y_scroll()"'
check "Iteration 30 viewport painter has no stale Window import" not_grep 'ShapedLine, Window' crates/app/src/ui/editor_viewport_paint.rs
check "Iteration 30 speech chunking uses clippy-clean let chain" bash -c 'grep -q "&& let Some(split)" crates/core/src/speech.rs && grep -q "&& split > chunk" crates/core/src/speech.rs'
check "Iteration 30 PCM alignment uses Rust is_multiple_of lint idiom" bash -c 'grep -q "is_multiple_of" crates/plugin-runtime/src/lib.rs && grep -A2 "is_multiple_of" crates/plugin-runtime/src/lib.rs | grep -q "usize::from(pcm.channels) \\* 2"'
check "Iteration 30 target-specific audio extension is explicitly consumed off Linux" bash -c 'grep -A5 "fn spawn_audio_player" crates/app/src/plugins/tts_host.rs | grep -q "cfg(not(target_os = \"linux\"))" && grep -A5 "fn spawn_audio_player" crates/app/src/plugins/tts_host.rs | grep -q "let _ = extension"'
check "Iteration 30 Read Aloud restart keeps private audible state and empty-plan failure transactional" bash -c 'grep -q "ReadAloudState::with_follow(read_aloud_follow)" crates/app/src/ui/window.rs && grep -q "failed_start_does_not_leave_session_stuck_preparing" crates/app/src/plugins/read_aloud.rs && grep -q "caret_after_trailing_blank_lines_falls_back_to_last_readable_segment" crates/core/src/speech.rs'
check "Iteration 30 Read Aloud keeps bounded concurrent synthesis and a following prefetch path" bash -c 'grep -q "MAX_SYNTHESIS_IN_FLIGHT: usize = 2" crates/app/src/plugins/read_aloud.rs && grep -q "fn prefetch_read_aloud_following" crates/app/src/ui/window.rs && grep -q "prefetch_read_aloud_following(self.read_aloud.generation)" crates/app/src/ui/window.rs'
check "Iteration 30 speech projection reuses Reading semantics and strips TTS formatting noise" bash -c 'grep -q "build_reading_display_map" crates/core/src/speech.rs && grep -q "list_content_start" crates/core/src/speech.rs && grep -q "normalized.ch = '''.'''" crates/core/src/speech.rs && grep -q "list_items_keep_structural_pauses_while_sharing_provider_chunks" crates/core/src/speech.rs'
check "Iteration 30 activity rail persists separate system and Community Plugin orders" bash -c 'grep -q "pub activity_rail_system_order" crates/core/src/session.rs && grep -q "pub activity_rail_plugin_order" crates/core/src/session.rs && grep -q "enum ActivityRailSection" crates/app/src/ui/window.rs && grep -q "System and Community Plugin rail sections stay separate" crates/app/src/ui/window.rs && grep -q "reordered_activity_rail_preference" crates/app/src/ui/window.rs'
check "Iteration 30 Community Plugin rail remains below a visible section separator" bash -c 'grep -A45 "fn render_sidebar" crates/app/src/ui/window.rs | grep -q "BORDER.with_alpha(0.35)" && grep -A55 "fn render_sidebar" crates/app/src/ui/window.rs | grep -q "rail_plugin_button"'
check "Iteration 30 report is bundled" test -f docs/iteration_reports/inkvault-iteration-30-report.md

# Iteration 31: medium TTS batches, adaptive diagnostics/recording, plugin visuals, workflow repair
# plus same-iteration minimap/TTS/search corrections after target-host testing.
check "Iteration 31 speech projection keeps one centralized provider chunk policy and preserves caret start" bash -c 'grep -q "TARGET_SPEECH_SEGMENT_CHARS: usize = 1_000" crates/core/src/speech.rs && grep -q "MIN_SPEECH_SEGMENT_CHARS: usize = 800" crates/core/src/speech.rs && grep -q "MAX_SPEECH_SEGMENT_CHARS: usize = 1_200" crates/core/src/speech.rs && grep -q "configured_tts_chunk_policy_matches_iteration_target" crates/core/src/speech.rs && grep -q "short_sentences_are_coalesced_into_provider_sized_chunks" crates/core/src/speech.rs && grep -q "caret_sentence_starts_a_new_chunk_even_when_paragraph_is_batched" crates/core/src/speech.rs'
check "Iteration 31 Read Aloud exposes adaptive three-slot health and bounded retry" bash -c 'grep -q "READ_ALOUD_BASE_PREFETCH_AHEAD: usize = 1" crates/app/src/plugins/read_aloud.rs && grep -q "READ_ALOUD_SLOW_PREFETCH_AHEAD: usize = 2" crates/app/src/plugins/read_aloud.rs && grep -q "slow_provider_unlocks_third_slot_only_after_next_chunk_is_ready" crates/app/src/plugins/read_aloud.rs && grep -q "TTS_MAX_ATTEMPTS: u8 = 3" crates/app/src/plugins/tts_host.rs && grep -q "synthesize_with_retry" crates/app/src/plugins/tts_host.rs && grep -q "BUFFER DEBUG" crates/app/src/ui/window.rs && grep -q "read_aloud_buffer_state_color" crates/app/src/ui/window.rs'
check "Iteration 31 Read Aloud waterfall starts current-only before admitting lookahead" bash -c 'python3 - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/window.rs").read_text()
a=s.index("    fn queue_read_aloud_window")
b=s.index("    fn prefetch_read_aloud_following", a)
chunk=s[a:b]
assert "dispatch_read_aloud_segment" in chunk
assert "prefetch_read_aloud_following" not in chunk
PY2'
check "Iteration 31 background TTS recording is a separate file-backed provider render lane" bash -c 'grep -q "pub struct ReadAloudRecorder" crates/app/src/plugins/read_aloud.rs && grep -q "inkvault-tts-recording" crates/app/src/plugins/read_aloud.rs && grep -q "pub struct RecordingAssembler" crates/app/src/plugins/tts_host.rs && grep -q "temp_path: Option<PathBuf>" crates/app/src/plugins/tts_host.rs && grep -q "finish_to_downloads" crates/app/src/plugins/tts_host.rs && grep -q "BACKGROUND RECORD" crates/app/src/ui/window.rs && grep -q "read-aloud-sidebar-record" crates/app/src/ui/window.rs'
check "Iteration 31 plugin manifests carry bounded SVG visual metadata and dist packages copy it" bash -c 'grep -q "pub icon: Option<String>" crates/app/src/plugins/manifest.rs && grep -q "pub color: Option<String>" crates/app/src/plugins/manifest.rs && grep -q "fn validate_icon_file" crates/app/src/plugins/store.rs && grep -q "plugin-icons/" crates/app/src/assets.rs crates/app/src/ui/icons.rs && grep -q "cp .*icon.svg.*dist/icon.svg" plugins/markdown-cleanup/Justfile && grep -q "cp .*icon.svg.*dist/icon.svg" plugins/read-aloud/Justfile && test -f plugins/markdown-cleanup/icon.svg && test -f plugins/read-aloud/icon.svg'
check "Iteration 31 TTS floating controls use SVG assets and three health indicators" bash -c 'for f in tts-play tts-pause tts-retry tts-stop tts-previous tts-next tts-previous-paragraph tts-next-paragraph tts-follow tts-record; do test -f "crates/app/assets/icons/$f.svg" || exit 1; done && grep -q "icons::TTS_RECORD" crates/app/src/ui/window.rs && grep -q "for offset in 0..3" crates/app/src/ui/window.rs'
check "Iteration 31 Activity Rail still separates persisted System and Community ordering" bash -c 'grep -q "System and Community Plugin rail sections stay separate" crates/app/src/ui/window.rs && grep -A45 "fn render_sidebar" crates/app/src/ui/window.rs | grep -q "BORDER.with_alpha(0.35)" && grep -q "activity_rail_system_order" crates/core/src/session.rs && grep -q "activity_rail_plugin_order" crates/core/src/session.rs'
check "Iteration 31 macOS release environment is job-scoped and normal CI has no push trigger" bash -c 'grep -A8 "^jobs:" .github/workflows/release-macos.yml | grep -q "environment: release" && ! grep -q "^environment:" .github/workflows/release-macos.yml && grep -q "workflow_dispatch:" .github/workflows/release-macos.yml && grep -q "pull_request:" .github/workflows/ci.yml && grep -q "workflow_dispatch:" .github/workflows/ci.yml && ! grep -q "^[[:space:]]*push:" .github/workflows/ci.yml'
check "Iteration 31 correction restores conservative row prepaint and keeps frame-local editor bookkeeping compact" bash -c 'python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/ui/window.rs").read_text()
paint = Path("crates/app/src/ui/editor_viewport_paint.rs").read_text()
assert "struct EditorRowPrepaintCapture" not in s
assert "on_prepaint: Option<Rc<dyn Fn(Bounds<Pixels>)>>" not in paint
assert "editor_pointer_rows: Rc<RefCell<Vec<EditorPointerRowLayout>>>" in s
assert "editor_block_layouts: Rc<RefCell<Vec<EditorBlockLayout>>>" in s
assert "let mut pointer_rows = capture_pointer_rows.borrow_mut()" in s
assert "pointer_rows.push(EditorPointerRowLayout" in s
assert "capture_layouts.borrow_mut().push(EditorBlockLayout" in s
assert ".id((\"editor-block\", block.line_index))" in s
assert "source_owner: &Arc<str>" in s
assert s.index("let dynamic_decorations = editor_block_has_dynamic_decorations(") < s.index("if dynamic_decorations {") < s.index("let decorations = editor_block::BlockDecorations {")
PY2'
check "Iteration 31 correction keeps minimap scroll off raster and virtual-row measurement hot paths" bash -c 'grep -q "fn image_for_snapshot" crates/app/src/ui/minimap.rs && grep -q "rasterize_sampled_atlas" crates/app/src/minimap/rasterizer.rs crates/app/src/ui/minimap.rs && grep -q "sampled_atlas_keeps_late_geometric_samples_without_virtual_height_allocation" crates/app/src/minimap/rasterizer.rs && python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/ui/window.rs").read_text()
view = s[s.index("fn minimap_viewport_rows"):s.index("fn scroll_editor_to_minimap_ratio")]
assert "editor_scrollbar_units" in view and "visual_row_for_source_units" in view
assert ".bounds_for_item(" not in view
ui = Path("crates/app/src/ui/minimap.rs").read_text()
identity = ui[ui.index("struct TextureIdentity"):ui.index("pub struct MinimapTextureCache")]
assert "window_start_visual_row" not in identity
assert "MINIMAP_TEXTURE_WINDOW_STEP_ROWS" not in ui
assert "MINIMAP_TILE_VISUAL_ROWS" not in ui
assert "fill(bounds, BG_EDITOR)" not in ui
assert "long_minimap_follows_smoothly_without_quantized_texture_jumps" in ui
PY2'
check "Iteration 31 target telemetry gates dead minimap raster helper and adds opt-in render diagnostics" bash -c 'test -f crates/app/src/render_telemetry.rs && grep -q "INKVAULT_RENDER_TELEMETRY" crates/app/src/render_telemetry.rs Justfile && grep -q "debug-dev \*args:" Justfile && grep -q "render_telemetry::init_from_env" crates/app/src/main.rs && grep -q "Stage::EditorRowMaterialize" crates/app/src/ui/window.rs && grep -q "Stage::EditorViewportPaint" crates/app/src/ui/editor_viewport_paint.rs && grep -q "Stage::MinimapPaint" crates/app/src/ui/minimap.rs && grep -q "known_paint_ops" crates/app/src/render_telemetry.rs && python3 - <<"PY2"
from pathlib import Path
s = Path("crates/app/src/minimap/rasterizer.rs").read_text()
assert "#[cfg(test)]\n#[must_use]\nfn rasterize(" in s
assert "pub fn rasterize(" not in s
PY2'
check "Iteration 31 correction batches TTS across paragraphs while preserving hard exclusion boundaries" bash -c 'grep -q "source_ranges: Vec<Range<SourceOffset>>" crates/core/src/speech.rs && grep -q "paragraph_end: usize" crates/core/src/speech.rs && grep -Fq "pending.text.push_str(\"\n\n\")" crates/core/src/speech.rs && grep -q "append_group" crates/core/src/speech.rs && grep -q "short_paragraphs_batch_across_block_boundaries_toward_provider_target" crates/core/src/speech.rs && grep -q "excluded_code_is_a_hard_batch_boundary_and_never_part_of_highlight_ranges" crates/core/src/speech.rs'
check "Iteration 31 correction gives floating TTS traffic-light health without verbose preparing text" bash -c 'python3 - <<"PY2"
from pathlib import Path
s=Path("crates/app/src/ui/window.rs").read_text()
color=s[s.index("fn read_aloud_buffer_state_color"):s.index("fn read_aloud_recording_debug_line", s.index("fn read_aloud_buffer_state_color"))]
assert "BufferItemState::Waiting | BufferItemState::Failed => ERROR" in color
assert "BufferItemState::Rendering => WARNING" in color
assert "BufferItemState::Ready | BufferItemState::Playing => SUCCESS" in color
overlay=s[s.index("fn render_read_aloud_overlay"):s.index("fn render_settings", s.index("fn render_read_aloud_overlay"))]
assert "let rendering = self.read_aloud.status == PlaybackStatus::Preparing" in overlay
assert ".when(!rendering" in overlay
PY2'
check "Iteration 31 correction gives Spotlight and global search shared native selection input semantics" bash -c 'grep -q "fn begin_search_input_pointer" crates/app/src/ui/window.rs && grep -q "fn update_search_input_drag" crates/app/src/ui/window.rs && grep -q "fn apply_search_input_history" crates/app/src/ui/window.rs && test "$(grep -c "background_color: Some(Hsla::from(EDITOR_SELECTION_BG))" crates/app/src/ui/window.rs)" -ge 2 && grep -q "SearchInputSnapshot" crates/app/src/models/search_state.rs && grep -q "search_input_history_restores_query_and_utf16_selection" crates/app/src/models/search_state.rs'
check "Iteration 31 architecture spike ADRs and handbook amendment are bundled" bash -c 'test -f docs/architecture/inkvault-iteration-31-editor-hot-path-spike.md && test -f docs/adr/0021-adaptive-read-aloud-recording-and-plugin-visuals.md && test -f docs/adr/0022-content-addressed-minimap-atlas-and-scroll-hot-path.md && grep -q "ADR-0021" docs/adr/README.md && grep -q "ADR-0022" docs/adr/README.md && grep -q "ADR-0022" docs/architecture/inkvault-iteration-31-editor-hot-path-spike.md && grep -q "ADR-0022 supersedes the interim fixed-tile minimap attempt" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && grep -q "35.10. Iteration 31" docs/architecture/inkvault-implementation-foundation-handbook-v1.md'
check "Iteration 31 report is bundled" test -f docs/iteration_reports/inkvault-iteration-31-report.md

# Iteration 32: semantic Markdown tables, caret reveal, occurrence-aware Spotlight, playback-ready
# TTS preparation, title drag selection and corrected editor-scroll progress.
check "Iteration 32 renders inactive Markdown tables and reveals the whole semantic table on caret entry" bash -c 'grep -q "pub enum MarkdownTableRowKind" crates/core/src/display_map/model.rs && grep -q "classify_markdown_tables" crates/core/src/display_map/builder.rs && grep -q "active_table_group" crates/core/src/display_map/builder.rs && grep -q "inactive_markdown_table_projects_cells_and_alignment" crates/core/tests/display_map_golden.rs && grep -q "caret_inside_table_reveals_the_whole_semantic_table_source" crates/core/tests/display_map_golden.rs'
check "Iteration 32 defers Enter caret reveal until the updated projection/list is synchronized" bash -c 'grep -q "pending_caret_reveal_source_line" crates/app/src/models/editor_view_state.rs && grep -q "queue_active_caret_reveal_after_layout" crates/app/src/ui/window.rs && grep -q "scroll_to_reveal_item" crates/app/src/ui/window.rs'
check "Iteration 32 Spotlight keeps one global file row but expands file scope by exact occurrences" bash -c 'grep -q "pub match_range: Option<Range<usize>>" crates/search-index/src/model.rs && grep -q "summarize_body_occurrences" crates/search-index/src/lib.rs && grep -q "literal_match_ranges" crates/search-index/src/lib.rs && grep -q "file_scoped_search_expands_every_occurrence_into_a_stable_candidate" crates/search-index/tests/ranking.rs && grep -q "global_search_reports_file_occurrence_count_but_keeps_one_ranked_row" crates/search-index/tests/ranking.rs && grep -q "match_start: Option<usize>" crates/app/src/spotlight/model.rs'
check "Iteration 32 Spotlight content UI is compact, deduplicated and occurrence-counted" bash -c 'grep -q "max_h(rems(360.0 / 16.0))" crates/app/src/ui/window.rs && grep -q "pb(rems(72.0 / 16.0))" crates/app/src/ui/window.rs && grep -q "occurrence_badge" crates/app/src/ui/window.rs && grep -q "single_line_snippet(&hit.snippet)" crates/app/src/ui/window.rs'
check "Iteration 32 TTS guest contract accepts the centralized 1200-character hard cap" bash -c 'grep -q "MAX_SEGMENT_CHARS: usize = 1_200" sdk/rust/inkvault-plugin-sdk/src/tts.rs && grep -q "guest_tts_segment_limit_matches_host_hard_cap" sdk/rust/inkvault-plugin-sdk/src/tts.rs && grep -q "SDK contract" docs/adr/0023-playback-ready-tts-and-iteration-32-editor-corrections.md'
check "Iteration 32 prepares provider audio before the audible boundary and owns temp lifetime by RAII" bash -c 'grep -q "pub struct PreparedAudio" crates/app/src/plugins/tts_host.rs && grep -q "pub fn prepare_audio" crates/app/src/plugins/tts_host.rs && grep -q "pub fn spawn_prepared_audio" crates/app/src/plugins/tts_host.rs && grep -q "_prepared_audio: Option<tts_host::PreparedAudio>" crates/app/src/plugins/read_aloud.rs && grep -q "PreparedPayload::Plugin" crates/app/src/plugins/read_aloud.rs'
check "Iteration 32 Read Aloud overlay is single-line, tooltip-enabled and follow snaps immediately" bash -c 'grep -q "compact_single_line_preview" crates/app/src/ui/window.rs && grep -q "TtsControlTooltip" crates/app/src/ui/window.rs && grep -q "icons::icon(icon_path, 18.0" crates/app/src/ui/window.rs && grep -q "ensure_current_read_aloud_visible" crates/app/src/ui/window.rs'
check "Iteration 32 header rename supports pointer drag selection" bash -c 'grep -q "rename_finish_pointer_selection" crates/app/src/ui/window.rs && grep -A150 "fn render_inline_title_block" crates/app/src/ui/window.rs | grep -q "on_mouse_move" && grep -A150 "fn render_inline_title_block" crates/app/src/ui/window.rs | grep -q "selection_anchor = Some"'
check "Iteration 32 scrollbar keeps stable thumb extent but corrects progress from observed materialized geometry" bash -c 'grep -q "fn editor_scrollbar_observed_units" crates/app/src/ui/window.rs && grep -q "stable_visible_units" crates/app/src/ui/window.rs && grep -q "at_real_bottom" crates/app/src/ui/window.rs && grep -q "target_progress >= 0.999" crates/app/src/ui/window.rs'
check "Iteration 32 architecture decision and report are bundled" bash -c 'test -f docs/adr/0023-playback-ready-tts-and-iteration-32-editor-corrections.md && grep -q "ADR-0023" docs/adr/README.md && grep -q "35.11. Iteration 32" docs/architecture/inkvault-implementation-foundation-handbook-v1.md && test -f docs/iteration_reports/inkvault-iteration-32-report.md'

printf '\nSUMMARY: PASS=%d FAIL=%d\n' "$pass" "$fail"
(( fail == 0 ))
