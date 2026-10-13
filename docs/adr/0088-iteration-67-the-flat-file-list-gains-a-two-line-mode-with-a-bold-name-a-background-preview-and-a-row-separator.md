# ADR-0088 — Iteration 67: the flat file list gains a two-line mode — the name in bold, a one-line preview read off the UI thread, the trailing control on the first line, and a separator between rows

**Status:** accepted

**Supersedes:** one implicit rule, quoted.

1. The implicit rule that a flat-list row is **one fixed line**, `TREE_ROW_HEIGHT` tall, everywhere the
   flat list reasons about a row's pixels:

   > `.h(rems(TREE_ROW_HEIGHT / 16.0))` — the row itself, and
   > `center_fixed_row_list_item(&self.flat_list, index, TREE_ROW_HEIGHT * self.app.settings.ui_zoom)` —
   > the reveal's centring arithmetic.

   What stands: a flat row's height is a design decision, not a measurement, and the two places that
   reason about it must read the *same* number or the centring is wrong. What is superseded is that the
   number is a single constant. It is now a function of the mode, and both sites read one function
   (`flat_row_height`) so they cannot disagree.

## Context

One request, five clauses:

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

The flat file list is `render_flat_files` (`crates/app/src/ui/window.rs`), fed by
`flat_files_with_manual_order` (`crates/app/src/ui/file_tree.rs`). It is the managed Temporary-files
workspace's default view (ADR-0084) and is reachable in an ordinary vault from the activity rail.

Three facts shaped the design, and each was checked against the source rather than assumed.

**1. Nothing in memory holds another note's body.** The preview has to come from the file. The search
index deliberately keeps no body — the file tooltip says so and reads the file off the UI thread
(`begin_search_result_tooltip`, window.rs:20129) — and there is no body cache anywhere in the app
(grep for `HashMap<VaultRelativePath` and `note_body` finds only `external_entry_statuses`). A read is
therefore required, and it is the whole cost of the mode.

**2. A render phase must not spawn a task.** `tick` says it in as many words about the editor's scroll
tween: "a render phase must not spawn a task that invalidates the view it is building". The flat list's
rows are built during render and the request would be a spawn, so the request lives on the pump
(`tick`), one `EVENT_PUMP` (32 ms) later at worst.

**3. The list virtualizes but publishes no "last visible index".** `ListState` exposes
`logical_scroll_top()` and nothing that names the last painted row, and the documented reason
(ADR-0074) is that its sum tree is measured-only. The warm window therefore has to be a fixed allowance
ahead of the scroll top.

**4. Bold cannot be a highlight.** `StyledText::compute_runs` (gpui 0.2.2, `elements/text.rs:208`)
splits its runs on **every** highlight range in turn and computes `range.start - ix`; overlapping ranges
underflow rather than merge. `filter_match_highlights` already emits a range for the sidebar filter, so
a second, whole-name bold range would overlap it. `TextStyle::highlight` keeps the element's own weight
when the highlight's `font_weight` is `None` (`style.rs:428`), so the bold goes on the element and the
filter's mark rides on top of it unharmed.

## Decision

**1. One setting, off by default, no schema bump.** `AppSettings::flat_list_two_line: bool`, default
`false`, rendered as a toggle in **both** settings surfaces (the Settings window's *Interface* section
and the workspace's own settings content, beside *Tabs*). Off is the list exactly as it was. A new
`bool` with a serde default needs no migration, so `APP_SETTINGS_SCHEMA` is not bumped and `normalize()`
gains no arm.

**2. A row is as tall as its mode, and one function says how tall.** `FLAT_TWO_LINE_ROW_HEIGHT` (54 px,
pinned by a test to the sidebar's search-result row so the two two-line lists cannot drift) and
`flat_row_height()` — which folds in `ui_zoom` for the pixel-domain callers. The row renderer uses the
constant (its units are `rem`, which the window has already scaled); `reveal_pending_flat_file` uses the
function.

**3. Line 1 is the name, bold, with the trailing control beside it.** The row's content is factored into
a name lane and an action cluster, and the mode decides which line they live on: in one line they are
the row's two children; in two lines they share the first line, so the status dot/cross or the `…` sits
*at the level of the name* instead of vertically centred between the name and the preview. The bold is
`font_weight(FontWeight::BOLD)` on the name element, not a highlight (context §4). The rename lane is
deliberately **not** bolded: it is an editor showing what the reader is typing, not the row's label.

**4. Line 2 is the preview, read off the UI thread and clipped twice.** `flat_row_preview` collapses the
body to one line with the sidebar's own `single_line_snippet` rule (line breaks become single spaces)
and caps it at `FLAT_ROW_PREVIEW_MAX_CHARS` (128) **characters** — not bytes, so the cap cannot split a
UTF-8 sequence — appending `…` when the cap cuts. The row then clips that to its own width with
`trailing_ellipsis_to_width`, which appends its own `…`. So a cut is always visible, and the 128 cap is
a *safety* ceiling rather than the layout bound: in every realistic sidebar the width bites first.

**5. The reads are one bounded batch on the pump, cached by path and validated by the tree's own
`modified` stamp.** `request_flat_previews` takes the window `flat_preview_window(top, count)` — a few
rows behind the scroll top and a fixed allowance ahead — and reads the missing ones in **one**
background task, so a scroll step costs one task and one repaint rather than one of each per row. The
cache is keyed by relative path and holds the `modified` stamp the read was requested for; a row accepts
an entry only when its stamp equals its own node's, so a file edited under the reader is re-read the
moment the reconcile publishes the new stamp and never shown stale. A failed read is cached as a
failure, so an unreadable file is asked for once per stamp rather than once per frame. An in-flight set
stops the 32 ms pump from queueing the same file repeatedly, and the cache is pruned back to the live
rows once it passes `FLAT_PREVIEW_CACHE_MAX`. A row whose preview has not landed yet still draws its
second line — empty — so the row's height never changes under the reader.

**6. The separator is a top border on every row but the first, and only in two-line mode.**
`.border_t_1().border_color(BORDER)` — `BORDER` is the editor's own `---` colour (window.rs:37432), so
the two read as the same line. A bottom border on the last row would draw a line against the list's own
padding, a separator from nothing. The single-line mode gets no border at all, so its painted tree is
unchanged.

## Consequences

* The mode is opt-in and its cost is proportional to what is on screen: a file is read once, and only
  when it scrolls into (or near) the viewport. A vault of a hundred thousand notes is not read.
* The first frame after the mode is switched on, or after a fast scroll, shows rows with an empty second
  line for up to one read latency. That is the honest state — the alternative is a blocking read on the
  UI thread or a row that changes height under the reader.
* A file edited on disk shows its old preview until the watcher's reconcile publishes a new `modified`
  stamp. The preview is a convenience, and the stamp is the tree's own answer to "has this changed", so
  there is no second source of truth to drift.
* `ui_zoom` scales both the row height and the preview's shaping size, so a zoomed sidebar keeps its
  proportion; the preview's width budget is an estimate (`sidebar_width − px_3`) because the row is
  built during render and the only measured width the row could offer is captured one frame late.
  Being a few pixels out only shortens a preview.
* In the managed Temporary-files workspace the preview is read from the mirror's own opaque file, which
  is where its content lives, so a mirror previews exactly like an ordinary note.

## Verification

* `a_flat_preview_collapses_line_breaks_to_single_spaces` — `\n`, `\r\n`, a run of blank lines, a tab
  and surrounding whitespace all collapse to single spaces, and no newline survives.
* `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` — exactly the cap is not a cut; one
  over is a cut and ends with `…`; and a Cyrillic body proves the cap counts characters, not bytes.
* `a_flat_preview_window_is_clamped_to_the_rows_it_has` — mid-list, at the top, near the end, past the
  end and on an empty list; the range is never inverted.
* `the_two_line_flat_row_matches_the_search_result_row` (in `ui/sidebar.rs`) — the two sidebar two-line
  heights are one number.
* New guards `Iteration 67 …` pin the setting field and its default, the two constants and the helper,
  the preview's collapse-and-cap contract, the pump-not-render request path and its stamp validation,
  the row's mode-dependent shape (bold, first-line control, separator, second line), both settings rows,
  and the bundling of this record. Each was proven able to fail with `guard_probe.py`
  (`cases.iteration-67.json`).
* `cargo deny` is not installed in this environment → **not run**.
