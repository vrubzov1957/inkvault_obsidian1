# InkVault — iteration 70 worklog

**Goal:** continue the `window.rs` split — plan `obs_windows_refactor-claude.md` phase 3, item 1
(**overlays**: context menu, tooltips, prompts, notice). Same method as iterations 68–69: move with a
script, compile-check and fix at every micro-step, keep the app building and the tests passing.

**Baseline:** `6a5bd18` (iteration 69). `crates/app/src/ui/window/mod.rs` = 26 599 lines;
`impl WorkspaceWindow` = 22 473 lines; 28 files in the module; 1019 functions; 84 tests.

---

## 1. Reconnaissance

The plan's phase-3 order is overlays (1), git (2), read aloud (3), find/spellcheck (4),
search/spotlight (5), plugins (6), sidebar (7). Iteration 69 took items 2, 3 and 6; the next slice in
the plan's order is **item 1, overlays**.

The plan names the bucket "контекстное меню, transform preview, выбор команды плагина, prompts,
tooltips". The transform preview and the plugin command picker already moved to `plugins.rs` in
iteration 69, so what is left is:

- **context menu** — `ContextMenuTarget`, `ContextMenuState`, `ContextMenuSpelling`,
  `CONTEXT_MENU_SPELLING_ROWS`, `CONTEXT_MENU_SPELLING_ROW_IDS`, and the methods `open_context_menu`,
  `open_tree_context_menu`, `request_context_menu_spelling`, `apply_context_menu_spelling`,
  `render_context_menu` (the 671-line, 35-branch monster);
- **tooltips** — `ControlTooltip` (+ `impl Render`), `FileTooltipPlacement`, `FileTooltipOverlay`,
  `FileTooltipPreview`, `TtsRenderQueueTooltip` (+ `impl Render`), and the methods `begin_file_tooltip`,
  `attach_file_tooltip_preview`, `end_file_tooltip`, `begin_search_result_tooltip`,
  `render_file_tooltip_overlay`;
- **prompts** — `ExternalClosePrompt`, `cancel_external_close_prompt`,
  `discard_external_close_prompt`, `render_external_close_prompt`;
- **notice** — `render_notice`.

Deliberately **not** in this slice: the caret-anchored spell popup (`PendingSpellSuggestion`,
`SpellSuggestionMenu`, `render_spell_suggestion_menu`, `apply_spell_popup_result`,
`active_caret_popup_anchor`). That is the spellcheck half of plan item 4, not the overlay half, and it
gets its own slice. Also left alone: `render_settings_overlay`, which is the duplicated settings
overlay of plan phase 1 item 1 — a product decision, and it is why `SettingsSection` /
`FontSettingTarget` still live in `mod.rs`.

The extraction-cluster section of the iteration-69 map still reports **one** weakly-connected
component of 786 items: nothing separates on its own yet, which is exactly why the plan's
"helpers first, then feature slices" order is the right one.

## 2. The move

A new mover, `/tmp/iter70/move_overlays.py`, because this slice mixes two kinds of item: top-level
definitions (structs, enums, consts, `impl Render for …`) and methods of `impl WorkspaceWindow`. The
iteration-68 mover only does the first, the iteration-69 mover only the second, and each overwrites
the destination. The new one does both in a single pass:

- top-level definitions gain `pub(super)` (never doubled on one that already carries a visibility) and
  `mod.rs` gets `mod overlays;` + `use overlays::*;`;
- methods are moved verbatim into a fresh `impl WorkspaceWindow { … }` in the destination.

Run:

```sh
python3 /tmp/iter70/move_overlays.py crates/app/src/ui/window/overlays.rs \
  "ContextMenuTarget,ContextMenuState,ContextMenuSpelling,CONTEXT_MENU_SPELLING_ROWS,CONTEXT_MENU_SPELLING_ROW_IDS,ExternalClosePrompt,ControlTooltip,FileTooltipPlacement,FileTooltipOverlay,FileTooltipPreview,TtsRenderQueueTooltip" \
  "open_context_menu,open_tree_context_menu,request_context_menu_spelling,apply_context_menu_spelling,begin_file_tooltip,attach_file_tooltip_preview,end_file_tooltip,begin_search_result_tooltip,render_file_tooltip_overlay,cancel_external_close_prompt,discard_external_close_prompt,render_context_menu,render_external_close_prompt,render_notice"
```

Result: **13 top-level spans** (11 names, two of which are a struct *and* its `impl Render`) and
**14 methods** → `overlays.rs`, 1 370 lines. `mod.rs` 26 599 → 25 248 lines (−1 351).

## 3. The micro-steps, and what the compiler said

| # | Step | Outcome |
| --- | --- | --- |
| 1 | First cut | `error: this file contains an unclosed delimiter` — `impl WorkspaceWindow` in `mod.rs` lost its closing brace |
| 2 | Fix the mover: stop the last method's span before the impl's `}` | still unclosed — the span was still *deleted* up to `close_i` |
| 3 | Fix the span itself, not just the chunk | compiles far enough to give real errors |
| 4 | `fix_private_methods.py` from the compiler's list | widened 10 methods to `pub(super)` |
| 5 | Widen the named fields | `ExternalClosePrompt::{relative_path, waiting}`, `ContextMenuState::spelling` |
| 6 | Widen `ContextMenuSpelling::suggestions` (sibling `editor_pointer.rs` reads it) | one more round |
| 7 | Widen `ControlTooltip::text`, `TtsRenderQueueTooltip::lines` | build green |

### Trap 1 — the last method's span swallows the impl's closing brace

The method-span rule is "from this method to the next method, or to the next top-level item". For the
**last** method the next top-level item is `impl Drop for WorkspaceWindow`, so the span ran over the
`}` that closes `impl WorkspaceWindow`. That brace was then moved into `overlays.rs` (where the
destination already writes its own, giving a doubled `}`) and *deleted* from `mod.rs` (leaving the
impl unclosed). Iteration 69 never hit this because none of its slices contained the last method of
the impl; this one contains `render_notice`, which is. The fix is in the span, not in the chunk: trim
the span back over the trailing blank lines and the column-0 `}` before recording it, so the brace
stays in `mod.rs` and is never copied.

### Trap 2 — E0616 comes before E0451, so the field errors arrive in two waves

A private field reached from the parent is reported as **E0616** when it is *read* (`prompt.waiting`)
and as **E0451** when the struct is *constructed* (`ControlTooltip { text: … }`). rustc reports the
E0616 wave first; only once those are fixed does the E0451 wave appear. So the field fix is two
builds, not one, and a `--message-format` grep for "private" alone will look complete after the first
wave while it is not. Both need `pub(super)`, and `pub(super)` is the right width: the field readers
are `mod.rs` itself (`ContextMenuState::spelling`, `ExternalClosePrompt::*`) and the sibling
`editor_pointer.rs` (`ContextMenuSpelling::suggestions`), and a `pub(super)` field is visible in the
whole `window` module.

### Trap 3 — `pub(super)` re-wraps long signatures

Adding `pub(super)` to `request_context_menu_spelling` and `render_external_close_prompt` pushed their
signatures past 100 columns, so `cargo fmt --all --check` failed on the moved code alone. Run
`cargo fmt --all` after the visibility pass, then re-check.

## 4. Gates

| Command | Result |
| --- | --- |
| `cargo build -p inkvault-app --locked` | **passed** after 7 micro-steps |
| `cargo fmt --all --check` | **passed** — 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** — 0 |
| `cargo test --workspace --locked` | **passed** — **652 passed / 0 failed** |
| `bash ./scripts/source-audit.sh` | **not run** this iteration — see the report |

## 5. Result

| Metric | iter 69 end | iter 70 end |
| --- | --- | --- |
| `crates/app/src/ui/window/mod.rs` | 26 599 | **25 248** (−1 351) |
| `impl WorkspaceWindow` in `mod.rs` | 22 473 | **21 251** (−1 222) |
| files in the module | 28 | 29 |
| functions in the module | 1019 | **1019** |
| test functions | 84 | **84** |
| `cargo test --workspace --locked` | 652 / 0 | **652 / 0** |

The 1019/1019 and 84/84 identities come from summing the regenerated map's per-file counts
(`fn` 242 + `method` 777 = 1019), and they are the evidence that this was a move and not a rewrite.
`struct` 60, `enum` 17, `const` 135 are unchanged too; only the counts a new module must raise did:
`mod` 27→28, `impl` 19→20 (the second `impl WorkspaceWindow`), `use` 56→58, module attrs 98→103.

## 6. Next

The rest of plan phase 3 in order: find/spellcheck (item 4), search/spotlight (5), sidebar (7);
editor render and `EditorSurface` last. Then plan phase 2 item 4 (the `FIND_*`/`SIDEBAR_*`/`TOPBAR_*`/
`RAIL_*`/`EDITOR_*` constants, ~445 lines) and phase 4 (the 187 fields).
