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
check "no generated target directory" test ! -d target
check "no nested git directory" bash -c '! find . -mindepth 2 -type d -name .git -print -quit | grep -q .'
check "no source TODO/FIXME/unimplemented markers" not_grep 'TODO|FIXME|todo!\(|unimplemented!\(' crates
check "vault operations re-exported" grep_q 'create_folder, create_note, move_to, move_to_trash, rename, validate_rename_stem' crates/core/src/vault/mod.rs
check "reconcile APIs re-exported" grep_q 'pub use reconcile::\{full_reconcile, full_reconcile_after_rename\}' crates/core/src/vault/mod.rs
check "theme constants do not call non-const gpui::rgba" not_grep '^pub const .*gpui::rgba\(' crates/app/src/ui/shell.rs
check "theme has const rgba constructor" grep_q '^const fn rgba\(' crates/app/src/ui/shell.rs
check "reference editor color sampled" grep_q 'BG_ROOT: Rgba = rgba\(0x1c2127ff\)' crates/app/src/ui/shell.rs
check "reference tab color sampled" grep_q 'BG_TAB: Rgba = rgba\(0x282c34ff\)' crates/app/src/ui/shell.rs
check "reference selection color sampled" grep_q 'BG_SELECTED: Rgba = rgba\(0x272b2fff\)' crates/app/src/ui/shell.rs
check "reference pink accent sampled" grep_q 'ACCENT: Rgba = rgba\(0xff82b2ff\)' crates/app/src/ui/shell.rs
check "reference blue accent sampled" grep_q 'LINK: Rgba = rgba\(0x2f80f2ff\)' crates/app/src/ui/shell.rs
check "iteration-2 before-image bundled" test -f docs/ui/current-iteration-2-before.png
check "reference image bundled" test -f docs/ui/ink-ref.png
check "transparent custom titlebar enabled" grep_q 'appears_transparent: true' crates/app/src/bootstrap.rs
check "macOS traffic-light position explicit" grep_q 'traffic_light_position: Some\(' crates/app/src/bootstrap.rs
check "custom topbar is a native drag control area" grep_q 'window_control_area\(WindowControlArea::Drag\)' crates/app/src/ui/window.rs
check "monospace UI font selected" grep_q 'font_family\(UI_FONT_FAMILY\)' crates/app/src/ui/window.rs
check "monospace font token is centralized" grep_q 'UI_FONT_FAMILY: &str = "Menlo"' crates/app/src/ui/shell.rs
check "editor readable width capped at 800px" grep_q 'EDITOR_CONTENT_MAX_WIDTH: f32 = 800\.0' crates/app/src/ui/editor.rs
check "body text uses soft wrapping" grep_q '\.whitespace_normal\(\)' crates/app/src/ui/window.rs
check "editor and fenced code use handbook soft-wrap semantics" bash -c 'test "$(grep -c "whitespace_normal()" crates/app/src/ui/window.rs)" -ge 2'
check "editor uses GPUI ListState" grep_q 'editor_list: ListState' crates/app/src/ui/window.rs
check "editor renders via GPUI list()" grep_q 'let editor_list = list\(' crates/app/src/ui/window.rs
check "editor ListState remeasures changed rows" grep_q 'editor_list\.splice\(' crates/app/src/ui/window.rs
check "event pump redraw is conditional" grep_q 'if workspace\.tick\(\)' crates/app/src/ui/window.rs
check "visible new-note button uses direct entity listener" grep_q 'fn new_note_button' crates/app/src/ui/window.rs
check "visible new-folder button uses direct entity listener" grep_q 'fn new_folder_button' crates/app/src/ui/window.rs
check "new-note click invokes create flow directly" grep_q 'this\.spawn_create\(false\)' crates/app/src/ui/window.rs
check "new-folder click invokes create flow directly" grep_q 'this\.spawn_create\(true\)' crates/app/src/ui/window.rs
check "create target follows selected tree context" grep_q 'let parent = self\.vault\.create_parent\(\)' crates/app/src/ui/window.rs
check "selected folder parent resolver exists" grep_q 'pub fn create_parent' crates/app/src/models/vault_model.rs
check "new item expands its parent folder" grep_q 'insert\(parent\.relative_path\.0\.to_string\(\)\)' crates/app/src/ui/window.rs
check "create flow reconciles immediately after filesystem create" grep_q 'full_reconcile\(&root, &baseline\)' crates/app/src/ui/window.rs
check "placeholder controls surface transient notice" grep_q 'this\.show_notice\(message\)' crates/app/src/ui/window.rs
check "initial index reports unreadable notes instead of silently returning zero" grep_q 'initial search indexing skipped unreadable note' crates/app/src/ui/window.rs
check "external vault deltas drive incremental reindex" grep_q 'reindex_vault_deltas\(&deltas\)' crates/app/src/ui/window.rs
check "inactive code-fence markers are hidden" grep_q 'inactive_code_fence_markers_are_hidden' crates/core/tests/display_map_golden.rs
check "focused code block reveals both fences" grep_q 'focusing_code_body_reveals_both_fences_without_unstyling_body' crates/core/tests/display_map_golden.rs
check "active heading keeps semantic block style" grep_q 'active_line_is_raw_source_without_losing_semantic_style' crates/core/tests/display_map_golden.rs
check "fenced code metadata reaches renderer" grep_q 'CodeBlockPart::OpeningFence' crates/app/src/ui/window.rs
check "code block copy control writes clipboard" grep_q 'code-copy-' crates/app/src/ui/window.rs
check "tab close controls use durable close contract" grep_q 'request_close_document\(id, cx\)' crates/app/src/ui/window.rs
check "tab close waits for an in-flight save instead of queueing a conflicting duplicate" grep_q 'save_in_flight\.contains_key\(&id\)' crates/app/src/ui/window.rs
check "tab close flushes edits made during an in-flight save" grep_q 'flush_latest_for_close' crates/app/src/ui/window.rs
check "conflict reload completes a pending close" grep_q 'close_after_reload = self\.editor\.pending_close\.remove' crates/app/src/ui/window.rs
check "closed documents clear pending editor bookkeeping" grep_q 'self\.editor\.pending_close\.remove\(&id\)' crates/app/src/ui/window.rs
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
check "keyboard search activation drops stale pending jumps" grep_q 'pending_jump = file_id\.map' crates/app/src/ui/window.rs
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
check "embedded GPUI asset source is installed" grep_q 'Application::new\(\)\.with_assets\(assets::Assets\)' crates/app/src/main.rs
check "SVG icon asset source exists" grep_q 'impl AssetSource for Assets' crates/app/src/assets.rs
check "top/tab/sidebar controls use SVG icon helper" grep_q 'icons::icon\(' crates/app/src/ui/window.rs
check "tab labels are clipped with ellipsis" grep_q 'text_ellipsis\(\)' crates/app/src/ui/window.rs
check "tabs synchronize the tree selection" grep_q 'this\.vault\.selected_node = this' crates/app/src/ui/window.rs
check "tree selected style has one source of truth" grep_q 'let selected = self\.vault\.selected_node == Some\(id\)' crates/app/src/ui/window.rs
check "tree rows have explicit vertical centering" grep_q '\.items_center\(\)' crates/app/src/ui/window.rs
check "tree chrome matches Obsidian-style disclosure-only rows" bash -c '! grep -q "kind_icon" crates/app/src/ui/window.rs && grep -q "div().size(px(18.0)).flex_none()" crates/app/src/ui/window.rs'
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

printf '\nSUMMARY: PASS=%d FAIL=%d\n' "$pass" "$fail"
(( fail == 0 ))
