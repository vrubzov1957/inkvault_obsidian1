# InkVault — Iteration 67 worklog (working map)

**Baseline:** iteration 66 committed as `0bf7eea` ("fix(mirror): collapse a mirror's status into one legend
with a coloured cross, observe existence cheaply, and stop Save from writing to a path that is not there").
Tree clean at start (`git status --short` empty).

**Task:** one request — a two-line mode for the flat file list's candidates.

**Purpose of this document:** the context anchor. Every code location, the mechanism of each item, the
decision and the status live here, so the iteration can survive a context compaction.

---

## 0. The task, verbatim and decoded

> «нужно доработать, включив режим двустрочный для кандидатов плоского списка файлов. в котором
> - первая строка само имя файла. жирным текстом делаем когда двустрочный режим включен
> - вторая строка - превью текста, обрезанная по длине вмещаемое (с лимитом 128 символом максимальным
>   для безопасности) и многоточиями в конце если обрезка, переносы строк заменены на одиночные пробелы
>   для превью
> - крестик-точка закрытия-состояние (в режиме временного ваулта), или троеточие (в обычном ваулте) на
>   уровне первой строки находятся
> - между пунктами добавить горизонтальный разделитель (такой же еле заметный как в `---` преобразовании
>   редактора)
>
> включаемое в настройках такой режим, когда выключен - то как сейчас было бы»

Decoded into numbered items:

1. **A two-line mode for the flat file list**, enabled in settings, defaulting **off**. Off ⇒ the flat list
   is exactly what it is today (one 28 px line, no separator, no bold, control vertically centred).
2. **Line 1 is the file name, and it is bold while the mode is on.**
3. **Line 2 is a text preview**: the file's text with line breaks replaced by single spaces, truncated to
   the width it has to fit, with a hard 128-character ceiling for safety, and a trailing `…` when anything
   was cut.
4. **The row's trailing control sits at line 1's level**: the temporary-workspace status mark (dot/cross) or
   the ordinary `…` menu.
5. **A horizontal separator between items**, the same barely-visible line the editor draws for `---`.
6. **A settings toggle**, both surfaces, persisted.

**"Плоский список файлов"** is the flat file list: `render_flat_files` in `crates/app/src/ui/window.rs`
(≈23846), fed by `flat_files_with_manual_order` in `crates/app/src/ui/file_tree.rs:128`. It is the managed
Temporary-files workspace's default view (ADR-0084) and also reachable in an ordinary vault
(`show_flat_files`, window.rs:19904).

---

## 1. Code map — what owns what

| Concern | Location | Notes |
| --- | --- | --- |
| Flat rows projection | `ui/file_tree.rs` `flat_files_with_manual_order` / `ordered_flat_file_paths` | pure, already tested |
| Flat row rendering | `ui/window.rs` `render_flat_files` (23846–24261) | the whole row is built here; the `list()` closure is 23898–24249 |
| Row height | `ui/sidebar.rs` `TREE_ROW_HEIGHT = 28.0` | one height for tree and flat today |
| Trailing control | `ui/window.rs` `external_status_control` (1388) | the temporary-workspace dot→cross; `more` (24090) is the ordinary `…` |
| Row name resolution | `ui/window.rs` `flat_node_display_name` (1453) | virtual mirror name, else the Markdown stem |
| Preview source | none | the search index deliberately keeps no body; the file tooltip reads the file off the UI thread (window.rs:20129) |
| Settings model | `core/session.rs` `AppSettings` (296) | `#[serde(default)]`, schema 13, `normalize()` migrates |
| Settings surface A (own window) | `ui/window.rs` `SettingsWindow::section_content` (4108), Interface arm 4214, Editor arm 4355 | `control_button` + `apply_to_workspace` |
| Settings surface B (in workspace) | `ui/window.rs` `WorkspaceWindow::render_settings_content` (32055), Interface arm 32228 | `settings_button` + `persist_app_settings` |
| Separator reference | `ui/window.rs` 37432 — the editor's `---` is `div().w_full().border_t_1().border_color(BORDER)` | also the sidebar search row: `.border_b_1().border_color(BORDER)` (26846) |
| Clipping helper | `ui/window.rs` `trailing_ellipsis_to_width` (1588) | binary-search tail clip + `…` |
| One-line collapse helper | `ui/search_panel.rs` `single_line_snippet` (19) | `split_whitespace().join(" ")`, already imported into window.rs |
| Two-line sidebar precedent | `ui/window.rs` 26842–26872 (search results row) | `.flex().flex_col().justify_center()`, two `.h(20/16)` lines, `line_max_width = (sidebar_width - 24.0).max(48.0)` |
| Pump | `ui/window.rs` `tick` (7102) | **a render phase must not spawn** (comment at 7115) — deferred work lives here |
| Async read precedent | `ui/window.rs` `begin_search_result_tooltip` (20109) | `cx.background_spawn` for the read, `cx.spawn` + `this.update` to deliver |

---

## 2. Item-by-item state before any change

| # | Item | State | Evidence |
| --- | --- | --- | --- |
| 1 | Two-line mode toggle | **not done** | no `flat_list_two_line` (or any such) field in `AppSettings`; `render_flat_files` has a single 28 px line |
| 2 | Bold name line | **not done** | the flat row's `name` div carries no `font_weight` (23948) |
| 3 | Text preview line | **not done** | no preview anywhere in the flat row; no body cache exists in the app |
| 4 | Control at line 1's level | **partially done** | the control exists and is correct (`external_status_control` / `more`), but it is a sibling of the *whole* row (`.items_center()`), so in a two-line row it would sit between the lines |
| 5 | Separator between items | **not done** | the flat row has no border at all; only the drag-hover indicator adds `border_t_1` (24149) |
| 6 | Settings toggle | **not done** | — |

So items 1–3, 5 and 6 are new work, and item 4 is a re-parenting of an existing control.

---

## 3. Hypotheses and how each was checked

| # | Hypothesis | Check | Result |
| --- | --- | --- | --- |
| H1 | The preview's text must be read from the file; nothing in memory holds another note's body | grep for a body cache (`HashMap<VaultRelativePath`, `body_cache`, `note_body`) → only `external_entry_statuses` and the tooltip's on-demand read; the search index's `snippet` is per-query, not per-row | **confirmed** — a file read is required |
| H2 | A render phase must not spawn a task | `tick`'s own comment (window.rs:7115–7118): "a render phase must not spawn a task that invalidates the view it is building" | **confirmed** — the read is requested from `tick` |
| H3 | A highlight carrying `font_weight: BOLD` would be the way to bold the name | read `gpui-0.2.2/src/elements/text.rs::compute_runs` (208) — it splits runs on **each** highlight range and computes `range.start - ix`; **overlapping** ranges underflow. `filter_match_highlights` already emits a range | **rejected** — bold via the element's own text style instead (`styled.rs:404 font_weight`, `style.rs:428 highlight()` keeps the default weight when the highlight's is `None`) |
| H4 | The editor's `---` separator colour is available | window.rs:37432 — `border_t_1().border_color(BORDER)` | **confirmed** — reuse `BORDER` |
| H5 | The row height is used for centring a revealed row | `reveal_pending_flat_file` (22918) passes `TREE_ROW_HEIGHT * zoom` to `center_fixed_row_list_item` | **confirmed** — must follow the mode |
| H6 | Adding a field needs no schema bump | `AppSettings` is `#[serde(default)]`; `normalize()` bumps only when it has a migration to run | **confirmed** — no bump, no migration |

---

## 4. Plan and progress

| # | Step | Status |
| --- | --- | --- |
| 1 | `AppSettings::flat_list_two_line` (default `false`) | **done** — `crates/core/src/session.rs`, no schema bump (D6) |
| 2 | `FLAT_TWO_LINE_ROW_HEIGHT` in `ui/sidebar.rs`, pinned equal to `search_panel::SEARCH_RESULT_HEIGHT` | **done** — 54.0 + `the_two_line_flat_row_matches_the_search_result_row` |
| 3 | `flat_row_preview` (single-line collapse + 128 cap + `…`) | **done** — reuses `single_line_snippet`, caps in *chars*, appends `…` on a cut |
| 4 | `flat_preview_window` (the bounded warm window) | **done** — clamped at both ends |
| 5 | The preview cache + `request_flat_previews` on the pump | **done** — `flat_preview_cache` (`Rc<RefCell<..>>`), `flat_preview_in_flight`, one batch per window, stamp-validated, pruned past the cap |
| 6 | The two-line row layout in `render_flat_files` | **done** — name lane + action cluster factored out; the mode picks the line; bold via the element; separator on every row but the first |
| 7 | Row height follows the mode (row + reveal centring) | **done** — `flat_row_height()`; the row renderer uses the constant (rem units), the reveal the function |
| 8 | The toggle in both settings surfaces | **done** — `settings-window-flat-two-line` (Settings window) and `settings-flat-two-line` (workspace) |
| 9 | Tests for the pure functions and the height pin | **done** — 4 new tests, all green |
| 10 | Guard + probe, ADR, report, zip | in progress |


---

## 5. Decisions

* **D1 — the preview is read off the UI thread, in a bounded window, on the pump.** The list virtualizes
  but exposes no "last visible index", so a fixed window ahead of `logical_scroll_top()` is the honest
  bound. The read is one background task per window step, batched so one scroll is one repaint.
* **D2 — the cache is keyed by relative path and validated by the node's `modified` stamp.** A file edited
  under the reader is re-read rather than shown stale; the stamp comes from the same tree snapshot the row
  renders from, so there is no second source of truth.
* **D3 — the 128-character cap is a *safety* bound, not the layout bound.** The row clips the preview to its
  own width (the smaller of the two in every realistic sidebar); the cap only stops a pathological
  single-line file from being carried and shaped at full length. The cap appends its own `…`, so a cut is
  never invisible even when the capped text happens to fit.
* **D4 — bold comes from the element's text style, not from a highlight.** A whole-name bold highlight would
  overlap the filter's match highlight and `StyledText::compute_runs` cannot take overlapping ranges (H3).
* **D5 — the separator is a top border on every row but the first.** "Between items" literally: a bottom
  border on the last row would draw a line against the list's own padding. Only in two-line mode, so the
  mode-off tree is byte-identical.
* **D6 — no schema bump.** A new `bool` with a serde default needs no migration; `normalize()` only bumps
  the schema when it has a migration to apply.

## 6. Risks / must not break

* The mode-off flat row must be **unchanged** — same height, no border, no bold.
* The rename lane measures itself through `rename_lane_bounds`; the name lane stays one element so the
  measurement seam is untouched.
* `sync_flat_list_rows` / `restore_pending_flat_scroll` / `reveal_pending_flat_file` key on item indices, not
  pixels, so the height change is safe — except the centring call, which takes a row height.
* The `flat-file-<id>` / `flat-file-more-<id>` / `flat-file-status-<id>` element ids are pinned by
  iteration-65/66 guards; keep them.

## 7. Verification log

| Command | Result |
| --- | --- |
| `bash -n scripts/source-audit.sh` | passed |
| `cargo fmt --all` then `cargo fmt --all --check` | applied, then exit 0 |
| `cargo check -p inkvault-app --locked --all-targets` | exit 0 (one type error found and fixed: `SharedString` is an `ArcCow`, so `as_deref()` does not give `&str`; the borrow is spelled out) |
| `cargo test -p inkvault-app -p inkvault-core --locked` | exit 0 — 584 passed, 0 failed; the four new tests ran and passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --locked` | exit 0 |
| `bash ./scripts/source-audit.sh` | `PASS=863 FAIL=0` (857 before; 6 added) |
| `bash dist/run-probe-67.sh` (guard_probe.py over `dist/cases.iteration-67.json`) | `non-vacuous=24 total=24 failures=0` |
| `bash dist/check-guards-67.sh` (the same six guards, unmutated) | 6/6 pass — the other half of the proof: a guard that failed only because its helper was missing would look non-vacuous |
| `cargo deny` | **not run** — not installed |

### Tooling trap hit and recorded

The probe's harness is a fresh `bash` process, so the audit's `gq` / `tree_grep_q` helpers reach it only
if they were **exported from bash**. The session shell here is **zsh**, where `export -f` is rejected
(`export: invalid option(s)`) — the first probe run therefore had no `gq` in the harness, and every
`gq`-using guard "failed after mutation" for the wrong reason and was reported non-vacuous. Fixed by
running the probe through a bash wrapper (`dist/run-probe-67.sh`), and by adding
`dist/check-guards-67.sh`, which runs the six guards **unmutated** and requires all six to pass. Both
halves are needed: the probe alone cannot tell a real assertion failure from a missing command.

### Files changed (from `git diff --stat`)

`crates/app/src/ui/window.rs`, `crates/app/src/ui/sidebar.rs`, `crates/core/src/session.rs`,
`docs/adr/README.md`, `scripts/source-audit.sh`; new: the ADR, the report, this worklog.

