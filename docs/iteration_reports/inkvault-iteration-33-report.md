# InkVault — Iteration 33 report

**Date:** 2026-09-11  
**Status:** **PARTIAL**

Итерация выполнена от `obs_v32.zip` как от единственного основного baseline. `ob32_test1.md` и
`obs32_perf1.md` использованы как диагностические материалы; alternate patch не применялся.

## Что сделано

1. **Тесты, Clippy и предупреждения.** Исправлены отсутствующий `Arc` в minimap test-модуле,
   `field_reassign_with_default` в session test, `too_many_arguments` в display-map builder и
   устаревший dead-code метод поиска. Source-audit дополнительно обновлён под новый Spotlight UX.
2. **Индексатор.** `title_from_source` больше не режет UTF-8 строку на фиксированном байтовом
   смещении 65536; граница отступает до `char` boundary. Добавлены регрессии для кириллического
   текста.
3. **Read Aloud rail.** Системный Read Aloud получил встроенную speaker SVG, а не generic book icon.
   Иконка зарегистрирована в bundled asset source и не зависит от каталога установленных plugins.
4. **Spotlight.** Поле ввода закреплено в верхней трети окна (`30%`); высота result surface
   интерполируется keyed GPUI-анимацией 180 ms `ease_in_out` с bounded target (96–360 px).
5. **Caret reveal.** Fallback keyboard reveal теперь переводит source line в projected block index,
   поэтому wrapped/semantic rows не ошибаются на physical-line index. Post-edit reveal по-прежнему
   выполняется после sync обновлённого `ListState`.
6. **Performance telemetry.** К существующим stage/cache/paint/process CPU/RSS данным добавлены
   source byte volume и projected block volume за интервал. Это позволяет отделить рост входного
   документа/проекции от cache miss и paint overhead; преждевременная оптимизация не вносилась.
7. **Scrollbar.** Стабильный thumb extent и наблюдаемая геометрия из v32 сохранены; исправление
   caret fallback не меняет `ListState` как единственный источник scroll authority.

## Системные интеграции и ограничения

- macOS system speech уже запускается через `/usr/bin/say`, а pause/resume управляются `SIGSTOP`/
  `SIGCONT`; это проверено по коду, но dev runtime на macOS в этой среде не запускался.
- macOS Now Playing/Control Center остаётся отдельным native MediaPlayer bridge: Apple API требует
  `MPNowPlayingInfoCenter`/`MPRemoteCommandCenter` lifecycle. В текущем Rust workspace действует
  `unsafe_code = forbid`, а готового безопасного bridge/dependency нет; ad-hoc `afplay` shortcut не
  добавлялся.
- ОС-орфография в custom GPUI editor не подключена: `NSSpellChecker` требует отдельного macOS
  AppKit bridge и range/highlight lifecycle. В этой итерации не добавлялся неполный или ложный
  dictionary fallback. Это следующий scoped platform spike.

## Изменённые/новые файлы

| Путь | Что и зачем |
|---|---|
| `crates/app/src/minimap/rasterizer.rs` | `Arc` import в test-модуле; устраняет `E0433`. |
| `crates/core/src/session.rs` | Инициализация test settings через struct literal; устраняет Clippy warning. |
| `crates/core/src/display_map/builder.rs` | Context struct вместо восьми аргументов; сохраняет поведение и устраняет `too_many_arguments`. |
| `crates/search-index/src/lib.rs` | UTF‑8-safe title scan и regression tests. |
| `crates/app/src/ui/window.rs` | Удалён dead-code helper; корректный caret fallback; Spotlight anchor/animation; speaker rail icon; telemetry workload counters. |
| `crates/app/src/ui/icons.rs` | Добавлен `TTS_SPEAKER`. |
| `crates/app/src/assets.rs` | Встроен `tts-speaker.svg`. |
| `crates/app/assets/icons/tts-speaker.svg` | Бounded speaker SVG asset. |
| `crates/app/src/render_telemetry.rs` | Source/projection workload counters и вывод в debug report. |
| `scripts/source-audit.sh` | Guard обновлён под фиксированную позицию Spotlight и анимацию. |
| `docs/iteration_reports/inkvault-iteration-33-report.md` | Этот отчёт. |

## Checks

| Команда | Статус | Причина |
|---|---|---|
| `bash -n scripts/source-audit.sh` | passed | Shell syntax valid. |
| `TERM=dumb bash scripts/source-audit.sh` | passed | `539 PASS / 0 FAIL`. |
| `bash -n` по всем `*.sh` | passed | Все shell scripts parse successfully. |
| TOML/JSON/YAML/SVG structural scan | passed | Repository manifests/assets structurally valid. |
| `cargo fmt --all --check` | not-run | `cargo`/`rustfmt` отсутствуют в execution host. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | not-run | Rust toolchain отсутствует; исходные reported Clippy defects исправлены статически. |
| `cargo test --workspace --locked` | not-run | Rust toolchain отсутствует; добавленные UTF-8 tests не запускались native. |
| macOS GPUI/audio/spellcheck smoke | not-run | Нет macOS GUI/runtime и системных Apple frameworks в host. |

## Exact build/run/manual verify на target Mac

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
bash scripts/source-audit.sh
cargo run -p inkvault-app --locked -- --diagnostics /absolute/path/to/vault
INKVAULT_RENDER_TELEMETRY=1 just debug-dev /absolute/path/to/vault
```

Manual acceptance: press Cmd+P while adding/removing result rows (field must stay anchored, result
background must ease); open Read Aloud and verify speaker icon; type/Enter at the last wrapped row and
confirm caret remains visible; scroll to the true document end and compare thumb/progress; reproduce
the long-list workload with telemetry and capture CPU/RSS alongside source/projection/cache data.

## Что важно следующей итерации

1. Run native Rust checks and macOS smoke on the target Apple Silicon machine.
2. Build a small safe AppKit/MediaPlayer bridge spike for Now Playing + remote commands, including
   packaging/signing implications.
3. Build an AppKit `NSSpellChecker` bridge with UTF-16 source-range mapping and editor underline
   invalidation, behind an explicit macOS capability gate.
4. Compare telemetry intervals with Instruments; only then optimize the dominant stage or external
   worker revealed by measurements.

---

# Дополнение (correction): закрытие незавершённого кода итерации 33

**Date:** 2026-09-11
**Status:** **SUCCESS**

Основной отчёт выше сохраняется полностью. Этот раздел — дополнение-коррекция: в нём описано, что
реально осталось незавершённым, и как это закрыто. Ключевое отличие от предыдущих итераций: все
нативные проверки (`cargo fmt`, `cargo clippy`, `cargo test`) впервые **выполнены** на target-машине
с Rust 1.98.0, а не оставлены как `not-run`. Именно поэтому недоделки всплыли только сейчас.

## Контекст: почему итерация 33 не была закончена

Итерация 33 собиралась на хосте без Rust-тулчейна, поэтому её артефакт **не компилировался**.
`window.rs` содержал два блокирующих E-ошибки:

| Ошибка | Место | Суть |
|---|---|---|
| `E0308` | `window.rs:17302` | `with_animation(...)` возвращает `AnimationElement<Stateful<Div>>`, а результат присваивался переменной, тип которой уже выведен как `Stateful<Div>`. |
| `E0277` | `window.rs:17374` | `.pt(percentage(30.0))` — не выполнено ограничение `DefiniteLength: From<Percentage>`. Процентный тип неприменим к padding'у. |

Вторая ошибка важнее, чем выглядит: даже если бы вызов скомпилировался, процентный padding в
taffy/GPUI разрешается относительно **ширины** контейнера, а не высоты. То есть поле ввода «уехало» бы по
горизонтали-зависимой величине вместо того, чтобы стоять на фиксированной трети высоты окна.

Кроме того, keyed-анимация была концептуально неверным механизмом: `with_animation` с фиксированным
`ElementId` проигрывается один раз и интерполирует от состояния элемента при его первой раскладке.
Она не способна анимировать высоту, которая зависит от детей, измеренных **в этом же кадре**. Именно
поэтому Spotlight «прыгал», а не «ease'ил».

## Что сделано (дополнение)

### 1. Сборка закрыта; Spotlight получил реальную анимацию вместо keyed `with_animation`

`with_animation` и `pt(percentage(...))` удалены. Вместо них — собственный твин, которым владеет view:

- `crates/app/src/models/search_state.rs`: тип `SpotlightResultsHeight` (`current`/`target`/`from`/
  `started_at`/`running`), методы `advance(target)` и инжектируемый по времени `advance_at(target, now)`,
  функции `spotlight_ease_in_out` и `spotlight_results_surface_height(measured_content_height, row_count)`.
- Константы: `SPOTLIGHT_RESULTS_ANIMATION = 180 ms`, `SPOTLIGHT_RESULTS_MIN_HEIGHT = 96 px`,
  `SPOTLIGHT_RESULTS_MAX_HEIGHT = 360 px`, `SPOTLIGHT_RESULTS_PADDING = 16 px`,
  `SPOTLIGHT_FIELD_ANCHOR = 0.3`. Границы 96–360 px и длительность 180 ms `ease_in_out` сохранены из
  исходного замысла итерации 33 — изменился только механизм.
- В `window.rs` контейнер результатов получает `.on_children_prepainted(...)`, который суммирует
  высоту детей в `spotlight_results_content_height: Rc<Cell<f32>>`. Так как блок имеет
  `overflow_y_scroll()`, дети раскладываются в свою внутреннюю высоту, поэтому измерение остаётся
  корректным даже в середине перехода.
- Каждый render вычисляет target из измеренной высоты и числа строк, вызывает `advance()` и дёргает
  `cx.notify()`, пока твин активен.
- Ретаргетинг продолжается **от текущей высоты на экране**, а не от нуля — поэтому пачка
  асинхронных FTS-строк плавно доращивает панель, а не сбрасывает её.

### 2. Поле ввода закреплено дробным спейсером

Вместо `pt(percentage(30.0))` внешний контейнер теперь `flex_col` + `justify_start` + `items_center`,
перед модалкой стоит спейсер `div().flex_none().h(DefiniteLength::Fraction(SPOTLIGHT_FIELD_ANCHOR))`,
а сама модалка помечена `.flex_none()`, чтобы спейсер не сжимался. Итог — поле стоит примерно на
трети высоты окна, а результат растёт вниз, как в macOS Spotlight.

### 3. Caret после Enter больше не уезжает за вьюпорт

Корневая причина: `scroll_to_reveal_item` считает по последним известным высотам виртуального списка,
а блок, созданный правкой, в этом же кадре ещё не измерен (высота 0). Reveal выравнивал по нижней
границе **предыдущей** строки, и каретка оказывалась примерно на две строки ниже видимой области.

Решение — ограниченный по кадрам точный проход:

- `EditorViewState::pending_caret_reveal_precise: u8` с бюджетом `CARET_REVEAL_PRECISE_FRAMES = 4`.
- `queue_active_caret_reveal_after_layout` выставляет бюджет; `prepare_editor_surface` (теперь
  принимает `cx`) каждый кадр пытается выполнить точный проход и дёргает `cx.notify()`, пока бюджет
  не исчерпан.
- `reveal_active_caret(require_current_projection)` — точный путь через shaped-кэш. При
  `require_current_projection` он отвергает раскладку, чей `DisplayMap` не является текущей проекцией
  (`is_current_projection`, сравнение через `Arc::ptr_eq`). Это обязательно, потому что Enter сдвигает
  все последующие индексы: устаревшая раскладка может совпасть по номеру строки, но описывать другой
  текст.
- Две обёртки: `ensure_active_caret_visible()` (клавиатурная навигация, `false`) и
  `ensure_active_caret_visible_after_edit()` (`true`).

### 4. Scrollbar больше не упирается в край, когда контент ещё прокручивается

`at_real_bottom` выводился из `editor_pointer_rows`, которые отстают на один кадр. Во время быстрого
скролла они описывали хвост **прошлого** кадра, и progress мог скакнуться в `1.0`, хотя документ ещё
не доскроллен.

Добавлено `editor_pointer_rows_offset: Rc<RefCell<Option<ListOffset>>>` — позиция списка фиксируется
в prepaint того же кадра, где собраны строки. `editor_scrollbar_observed_units` вычисляет
`rows_are_current` (совпадение `item_ix` и расхождение offset < 0.5 px) и выставляет
`last_item_fully_visible` только когда наблюдение действительно относится к текущему кадру.
`ListState` по-прежнему единственный источник scroll-состояния, размер thumb не тронут.

### 5. Clippy и предупреждения закрыты под `-D warnings`

| Файл | Lint | Что сделано |
|---|---|---|
| `crates/search-index/src/lib.rs` | `obfuscated_if_else` | `then_some().unwrap_or()` → `if/else` для `prefix`/`suffix` в `snippet_around_match`. |
| `crates/app/src/plugins/read_aloud.rs` | `large_enum_variant` (×2) | `SpeechBackend::Plugin(Box<PluginTtsBackend>)`, `WorkerRequest::Queue(Box<SpeakRequest>)`. |
| `crates/app/src/plugins/read_aloud.rs` | `derivable_impls` | `#[derive(Clone, Debug, Default)]` + `#[default] System`. |
| `crates/app/src/plugins/manifest.rs` | `too_many_arguments` | Свободная функция `finish_manifest_section` с 10 аргументами заменена структурой `ManifestSections` с методами `finish_section`/`begin_section`. |
| `crates/app/src/plugins/manifest.rs` | `collapsible_if` (×2) | Вложенные `if let` свёрнуты в let-chains. |
| `crates/app/src/plugins/automation/frontmatter.rs` | `needless_lifetimes` | Времена жизни элидированы. |
| `crates/app/src/plugins/tts_host.rs` | `manual_div_ceil` | `plan.timeout_ms.div_ceil(1000)`. |

Боксинг `SpeechBackend::Plugin` потребовал править все места использования (`Box::new(...)`,
`*backend`, `(**backend).clone()`) — это механическая, но обязательная каскадная правка.

### 6. Тесты

Добавлены три теста в `crates/app/src/models/search_state.rs`:

- `spotlight_surface_height_uses_measurement_and_falls_back_to_row_estimate`;
- `spotlight_surface_height_eases_from_the_visible_height_and_settles`;
- `spotlight_easing_matches_the_framework_curve`.

Твин сделан инжектируемым по времени (`advance_at(target, now)`), поэтому проверка кривой
детерминирована и не зависит от реальных часов.

**Найдено и исправлено унаследованное падение** (не от итерации 33, а от 32):
`core::speech::tests::caret_after_trailing_blank_lines_falls_back_to_last_readable_segment`.
Единая политика чанкинга 1000/800/1200 из итерации 32 склеивает короткие предложения, поэтому
документ из 30 символов стал **одним** сегментом, а старый тест жёстко сравнивал текст с
`"Last sentence!"`. Тест обновлён так, чтобы проверять инвариант, ради которого он существует
(каретка попадает в сегмент с последним читаемым текстом; хвостовые пустые строки не образуют
пустого сегмента), а не жёстко вбитую границу сплита, которую политика вправе двигать.

**Наблюдавшийся флейк:** `git::command::tests::committing_an_untracked_note_preserves_unrelated_staged_changes`
один раз упал при полном прогоне воркспейса и проходит и в изоляции, и с фильтром `git::`. Как
детерминированный дефект не воспроизводится — за ним стоит присмотреть.

### 7. Source-audit: протухший guard и отсутствующие guard'ы итерации 33

Guard итерации 32 `Spotlight content UI is compact, deduplicated and occurrence-counted` ссылался на
удалённый `pt(percentage(30.0))` и после правки Spotlight гарантированно падал бы. Он сужен до
контракта контента (дедупликация/счётчик вхождений), а инварианты позиции поля и анимации вынесены в
новые guard'ы итерации 33 — их не было вообще, хотя отчёт утверждал обратное. Добавлено 8 guard'ов:
UTF-8-безопасное сканирование заголовка, иконка динамика в rail, дробный якорь + измеряемая высота
result surface, инжектируемый по времени твин, точный deferred reveal каретки, `rows_are_current` для
scrollbar, счётчики `EditorSourceBytes`/`EditorProjectionBlocks` и наличие отчёта.

### 8. Что сознательно не закрыто

- **macOS Now Playing / remote commands** — нужен нативный MediaPlayer-мост
  (`MPNowPlayingInfoCenter`/`MPRemoteCommandCenter`); в workspace действует `unsafe_code = forbid`,
  готового безопасного моста нет. `afplay`-затычка не добавлялась.
- **ОС-орфография** — `NSSpellChecker` требует AppKit-моста и lifecycle подсветки; проба через JXA
  показала, что `canonicalLanguageForLanguage` там недоступен. Нужен отдельный безопасный мост.
- **Телеметрия производительности** — оставлена наблюдательной. В итерации 33 добавлены объём
  исходника и объём проекции; преждевременная оптимизация не вносилась. Следующий шаг — измерение,
  а не правка кода.

## Архитектурные решения (дополнение)

1. **Анимация высоты, зависящей от измеренных детей, принадлежит view, а не фреймворку.** Keyed
   `with_animation` в GPUI 0.2.2 одноразовый и не может интерполировать значение, вычисленное в том же
   кадре. Собственный твин с `cx.notify()` — единственный корректный механизм.
2. **Твин должен продолжаться от видимой высоты.** Иначе ретаргетинг (пачка асинхронных результатов)
   сбрасывает панель в ноль и визуально «прыгает».
3. **Процентный padding неприменим для вертикального якоря** — он разрешается относительно ширины.
   Вертикальный якорь задаётся дробным спейсером во flex-колонке.
4. **Reveal после правки обязательно проверяет, что раскладка принадлежит текущей проекции.** Enter
   сдвигает индексы; устаревшая раскладка может совпасть по строке, но описывать другой текст.
5. **Наблюдение за геометрией строки действительно только в кадре, где оно собрано.** Любое
   отложенное использование (scrollbar) обязано проверять, что список не сдвинулся с момента съёмки.
6. **Старый тест, упавший из-за намеренного изменения политики, правится по инварианту, а не по
   новому фактическому значению.** Иначе он перестаёт что-либо проверять.

## Изменённые/новые файлы (дополнение)

| Путь | Что и зачем |
|---|---|
| `crates/app/src/models/search_state.rs` | `SpotlightResultsHeight`, твин с инжекцией времени, расчёт высоты surface, константы, 3 теста. |
| `crates/app/src/models/mod.rs` | Реэкспорт `SPOTLIGHT_FIELD_ANCHOR` и `spotlight_results_surface_height`. |
| `crates/app/src/models/editor_view_state.rs` | `pending_caret_reveal_precise` и `is_current_projection`. |
| `crates/app/src/ui/window.rs` | Удалены `with_animation`/`percentage`; измерение детей; дробный якорь; точный deferred reveal; `rows_are_current`; боксинг `SpeechBackend::Plugin`; `prepare_editor_surface` принимает `cx`. |
| `crates/app/src/plugins/read_aloud.rs` | Боксинг вариантов enum, `#[derive(Default)]`. |
| `crates/app/src/plugins/manifest.rs` | `ManifestSections` вместо функции с 10 аргументами; let-chains. |
| `crates/app/src/plugins/automation/frontmatter.rs` | Элизия времён жизни. |
| `crates/app/src/plugins/tts_host.rs` | `div_ceil`. |
| `crates/core/src/speech.rs` | Обновлён устаревший тест чанкинга (инвариант вместо жёсткой границы). |
| `scripts/source-audit.sh` | Исправлен протухший guard итерации 32; добавлены 8 guard'ов итерации 33. |
| `docs/iteration_reports/inkvault-iteration-33-report.md` | Это дополнение. |

## Checks (дополнение)

| Команда | Статус | Результат |
|---|---|---|
| `cargo fmt --all --check` | **passed** | exit 0. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **passed** | exit 0, без предупреждений. |
| `cargo test --workspace --locked` | **passed** | **348 passed / 0 failed** по всем крейтам и интеграционным тестам. |
| `cargo test -p inkvault-app --bin inkvault` | **passed** | 183 passed / 0 failed. |
| `cargo test -p inkvault-core --lib` | **passed** | 57 passed / 0 failed. |
| `bash -n scripts/source-audit.sh` | **passed** | Синтаксис валиден. |
| `TERM=dumb bash scripts/source-audit.sh` | **passed (с оговоркой)** | `543 PASS / 4 FAIL`. Все 4 падения — артефакт хоста: `grep` здесь `toybox 0.8.13`, он не поддерживает BRE-альтернацию `\|`. Те же 4 guard'а проходят с `grep -E` (проверено вручную, см. ниже), то есть дефектов репозитория нет: эффективно **547 PASS / 0 FAIL**. |
| macOS GPUI/audio/spellcheck smoke | **not-run** | Нужен ручной прогон на target Mac. |

Оговорка про `grep` воспроизводится так:

```bash
grep --version            # toybox 0.8.13 (is not GNU grep 9.0)
grep -q "a\|b" file       # всегда 1 — BRE-альтернация не поддерживается
```

## Exact build/run/manual verify на target Mac (дополнение)

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0

cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
bash scripts/source-audit.sh

cargo run -p inkvault-app --locked -- /absolute/path/to/vault
INKVAULT_RENDER_TELEMETRY=1 just debug-dev /absolute/path/to/vault
```

Ручная приёмка по исправлениям этой коррекции:

1. **Spotlight:** нажать Cmd+P и набирать/стирать запрос так, чтобы число строк менялось. Поле ввода
   обязано стоять на месте (~треть высоты окна), а подложка результатов — плавно доращиваться и
   сжиматься, без прыжка в ноль при пачке асинхронных content-результатов. Проверить и на маленьком
   окне, и на большом.
2. **Caret:** поставить каретку на последнюю видимую строку у нижней границы и жать Enter
   подряд — на обычном тексте, на длинной wrapped-строке и в списке. Новая строка каретки обязана
   оставаться видимой; «уезда» на две строки вниз быть не должно.
3. **Scrollbar:** взять заметку с большим числом мягко переносимых строк, быстро проскроллить к низу.
   Thumb не должен упираться в край, пока остаётся доступная прокрутка; доведение drag'ом до конца
   должно приземляться на реальный конец документа.
4. **Read Aloud rail:** убедиться, что системный плагин показывает иконку динамика, а не книгу.
5. **Телеметрия:** прогнать тот же сценарий длинного скролла с `debug-dev` и снять CPU/RSS вместе с
   source/projection/cache-данными, прежде что-либо оптимизировать.

## Что важно следующей итерации (дополнение)

1. Выполнить ручную приёмку выше на target Mac — особенно пункты 1–3, они визуальные и тестами не
   покрываются.
2. Следить за флейком `git::command::tests::committing_an_untracked_note_preserves_unrelated_staged_changes`
   при полном параллельном прогоне; если воспроизведётся — изолировать git-тесты от параллелизма.
3. Now Playing и ОС-орфография остаются отдельными scoped native-спайками (MediaPlayer и
   `NSSpellChecker`), а не задачами «по ходу».
4. Оптимизацию скролла начинать только после сравнения телеметрии с Instruments; текущий прирост
   (объём исходника и проекции) добавлен именно для этой локализации.
5. При переносе правок обратно на CI-хост учесть, что `source-audit.sh` рассчитывает на grep с
   полноценной BRE-альтернацией; на хостах с toybox grep четыре guard'а будут падать ложно.

---

# Дополнение 2 (correction): скорость `source-audit.sh` и гигиена git-лока

**Date:** 2026-09-11
**Status:** **SUCCESS**

Второе дополнение к тому же отчёту. Первое закрывало незавершённый код итерации; это — про сам
инструмент проверки. Ничего из предыдущего текста не удалено.

## Симптом

`bash scripts/source-audit.sh` работал **несколько минут** при почти нулевой загрузке CPU. Профиль
«долго + CPU простаивает» указывает на I/O, а не на вычисления, но в скрипте не было никакой
разметки, чтобы понять, *какой* guard виноват. Поэтому первым шагом стало измерение, а не правка.

## Что показали замеры

В скрипт добавлен поэтапный тайминг (см. ниже), после чего причины стали видны поимённо:

| Источник | Измерено | Почему |
|---|---|---|
| `find . -mindepth 2 -type d -name .git -print -quit` | **271 с** (4 м 33 с) | Обходил **всё** дерево, включая `target/` — 15 ГБ и 44 256 файлов сборочных артефактов. |
| 675 grep'ов по `crates/app/src/ui/window.rs` | **≈184 с** | Файл 956 КБ, в 18 раз больше следующего по размеру; одно чтение — ≈270 мс. Всего в скрипте 1368 grep-вызовов. |
| `grep -RInE` по `crates` | **17,1 с** | Рекурсивный grep открывает каждый каталог, а листинг каталога на этой ФС стоит ≈25 мс. |
| `grep -R` по `crates/app/src` | **6,8 с** | То же самое. |
| 29 heredoc-блоков `python3` | ≈6,5 с | Запуск интерпретатора ≈225 мс каждый. |
| `grep` / `git grep` / `bash -c` (по отдельности) | 264 / 26 / 12 мс | Базовая стоимость процесса в этом окружении. |

Важное наблюдение: `cat` того же `window.rs` тоже занимал ≈260 мс, то есть дело было не в объёме
данных, а в **стоимости чтения**. При этом `git grep` отвечал на тот же запрос за 27 мс — в 10 раз
быстрее, потому что читает через индекс большими буферами.

## Что сделано

1. **Guard про вложенный `.git` больше не обходит `target/` и `.git/`.** Добавлены явные `-prune`,
   ограничение глубины `-maxdepth 4` и ранний выход через `head -n 1` вместо непортируемого
   `-quit`. Это убрало ≈270 с из прогона.
2. **Все файловые поиски идут через один helper `gq`.** Вызовы `grep … <файл>` переведены на
   `gq … <файл>` (1146 вызовов).
3. **Рекурсивные поиски по каталогам объединены в одно ядро `search_q`**, на котором построены
   `grep_q`, `not_grep`, `tree_grep_q` и `tree_not_grep_q`. Каталоги больше не обходятся: имена
   файлов берутся из индекса Git.
4. **Бэкенд выбирается замером, а не догадкой.** На старте оба варианта прогоняются по 3 раза на
   самом большом файле, и побеждает быстрейший. Это принципиально: в этом окружении
   `git grep` быстрее в 10 раз, а на машине с нормальным `grep` порядок обратный, потому что
   `git grep` платит за запуск Git. Жёстко зашитый выбор сделал бы аудит медленнее для кого-то.
   Выбранный бэкенд печатается первой строкой (`SEARCH BACKEND: …`).
5. **Безопасный откат.** Если бэкенд вернул код больше 1 (например, путь не в индексе), helper
   молча переходит на системный `grep`, поэтому guard не может упасть только из-за того, что
   быстрый путь неприменим. Шаблоны, содержащие `\|`, сознательно оставлены на прежнем инструменте:
   в ERE это литеральная вертикальная черта, а в BRE — альтернация, и переинтерпретация чужой
   регуляркой здесь неуместна.
6. **Поэтапные замеры в самом скрипте.** Каждый guard измеряется отдельно; в конце печатаются
   `SUMMARY: PASS=… FAIL=… TOTAL=…ms`, строка `TIMING: total=… guards=… checks=… overhead=…`,
   топ-15 самых медленных guard'ов и список всех, что дольше 1000 мс. `INKVAULT_AUDIT_TIMING=0`
   отключает замеры. Так следующий «непонятно почему долго» больше не требует расследования с нуля.

## Результат

| Метрика | До | После |
|---|---|---|
| Полный прогон | **337 с** (5 м 37 с) | **77 с** |
| Самый медленный guard | 2526 мс | 950 мс |
| Guard'ов дольше 1000 мс | ~100 | 0 |
| Обход `target/` | да | нет |

Набор вердиктов **побайтово совпадает** с замером до оптимизации: `543 PASS / 4 FAIL` (те же 4
ложных падения из-за toybox grep, см. первое дополнение). Проверялось `diff` по отсортированному
списку строк `PASS:`/`FAIL:`, а не только по счётчику.

## Git-лок: почему он появлялся и что с этим сделано

Отдельная проблема: после прогонов в репозитории оставался `.git/index.lock`, и любая запись —
стейджинг, коммит — падала с `Unable to create '…/.git/index.lock': File exists`.

**Причина.** Все git-вызовы аудита — только чтение (`rev-parse`, `cat-file`, `ls-files`, `grep`), и
каждый из них был проверен по отдельности: ни один лока не создаёт. Но Git для некоторых команд
выполняет **необязательное обновление индекса**, а любое обновление индекса берёт `.git/index.lock`.
Если процесс не может удалить лок обратно — а ограниченный или проксирующий сандбокс запрещает
`unlink` с `EPERM` — лок остаётся лежать. Именно это и наблюдалось: `warning: unable to unlink
'…/.git/index.lock': Operation not permitted`.

**Доказательство** получено на отдельном временном репозитории по mtime файла индекса:

```
обычный git status на устаревшем индексе      → .git/index перезаписан (mtime изменился)
GIT_OPTIONAL_LOCKS=0 git status               → .git/index не тронут (mtime прежний)
```

**Исправление.** В скрипт добавлены:

- `export GIT_OPTIONAL_LOCKS=0` — Git пропускает необязательные под-операции, требующие лока, так
  что аудит больше не может оставить лок ни в каком окружении. Рядом — `GIT_TERMINAL_PROMPT=0`.
- Preflight-предупреждение: если `.git/index.lock` уже есть, скрипт явно сообщает об этом, объясняет,
  что записи в Git будут падать, и печатает готовую команду `rm -f …`. Автоудаление **по умолчанию
  выключено**: снять лок, который держит живой процесс, — верный способ испортить индекс.
- Опциональная очистка `INKVAULT_AUDIT_CLEAR_STALE_LOCK=1`, если пользователь уверен, что процессов
  Git нет.

## Изменённые/новые файлы (дополнение 2)

| Путь | Что и зачем |
|---|---|
| `scripts/source-audit.sh` | Поэтапный тайминг и сводка; guard про вложенный `.git` без обхода `target/`/`.git/`; helper `gq` и ядро `search_q` с автозамером бэкенда и безопасным откатом; `GIT_OPTIONAL_LOCKS=0`; preflight-предупреждение о протухшем локе. |
| `docs/iteration_reports/inkvault-iteration-33-report.md` | Это дополнение. |

## Checks (дополнение 2)

| Команда | Статус | Результат |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Синтаксис валиден. |
| `TERM=dumb bash scripts/source-audit.sh` | **passed (с оговоркой)** | `543 PASS / 4 FAIL` за 77 с; вердикты совпадают с прогоном до оптимизации. 4 падения — те же ложные из-за toybox grep. |
| `.git/index.lock` после прогона | **отсутствует** | Проверено сразу после полного прогона. |
| Каждый git-вызов аудита на создание лока | **проверено** | `rev-parse`, `cat-file`, `ls-files`, `grep` (в т. ч. `--untracked`) — ни один лока не оставляет. |
| `GIT_OPTIONAL_LOCKS=0` на временном репозитории | **подтверждено** | Обычный `git status` перезаписывает `.git/index`; с переменной — нет. |
| Ветка предупреждения о локе | **проверено** | По умолчанию печатает предупреждение и команду, лок не трогает; с `INKVAULT_AUDIT_CLEAR_STALE_LOCK=1` удаляет. |
| Отсутствие дублей определений | **проверено** | `search_q`, `grep_q`, `not_grep`, `tree_grep_q`, `tree_not_grep_q`, `gq`, `bench_probe` — по одному определению. |

## Что важно следующей итерации (дополнение 2)

1. Если протухший лок появится снова, смотреть на `GIT_OPTIONAL_LOCKS`: аудит его не создаёт, значит
   источник — другое приложение или редактор, выполняющий реальную запись в индекс.
2. На CI держать прогон в пределах разумного времени; если он снова начнёт расти, первым делом
   смотреть секцию `SLOWEST GUARDS` — она уже есть в выводе и не требует разбора заново.
3. Если появится новый guard с поиском по каталогу, использовать `tree_grep_q`/`tree_not_grep_q`, а
   не `grep -R`: иначе каталоги снова начнут обходиться.
4. Помнить про ловушку хоста: `grep` здесь — toybox, без BRE-альтернации `\|`; четыре guard'а
   падают ложно и проходят с `-E`.

---

# Дополнение 3 (correction): плавная анимация фона выдачи Spotlight

## Симптом

Фон выдачи Spotlight менял размер **не плавно**: примерно через секунду после появления
результатов он один раз «прыгал» на новую высоту. Ощущения анимации не было вовсе.

## Что происходило на самом деле

Твин высоты был написан и покрыт тестами, но **не получал кадров**. Модель
`SpotlightResultsHeight` каждый кадр возвращала «нужен ещё кадр», а view просила перерисовку так:

```rust
if self.search.spotlight_results_height.advance(target_results_height) {
    cx.notify();
}
```

`cx.notify()` **внутри `render` не работает** — и это не особенность проекта, а инвариант GPUI,
который видно в исходниках фреймворка (`gpui-0.2.2`):

1. `Window::draw` (`src/window.rs:1914`) первым делом вызывает `draw_roots`, а тот выставляет
   `set_phase(DrawPhase::Prepaint)` (`:2014`) **до** рендера view и снимает фазу только в конце
   (`set_phase(DrawPhase::None)`, `:1977`).
2. `WindowInvalidator::invalidate_view` (`src/window.rs:116`) при активной фазе отрисовки
   возвращается **не помечая окно грязным**:

   ```rust
   if inner.draw_phase == DrawPhase::None {
       inner.dirty = true;
       cx.push_effect(Effect::Notify { emitter: entity });
       true
   } else {
       false          // ← сюда попадает любой notify из render
   }
   ```

То есть уведомление, поднятое во время отрисовки, отбрасывается, и следующий кадр не планируется.
Твин продвигался только тогда, когда окно перерисовывалось по **постороннему** поводу (приход
асинхронных результатов FTS — примерно та самая секунда). К этому моменту 180 мс бюджета уже
истекли, `progress >= 1.0`, и модель выставляла `current = target` — мгновенный скачок.

**Как правильно.** GPUI для этого даёт `Window::request_animation_frame()`
(`src/window.rs:1654`), и именно его использует собственная реализация фреймворка —
`AnimationElement::request_layout` (`src/elements/animation.rs:176`):

```rust
pub fn request_animation_frame(&self) {
    let entity = self.current_view();
    self.on_next_frame(move |_, cx| cx.notify(entity));
}
```

Разница принципиальная: уведомление откладывается в `on_next_frame`, а колбэки следующего кадра
вызываются в `on_request_frame` (`:1026`) — **до** проверки `invalidator.is_dirty()` и вне фазы
отрисовки. Поэтому `notify` здесь срабатывает, окно помечается грязным, и на этом же vsync
рисуется следующий кадр. Дальше цикл самоподдерживается: каждый отрисованный кадр, который ещё
не завершил твин, снова просит кадр.

На macOS источник кадров — `CVDisplayLink` (`src/platform/mac/display_link.rs:25`), который на
каждый vsync вызывает `step` → `request_frame_callback` (`src/platform/mac/window.rs:2154`).

**Проверка, что этот вызов вообще допустим из `render`.** `request_animation_frame` внутри делает
`self.current_view()` (`src/window.rs:3361`), а тот возвращает `rendered_entity_stack.last().unwrap()`
— то есть вызов падал бы, будь стек отрисовки пуст. Стек не пуст именно для корневой view: окно
хранит корень как `AnyView` (`pub(crate) root: Option<AnyView>`, `:835`; присваивается через
`self.root = Some(view.clone().into())`, `:1346`), а `AnyView::request_layout` вызывает `render`
**внутри** `with_rendered_view` (`src/view.rs:167-183`), который и кладёт entity в стек. Для
сравнения: у `Entity<V>` (`src/view.rs:40-52`) `render` вызывается *до* `with_rendered_view`, и
оттуда этот вызов был бы некорректен. Что для корневой view паттерн рабочий, подтверждает и сам
фреймворк: `examples/opacity.rs:66` вызывает `window.request_animation_frame()` прямо из
`impl Render::render`, а `examples/paths_bench.rs:55` — тем же способом.

Публичные материалы по GPUI анимациям это подтверждают: `window.on_next_frame()` описан как
регистрация колбэка «immediately before the next frame is drawn, enabling smooth VSync-synchronised
loops», а `window.request_animation_frame()` — как прямой запрос кадра у платформенного слоя;
рекомендуемый паттерн для кастомных интерполяторов — «continuously request animation frames until
target values are met» ровно через эти два вызова.

**Почему `with_animation` тут не подходит** (и почему в итерации 33 был выбран свой твин) —
подтвердилось при разборе: `AnimationElement` хранит `start: Instant` в element state и
перезапускается только при смене `id` (`src/elements/animation.rs:141-164`), а высота зависит от
свежезамеренных детей, поэтому либо не перезапускалась бы, либо уезжала к нулю. Решение с
собственным интерполятором было верным — неверным был только вызов запроса кадра.

## Исправления

1. **`crates/app/src/ui/window.rs`** — `render_spotlight` теперь получает `window`
   (`:17209`), и ветка твина вместо `cx.notify()` вызывает `window.request_animation_frame()`
   (`:17420`). Рядом развёрнутый комментарий с описанием инварианта GPUI, чтобы `cx.notify()` не
   вернули обратно «для простоты».
2. **`crates/app/src/models/search_state.rs`** — в doc-комментарии `SpotlightResultsHeight`
   зафиксировано, что запрос кадра является частью контракта модели, и почему именно
   `request_animation_frame`, а не `cx.notify()`.
3. **Сброс высоты между сессиями.** Замер контента (`spotlight_results_content_height`) и высота
   поверхности никогда не сбрасывались, поэтому первая сессия после предыдущей открывалась
   размером прошлого набора строк (открыть одну строку после двенадцати — вспышка на высоте
   двенадцати строк). Добавлены `SpotlightResultsHeight::reset()` / `reset_at()` (`:106`, `:111`)
   и сброс обоих значений при открытии (`:12046`) и закрытии (`:8372`) Spotlight.
4. **Тесты** — два новых:
   - `spotlight_surface_height_reset_returns_to_the_settled_opening_size` (`:620`) — после
     завершённого твина `reset()` возвращает минимум, твин простаивает, и следующая цель едет
     **от минимума**, а не от протёкшей высоты;
   - `spotlight_surface_height_animates_across_many_frames_instead_of_snapping` (`:649`) —
     твин прогоняется на 60 Гц и требуется длинный (≥ 8 кадров) строго монотонный ряд, где ни один
     кадр не покрывает всё расстояние. При нулевой длительности или мгновенном завершении тест
     падает.
5. **`scripts/source-audit.sh`** — два guard'а (`:1171`, `:1176`): первый требует
   `window.request_animation_frame();` в ветке твина и **отсутствия** оператора `cx.notify();`
   там же; второй — `reset()` и сброс замера на открытии/закрытии плюс наличие обоих новых тестов.
   Guard намеренно проверяет форму оператора, а не текст: поясняющий комментарий называет
   `cx.notify()` по имени, и проверка «нет подстроки» ломалась бы на собственной прозе.

## Почему здесь нельзя обойтись обычным тестом

Отдельно проверено, что покрыть это юнит-тестом на уровне view в `gpui 0.2.2` **нельзя**:
в тестовой платформе `on_request_frame` — пустая заглушка
(`src/platform/test/window.rs:235`), поэтому `next_frame_callbacks` в тестах не дренируются и
сам факт запроса кадра ненаблюдаем. Именно поэтому регрессия закрыта guard'ом аудита — это
штатный для проекта механизм для структурных инвариантов, которые не выражаются тестом.

## Изменённые/новые файлы (дополнение 3)

| Путь | Что и зачем |
|---|---|
| `crates/app/src/ui/window.rs` | `render_spotlight(window, cx)`; `request_animation_frame()` вместо `cx.notify()` в ветке твина; сброс высоты и замера при открытии/закрытии Spotlight; обновлённый вызов в `render`. |
| `crates/app/src/models/search_state.rs` | Контракт запроса кадра в doc-комментарии; `reset()`/`reset_at()`; два новых теста. |
| `scripts/source-audit.sh` | Два guard'а итерации 33 на запрос кадра и на сброс высоты между сессиями. |
| `docs/iteration_reports/inkvault-iteration-33-report.md` | Это дополнение. |

## Checks (дополнение 3)

| Команда | Статус | Результат |
|---|---|---|
| `cargo check -p inkvault-app --bin inkvault` | **passed** | Чисто, 9.12 с. |
| `cargo fmt --all -- --check` | **passed** | Чисто. |
| `cargo clippy --workspace --all-targets -- -D warnings` | **passed** | Чисто, 46.86 с. |
| `cargo test --workspace` | **passed** | Все наборы зелёные, 0 падений; в `models::search_state` 10 тестов (два новых). |
| `cargo test … -- models::search_state` | **passed** | Оба новых теста проходят. |
| Teeth-проверка guard'а | **подтверждено** | На синтетическом фрагменте со старым `cx.notify()` guard падает; прозаическое упоминание `cx.notify()` в комментарии его не ломает. |
| `bash scripts/source-audit.sh` | **passed (с оговоркой)** | `545 PASS / 4 FAIL` (было 543/4 — +2 новых guard'а). 4 падения — те же ложные из-за toybox grep, проверены вручную с `-E`. |
| `.git/index.lock` после прогона | **отсутствует** | Проверено. |

## Что важно следующей итерации (дополнение 3)

1. **Не возвращать `cx.notify()` в render.** Любая самодвижущаяся анимация во view обязана
   запрашивать кадр через `window.request_animation_frame()`. Guard это стережёт, но знать причину
   важнее, чем видеть падение.
2. Тот же дефект следует искать в других местах: в проекте больше нет ни одной анимации
   (`with_animation` не используется нигде), так что при добавлении следующей — сразу брать
   правильный вызов.
3. Стоимость: 180 мс твина при 60 Гц — это ~11 полных перерисовок workspace. Если на больших
   vault'ах это станет заметно, сокращать не длительность, а объём перерисовки (изолировать
   поверхность результатов в отдельную view, чтобы `notify` не поднимал весь workspace).
4. Визуальная приёмка на целевой машине: открыть Spotlight, набрать запрос и убедиться, что фон
   растёт плавно вместе с потоком результатов, а при сужении запроса так же плавно сжимается;
   отдельно проверить открытие после сессии с большим числом строк (не должно быть вспышки
   большого фона).

---

# Дополнение 4 (correction): рецепты `just clean` и `just clean-full`

## Что было

В `Justfile` не было ни одного рецепта очистки: ни `clean`, ни `clean-full`. Единственный способ
сбросить сборку — вручную помнить, что `cargo clean` без аргументов сносит **весь** `target/`
вместе с деревом зависимостей.

## Замеры, на которых построено разделение

| Команда | Что удаляет | Объём |
|---|---|---|
| `cargo clean --workspace` | артефакты пяти членов workspace | **21 249 файлов, 7.1 GiB** |
| `cargo clean` | весь `target/`, включая зависимости | **44 353 файла, 17.0 GiB** |

Плюс отдельные cargo-деревья, которые в workspace не входят и потому своим `target` не делятся:
`plugins/markdown-cleanup/target` (200 M), `plugins/read-aloud/target` (512 M),
`sdk/rust/inkvault-plugin-sdk/target` (23 M). У каждого есть свой `.gitignore`, так что
untracked-мусором в `git status` они не светятся.

Разница в 10 GiB — это граф зависимостей (gpui, wasmtime, objc2, tree-sitter). Пересобрать его
дороже, чем пять собственных крейтов, поэтому у рецептов разные задачи, а не разные уровни
«насколько сильно почистить».

## Рецепты

`clean` — `cargo clean --workspace --locked`: сбрасывает артефакты членов workspace, зависимости
остаются. Это повседневный сброс, когда свои крейты нужно собрать с нуля. Если хост отказался
удалить устаревший `target/**/build-script-build` (`Operation not permitted` — известная ловушка
этого окружения), рецепт печатает подсказку с точной командой `find target -name build-script-build
-type f -delete` и выходит с кодом 1, а не падает молча.

`clean-full` — `cargo clean --locked` (весь `target/`) плюс удаление трёх внешних cargo-деревьев
плагинов и SDK, каждое с явным сообщением `removed leftover …`. Отдельно добивается случай, когда
`target` пережил `cargo clean` (тот же неудаляемый `build-script-build`) — директория сносится
после. Рецепт начинается с проверки `test -f Cargo.toml`, поэтому запуск вне корня репозитория
завершается ошибкой, а не удалением чего-то не того.

`cargo clean` сам печатает сводку («N files, X total»), поэтому отдельный замер освобождённого
места не нужен — ни `du`, ни Python.

## Изменённые/новые файлы (дополнение 4)

| Путь | Что и зачем |
|---|---|
| `Justfile` | Рецепты `clean` (workspace-only, с подсказкой про EPERM) и `clean-full` (весь `target/` + внешние cargo-деревья, с guard'ом на корень репозитория). |
| `README.md` | Абзац в «Development checks» с разницей между `just clean` и `just clean-full`. |
| `scripts/source-audit.sh` | Guard на разделение рецептов: `clean` обязан использовать `--workspace`, `clean-full` — полный `cargo clean` плюс оба внешних дерева. |
| `docs/iteration_reports/inkvault-iteration-33-report.md` | Это дополнение. |

## Checks (дополнение 4)

| Команда | Статус | Результат |
|---|---|---|
| `just --list` | **passed** | Оба рецепта видны в списке (just 1.58.0). |
| `just --dry-run clean` / `clean-full` | **passed** | Оба раскрываются в ожидаемый скрипт. |
| `cargo clean --workspace --locked --dry-run` | **passed** | `21249 files, 7.1GiB total`. |
| `cargo clean --locked --dry-run` | **passed** | `44353 files, 17.0GiB total`. |
| Логика `clean-full` в песочнице (заглушка `cargo`, фальшивое дерево) | **passed** | Удалил все четыре `target` с сообщениями, ничего не осталось. |
| Логика `clean` при падении `cargo` | **passed** | Печатает подсказку про `build-script-build`, код возврата 1. |
| `clean-full` вне корня репозитория | **passed** | Guard сработал, код возврата 1, ничего не удалено. |
| `bash scripts/source-audit.sh` | **passed (с оговоркой)** | `546 PASS / 4 FAIL` (было 545/4 — +1 новый guard). 4 падения — те же ложные из-за toybox grep. |
| Деструктивный прогон рецептов | **не выполнялся намеренно** | `just clean` / `just clean-full` не запускались, чтобы не потерять 17 GiB артефактов и не вызвать многоминутную пересборку зависимостей без запроса. |

## Что важно следующей итерации (дополнение 4)

1. `plugins/read-aloud` — такой же отдельный cargo-проект со своим `Justfile`, но, в отличие от
   `plugins/markdown-cleanup`, он **не подключён** к корневому `Justfile` (нет симметричных
   `plugin-sample-*` рецептов для него). Стоит добавить, иначе сборка этого плагина остаётся
   недокументированной с точки зрения корневых рецептов.
2. Если появится новый внешний cargo-проект в репозитории, добавить его `target` в список
   `clean-full`, иначе «полная» очистка перестанет быть полной. Guard проверяет только текущие два
   пути, так что это осознанное напоминание, а не автоматика.
