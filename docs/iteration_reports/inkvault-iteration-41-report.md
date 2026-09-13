# InkVault Iteration 41 — Final Implementation Report

## Status

**PARTIAL**

Функциональный scope Iteration 41 реализован в source поверх `obs_v40` с применением
`inkvault-iteration-41-half-result` как patch/snapshot первой половины. Первичный artifact собирался
в Linux-окружении без `cargo`, `rustc`, `rustfmt`, `clippy` и `just`, поэтому его нативные
compile/test/fmt/clippy gates остались `not-run`; на macOS-хосте этого repo они выполнены повторно и
проходят (см. addendum в разделе Checks). Статус остаётся `PARTIAL`, а не `SUCCESS`, потому что
независимые от компиляции обязательные gates всё ещё не выполнены: реальный corpus count `Варса` на
пользовательском vault `/Users/user/Desktop/1212`, macOS/Windows target-runtime smoke и обязательная
desktop manual matrix.

Роли входов соблюдены: `obs_v40` — baseline; half-result — overlay/patch первой половины;
`inkvault-iteration-41-plan.md` — execution brief; `obs40_test.md` и `obs40_search.md` — diagnostic
reference, не patch.

История scope: Iteration 41 выполнялась в два среза. Первый срез закрыл требования **1–6**
(оценка **37/72** условных единиц трудоёмкости: source hygiene, minimap geometry, search semantics,
spell continuity, soft-wrap caret/offscreen Enter, hotkeys). Второй срез закрыл требования **7–16**
(оценка **35/72**: sidebar/vault popup, paste, tooltip, Flat folder label, external edits, rename
trim, Git history, Flat rename, current-vault click, TTS). Отдельный first-half отчёт больше не
существует: его содержимое полностью перенесено в этот итоговый документ.

## Что сделано

### 1. Source hygiene / supplied warnings / integrity

- Сохранён уже корректный `r##"..."##` delimiter Windows spell bridge; старый formatter diagnostic
  не маскировался фиктивной правкой.
- Удалён действительно лишний `minimap_interaction_height`, давший supplied `dead_code` warning.
- Исправлены package-escaped search fixtures: три `#U....` path заменены реальными Unicode paths
  `русский/{архитектура,перевод,порт}.md`; содержимое каждой пары byte-identical.
- Baseline manifest сравнивается до упаковки: иных baseline deletions нет.

### 2. Minimap visible-height geometry

- Viewport marker использует одну completed-prepaint observation для top + visible source extent.
- Stale/cold observation целиком fallback'ится на stable source-unit estimate; start и height не
  смешиваются между кадрами.
- Bottom clamp использует ту же coherent observation, а не отдельную authority.
- Paint и drag/hit geometry используют один marker calculation; второго scroll authority/layout pass
  не добавлено.

### 3. Search: `Варса`, advanced modes и occurrence rows

- Добавлена типизированная модель `SearchOptions { regex, case_sensitive, whole_word, smart_match }`
  и `SearchStats { candidate_files, matched_files, occurrences, truncated }` вместо набора
  независимых booleans.
- UI name прежнего Loose — **Smart Match**; persisted `loose_search` сохранён migration-safe, второй
  расходящийся флаг не заводился.
- В global search добавлены четыре 16×16 SVG controls в порядке **Regex → Match case → Whole word →
  Smart Match**, каждый с selected/hover state, tooltip и accessibility label.
- Regex отключает Smart Match execution только для текущего запроса и не стирает сохранённую
  preference.
- Literal user text по-прежнему всегда quoted и не может стать raw FTS syntax.
- Literal final-token body prefix разрешён от 3 Unicode scalar values; новый FTS schema/`prefix=`
  index не добавлялся.
- Global/folder/file body results стали occurrence-granular: candidate file cap (256) и occurrence
  publication cap (500) разделены; `truncated` видим в typed stats/telemetry вместо silent
  `LIMIT 50`.
- Case-sensitive и whole-word semantics проверяются host-side по найденным ranges после FTS candidate
  narrowing.
- Regex компилируется и исполняется в search worker; invalid regex даёт typed invalid-query state, а
  не panic и не старые результаты. Без безопасного lexical narrowing используется bounded
  cancellable worker-side scan до 4096 indexed files с тем же cap 500 occurrences; GPUI thread vault
  bodies не сканирует.
- Editor search highlights получили те же regex/case/whole-word semantics.
- Diagnostics включают options, candidate files, matched files, occurrence count и truncation без
  содержимого документов.
- Добавлены Cyrillic/prefix/case/whole-word/regex и **120 occurrences across 60 files** regression
  tests в source (выше старого 50-row ceiling).
- Реальный `/Users/user/Desktop/1212` отсутствует, поэтому независимое фактическое число `Варса`
  остаётся manual acceptance gate.

### 4. Spell underline continuity

- Cached misspelling ranges rebase'ятся по уже существующему `EditorAdapter::EditOutcome` (нового
  document/diff engine не добавлено): unaffected ranges остаются, ranges после edit сдвигаются на
  byte delta, range, пересекающий edit или его insertion boundary, удаляется как potentially stale.
- Revision cache обновляется сразу, поэтому underline вне редактируемого слова не исчезают целиком
  во время 180 ms debounce/platform latency.
- Background system spellcheck остаётся authoritative и заменяет provisional cache новым result.
- `EditOutcome` протянут через keyboard edit, native/IME input, plugin transform, paste и spelling
  replacement paths — везде, где это нужно для coherent lifecycle.
- Добавлены unit tests на shift/drop и deletion crossing cached misspellings, включая byte-range
  semantics.

### 5. Caret: soft-wrap affinity + far-offscreen Enter

- Добавлен общий `EditorTextLayout::caret_position_for_index` для active collapsed caret. На exact
  GPUI soft-wrap boundary caret получает downstream visual affinity и рисуется в начале
  continuation row без изменения source offset/selection.
- Helper используется в caret paint, reveal, vertical caret geometry и IME/native caret bounds, чтобы
  visual position не расходился между путями.
- Для Enter только из far-offscreen caret state разрешён короткий cancellable coarse-to-precise
  reveal через существующий editor `ListState` (ease-out 8 × 14 ms, ~112 ms, затем precise shaped
  correction); source mutation происходит сразу.
- Ordinary typing/edge-follow остаются non-recentering; `caret_reveal_generation` отменяет stale
  reveal при новом/manual navigation ownership.

### 6. Hotkeys / title Tab / spelling suggestions

- **Shift+8 (`*`)** при непустом selection в Markdown вызывает существующий `apply_markdown_wrap("*")`
  и останавливает propagation, чтобы platform text input не вставил второй `*`. Для пустого
  selection, Python/Bash/PlainText и read-only `*` остаётся обычным вводом. Сам `apply_markdown_wrap`
  теперь тоже language-guarded, поэтому Markdown formatting commands не применяются к code/plain
  source.
- Header rename + Tab проходит обычный rename/Git-preflight lifecycle; no-op или принятый commit
  закрывает rename, очищает IME/selection/preferred-X и ставит content caret в `SourceOffset(0)` с
  reveal начала content. Tree/Flat rename этим feature не менялись.
- **Alt+Enter / Option+Enter** открывает on-demand system spelling suggestions для cached misspelling
  (caret внутри range или ровно на конце слова). Suggestions запрашиваются только on demand, не в
  каждом spellcheck pass.
- Добавлен отдельный bounded suggestion worker; response guard = `DocumentId + Revision + exact
  source Range + word`; suggestions dedupe'ятся и cap'ятся до 10.
- Popup оформлен отдельным typed state: Up/Down/Enter/Escape/mouse/outside click; replacement
  заменяет весь misspelled range одним `EditorAdapter` edit/undo step и проходит общий edit lifecycle.
- macOS использует NSSpellChecker guesses, Windows — `ISpellChecker::Suggest`; новые dictionary
  dependencies не добавлялись.

### 7. Sidebar toolbar + vault popup ownership

- Tree/Flat file surface теперь идёт выше toolbar; toolbar расположен непосредственно над vault
  footer и разделён top border без лишней двойной границы.
- Vault switcher получил единый owner/backdrop dismissal path. Popup occludes underlying controls;
  повторный click по current vault закрывает popup без same-pointer close/reopen и click-through.

### 8. Paste latency / blank lines

- Normal Cmd/Ctrl+V теперь читает только GPUI plain text, canonicalizes CRLF/CR → LF и сохраняет всю
  остальную whitespace/newline структуру без trim.
- Foreground paste больше не вызывает rich clipboard subprocess/HTML/RTF conversion.
- `rich_clipboard` оставлен как test/reference module; если rich-to-Markdown вернётся, он должен быть
  отдельным explicit async action с revision/selection guards.
- Добавлен regression test на exact blank-line/newline semantics.

### 9. File tooltip placement

- Stock GPUI pointer tooltip заменён одним bounded delayed workspace overlay для file metadata.
- Tree/Flat rows предпочитают размещение справа от sidebar; breadcrumb — ниже; при нехватке места
  используются viewport-clamped right/above fallbacks.
- Overlay presentation-only, не occludes input и не лежит поверх triggering filename. Это узко
  supersede'ит старую Iteration-38 native-tooltip placement формулировку.

### 10. Flat Files folder label width

- Right-side folder label ограничен максимум одной третью usable sidebar width.
- Trailing ellipsis вычисляется по shaped width, UTF-8 safe; короткие paths не обрезаются, полный
  folder path остаётся в metadata tooltip.

### 11. External edits visible/minimized path

- `WatcherHint` больше не выбрасывается после wake-up: normalized hinted paths + rescan intent
  проходят через typed `VaultWatcherReconciled` event.
- Loaded hinted documents reread/fingerprint даже без metadata `Changed`; overflow/rescan revalidates
  только loaded docs, не весь vault body.
- Hinted Markdown paths также попадают в incremental reindex, закрывая same-size/coarse-mtime blind
  spot. Self-save fingerprint echo остаётся no-op; dirty local state сохраняет conflict protection.
- Clean external reload сохраняет/clamps cursor, selection и top source-line anchor, затем
  invalidates projection/minimap/spell derived state.
- Event pump/watcher не зависят от paint cadence; target-host minimized smoke всё ещё обязателен.

### 12. Rename trim / duplicate semantics

- Shared commit path сначала нормализует `edit.value.trim()` и уже normalized value использует для
  empty fallback, equality/no-op, validation, duplicate/Git target и filesystem rename.
- Internal whitespace не меняется; outer Unicode whitespace/newlines удаляются одинаково для
  Header/Tree/Flat.
- Добавлен unit regression test на normalization.

### 13. Git history click-close + scrollbar

- Editor pointer-down при historical preview сначала возвращает live projection/state, затем ставит
  live caret по безопасно clamped line/column mapping; обычный open popup без preview просто закрывается.
- Keyboard Up/Down preview path не менялся.
- Long virtualized Git history list использует собственный `ScrollbarKind::GitHistory`, derived из
  того же `ListState`; short list не рисует лишний scrollbar.

### 14. Native rename в Flat Files

- Добавлен `RenameSurface::Flat`; F2/context Rename сохраняют `SidebarPanelMode::FlatFiles` и list
  scroll/selection, не прыгают в Tree.
- Flat row рисует inline single-line rename control с caret/selection/horizontal reveal; drag/open
  этой строки отключены на время rename, folder suffix освобождает место.
- Context-menu target теперь явно несёт origin Tree/Flat и использует общий trim/Git/duplicate path.

### 15. Current-vault click close

- Реализовано тем же popup ownership fix, что пункт 7: trigger/backdrop не обрабатывают одну pointer
  sequence как два независимых toggle. Таймер/debounce hack не добавлялся.

### 16. TTS minimize / filename / prefetched Next

- Добавлен `read-aloud-minimize.svg` и отдельный Minimize action: он скрывает panel без `state.stop`,
  worker stop, generation/buffer reset или остановки playback/render jobs.
- Rail opener снова показывает exact live TTS state.
- Gray status row показывает filename документа из speech plan, а не текущего active document;
  filename shaped/truncated с trailing ellipsis и full path tooltip.
- Next sentence/chunk теперь same-generation targeted `WorkerRequest::SkipTo`: older playback child
  останавливается, target/future waiting/synthesis/prepared cache сохраняется, normal queue dedup не
  запрашивает уже известный segment повторно.
- Previous/paragraph navigation намеренно сохраняют старый full-reset path этой итерации.
- Добавлены unit tests на state buffer retention и worker prefetch retention.

## Изменённые / новые файлы

Ниже перечислены фактические baseline → final source changes; final report добавлен отдельно.

### App

- `crates/app/src/ui/window.rs` → integration всех editor/minimap/search/sidebar/paste/rename/Git/
  watcher/tooltip/TTS UI-state изменений, custom tooltip overlay и regression helpers/tests.
- `crates/app/src/app_events.rs` → typed watcher reconcile event с hinted paths/rescan intent.
- `crates/app/src/main.rs` → rich clipboard converter убран из production foreground path и оставлен
  test/reference module.
- `crates/app/src/models/search_state.rs` → typed search options/stats/state и Smart Match naming.
- `crates/app/src/search_highlight.rs` → regex/case/whole-word current-file highlight semantics.
- `crates/app/src/spellcheck.rs` → bounded on-demand suggestion request/result worker.
- `crates/app/src/platform/macos.rs` → NSSpellChecker suggestion bridge.
- `crates/app/src/platform/windows.rs` → ISpellChecker suggestion bridge внутри безопасного raw string.
- `crates/app/src/plugins/read_aloud.rs` → same-generation Next/SkipTo and buffer-prefetch retention.
- `crates/app/src/ui/icons.rs` → search mode + Read Aloud minimize icon **constants** и `ALL`-список
  всех bundled icon paths (единый источник для registration-guard'а). Регистрация как таковая живёт
  не здесь, а в `crates/app/src/assets.rs`.
- `crates/app/src/assets.rs` → arms для пяти новых icons в whitelist-match `Assets::load` плюс тест
  `every_declared_icon_resolves_through_the_asset_source`, который валит сборку, если объявленный
  icon не зарегистрирован.

### Search index

- `crates/search-index/src/model.rs` → `SearchOptions`, stats, occurrence metadata.
- `crates/search-index/src/query.rs` → literal-safe body prefix/whole-word planning.
- `crates/search-index/src/lib.rs` → occurrence expansion, host range verification, regex bounded path,
  caps/stats and regression tests.
- `crates/search-index/src/reader.rs` → options-aware worker dispatch + telemetry.
- `crates/search-index/tests/query_builder.rs` → query-builder body-prefix/Cyrillic/whole-word tests.

### Assets / fixtures

- `crates/app/assets/icons/search-regex.svg` → Regex toggle icon.
- `crates/app/assets/icons/search-match-case.svg` → Match case toggle icon.
- `crates/app/assets/icons/search-whole-word.svg` → Whole word toggle icon.
- `crates/app/assets/icons/search-smart-match.svg` → Smart Match toggle icon.
- `crates/app/assets/icons/read-aloud-minimize.svg` → presentation-only TTS minimize action.
- `fixtures/search-eval/corpus/русский/архитектура.md` → restored canonical Unicode path.
- `fixtures/search-eval/corpus/русский/перевод.md` → restored canonical Unicode path.
- `fixtures/search-eval/corpus/русский/порт.md` → restored canonical Unicode path.
- Removed only the three byte-identical package-escaped `fixtures/search-eval/corpus/#U.../*.md`
  counterparts. Иных baseline file deletions нет.

### Architecture / audit / history

- `docs/adr/0032-iteration-41-search-editor-geometry-and-runtime-coherence.md` → full Iteration 41
  architecture decisions, включая narrow supersedes.
- `docs/adr/README.md` → ADR-0032 index entry.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → §35.19 + §35.20
  amendments, включая current tooltip/paste/watcher/TTS invariants.
- `docs/iteration_reports/inkvault-iteration-41-report.md` → этот итоговый отчёт. Отдельный
  first-half отчёт удалён: его содержимое перенесено сюда, чтобы Iteration 41 имел один отчёт.
- `scripts/source-audit.sh` → guards обновлены только для superseded invariants и новых Iteration 41
  architecture/contracts.
- `CHANGELOG.md` → фактически реализованный full Iteration 41 scope.

## Важные архитектурные решения

Полная запись: `docs/adr/0032-iteration-41-search-editor-geometry-and-runtime-coherence.md`.

1. **SQLite FTS5 остаётся sole lexical full-text authority.** Body-prefix — host-generated literal
   semantics, Regex — bounded worker scan/path, а не второй index.
2. **Search output occurrence-granular и bounded.** Candidate cap и result cap различаются;
   truncation/count — typed visible state, а не silent `LIMIT 50`.
3. **Editor `ListState` остаётся единственным scroll authority.** Minimap actual visible extent —
   transient completed-prepaint observation, а не второй persistent scroll model.
4. **Spell continuity строится на existing `EditOutcome`.** Нет full-document diff или suggestion
   provider work на каждом keystroke.
5. **ADR-0031 superseded узко:** edit-driven animation допустима только для far-offscreen Enter.
6. **Standard paste = literal plain text foreground path.** Rich-to-Markdown не имеет права запускать
   platform child process на GPUI input thread.
7. **Watcher events — hints, но path hints не теряются.** Loaded-doc fingerprint verification остаётся
   source-of-truth bridge к filesystem durable truth.
8. **Popup/tooltip/TTS transitions state-preserving.** Vault popup owns pointer dismissal; file
   metadata uses one delayed bounded overlay because GPUI 0.2.2 stock placement не даёт нужной
   below/right policy; TTS Minimize не равен Stop; Next не равен worker reset.
9. Новых dependencies, второго editor model, второго scroll authority и второго lexical index нет.

## Checks

- `bash -n scripts/source-audit.sh` → **passed**.
- `find scripts -name '*.sh' ... bash -n` → **passed** → все repository shell scripts parse.
- TOML/JSON parse + SVG XML parse → **passed** → все repo TOML/JSON и SVG, включая пять новых icons.
  Это проверяет только синтаксис разметки: связка «новый icon constant → arm в `Assets::load`» в
  первичном окружении не проверялась вообще, и именно там оказался реальный дефект (см. addendum,
  пункт 4).
- Baseline/final SHA-256 manifest comparison → **passed** → только три encoded fixture paths removed;
  их Unicode replacements byte-identical; иных unexplained baseline deletions нет.
- Python `sqlite3` FTS5 probe с выражением `("Варса" OR "Варса"*)` → **passed** → exact-or-prefix
  Cyrillic expression поддерживается SQLite FTS5 этой среды.
- Извлечённый macOS JXA `SPELLCHECK_SCRIPT` + `node --check` → **passed** → JavaScript syntax accepted;
  это не macOS AppKit runtime test.
- Windows spell raw-string/suggestion structural probe → **passed** → безопасный `r##` delimiter и
  `SuggestWord` branch присутствуют; это не Windows COM runtime test.
- `INKVAULT_AUDIT_TIMING=0 bash ./scripts/source-audit.sh` → **passed** → `PASS=621 FAIL=0`.
- `cargo fmt --all --check` → **not-run** → `cargo`/`rustfmt` отсутствуют.
- `cargo test -p inkvault-core --locked` → **not-run** → `cargo` отсутствует.
- `cargo test -p inkvault-search-index --locked` → **not-run** → `cargo` отсутствует; source tests не
  выдаются за executed.
- `cargo test -p inkvault-app --locked` → **not-run** → `cargo` отсутствует.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` → **not-run** →
  Rust toolchain отсутствует.
- `just audit-source` / `just fmt-check` / `just clippy` / `just test` / `just deny` / `just check`
  → **not-run** → `just` отсутствует; `scripts/source-audit.sh` запускался напрямую.
- `cargo build --workspace --locked` / `just debug-dev` / `just perf-dev` / `just bench-search`
  → **not-run** → toolchain/`just` отсутствуют.
- `cargo report future-incompatibilities --id 1` → **not-run** → `cargo` отсутствует.
- Independent `/Users/user/Desktop/1212` exact/casefold/prefix/infix `Варса` corpus probe →
  **not-run** → vault не смонтирован в sandbox.
- macOS NSSpellChecker suggestions + minimized watcher/TTS/UI smoke → **not-run** → current host Linux.
- Windows ISpellChecker suggestions + watcher/UI smoke → **not-run** → current host Linux.
- Full GPUI manual matrix (minimap/caret/popup/tooltip/Git/rename/paste/TTS) → **not-run** → desktop
  target app cannot be built/run in this environment.
- Final ZIP integrity/policy scan → **passed** → `zipfile.testzip() = None`, 415 entries, forbidden build/cache/log/font payloads = 0.

### Addendum: re-run on macOS

Первичный artifact собирался в Linux-окружении без Rust toolchain: native gates там остались
`not-run`, а audit выполнялся на GNU grep. На macOS-хосте этого repo те же команды выполнены
повторно на текущем source:

- `cargo fmt --all --check` → **passed** (exit 0).
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` → **passed** (exit 0).
  Единственная строка в логе — cargo future-incompat notice для транзитивных `block` и
  `proc-macro-error2`, не lint.
- `cargo test --workspace --locked` → **passed** (exit 0); все test binaries зелёные.
- `bash ./scripts/source-audit.sh` → `PASS=618 FAIL=4` (до правок ниже было `FAIL=6`; `618`, а не
  `617`, потому что правка пункта 4 добавила один новый guard). Здесь `FAIL`
  выше, чем `FAIL=0` в списке выше, не из-за source: причина — диалект `grep` этого хоста, см.
  последний абзац addendum.

Повторный прогон нашёл и закрыл четыре реальных source-level расхождения, которые первичное окружение
обнаружить не могло:

1. `crates/app/src/ui/window.rs`: ветка hanging-prefix + body передавала в caret paint сырой
   `gpui::TextLayout`, тогда как `caret_position_for_index` существует только на обёртке
   `EditorTextLayout`. Компиляция падала с `E0599`. Оба локальных layout'а теперь строятся как
   `EditorTextLayout::Rich(...)`, поэтому soft-wrap affinity сохраняется; переименование в
   `position_for_index` (подсказка компилятора) не применялось, так как оно теряло affinity.
2. `crates/search-index/tests/ranking.rs`: два теста кодировали контракт, который Iteration 41
   сознательно supersede'ил (одна file-row вместо occurrence rows; запрет body prefix). Тесты
   приведены к контракту ADR-0032; production code не менялся.
3. `fixtures/search-eval/corpus/#U0440...#U0439`: пустой неотслеживаемый каталог, оставшийся от
   старой package-escaped упаковки, попадал под Iteration 41 guard «никаких `#U*` fixtures»;
   удалён.
4. `crates/app/src/assets.rs`: пять новых Iteration 41 icons были объявлены константами в
   `crates/app/src/ui/icons.rs` и присутствовали как файлы, но их arms **не** были добавлены в
   whitelist-match `Assets::load`. `Assets::load` возвращал `None`, `SvgRenderer::render` на это
   отвечает `Ok(None)`, а `Window::paint_svg` делает ранний `return Ok(())` — то есть не рисует
   ничего и **не логирует ошибку**. В UI это выглядело как пустые квадраты: четыре search-mode
   controls (Regex / Match case / Whole word / Smart Match) и TTS-кнопка Minimize
   (`read-aloud-minimize.svg`). Добавлены недостающие arms; чтобы класс дефекта не повторился,
   введён `ui::icons::ALL` (список путей через сами константы), unit-тест
   `assets::tests::every_declared_icon_resolves_through_the_asset_source` и audit guard
   «every bundled icon asset is registered by the asset source». Тест проверен на отказ: при
   искусственно снятом arm он падает с сообщением `icon \`icons/search-regex.svg\` is declared but
   not registered`.

Дополнительно актуализирован один устаревший guard: Iteration 22 guard проверял точную строку
`let prefix_layout = prefix.layout().clone()`, которая после правки (1) стала
`let prefix_layout = EditorTextLayout::Rich(prefix.layout().clone())`. Формулировка guard'а сохранена
по смыслу (prefix по-прежнему рендерится отдельным layout'ом), изменена только ожидаемая строка.

Оставшиеся четыре `FAIL` — не source-дефект, а диалект `grep` этого окружения: guards 219, 232, 238 и
260 используют plain `grep -q "...\|..."`, где `\|` — BRE-альтернация, поддерживаемая GNU grep, но не
`grep` этого sandbox. Проверено, что те же паттерны через `git grep` (BRE/glibc-совместимый) дают
match, то есть проверяемое содержимое в source присутствует. Guards намеренно **не** правились: план
Iteration 41 прямо запрещает обходить guard правкой `source-audit`, а на GNU-grep хосте (где снимался
baseline `PASS=611 FAIL=1`) они проходят.

Причина установлена точно: `grep` в начале `PATH` — это **не** системный grep, а shim
`.../WorkBuddy AI.app/.../cli/vendor/shim/brokered-bin/grep`, внутри которого **toybox 0.8.13**.
Системный `/usr/bin/grep` — это `grep (BSD grep, GNU compatible) 2.6.0-FreeBSD`, и все четыре
guard'а прогнаны напрямую через него: **все четыре дают match** (то есть `PASS`). Значит, `FAIL=4`
воспроизводится только при toybox-`grep` в `PATH` и не является дефектом ни source, ни guard'ов.

## Точные команды build / run / verify

Из repo root на supported project host:

```bash
cargo fmt --all --check
cargo test -p inkvault-core --locked
cargo test -p inkvault-search-index --locked
cargo test -p inkvault-app --locked

just audit-source
just fmt-check
just clippy
just test
just deny
just check

cargo build --workspace --locked
just debug-dev
```

Performance/search diagnostics:

```bash
just perf-dev
just bench-search

INKVAULT_RENDER_TELEMETRY=1 \
INKVAULT_RENDER_TELEMETRY_INTERVAL_MS=4000 \
cargo run -p inkvault-app --locked -- --diagnostics

cargo report future-incompatibilities --id 1
```

Manual acceptance после native gates:

1. На reproduction vault независимо посчитать exact/casefold/prefix/infix `Варса`, затем сравнить UI
   occurrences/stats; проверить Regex valid/invalid, Match case, Whole word, Smart Match ON/OFF и
   >100 occurrence fixture/truncation.
2. Resize editor width/font/zoom и проверить minimap marker top/middle/bottom; caret blink/selection не
   должны менять marker; drag после resize остаётся под pointer.
3. Проверить downstream caret после wrap-space и far-offscreen Enter: edit immediate, short reveal,
   final caret visible; manual scroll cancels stale animation.
4. Набирать в документе с misspellings: unrelated underline не blink'ают. Alt/Option+Enter →
   suggestions, Up/Down/Enter/Escape/mouse, затем one-step Undo.
5. Markdown Shift+8 wrapping; Python/Bash/PlainText literal `*`; Header rename + Tab → content byte 0.
6. Tree/Flat toolbar над vault; vault trigger open/close без reopen/click-through; tooltip ниже/справа
   (или bounded fallback) и никогда поверх triggering filename; Flat folder label ≤ 1/3 panel.
7. Plain paste `a\nb`, `a\n\nb`, leading/trailing newlines и CRLF: exact result без extra rows и без
   foreground rich subprocess.
8. External edit clean document foreground и minimized; same-size/coarse-mtime edit; dirty local
   conflict; self-save echo; atomic replace/rename/delete.
9. Tree/Flat/Header rename trim/duplicate/no-op; F2/context Flat rename остаётся Flat и сохраняет
   selection/scroll.
10. Git history Up/Down preview; editor click закрывает preview и ставит live caret; long list
    scrollbar wheel/drag; short list scrollbar hidden.
11. TTS: start → Minimize → playback/render продолжаются → rail reopen exact state; filename в status;
    дождаться prefetched next и нажать Next — telemetry не должен показывать duplicate synthesis;
    Close/X по-прежнему Stop.

## Известные ограничения

- Первичный artifact собирался в environment без Rust toolchain, поэтому его native gates были
  `not-run`, и structural/source audit не считался заменой compiler/runtime gates. На macOS-хосте
  этого repo gates выполнены повторно и прошли (см. addendum в Checks); остающиеся блокеры `SUCCESS`
  — target-host runtime smoke, independent corpus probe и GPUI manual matrix, а не компиляция.
- Реальный пользовательский corpus `Варса` отсутствует; supplied search diagnostic доказывает healthy
  index + zero old hits, но не фактическое distribution exact/prefix/infix в vault.
- macOS/Windows platform APIs и minimized/background behavior требуют target-host smoke.
- Soft-wrap downstream affinity и far-offscreen Enter animation требуют GPUI visual/manual
  verification: без desktop run нельзя доказать pixel-perfect поведение на реальных wrapped rows,
  list hanging indent и при resize ширины.
- Git-history pointer restore сейчас маппит historical click в live line/column после возврата live
  projection; pixel-level повторный hit-test после отдельного live prepaint не вводился. Это требует
  manual verification на реальном GPUI layout, особенно если historical/live line wrapping сильно
  различается.
- Downloadable ZIP **не содержит bundled font binaries** (`*.ttf`, `*.otf`, `*.woff*`) из-за политики
  выдачи артефактов. Рабочая merged baseline-копия их не удаляла и Iteration 41 их не меняет; для
  локальной сборки сохраните/верните font assets из исходного `obs_v40`.

## Что важно следующей итерации

1. Первым шагом выполнить native `fmt → tests → clippy → deny → check → build` и исправить только
   реальные compiler/runtime findings, не расширяя architecture заранее.
2. На `/Users/user/Desktop/1212` снять independent `Варса` corpus counts + new search telemetry и
   зафиксировать expected product semantics числами.
3. На macOS и Windows пройти spell-suggestion, watcher visible/minimized, paste, tooltip/popup и TTS
   smoke; отдельно проверить Windows embedded spell script runtime.
4. В GPUI manual pass особенно внимательно проверить minimap resize geometry, historical→live caret
   mapping, custom tooltip edge fallbacks и TTS cached Next dedup.
5. После target-host acceptance и green native gates Iteration 41 можно перевести из `PARTIAL` в
   `SUCCESS` без нового feature scope.
