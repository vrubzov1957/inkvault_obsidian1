# InkVault — iteration 71 worklog

**Goal:** continue the `window.rs` split — plan `obs_windows_refactor-claude.md` phase 3, item 4
(**find-in-file and spellcheck**). Same method as iterations 68–70: move with a script, compile-check
and fix at every micro-step, keep the app building and the tests passing.

**Baseline:** `243e8f4` (iteration 70). `crates/app/src/ui/window/mod.rs` = 25 248 lines;
`impl WorkspaceWindow` = 21 251 lines; 29 files in the module; 1019 functions; 84 tests.

---

## 1. Reconnaissance

The plan's phase-3 order is overlays (1), git (2), read aloud (3), find/spellcheck (4),
search/spotlight (5), plugins (6), sidebar (7). Iterations 69 and 70 took 2, 3, 6 and 1, so the next
slice is **item 4**, and the plan splits it into two modules: `find.rs` and `spellcheck.rs`.

**This slice is methods-only.** The types are all outside the module and stay where they are:

| Type | Lives in |
| --- | --- |
| `FindState`, `FindField`, `FindOptions`, `FindBarWidth`, `FindRevealAnchor` | `crates/app/src/models/` |
| `FindRequest`, `FindResult`, `FindWorker`, `replacement_edits` | `crates/app/src/find_in_file.rs` |
| `SpellcheckWorker`, `SpellcheckRequest`, `SpellcheckResult` | `crates/app/src/spellcheck.rs` |
| `SpellSuggestionRequest`, `SpellSuggestionResult` | `crates/app/src/spellcheck.rs` |
| `PendingSpellSuggestion`, `SpellSuggestionMenu` | `window/mod.rs` (moved to `overlays.rs` in iteration 70) |

The two in-module spell-popup types went to `overlays.rs` last iteration, so nothing has to move with
this slice. What is left is 53 methods of `impl WorkspaceWindow`: 40 find and 13 spellcheck.

**Naming.** The plan calls the second module `spellcheck.rs`, and there is already a
`crates/app/src/spellcheck.rs`. They are different modules — `crate::spellcheck` versus
`crate::ui::window::spellcheck` — and the only in-module reference to the crate-level one is the fully
qualified `use crate::{ …, spellcheck::{…} }`, which cannot be confused with a bare `spellcheck::…`
because there is no bare use of it anywhere in the module. Iteration 70 already proved the "a child
module globs its own parent, which names the child itself" pattern is fine (`overlays.rs` does it), so
`spellcheck.rs` is safe.

## 2. The mover

`/tmp/iter71/move_methods.py` is the iteration-69 mover **with the iteration-70 span fix baked in**.
The fix matters here for a concrete reason: after iteration 70 moved `render_notice` out, the last
method of `impl WorkspaceWindow` became `render_spell_suggestion_menu`, which is *in this slice* — so
the unfixed mover would have swallowed the impl's closing brace exactly as it did last time. The span
now trims back over the trailing blank lines and the column-0 `}` before it is recorded.

Run (two passes; each recomputes its own line indices):

```sh
python3 /tmp/iter71/move_methods.py crates/app/src/ui/window/spellcheck.rs \
  rebase_spellcheck_cache_after_edit clear_spellcheck_pass maybe_dispatch_spellcheck \
  apply_spellcheck_result active_caret_popup_anchor spell_suggestion_request_at \
  request_spell_suggestions apply_spell_suggestion_result apply_spell_popup_result \
  apply_selected_spell_suggestion replace_spelling handle_spell_suggestion_key \
  render_spell_suggestion_menu

python3 /tmp/iter71/move_methods.py crates/app/src/ui/window/find.rs \
  show_find_event open_find_in_file open_find_replace toggle_find_replace_row close_find_in_file \
  find_query_mutated handle_find_key replace_active_find_match \
  replace_active_find_match_and_navigate replace_all_find_matches find_replacement_edits \
  apply_find_replacement find_accepts_platform_input find_match_set_is_live_for \
  find_match_set_is_live live_find_matches paste_find_clipboard copy_find_selection \
  cut_find_selection select_all_find insert_find_text replace_find_text set_find_options \
  maybe_dispatch_find apply_find_result resolve_find_reveal_anchor clear_find_results \
  navigate_find_match reveal_find_match toggle_find_bar_width scroll_to_active_find_match \
  on_find_in_file on_toggle_find_replace focus_find_field find_field_text find_input_byte_for_point \
  begin_find_field_pointer update_find_field_drag render_find_field render_find_in_file
```

## 3. The micro-steps

| # | Step | Outcome |
| --- | --- | --- |
| 1 | Move the 13 spellcheck methods → `spellcheck.rs` | 12 × E0624, no span or brace error |
| 2 | `fix_private_methods.py` from the compiler's list | widened 10 of 13 |
| 3 | Rebuild | **green** |
| 4 | Move the 40 find methods → `find.rs` | 27 × E0624, no span or brace error |
| 5 | `fix_private_methods.py` | widened 15 of 40 |
| 6 | Rebuild | **green** |
| 7 | `cargo fmt --all` then `--check` | clean |

**What was *not* hit, and why that is the point.** The two traps from iteration 70 did not recur:
the span fix was carried over, so the last method (`render_spell_suggestion_menu`) left the impl's
closing `}` in `mod.rs`; and this slice moves no types, so neither the E0616 wave nor the E0451 wave
appeared. The only errors were the expected E0624 method-privacy ones, and every caller was inside the
module — 26 in `mod.rs` and 1 in the sibling `overlays.rs` (the context menu calls
`spell_suggestion_request_at`), which `pub(super)` covers.

Visibility, from the compiler: **25 of 53** methods needed `pub(super)` (15 find, 10 spellcheck);
the other 28 stayed private. The other 12 spellcheck methods that stayed private are the ones only
`spellcheck.rs` itself calls.

## 4. Gates

| Command | Result |
| --- | --- |
| `cargo build -p inkvault-app --locked` after each micro-step | **passed** |
| `cargo fmt --all --check` | **passed** — 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** — 0 |
| `cargo test --workspace --locked` | **passed** — **652 passed / 0 failed** |

## 5. Result

| Metric | iter 70 end | iter 71 end |
| --- | --- | --- |
| `crates/app/src/ui/window/mod.rs` | 25 248 | **23 275** (−1 973) |
| `impl WorkspaceWindow` in `mod.rs` | 21 251 | **19 274** (−1 977) |
| functions in `mod.rs` | 587 | **534** (−53) |
| files in the module | 29 | 31 |
| functions in the module | 1019 | **1019** |
| test functions | 84 | **84** |
| `cargo test --workspace --locked` | 652 / 0 | **652 / 0** |

The 1019/1019 identity is `fn` 242 + `method` 777 in the regenerated map; `struct` 60, `enum` 17 and
`const` 135 are unchanged. Only the counts a new module must raise did: `mod` 28→30, `impl` 20→22,
`use` 58→60, module attrs 103→113.

## 6. Next

The rest of plan phase 3 in order: search/spotlight (item 5), sidebar (7), tabs/saving (8), then the
editor (9–10), lifecycle (11), keys/IME (12) and chrome (13). Then plan phase 2 item 4 (the constants)
and phase 4 (the 187 fields).
