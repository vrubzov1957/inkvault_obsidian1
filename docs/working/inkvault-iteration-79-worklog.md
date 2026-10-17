# InkVault — iteration 79 worklog

Fourteen reader reports, one iteration. The theme running through most of them is the same one:
**a surface is painted from a cached copy of something that has already changed**, and the reader sees
the previous frame's answer. Two are genuine behaviour gaps (autocorrect sentence starts, a flat list
with no scrollbar), one is a clipboard conversion that loses whitespace, and one asks for more
themes.

Repo state at start: clean tree except the untracked reference file `horizon.md` (the reader supplied
it for item 11), HEAD = `25d675d` (iteration 78, report only).

The reader's list, verbatim, is reproduced per item below.

---

## 1. Task list, each with a checkable done-criterion

| # | Task | Done-criterion |
|---|---|---|
| 1 | Autocorrect capitalises after a **single** newline and after a **list bullet** | `capitalization_plan` opens a sentence after one `\n` and after a `*`/`-`/`+`/`1.` marker; unit tests for both, and a probe that fails on the old `\n\n`-only rule |
| 2 | The **flat file list gets a scrollbar** | `ScrollbarKind::Flat` with metrics/drag/jump/apply branches and the bar drawn in the flat surface, exactly as the tree's |
| 3 | The flat list's **top gap** under the header is deliberate | the list's own top inset is one constant, applied once, and the gap above the first row is the same with and without the filter row |
| 4 | **No unintended jump to the top** in the Git changes list or the Settings font list | the Git list reveals the active file only when the active file *changed*; the font list keeps its scroll position across a catalog reset |
| 5 | A **font filter** at the top of the font picker | typing narrows the list; the filter is a real text field (caret, Backspace, Escape), and the list's scroll resets on a query change only |
| 6 | **Rename never shows the old name** for a frame | the optimistic name is armed before the edit lane closes, on both the plain and the Git path, and is cleared on every refusal |
| 7 | **Cyclic toggles in Settings show the value they just set** | every shell row paints the same field its handler writes (or the profile's value when locked); soft rows update the cache in the same handler |
| 8 | The theme section's **Apply** lives in one top block | one toolbar: mode selector, Reset defaults, and Apply/Cancel that appear only while a preview is pending; the bottom actions row is gone |
| 9 | Pasting **pre-formatted text** (JSON) keeps its indentation and line count | `white-space: pre` on any element (not just `<pre>`) preserves whitespace and turns block boundaries into single newlines |
| 10 | File hover tooltips can be **turned off**, and are off in Notes/Code | a soft `ShellKey::FileTooltips` row; `begin_file_tooltip` is the single gate |
| 11 | **More colour schemes** | Horizon (dark + light), Simplenote (mono light + dark), and two modern families; built-in registry loads them with no diagnostics |
| 12 | The flat **filter matches the preview line too**, behind a constant | `FLAT_FILTER_MATCHES_PREVIEW`; the second line is highlighted like the first; turning the constant off restores name-only matching |
| 13 | **Shift+Up / Shift+Down** in the rename field select to the start/end | both directions, with and without an existing anchor |
| 14 | Autocorrect a **letter that stuck to the wrong word** (`таког овизуального`) | attempted; if it needs a second engine path, reported as not done with the reason |

---

## 2. Reconnaissance

### 2.1 Item 1 — the two capitalization paths disagree about a newline

There are two rules, and they were written for different callers:

* `crates/core/src/spelling/case.rs::starts_sentence` — used by the *pass*. It treats **one** newline
  as a sentence start (`saw_break`).
* `crates/app/src/models/spelling_state.rs::capitalization_plan` — used by the **boundary** (the
  keystroke that closes a word). It requires `\n\n`, with the comment "a single `\n` is a
  hard-wrapped line of the *same* paragraph".

The reader types Enter once, expects a new sentence, and gets nothing. The boundary rule is the one
that fires on Enter, so the fix is there. A bullet marker has to be recognised too: `* item` is a new
block even with no blank line before it.

### 2.2 Item 2 — the flat list simply never draws a bar

`render_tree` ends with `self.render_scrollbar(ScrollbarKind::Tree, cx)`; `render_flat_files` ends
with the list and nothing else. Every scrollbar branch in `scrollbar_metrics` / `arm_scrollbar_drag` /
`apply_scrollbar_progress` / `jump_scrollbar_from_pointer` / `end_scrollbar_drag` is a `match` on
`ScrollbarKind`, so a new variant is a compile error until every branch answers — which is the
mechanism to reuse.

### 2.3 Item 3 — the inset is `py_2` on the list itself

Both lists are `.py_2()`. With the filter row above them the 8 px reads as the field's breathing
room; with the filter hidden (a Code/Notes profile, or the setting off) it reads as an accidental gap
under the topbar. The reader's complaint is that it is *neither* — so the inset becomes a named
constant, one value, and the list stops contributing a second one.

### 2.4 Item 4 — two different resets, one symptom

* **Git**: `render_git_changes_sidebar` calls `git_changes_list.reset(rows.len())` whenever the row
  count changes, and — the actual every-2-seconds jump — re-runs the *follow the active file*
  `scroll_to_reveal_item(index)` on every render. A render happens on each 2 s status refresh, so a
  reader who scrolled away from the active file is pulled back to it every refresh. Following is
  meant to answer "the active file changed", not "a frame was painted".
* **Fonts**: `SettingsWindow::new` starts the catalog read with a handful of names and resets the
  list when the full catalog lands (10–30 s on a cold system). `reset` returns the list to the top.

The fix for both is the same shape: a list keeps its position unless the *content* it is showing
changed, and a reveal is armed by an event rather than re-derived per frame.

### 2.5 Item 5 — the picker has no input at all

`render_standalone_font_picker` is a header, a `list`, and a loading footer. There is no focus
handle anywhere in `SettingsWindow`, so the field needs one; the settings window is a root view, so a
`track_focus`ed div with `on_key_down` is enough (the app's other fields are hand-painted for the
same reason).

### 2.6 Item 6 — the optimistic name is armed too late

`commit_rename` takes `rename_edit` (the row stops painting the typed value), then either sends the
Git history preflight or waits for pending saves. `arm_pending_rename_preview` runs only when the
operation is actually dispatched (`spawn_file_operation`). Every frame in between paints the old
name. The preview is deliberately armed at dispatch so an abandoned rename never shows a name — the
fix keeps that property by arming at the *point the rename becomes unconditional* (validation passed)
and clearing on refusal.

### 2.7 Item 7 — the rows paint a cache the handler does not write

`minimap`, `line_numbers`, `sidebar`, `tabs`, `two_line`, `status_readouts` all read
`self.target_shell.*`; their handlers write `self.settings.*` and then `apply_to_workspace`, which
refreshes `target_shell` **asynchronously** (`cx.spawn` → `target.update` → refresh). So the label is
always one or more frames behind, and a fast second click advances the value while the label still
shows the previous one — the "it blinked but did not change, then it lags" report. The minimap itself
is correct: `effective_minimap_mode` reads the shell, which is rebuilt at the top of every render.

### 2.8 Item 8 — the theme section has two toolbars and no single place to apply

`theme_controls` renders: header (title + System/Light/Dark), light list, dark list, then an actions
row of Install/Reload/Reset with Apply/Cancel *appended* while previewing. The Apply pair is at the
bottom, after two long lists, and it is the one control the reader needs while choosing.

### 2.9 Item 9 — VS Code's clipboard HTML is `white-space: pre` on a `div`

The converter only preserves whitespace inside `<pre>`. VS Code (and several other editors) copy HTML
as `<div style="…white-space: pre;"><div>line</div>…</div>`: the outer div opens a paragraph break,
every inner div opens another (a blank line per line of JSON), and the text runs through the
whitespace collapser (all indentation lost). Exactly the report.

### 2.10 Item 10 — one gate, five call sites

`begin_file_tooltip` is the single entry point for the tree, the flat list, the Git list, search
results and the breadcrumb. The shell already has the mechanism for "a row a profile may fix and the
reader may override" (`ShellKey` + `ShellSoftOverrides`), so file tooltips become the third soft row.

### 2.11 Item 12 — the preview is a cache with a bounded window

`request_flat_previews` reads a window around the viewport. A preview-based filter needs the preview
of every candidate row, so the sweep is widened **only while a query is active**, bounded, and
deduplicated by the existing in-flight set. Behind a constant, as asked.

---

## 3. Decisions and risks

* **No new dependency.** Every item is a change to existing code.
* **The spelling engine is not restructured for item 14.** A split-word correction spans two tokens
  and the space between them; the engine's unit is one token, its confidence formula is calibrated per
  token, and the eval gate measures it. A cross-token rule is a new engine path, not a local fix —
  reported as not done with the reasoning (the reader allowed this).
* **The painted value is the written value.** Item 7's rule is stated once and applied to every shell
  row, rather than patched per row.
* **Themes must not raise contrast diagnostics.** The built-in family test asserts
  `diagnostics.is_empty()`; every new variant keeps text/muted/editor pairs ≥ 4.5:1.

---

## 4. Progress log

| Step | State |
|---|---|
| Reconnaissance | done |
| Item 1 | done — `line_prefix_opens_block` in core, boundary rule rewritten, both paths agree |
| Item 2 | done — `ScrollbarKind::Flat` + metrics/arm/progress/end/render, wired into `render_flat_files` |
| Item 3 | done — `SIDEBAR_LIST_TOP_INSET` / `SIDEBAR_LIST_BOTTOM_INSET` replace `py_2` in both lists |
| Item 4 | done — Git list keeps its logical top and reveals once per path; font list keeps its top *name* |
| Item 5 | done — `render_font_filter_field` above the font picker, folding match + highlight |
| Item 6 | done — `arm_pending_rename_preview` runs at dispatch, not at the end of the transaction |
| Item 7 | done — rows paint the preference, writes go through `set_shell_pref`, minimap re-arms its pump |
| Item 8 | done — one decision block at the top: mode chips, Apply/Cancel left, Reset defaults right |
| Item 9 | done — `white-space: pre` honoured on any element; block boundary becomes a line boundary |
| Item 10 | done — `ShellKey::FileTooltips` (soft, 18th row), Settings row, single gate in `begin_file_tooltip` |
| Item 11 | done — Horizon, Simplenote (monochrome), Catppuccin, Rosé Pine families |
| Item 12 | done — `FLAT_FILTER_MATCHES_PREVIEW`, preview branch of the filter, marked second line |
| Item 13 | done — `rename_select_toward` + Up/Down in `handle_rename_key` |
| Item 14 | not done — reported with reasoning (see §3) |
| Docs, guards, gates | done — ADR-0099, CHANGELOG, README, report; 12 guards added, 3 re-pinned, 15/15 probed; all four gates green |

## 5. Verification log

| Command | Result |
|---|---|
| `cargo check --workspace --locked` (baseline) | passed, 3 m 50 s |
| `cargo test -p inkvault-app rich_clipboard` | 27 tests, 26 passed; one expectation corrected (document-level trim) |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 (one earlier failure: `E0063 missing field file_tooltips` in two `ShellSoftOverrides` test literals) |
| `cargo test --workspace --locked` | exit 0 — 932 passed, 0 failed, 26 targets |
| `bash ./scripts/source-audit.sh` on a clean `HEAD` worktree | PASS=854 FAIL=14 |
| `bash ./scripts/source-audit.sh` after this iteration | PASS=866 FAIL=14, `FAIL:` list **byte-identical** to the baseline |
| `guard_probe.py cases.iteration-79.json` | `non-vacuous 15/15`, exit 0 |

### 5.1 What the audit cost, and what it caught

* **Three guards failed on the pre-iteration-79 code by construction** (PY79A, PY79G) or by a
  legitimate change (iteration 67, iteration 77). Both PY79A failures were rustfmt reflows — a
  `let opens_sentence =` split across two lines, and an argument that lost its trailing comma — and
  PY79G failed because the Settings row writes through `this`, not `self`, inside a listener closure.
  Pinning a receiver rather than a call is pinning a spelling; the call is now pinned whole.
* **The count alone was not enough.** PASS=861 FAIL=19 looked like "five new failures" and was really
  "four, plus one guard that already failed at HEAD". Only the baseline `diff` could tell them apart —
  and it then exposed the reverse error too: the iteration-47 guard was broken *by* this iteration and
  did not appear in the count as new at all, because the count had no baseline.
* **A fixed character window is a latent failure.** `gq -A60 "fn scrollbar_metrics"` broke when a new
  match arm was inserted above the call. Re-pinned onto the function body, which is what the guard
  always meant.
