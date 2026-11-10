# InkVault — gpui upgrade supplement v1

**Дата:** 2026-10-09 (дополнено 2026-11-10)
**Статус:** Часть 1 **заменена** [ADR-0253](../adr/0253-iteration-111-gpui-is-the-pinned-pre-snapshot.md); Часть 2 — руководство по gpui для новых проектов
**Основание:** `inkvault-foundation-research-v2.md` (§4.1, §5.1, §28), ADR-0038, ADR-0043, handbook §35.
**Что меняет в основном research:** только обоснование в §5.1 и один новый источник в той же таблице. Подробно в §1.3.

> **Баннер (2026-11-10, итерация 111).** Решение Части 1 «остаёмся на `gpui = 0.2.2`» больше не
> действует: InkVault переведён на `gpui-pre` **0.3.9** и `gpui-pre-platform` **0.3.9** (exact pins),
> см. ADR-0253. Часть 1 сохранена как история решения и его триггеров; Часть 2 остаётся полезным
> руководством, но её примеры версий (0.3.8) и таблицу §2.6 надо читать с поправкой на 0.3.9.
> Триггер §1.4 «требование продукта» сработал: читатель попросил полный переход, а не потому, что
> 0.2.2 перестала собираться.

---

# Часть 1. Решение (короткая)

## 1.1. Принято

1. ~~**InkVault остаётся на опубликованном `gpui = "=0.2.2"` (crates.io, exact pin).**~~ **Заменено ADR-0253:** InkVault на `gpui-pre = "=0.3.9"` + `gpui-pre-platform = "=0.3.9"`. Абзац оставлен как запись исходного решения.
2. **Отдельно и срочно (не gpui):** `wasmtime = "=48.0.1"` → `"=48.0.5"` отдельным PR. Версия 48.0.1 затронута пятью RustSec-записями (см. §1.2, п. 7).

## 1.2. Почему

1. **Официальный gpui не обновлялся год.** Последняя версия на crates.io — `0.2.2` (опубликована 2025-10-22). Подтверждено индексом и API crates.io.
2. **Номер версии в Zed не отражает код.** В теге `v1.23.2` (SHA `c0199504b9cce79bc27524950022ed701bc3ebd5`, 2026-10-07) в `crates/gpui/Cargo.toml` всё ещё `version = "0.2.2"`. Идентичность источника — только commit SHA.
3. **Новый gpui — это другая архитектура, а не апгрейд.** Платформы вынесены в отдельные крейты (`gpui_platform`, `gpui_macos`, `gpui_linux`, `gpui_windows`, `gpui_wgpu`, `gpui_web`). Нет `Application::new()` — нужен `gpui_platform::application()`. Нет `gpui::Timer` — нужен `background_executor().timer()`. Из манифестов main пропал `blade-graphics`.
4. **Выгода небольшая.** Закрываются: `on_reopen` на Linux/Windows (был inert), появился `tooltip_show_delay`. **Не закрываются:** паника «hover style already set» (проверено в теге), отсутствие placement у tooltip, отсутствие HTML в `ClipboardEntry` (ADR-0038 остаётся), реентерабельность `ListState` — `scroll_handler` вызывается внутри `borrow_mut` (`elements/list.rs:1605` в теге). Это тот же класс ошибки, что вызвал падение итерации 59.
5. **Стоимость высокая.** Размер `window.rs` вырос с 5.1k до 9.8k строк, `platform.rs` с 1.9k до 3.8k. Все замеры производительности итераций 22–59 сняты на blade-рендере; после перехода их надо снимать заново относительно `benches/baselines/macos-m2-foundation.json`.
6. **Команда 1–2 человека.** Spike на новом gpui сопоставим по объёму с текущей фичей. Сейчас это отнимает время у продукта без измеримого выигрыша.
7. **Срочное — wasmtime.** `wasmtime =48.0.1` в `Cargo.toml` затронута RUSTSEC-2026-0315 и -0316 (fuel accounting, 2026-09-24) и RUSTSEC-2026-0325, -0326, -0327 (GC heap corruption, native stack overflow в component async, 2026-10-02). Исправлено в 48.0.3–48.0.4. Версия **48.0.5** существует на crates.io, не yanked, и покрывает все пять. RustSec не указывает затронутые фичи. Наш `plugin-runtime` использует `component-model`, `consume_fuel(true)` и cranelift — то есть пересекается с темами advisories. Считать уязвимость вероятно достижимой, пока не проверено по коду.

## 1.3. Что меняется в основном research

| Пункт | Было | Стало | Решение меняется? |
|---|---|---|---|
| §5.1 «GPUI registry vs current main» | «current `zed/main` содержит `ztracing` (GPL-3.0-or-later)» | В манифесте gpui тега v1.23.2 ztracing не объявлен. Внутренний граф из 25 крейтов платформы — Apache-2.0 по манифестам | **Нет.** Меняется обоснование: GPL-аргумент против git снят, остальные аргументы остаются |
| §5.1 таблица источников | только crates.io `gpui 0.2.2` и git main | добавлены: тег Zed с SHA (официальный git) и сторонний снимок `gpui-pre` 0.3.x | **Нет**, но нужен ADR, если когда-либо возьмём снимок (издатель не Zed-организация) |
| §4.4 «не копировать Zed» | — | без изменений: копировать код Zed всё так же нельзя, зависеть от его крейтов по git можно после аудита | Нет |
| §28.5 порядок источников истины | commit/tag — «research only» | commit SHA тега — authoritative для Zed-зависимости | Уточнение, не изменение |

## 1.4. Триггеры пересмотра (когда возвращаться к вопросу)

- На crates.io опубликован официальный `gpui` новее `0.2.2`.
- Воспроизводимый краш или баг 0.2.2 на поддерживаемой macOS, который исправлен только в Zed-коммите.
- Advisory на gpui или его транзитивном графе без патча в нашей версии.
- Требование продукта, которое нельзя реализовать на 0.2.2. Сейчас таких не найдено: tooltip placement и HTML-буфер в main тоже не решены, поэтому они не повод для апгрейда.
- Сломанная сборка на новой macOS или Rust toolchain.

## 1.5. Что проверено и что нет

**Проверено** (источники в Приложении A): версии и даты gpui на crates.io; теги Zed; манифесты и исходники тега v1.23.2 и коммита 279fe07; сравнение `gpui-pre` с Zed по файлам; лицензии внутреннего графа и git-форков; RustSec по wasmtime и основным зависимостям; использование wasmtime в `plugin-runtime`.

**Не проверено:**
- `cargo build`, `cargo test`, `cargo deny` и `cargo metadata` на реальном графе — `cargo` в контейнере отсутствует.
- Runtime на macOS, Linux и Windows.
- Лицензии транзитивных registry-крейтов (wgpu, naga и др.).
- Достижимость wasmtime-advisories по коду построчно.
- Лицензии `scap`, `async-tar`, `proptest` (git-форки из графа).

---

# Часть 2. Руководство: свежий gpui из Zed для новых проектов

Этот раздел — для любого высокопроизводительного приложения на gpui: редактор, эмулятор терминала, локальный поисковик, заметки в стиле Obsidian. Для InkVault он не означает миграции.

## 2.1. Карта источников: что есть и чему доверять

| Источник | Что это | Статус | Как использовать |
|---|---|---|---|
| `github.com/zed-industries/zed`, теги `v1.x.y` | исходники Zed и gpui | **официальный, source of truth** | pin на полный SHA тега |
| ветки `v1.23.x`, `v1.24.x` | патч-линии релизов | официальные | отслеживать патчи, пинить на SHA |
| `main` | разработка | нестабильно | только для исследования, не пинить |
| crates.io `gpui` 0.2.2 | снимок от 2025-10 | официальный, не обновляется | только текущий InkVault |
| crates.io `gpui-pre` 0.3.1–0.3.8 + `gpui-pre-*` | снимки `zed@<commit>`, выходили примерно раз в неделю (последний 2026-10-05) | **сторонний издатель** (`huacnlee`); код совпадает с Zed на проверенных файлах | удобный registry-пин, обязательно сверка SHA |
| crates.io `zed-font-kit`, `zed-scap` | форки Zed для gpui-pre | опубликованы Zed-форки под другим именем | приходят транзитивно через gpui-pre |
| crates.io `gpui-ce` 0.2.2 (github `gpui-ce/gpui-ce`) | community fork | не оценён глубоко | не выбирать без отдельной оценки |
| crates.io `gpui-component` 0.7.1, `gpui-base`, `gpui-kit` (longbridge) | компонентные библиотеки поверх gpui | `gpui-component` зависит от **`gpui-pre =0.3.8`** | не смешивать с другим gpui в одном графе |
| Zed `ui`, `theme`, `component`, `terminal`, `ui_macros` | UI и терминал Zed | **GPL-3.0-or-later** (проверено в манифестах тега) | не использовать в закрытом или коммерческом коде |

**Главное правило:** в одном графе должен быть один источник gpui. Смешивание `gpui 0.2.2`, `gpui-pre` и git-Zed даст дубли типов и ошибки компиляции.

## 2.2. Выбор версии: процедура

1. **Линия.** Для продукта берём последний стабильный тег (на 2026-10-09 это `v1.23.2`). Ветка `v1.23.x` — для патчей внутри линии. `main` — только для исследования.
2. **Фиксируем SHA.** Тег сначала превращаем в SHA (peeled):
   ```bash
   git ls-remote --tags https://github.com/zed-industries/zed.git | grep 'v1.23.2'
   # строка с ^{} даёт SHA коммита, на который указывает тег
   ```
   На 2026-10-07 для `v1.23.2` это `c0199504b9cce79bc27524950022ed701bc3ebd5`. Записываем SHA в ADR, а не тег: теги могут быть перенесены.
3. **Toolchain.** Берём `rust-toolchain.toml` того же SHA. На main сейчас `1.98.1`, у InkVault `1.98.0`. Для нового проекта можно взять тот же, что у Zed, и прогнать сборку.
4. **Не доверяем полю `version`.** В `crates/gpui/Cargo.toml` тега написано `0.2.2`, хотя код новее. Определяем версию по SHA.
5. **Граф.** После первого резолва: `cargo metadata --locked`, `cargo tree -d`, `cargo deny check`.
6. **Если берём снимок `gpui-pre`,** обязательно сверяем его с Zed (см. §2.4).

## 2.3. Вариант A: официальный git rev (source of truth)

**Cargo.toml (workspace root):**
```toml
[workspace.dependencies]
gpui          = { git = "https://github.com/zed-industries/zed", rev = "<FULL_SHA>", default-features = false, features = ["font-kit"] }
gpui_platform = { git = "https://github.com/zed-industries/zed", rev = "<FULL_SHA>", features = ["font-kit", "wayland", "x11"] }
```

**Патч.** Cargo **не применяет `[patch]` из зависимостей**. Zed держит в корне `[patch.crates-io]` с git-форками: `async-process`, `async-task`, `calloop`, `libwebrtc`, `livekit`, `notify`, `notify-types`, `scratch`, `tree-sitter-language`, `webrtc-sys`, `windows-capture` (список на `279fe07`). Потребитель должен скопировать блок **из того же SHA**:
```toml
[patch.crates-io]
# скопировать из корневого Cargo.toml Zed на том же SHA, без изменения rev
async-task = { git = "https://github.com/smol-rs/async-task.git", rev = "<rev из SHA>" }
```

**Осторожно с `notify`.** Патч `notify` из Zed переопределит `notify` для **всего графа**, включая наш watcher. Не копировать его вслепую, сначала сравнить версии и поведение. То же для `calloop`, `scratch`, `libwebrtc`, `livekit`: это не нужно gpui для десктопного приложения без WebRTC.

**Git-зависимости, которые тянутся из графа** (все опциональны, но `font-kit` включён по умолчанию у gpui):
- `font-kit` — форк Zed, MIT OR Apache-2.0; включён в `default` gpui на macOS;
- `xim` — форк `xim-rs`, MIT; тянется через `x11` на Linux;
- `wasm_thread` — форк, Apache-2.0 OR MIT; только wasm;
- `scap` (захват экрана), `async-tar`, `proptest` — лицензии не проверены.

**deny.toml:** git-источники запрещены по умолчанию (`unknown-git = "deny"`). Нужно явно разрешить их URL. Список собрать из `cargo metadata` после первого резолва. Синтаксис ключа `allow-git` проверить по документации cargo-deny 0.20.2.

**Конфиг сборки.** В Zed есть `.cargo/config.toml` с `rustflags` (`symbol-mangling-version=v0`) и `[env] MACOSX_DEPLOYMENT_TARGET = "10.15.7"`. Потребитель это не наследует. Значения — выбор Zed; свой `MACOSX_DEPLOYMENT_TARGET` задаём сами. `tokio_unstable` в gpui-крейтах не используется (проверено).

## 2.4. Вариант B: снимок `gpui-pre` с crates.io (удобно, но доверие к издателю)

**Cargo.toml:**
```toml
[workspace.dependencies]
gpui          = { package = "gpui-pre",          version = "=0.3.8" }
gpui_platform = { package = "gpui-pre-platform", version = "=0.3.8", features = ["font-kit", "wayland", "x11"] }
```
Имя в коде остаётся `gpui` и `gpui_platform`. Названия features `gpui-pre-platform` перед использованием сверить с его `Cargo.toml`.

**Чем это удобно:** нет git-источников, `deny.toml` не меняем, lock полностью registry.

**Чем это опасно:**
- Издатель — частное лицо, не Zed. Нужен ADR по доверию.
- Снимок собирает `async-task` 4.7 с crates.io. В Zed на том же коммите стоит **патч** `async-task`, и публичные сигнатуры `runnable.rs` у них совпадают, а внутренняя реализация waker и drop — нет. Поведение executor может отличаться от того, что тестирует Zed. Опубликованного аналога патча (`zed-async-task`) на crates.io нет (404).
- Сверка с Zed обязательна при каждом обновлении.

**Сверка снимка с Zed (проверенный процесс):**
```bash
SHORT=279fe07
# 1. полный SHA из страницы коммита
FULL=$(curl -sSL https://github.com/zed-industries/zed/commit/$SHORT | grep -oE '/zed-industries/zed/commit/[0-9a-f]{40}' | head -1 | grep -oE '[0-9a-f]{40}')

# 2. blobless sparse-клон нужного коммита
git init zed-check && cd zed-check && git remote add origin https://github.com/zed-industries/zed.git
git fetch --depth 1 --filter=blob:none origin "$FULL" && git sparse-checkout init --cone
git sparse-checkout set crates/gpui crates/gpui_macos crates/gpui_linux crates/gpui_windows crates/gpui_platform
git checkout -q FETCH_HEAD && cd ..

# 3. снимок с crates.io
curl -sSL -o gpui-pre.crate https://static.crates.io/crates/gpui-pre/gpui-pre-0.3.8.crate && tar -xzf gpui-pre.crate
diff -rq zed-check/crates/gpui/src gpui-pre-0.3.8/src
```
Ожидаемый результат на 2026-10-09: различается только `action.rs` (относительные пути в `actions!`). Любое другое различие — остановиться и разобраться.

**Важно:** `gpui-component` 0.7.1 использует `gpui-pre`. Если берём его, gpui должен быть `gpui-pre`, а не `gpui 0.2.2` и не git-Zed.

## 2.5. Что выбрать

| Ситуация | Вариант |
|---|---|
| Прототип, личный проект, быстрый старт | B (`gpui-pre`) с проверкой SHA |
| Продукт с политикой «только официальный источник» | A (git rev тега) |
| InkVault сейчас | `gpui-pre` 0.3.9 из crates.io (ADR-0253) |

## 2.6. Отличия свежего gpui/Zed от gpui 0.2.2 (проверено по исходникам)

| Область | gpui 0.2.2 (crates.io, 2025-10) | Zed v1.23.2 / снимок 0.3.9 | Что это значит на практике |
|---|---|---|---|
| Источник | опубликован один крейт `gpui` | git-монорепо (A) или крейты `gpui-pre-*` (B) | вариант A требует git-зависимостей и `[patch]` |
| Структура | платформы внутри `gpui` | `gpui` + `gpui_platform` + `gpui_macos`/`linux`/`windows`/`wgpu`/`web`/`apple` | ищите платформенный код в другом крейте |
| Точка входа | `Application::new()` | `gpui_platform::application()` (в main `Application::new()` отсутствует) | переписать `main` |
| Рендер macOS | blade-graphics | собственный Metal-путь в `gpui_macos`, без blade | все замеры старой версии не переносятся |
| Рендер Linux | blade | wgpu через `gpui_wgpu` | новая зависимость, проверить драйверы GPU на целевых машинах |
| Рендер Windows | DirectX + fxc | DirectX + fxc (`gpui_windows/build.rs`) | `GPUI_FXC_PATH` по-прежнему нужен |
| Таймеры | `gpui::Timer::after` | `gpui::Timer` не экспортируется; `cx.background_executor().timer(d)` возвращает `Task<()>` | вызовы `Timer::after` в InkVault заменены (итерация 111) |
| `on_reopen` | inert на Linux/Windows | реализован на всех бэкендах | снимается ограничение §35 |
| Tooltip | нет задержки | `tooltip_show_delay` и `hoverable_tooltip` | placement всё ещё не настраивается |
| Clipboard | `String`, `Image` | `String`, `Image`, `ExternalPaths` | HTML по-прежнему только через платформенный код |
| `taffy` | `=0.9.0` | `=0.13.0` (workspace main) | layout поведения может отличаться |
| `ListScrollEvent` | поля `visible_range`, `count`, `is_scrolled` | добавлено `is_following_tail` | для читателей полей несущественно |
| Форки | нет | Zed-форки `font-kit`, `xim`, `scap`, `async-tar`, `wasm_thread` | добавить в `deny.toml` |
| Toolchain | 1.98.0 (InkVault) | 1.98.1 (main) | InkVault запинен на 1.99.1 через `scripts/cargo_toolchain.sh` |
| Лицензия графа | Apache-2.0 | Apache-2.0 у платформенного графа; `ui`, `theme`, `terminal`, `component` — GPL-3.0-or-later | не тянуть Zed-UI в закрытый код |

## 2.7. Грабли, проверенные на исходниках

1. **Реентерабельность `ListState`.** `scroll_handler` вызывается внутри `borrow_mut` (тег, `elements/list.rs:1605`). В обработчике нельзя читать или менять тот же `ListState`. Откладывать действие на следующий кадр или через `cx.spawn`. Падение итерации 59 ровно из-за этого.
2. **Паника hover-стиля.** Два `.hover(...)` на одном stateful-элементе вызывают панику «hover style already set» (тег, `elements/div.rs:845`). Объединять стили в одно объявление.
3. **Placement tooltip не настраивается.** `tooltip_show_delay` есть, а выбор стороны (above/below/right) — нет. Для точного позиционирования свой overlay.
4. **HTML в буфере обмена не поддерживается.** `ClipboardEntry` — только `String`, `Image`, `ExternalPaths`. Для rich paste нужен платформенный код, как в ADR-0038 (`unsafe` ограничен одним модулем).
5. **README с `version = "*"`.** Пример в README тега рассчитан на публикацию. Для git-варианта заменить на `git` + `rev`. `gpui_platform` под официальным именем на crates.io не публиковался.
6. **Сборка на macOS требует полный Xcode.** `gpui_apple/build.rs` компилирует Metal-шейдеры. Одних Command Line Tools по README недостаточно.
7. **Сборка на Windows требует `fxc.exe`.** `gpui_windows/build.rs` ищет его через `GPUI_FXC_PATH`, `where.exe` или Windows SDK, иначе паника.
8. **Linux: нужен хотя бы один из `wayland` или `x11`.** Они включают рендерер и текстовую систему. Системные dev-библиотеки, которых потребует сборка, проверить на чистой машине (в этой проверке не выполнено).
9. **Pre-1.0.** README прямо говорит о частых breaking changes между версиями. Поэтому версия фиксируется SHA или точным `=`, а обновление — отдельным PR.
10. **Не смешивать источники gpui.** См. §2.4 про `gpui-component`.
11. **Не копировать патчи Zed без проверки** (см. §2.3, `notify`).
12. **Старые бенчмарки не переносятся.** Новый рендерер меняет производительность; снимайте свои замеры на своей машине.

## 2.8. Архитектура высокопроизводительного приложения на gpui

Правила общие, из опыта InkVault и из foundation research. Они не зависят от версии gpui.

1. **Только слой приложения знает о gpui.** Ядро (редактор, индекс, файловая логика) — без gpui. Так легче тестировать и заменить UI.
2. **Состояние.** Изменяемое состояние живёт во владении UI-модели (`Entity`). Фоновые задачи получают immutable snapshot с revision. Результат публикуется только если revision актуален. Не использовать глобальный `Arc<RwLock<AppState>>`.
3. **Списки и виртуализация.** `ListState` с `splice`/`reset` при изменении числа и высоты элементов. Не вызывать `measure_all` на больших списках. Высоту элемента менять только через уведомление списка.
4. **Ввод и IME.** Реализовать `EntityInputHandler` / `ElementInputHandler`. Диапазоны из платформы приходят в UTF-16, внутреннее представление держать отдельно (InkVault: UTF-8 байты). IME — релиз-блокер для текстового редактора.
5. **Фон.** `cx.spawn` для связки с UI, `background_executor().spawn` для тяжёлой работы, `background_executor().timer(d)` для задержек. Тяжёлое ни в коем случае не на главном потоке.
6. **Отрисовка.** Кастомная отрисовка через `canvas`. Кешировать shaped-строки. Не рисовать то, что вне viewport. Ограничивать overdraw. Профилировать, а не предполагать.
7. **Тесты.** `#[gpui::test]` и `TestAppContext`. Для запуска без окна — `gpui_platform::headless()` (README тега). Ядро тестировать headless, GUI-smoke минимальный.
8. **Профиль сборки.** Для ускорения зависимостей, как в `Cargo.toml` InkVault: `[profile.dev.package."*"] opt-level = 2`. Для gpui-крейтов, которые монорфизируются в вашем коде, отдельно проверить `profiling`-профиль.
9. **Единый источник gpui** во всём графе (см. §2.4).

## 2.9. Примеры типов приложений

**Эмулятор терминала (Warp-подобный).**
- Zed `terminal` — GPL-3.0-or-later. Не брать, если продукт закрыт.
- Для VT-парсера и сетки кандидат — `alacritty_terminal` (crates.io 0.26.0, лицензия Apache-2.0 по метаданным). Транзитивные лицензии не проверены.
- PTY — выбрать отдельный крейт и проверить лицензию (не проверено в этом исследовании).
- Отрисовка сетки через `canvas`, кеш shaped-строк по строкам, ввод через `EntityInputHandler`.
- Warp закрытый: брать только UX-ориентиры, код не смотреть и не копировать.

**Локальный поисковик по файлам.**
- Обход: `ignore` (лицензия проверить), watcher: `notify` (как в InkVault).
- Поиск по именам: `nucleo` (MPL-2.0, нужно решение по политике лицензий, см. foundation §14).
- Полнотекст: SQLite FTS5 через `rusqlite` с `bundled`, как в `search-index` InkVault.
- Индексация в фоне, отмена устаревших запросов через generation, финальная проверка результата по актуальному файлу.

**Заметки в стиле Obsidian.** Использовать foundation research и handbook InkVault напрямую.

**Любое высокопроизводительное приложение.** Чеклист:
- источник gpui зафиксирован SHA или `=`-пином и записан в ADR;
- git-источники разрешены в `deny.toml` явно;
- платформенные требования (Xcode, fxc, wayland/x11) проверены на CI-машинах;
- ни одного `Timer::after`, `Application::new()` и `gpui::Timer` в коде;
- бенчмарки на своей машине сохранены как baseline;
- тесты ядра headless.

## 2.10. Сопровождение: как следить за upstream без авто-обновлений

1. Раз в месяц: `git ls-remote --tags` по Zed, новый стабильный тег — в список кандидатов.
2. Для варианта B: раз в неделю проверять новые `gpui-pre` версии и сверять с Zed (§2.4).
3. Апгрейд — отдельный PR по процедуре handbook §28.2: только версия и необходимые правки, `Cargo.lock`, `cargo tree -d`, `cargo deny check`, тесты, smoke на Unicode и IME, бенчмарк до/после, короткая заметка о API.
4. Без auto-merge для gpui и форков.

---

# Приложение A. Источники и команды

Все проверки выполнены 2026-10-09 без запуска кода из интернета: скачивались манифесты, исходники, теги, RustSec-база (shallow clone), без `cargo build` и без `build.rs`.

| Что | Источник |
|---|---|
| gpui 0.2.2 версии, даты | `index.crates.io/gp/ui/gpui`; `crates.io/api/v1/crates/gpui` |
| gpui-pre версии, владелец, описание | `crates.io/api/v1/crates/gpui-pre` (+ `/owners`, `/versions`) |
| gpui-pre 0.3.8 исходники | `static.crates.io/crates/gpui-pre/gpui-pre-0.3.8.crate` |
| gpui-pre-macos/platform/wgpu | `static.crates.io/crates/gpui-pre-*/...` |
| gpui-component 0.7.1 зависимости | `index.crates.io/gp/ui/gpui-component` |
| Теги Zed и даты релизов | `git ls-remote --tags https://github.com/zed-industries/zed.git`; `github.com/zed-industries/zed/releases/tag/<tag>` |
| Тег v1.23.2 (SHA `c0199504…`) | sparse-клон `--branch v1.23.2` |
| Коммит 279fe07 (`279fe070…`, 2026-10-04) | sparse-клон по полному SHA |
| main (SHA `5f08939a`, 2026-10-09) | sparse-клон main |
| `[patch.crates-io]` Zed | корневой `Cargo.toml` тега и коммита 279fe07 |
| async-task 4.7.1 vs форк Zed | `static.crates.io/crates/async-task/...` и `codeload.github.com/smol-rs/async-task/tar.gz/b4486cd...` |
| wasmtime advisories | `github.com/rustsec/advisory-db` (shallow clone), каталог `crates/wasmtime` |
| wasmtime 48.x в индексе | `index.crates.io/wa/sm/wasmtime` |
| UI-лицензии Zed | `crates/{ui,theme,terminal,component,ui_macros}/Cargo.toml` тега |

**Команды сверки, которые можно повторить:**
```bash
# версия gpui по тегу и его SHA
curl -sS https://raw.githubusercontent.com/zed-industries/zed/v1.23.2/crates/gpui/Cargo.toml | grep -m1 '^version'
git ls-remote --tags https://github.com/zed-industries/zed.git | grep 'v1.23.2'

# публикации gpui на crates.io
curl -sS https://index.crates.io/gp/ui/gpui | tail -n 3

# advisories для нашей версии wasmtime
#   в каталоге advisory-db/crates/wasmtime: RUSTSEC-2026-0315/0316/0325/0326/0327
#   patched: >=48.0.3 / >=48.0.4 ; версия 48.0.5 покрывает все
```

# Приложение B. Что должно попасть в implementation handbook

1. **§5.1:** исправить утверждение про ztracing (сейчас — Apache-2.0 по манифестам тега v1.23.2; на момент research — GPL). Добавить строку про сторонний снимок `gpui-pre` как допустимый, но требующий ADR источник.
2. **§28.1:** добавить три уровня источников: официальный crates.io, официальный git по SHA тега, сторонний снимок (только по ADR). Правило «один источник gpui в графе».
3. **§28.2:** конкретизировать процедуру для git-варианта: SHA в ADR, копирование `[patch.crates-io]` из того же SHA, явное разрешение git-источников в `deny.toml`, проверка `notify`-патча на отсутствие конфликта с нашим watcher.
4. **§35 (ограничения GPUI 0.2.2):** обновить таблицу: `on_reopen` — снимается в новой версии; `tooltip_show_delay` — появился; placement tooltip, hover-паника, HTML-буфер и реентерабельность `ListState` — не решаются новой версией.
5. **Новый ADR-0065** (номер свободный): «Остаёмся на gpui 0.2.2 из crates.io; пересмотр по триггерам §1.4 части 1». Номер и текст согласовать перед записью.
6. **Срочный PR (не ADR):** `wasmtime` → `=48.0.5` с прогоном тестов плагинов и `cargo deny`. Отдельно проверить по коду, как `plugin-runtime` использует fuel и component-async, и записать вывод.
7. **Risk register:** добавить «реентерабельность ListState scroll_handler» (Medium/High, митигация: отложенная обработка); «зависимость от стороннего снимка gpui» (если когда-либо), «advisory в wasmtime» (High до обновления).
8. **Остаётся незакрытым:** `cargo build`/`test`/`deny` в CI на текущем 0.2.2 — при последней итерации `cargo deny` не запускался (iteration 59). Это надо закрыть до любого апгрейда.
