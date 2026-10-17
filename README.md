# 🖋️ InkVault

**Быстрый нативный Markdown‑заметочник на Rust:** по модели работы он близок к Obsidian, по
редакторным привычкам берёт идеи у Sublime Text и VS Code, а расширение возможностей строит через
изолированные WASM Component‑плагины с host-owned API — в духе безопасной plugin‑архитектуры Zed.
Vault остаётся обычной папкой с `.md` и изображениями: заметки принадлежат пользователю, а не базе
данных приложения.

<p align="center">
  <img src="assets/screenshot.webp" alt="InkVault — основное окно" width="920">
</p>

InkVault ориентирован на большие локальные коллекции, низкую задержку интерфейса, предсказуемое
сохранение и расширяемость без встраивания браузера/Node.js в основной процесс. В проекте также есть
поэтапный слой совместимости с Obsidian: semantic **Automation API preview** и ограниченный
декларативный compatibility‑набор для переносимых plugin‑workflow. Это не обещание запуска
произвольного `main.js`, DOM/CSS/Node API оригинальных плагинов без адаптации.

## ✨ Что уже умеет InkVault

- 🗂️ **Обычные vault‑папки** — Markdown и изображения без обязательного proprietary storage;
  `.inkvault/vault.json` содержит только небольшую неавторитетную metadata‑часть.
- ⚡ **Нативный Rust/GPUI UI** — activity rail, sidebar, вкладки‑navigation flows, command bar,
  многoоконный режим, темы, масштабы и настраиваемая типографика. Встроено шесть семейств палитр
  (Classic, Aurora, Horizon, монохромный Simplenote, Catppuccin, Rosé Pine), у каждого варианта
  контраст текста не ниже 4.5:1.
- ✍️ **Source-preserving Markdown Live Preview** — редактирование исходного Markdown без скрытого
  преобразования документа, fenced code, списки, форматирование и reading mode.
- 🅰️ **Автокоррекция по границе слова** — исправление опечаток и раскладки, капитализация первого
  слова предложения (новую строку и маркер списка считаем началом блока), popup с отменой и undo,
  собственный словарь vault‑а; работает и без системной проверки орфографии.
- 🔎 **Spotlight + Smart Search** — Nucleo для навигационных кандидатов и SQLite FTS5/BM25 для
  полнотекстового поиска; поиск остаётся derived‑индексом и может быть перестроен.
- 🧭 **Minimap и виртуализированный редактор** — один источник scroll state, bounded rendering и
  диагностируемый render hot path.
- 💾 **Безопасное сохранение** — autosave, BLAKE3 expected-base fingerprints и явный conflict state
  вместо тихой перезаписи изменённого снаружи файла.
- 🌿 **Git‑интеграция** — status, commit/history/restore и rename‑flow с `git mv`, не захватывающий
  посторонние staged изменения.
- 🪟 **Managed external files** — открытие отдельных UTF‑8 файлов через контролируемое временное
  workspace с ограничениями размера и конфликтами outward save.
- 🔌 **WASM Component plugins** — локальная установка, enable/disable/remove, bounded execution,
  декларативные capability/transport contracts и host‑owned UI/preview.
- 🧹 **Reference plugin `markdown-cleanup`** — пример DocumentTransform‑компонента и маленького Rust SDK.
- 🔊 **Read Aloud / TTS** — system voice, Edge Read Aloud, Gemini, OpenAI и local OpenAI‑compatible
  providers; отдельный bundled WASM adapter умеет работать с нашим VoxCPM2 сервером.

## 🧩 Плагины и совместимость

Production plugin boundary — **WASM Component Model** через Wasmtime 48 (Cranelift/Pulley) и WIT.
Guest не получает прямой доступ к GPUI, произвольному filesystem, сокетам, процессам, credential store
или audio device. Вместо этого компонент возвращает ограниченный plan, а host проверяет policy и
выполняет разрешённую операцию сам.

Сейчас в репозитории есть два законченных вертикальных примера:

- `plugins/markdown-cleanup` → `inkvault:document-transform`;
- `plugins/read-aloud` → `inkvault:tts-provider@0.1.0`.

Для Obsidian‑экосистемы проект придерживается **workflow compatibility**, а не эмуляции Electron.
`crates/app/src/plugins/automation` содержит host-side semantic API preview: document handles,
revision-safe edits, metadata/frontmatter, events, bounded storage, commands и declarative UI.
Активация более широкого compatibility ABI остаётся gate‑controlled: arbitrary JS/DOM/Node.js и
прямой доступ к `.obsidian` не считаются поддерживаемым контрактом.

## 🧱 Технологический стек

| Область | Технологии |
|---|---|
| Язык | Rust 2024, pinned **1.98.0**, `unsafe_code = "forbid"` |
| Desktop UI | **GPUI 0.2.2** |
| Editor / parsing | `floem-editor-core`, Tree-sitter Markdown, rope/source projections |
| Поиск | **SQLite FTS5** (`rusqlite`, bundled), BM25, Nucleo |
| Plugins | **Wasmtime 48**, Component Model, WASI P2, Cranelift/Pulley, WIT |
| Persistence | atomically replaced JSON metadata/session + disposable SQLite derived stores |
| File watching | `notify-debouncer-full` |
| Integrity | BLAKE3 fingerprints |
| Tooling | Cargo + `just`, `cargo-deny`, `cargo-about`, `cargo-packager` |
| TTS | host scheduler/cache + WASM providers |

## 🗺️ Структура репозитория

```text
crates/app/             GPUI shell, editor UI, Git, plugins, Read Aloud, platform adapters
crates/core/            document/vault/session/speech domain logic
crates/search-index/    SQLite FTS5 index и query pipeline
crates/plugin-runtime/  Wasmtime Component host и policy limits
crates/markdown-cleanup/reference transform engine
plugins/                standalone WASM plugin examples
sdk/                    WIT + Rust authoring SDK
docs/architecture/      handbook, research, implementation plans
docs/adr/               принятые Architecture Decision Records
docs/iteration_reports/ отчёты итераций и проверок
scripts/                source audit, packaging и developer helpers
```

## 🚀 Быстрый старт

### ### Требования

- Rust toolchain из `rust-toolchain.toml` (**1.98.0**);
- Cargo;
- `just` — рекомендуемый task runner;
- platform dependencies, необходимые GPUI и audio/player tooling на вашей ОС.

На Windows дополнительно нужны **Visual Studio Build Tools** с workload «Desktop development with C++»
и **Windows SDK**: GPUI 0.2.2 компилирует свои шейдеры через `fxc.exe` из SDK, а иконку и блок
версии в `.exe` встраивает `rc.exe` из того же SDK. Оба находятся автоматически —
`scripts/windows_fxc.sh`; при желании путь можно задать самому через `GPUI_FXC_PATH`.

Сборка работает из Git Bash, MSYS2 и из WSL: в WSL оболочка сообщает `Linux` и своего Rust не имеет,
поэтому тулчейн ищется через Windows-интероп (`scripts/cargo_toolchain.sh`), а пути к cargo
приводятся к виндовым.

Подготовить инструменты и зависимости:

```bash
just bootstrap
```

Запустить launcher:

```bash
just dev
```

Или сразу открыть vault:

```bash
just dev -- /absolute/path/to/vault
```

При первом открытии InkVault может создать `.inkvault/vault.json`. Search DB и остальные rebuildable
cache не складываются внутрь пользовательского vault как источник истины.

## 🛠️ Разработка

Основной quality pipeline:

```bash
just fmt-check
just clippy
just test
just audit-source
just deny
just check
```

`just check` объединяет source audit, форматирование, Clippy, workspace tests и dependency policy.
`source-audit.sh` проверяет архитектурные/package invariants, но сам по себе **не заменяет** Rust
compiler, unit tests и target GUI verification.

Полезные режимы запуска:

```bash
just dev                  # обычный dev build
just debug-dev            # render telemetry + debug assertions
just perf-dev             # release-shaped profiling build
just build-release        # release workspace build
just package-current      # package под текущую поддерживаемую ОС
just package-macos        # .app + .dmg + portable .zip в dist/ (macOS)
just package-windows      # папка программы + .zip в dist/windows-<arch>/ (Windows)
just verify-windows       # перепроверить уже собранные Windows-артефакты
```

Windows-сборка портативная: `dist/windows-<arch>/InkVault/` — готовая к запуску папка
(`InkVault.exe` со встроенной иконкой), рядом лежат `.zip` с тем же содержимым, `.sha256` и
`INSTALL.txt`. Установщика нет: всё, что приложение пишет (настройки, сессия, логи, индекс поиска),
лежит в per-user каталоге данных, а не рядом с `.exe`.

Для очистки только собственных workspace artifacts с сохранением дорогого dependency graph:

```bash
just clean
```

Полный reset `target/` и standalone plugin build trees:

```bash
just clean-full
```

## 🧪 Разработка WASM‑плагина

Reference transform plugin:

```bash
cd plugins/markdown-cleanup
just setup
just test
just build
```

Read Aloud provider plugin:

```bash
cd plugins/read-aloud
just setup
just test
just build
```

Получившийся `dist/` устанавливается через **Settings → Community Plugins → Install local plugin**.
Canonical WIT хранится в корневом `wit/`; копии SDK/example проверяются на byte identity source audit'ом.
Подробнее: [`sdk/rust/README.md`](sdk/rust/README.md),
[`plugins/markdown-cleanup/README.md`](plugins/markdown-cleanup/README.md) и
[`plugins/read-aloud/README.md`](plugins/read-aloud/README.md).

## 🔐 Модель безопасности и данных

InkVault не считает filesystem watcher источником истины. Перед записью save pipeline сравнивает
текущий on-disk fingerprint с base revision; внешний конфликт показывается пользователю. Symlink и
external-file paths проходят отдельные policy paths.

Plugin guest также не является authority: network origins и secret slots объявляются в manifest,
пользователь подтверждает provider disclosure, а credential хранится host'ом в OS credential store.
WASM output, request/response bytes, execution lanes и transport timeout имеют явные bounds.

## 📚 Архитектура

Начинать знакомство с внутренностями лучше отсюда:

- [`docs/architecture/inkvault-implementation-foundation-handbook-v1.md`](docs/architecture/inkvault-implementation-foundation-handbook-v1.md) — архитектурная конституция;
- [`docs/adr/README.md`](docs/adr/README.md) — принятые решения и их эволюция;
- [`docs/build/verification.md`](docs/build/verification.md) — target verification/gates;
- [`docs/release/cross-platform-packaging.md`](docs/release/cross-platform-packaging.md) — packaging;
- [`docs/iteration_reports/`](docs/iteration_reports/) — что менялось и какие проверки реально запускались.

## 🤝 Вклад в проект

Изменения должны сохранять текущие ownership boundaries: один canonical document model, один scroll
source of truth, rebuildable search index, host-owned plugin capabilities и явные revision checks на
асинхронных границах. Архитектурное изменение сначала оформляется ADR/handbook delta, затем кодом.

Перед PR/передачей iteration artifact запускайте `just check` на машине с pinned toolchain и отдельно
проверяйте затронутый desktop/audio/platform flow вручную. Наличие успешной компиляции не считается
доказательством корректности runtime поведения.
