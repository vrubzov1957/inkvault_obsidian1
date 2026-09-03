# InkVault — Bootstrap Report v1

> **Historical pre-compiler report.** This file describes the first generated bootstrap before the real macOS compiler run in `docs/build/evidence/boot-fix-macos-2026-09-03.md`. For the corrected source and current handbook-gate audit, use `docs/build/bootstrap-fix-report-v1.md`. Do not use this report as current build status.

**Дата:** 2026-09-03  
**Артефакт:** `inkvault-bootstrap-v1.zip`  
**Архитектурный authority:** `inkvault-implementation-foundation-handbook-v1.md`  
**Мотивационный источник:** `inkvault-foundation-research-v2.md`  
**UI reference:** `ink-ref.png` (2048×1348)

## 0. Статус без эвфемизмов

Репозиторий содержит **содержательный end-to-end proof-of-concept исходного кода**, а не набор snippets и не skeleton: 3 workspace crates, 85 Rust source files и около 4.1k строк Rust, GPUI shell, vault scanner/watcher/reconcile, editor adapter, live-preview `DisplayMap`, atomic autosave/conflict model, Quick Open, SQLite FTS5 actors, session/settings, diagnostics, CI/release recipes, integration/property/golden tests и benchmark executables.

Однако этот runtime **не содержит Rust toolchain** (`cargo`, `rustc`, `just`, `cargo-deny`, `cargo-packager` отсутствуют), а внешняя установка toolchain недоступна. Поэтому я не мог честно выполнить `cargo generate-lockfile`, compile, tests, clippy, cargo-deny, launch GPUI или packaging. `Cargo.lock` намеренно **не сфабрикован**.

Следствие: этот артефакт нельзя назвать *build-certified* или *MVP-complete по §33 handbook*. Он является полноценной исходной bootstrap/PoC реализацией вертикального среза с явно перечисленными незакрытыми gates. Первый запуск на машине с Rust 1.98.0 должен начинаться с Gate 0 и исправления любых реальных compiler/API errors, не с нового проектирования архитектуры.

---

# 1. Что реализовано

## 1.1. Repository foundation

Создан workspace:

```text
inkvault-bootstrap-v1/
├─ Cargo.toml
├─ rust-toolchain.toml
├─ Justfile
├─ deny.toml
├─ about.toml / about.hbs
├─ packager.json
├─ README.md
├─ CHANGELOG.md
├─ crates/
│  ├─ app/
│  ├─ core/
│  └─ search-index/
├─ fixtures/
├─ benches/
├─ scripts/
├─ docs/
│  ├─ architecture/
│  ├─ adr/
│  ├─ build/
│  ├─ release/
│  └─ ui/
└─ .github/
   ├─ dependabot.yml
   └─ workflows/
```

Граница handbook сохранена:

- только `crates/app` зависит от GPUI;
- domain/editor/vault/save/DisplayMap живут в `crates/core`;
- SQLite не протекает в app/core и изолирован в `crates/search-index`;
- Tokio не добавлен;
- web runtime не добавлен;
- второй search engine не добавлен.

Foundation pins в root manifest:

- `gpui = =0.2.2`;
- `floem-editor-core = =0.2.0`;
- `tree-sitter = =0.26.13`;
- `tree-sitter-md = =0.5.3` с parser feature;
- `rusqlite = =0.40.2` + bundled SQLite;
- `notify-debouncer-full = =0.7.0`;
- `atomic-write-file = =0.3.1`;
- `nucleo = =0.5.0`.

`rust-toolchain.toml` фиксирует Rust `1.98.0`, `rustfmt`, `clippy`.

### Известный Gate 0 blocker

`Cargo.lock` отсутствует: в текущем окружении нет `cargo`, а разрешать dependency graph вручную было бы фальсификацией. CI специально проверяет наличие lockfile, поэтому до его честной генерации Gate 0 считается failed.

---

## 1.2. Открытие vault и `.inkvault`

Реализован launcher flow:

- если CLI path не указан и last vault отсутствует — открывается отдельное компактное launcher window;
- `Open folder as Vault` использует platform path prompt GPUI;
- при наличии last vault bootstrap пытается открыть его автоматически;
- workspace открывается отдельным GPUI window;
- recent/last vault сохраняется в app settings.

По текущему запросу пользователя добавлено осознанное отклонение от исходного handbook: при первом открытии создаётся:

```text
<vault>/.inkvault/vault.json
```

`vault.json` содержит только минимальные метаданные InkVault (`schema`, opaque vault id, creation time, InkVault version). Папка:

- скрыта/игнорируется scanner'ом;
- не является source of truth;
- не содержит SQLite index;
- не нужна для чтения Markdown content;
- не модифицирует `.obsidian`.

Это зафиксировано в `docs/adr/0001-vault-metadata-folder.md`.

Derived state остаётся снаружи vault, в platform cache directory.

---

## 1.3. Vault tree

`crates/core/src/vault` реализует:

- root/path model;
- background scan;
- folders;
- `.md` notes;
- PNG/JPEG/WebP/GIF entries;
- deterministic sorting;
- ignore `.git`, `.obsidian`, `.inkvault`;
- no symlink recursion;
- stable in-process `FileId` при reconcile того же path;
- create note;
- create folder;
- rename/move domain operations;
- deletion через OS Trash без permanent-delete fallback;
- filesystem lock на machine-local cache для одного writable process;
- watcher + reconcile;
- external create/change/delete detection model.

UI слева строит activity rail + dense tree с folders/notes/images, expanded folders и selection.

### POC gap

Tree UI сейчас проводит open/create note/folder. Rename/move/trash реализованы в domain API, но не все команды выведены в готовое context-menu/picker interaction. Поэтому этот подпункт полного handbook MVP не считается завершённым.

---

## 1.4. Editor core

Editor adapter использует re-export rope family из `floem-editor-core` и не вводит второй rope type.

Реализованы:

- UTF-8 byte canonical offsets;
- rope-backed source;
- revisions;
- insert/delete/backspace;
- grapheme-left/right movement;
- selection;
- clipboard source semantics в app actions;
- undo/redo snapshot history для PoC;
- line/offset lookup;
- LF/CRLF handling;
- UTF-8 BOM preservation;
- invalid UTF-8 rejection;
- file load + fingerprint boundary в core;
- `CoordinateMapper` byte ↔ UTF-16 через `Utf16CodeUnitsMetric`, без второго синхронизируемого UTF-16 дерева.

### POC deviation

Undo/redo в этом bootstrap — bounded snapshot history вокруг editor adapter, а не окончательно интегрированная grouped upstream Buffer history. Public revision/source contracts оставлены такими, чтобы эту деталь заменить локально.

### Native input gap

Текущий app key loop поддерживает обычные key chars, navigation, clipboard, undo/redo, но **не реализует GPUI `EntityInputHandler`/custom-element input handler** с marked-text/candidate geometry. Поэтому Japanese/macOS IME из Gate 1 не считается реализованным. Это implementation blocker, а не документационный пункт.

Mouse click сейчас выбирает позицию на line-level boundary, а не полный x-coordinate shaped-text hit test; drag-selection не закрыт.

---

## 1.5. Markdown / Live Preview

Core содержит:

- `tree_sitter_md::MarkdownParser` / `MarkdownTree` worker;
- syntax snapshot model;
- wikilink overlay scanner;
- `DisplayMap`/`VisualRun`;
- source→visual / visual→source hit-test helpers;
- projection cache boundary;
- golden/property-oriented tests.

POC projection отображает:

- headings;
- bold;
- italic;
- strikethrough;
- inline code;
- block quote marker hiding;
- Markdown link label с hidden target syntax;
- `[[wikilink|alias]]`;
- image syntax как replacement object label;
- raw current editing line, formatted other lines.

Визуальная проекция не переписывает Markdown source.

### POC gaps

- App render path пока строит lightweight lexical DisplayMap непосредственно из current source; incremental `MarkdownTree` worker существует, но не подключён как live projection authority в workspace loop.
- Fenced blocks/list/task-list styling не доведены до полного handbook visual set.
- Image replacement сейчас текстовый placeholder `IMAGE · ...`; реальный decoded GPUI image paint не подключён.
- Markdown/wikilink resolver есть в core, но click navigation из rendered run не полностью wired.

Поэтому Gate 2/6 нельзя считать закрытыми.

---

## 1.6. Viewport

UI имеет scrollable editor viewport, dense sidebar и bounded-width document column.

Но текущий PoC создаёт visual lines для всего открытого source snapshot. GPUI `List` semantic/chunk virtualization из handbook ещё не подключён.

Следствие: 5 MiB / 100k-line Gate 3 **failed by implementation inspection**, и whole-document render path должен быть заменён до заявления о performance MVP.

Это самый важный performance gap после native input.

---

## 1.7. Autosave, atomic writes, conflicts

Реализованы:

- autosave debounce `500 ms`;
- immutable revision snapshot save requests;
- dedicated bounded save worker;
- full BLAKE3 + length fingerprint;
- expected-base compare перед commit;
- atomic replacement через `atomic-write-file`;
- symlink refusal;
- states `Clean / Dirty / Saving / Conflict / Error / Missing`;
- old-save completion не делает более новый revision clean;
- external dirty change переводит document в conflict;
- `Keep Mine` требует явной conflict action;
- `Reload Disk`;
- `Save Copy` через platform path prompt;
- user-visible persistent conflict banner;
- save/index event separation.

### POC gap

Tab-close path умеет ждать/flush save, но завершённый whole-application quit interception с ожиданием durable outcome не подключён к platform close lifecycle. Поэтому Gate 4 в полном виде не закрыт до реального test/GUI pass.

---

## 1.8. Watcher / reconciliation

Реализован `notify-debouncer-full` с handbook debounce `100 ms`, bounded event channel и reconcile model.

Правило сохранено:

> watcher event = hint; filesystem state = truth.

После watcher hint PoC делает safe full-root reconcile. Это намеренно проще оптимального affected-subtree reconcile и подходит для bootstrap correctness; после benchmarks его можно сузить без изменения контрактов.

---

## 1.9. Quick Open

Core содержит Nucleo-backed in-memory path matcher:

- filename/path corpus;
- interactive fuzzy query;
- bounded result set;
- Quick Open overlay в GPUI UI;
- keyboard up/down/enter/escape flow.

MPL-2.0 для Nucleo принят handbook policy и отражён в dependency policy.

---

## 1.10. Full-text indexing/search

`crates/search-index` реализует:

- machine-local SQLite DB вне vault;
- schema version 1;
- `files` table + `notes_fts` FTS5;
- `unicode61` tokenizer;
- BM25 ranking;
- filename/title/body weights 8/4/1;
- title extraction;
- literal-safe query builder;
- one dedicated IndexWriter thread;
- one dedicated SearchWorker/read connection;
- bounded queues;
- `rusqlite::InterruptHandle` reachable outside blocking query thread;
- generation stale-result suppression;
- 75 ms global-search UI debounce;
- snippets;
- current-source re-location для jump-to-match;
- initial background indexing;
- save/external-change incremental index commands;
- corruption/schema mismatch rebuild path;
- DB/WAL/SHM treated as disposable derived files.

Workspace UI содержит global search panel и selection/open flow. Search result open stores pending jump; после note load source match пересчитывается на current content и selection/reveal обновляются.

---

## 1.11. Session/settings

Реализованы versioned JSON settings/session вне vault:

- last vault;
- theme model;
- font size;
- sidebar width;
- open tabs;
- active document/path state;
- expanded tree folders;
- bounded recent cursor/scroll structures.

Запись settings/session выполняется atomic replacement.

### POC gap

Model существует, но полноценный Settings UI для theme/font size ещё не выведен в shell.

---

## 1.12. Diagnostics/logging

Реализованы:

- `tracing` + subscriber/appender boundary;
- optional `--diagnostics`;
- platform log directory;
- non-content-oriented operational events;
- CLI `--clear-derived-cache`;
- error/status messages в shell.

Privacy intent: note bodies не должны логироваться как diagnostic payload.

---

# 2. UI implementation относительно `ink-ref.png`

Референс реально доступен в repo как `docs/ui/ink-ref.png` и имеет размер 2048×1348.

POC ориентирован на его композицию:

- dark native desktop shell;
- activity rail `48`;
- плотная sidebar/tree около `360`;
- tab strip около `48`;
- узкие borders/dividers;
- editor column с max width около `920`;
- body около 16 px;
- более крупные H1/H2/H3;
- pink accent для emphasis;
- blue accent для links;
- bottom status strip;
- tree selection похожей плотности;
- editor занимает правую основную область, без web chrome.

Цвета POC shell:

```text
root      #171a1f
sidebar   #1b1f24
tab       #20242b
selected  #2a2f37
pink      #ff69a6
blue      #4399ff
```

**Pixel parity не заявляется:** приложение не было запущено в macOS GPUI runtime, поэтому rendered font metrics, native titlebar offsets и visual matching не проверены.

---

# 3. Error/conflict behavior

Репозиторий проводит ошибки через domain/AppEvent boundaries вместо panic-driven UI.

Ключевые поведения:

- vault bootstrap error → launcher window с ошибкой;
- note decode/read error → status error, без lossy overwrite;
- invalid UTF-8 → explicit unsupported/error path;
- save failure → document остаётся dirty/error;
- external dirty change → explicit conflict, autosave не должен молча перетереть disk;
- corrupt/index schema mismatch → derived DB rebuild;
- image/open error не должен превращать Markdown source в повреждённый state;
- delete domain path использует OS Trash, permanent fallback отсутствует.

`.inkvault/vault.json` metadata creation/schema failure в текущем bootstrap блокирует opening vault и показывается как bootstrap error. Это совпадает с ADR репозитория.

---

# 4. Concurrency/event model

POC придерживается handbook ownership:

```text
GPUI foreground WorkspaceWindow
    │
    ├─ bounded AppEvent channel ← watcher/reconcile/open/index background work
    ├─ bounded SaveWorker queue/results
    ├─ bounded IndexWriter queue
    └─ bounded SearchWorker queue/results
```

Foreground:

- command/input dispatch;
- small editor mutation;
- active selection/state;
- apply already-produced event/result;
- rendering.

Background/dedicated:

- filesystem scan/read/reconcile;
- watcher;
- atomic save;
- SQLite writer;
- SQLite search;
- initial indexing.

User-driven search carries generation; save carries document revision/base fingerprint. Bounded channels are used instead of unbounded queues.

---

# 5. Build/dev/test/package recipes

`Justfile` является human entry point.

После установки Rust 1.98.0:

```bash
# first bootstrap: generates the real lockfile and fetches exact graph
just bootstrap

# inspect dependency truth
cargo metadata --format-version 1
cargo tree -d

# normal development checks
just fmt-check
just test
just clippy
just deny
just check

# release build
just build-release

# generate 20k/large-note benchmark fixtures
just fixture

# benchmark executables
just bench-core
just bench-search

# run against a disposable vault
just dev /absolute/path/to/vault

# macOS packaging after signing/notarization credentials are configured
just package-macos
```

После первого успешного `just bootstrap` новый `Cargo.lock` должен быть reviewed и committed. Его нельзя оставлять generated-only в дальнейшей разработке.

### Development CLI

```text
inkvault [VAULT_PATH]
inkvault --diagnostics [VAULT_PATH]
inkvault --clear-derived-cache [VAULT_PATH]
```

---

# 6. Tests, fixtures and benchmarks included

## Core tests

- encoding/BOM/line-ending behavior;
- editor property-style edit/undo behavior;
- DisplayMap golden/source mapping behavior;
- vault metadata/scan/reconcile operations;
- safe file I/O boundary;
- save races/conflict behavior.

## Search tests

- query builder;
- index lifecycle/rebuild;
- ranking;
- cancellation/stale behavior.

## Fixtures

- Markdown examples under `fixtures/markdown`;
- generated benchmark-vault target directory kept empty in source archive except marker;
- generator can create synthetic large corpus locally rather than shipping hundreds of MB.

## Bench executables

- `crates/core/examples/bench_editor.rs`;
- `crates/core/examples/generate_benchmark.rs`;
- `crates/search-index/examples/bench_search.rs`.

---

# 7. CI/CD and release

## PR CI

`.github/workflows/ci.yml` contains:

- dependency/lockfile policy job;
- exact Rust 1.98.0 install;
- `cargo fmt --check`;
- `cargo deny` policy;
- macOS / Windows / Ubuntu matrix;
- tests;
- clippy;
- release build;
- Linux native package prerequisites where needed.

CI intentionally fails while `Cargo.lock` is missing. Это правильное поведение до Gate 0.

## Scheduled audit

`.github/workflows/scheduled-audit.yml` additionally runs dependency audit/build/tests and generated benchmark smoke.

## macOS release

`.github/workflows/release-macos.yml` + `packager.json` define:

- Apple Silicon macOS-oriented app/DMG packaging;
- release build;
- tests/clippy/deny/license notices before packaging;
- Developer ID credential import path;
- signed package verification commands;
- Gatekeeper/notarization verification hooks;
- checksums and GitHub release artifact upload.

Updater отсутствует по handbook. `cargo-dist` не добавлен.

**Packaging/signing/notarization NOT-RUN** в текущем Linux runtime.

---

# 8. Проверки — PASSED / FAILED / NOT-RUN

## 8.1. PASSED — свежие проверки в текущем runtime

Static verification log: `/mnt/data/inkvault-static-verification.log`.

На финальном source tree успешно проверено:

1. repo существует;
2. `target/` отсутствует;
3. nested `.git/` отсутствует;
4. `.sqlite`, WAL/SHM и compiled binaries отсутствуют;
5. все 7 TOML files парсятся;
6. все JSON files парсятся;
7. все 3 GitHub workflow YAML files парсятся;
8. обязательные contract/source files присутствуют;
9. в implementation source нет placeholder macros/markers;
10. app UI layer не делает прямой note filesystem I/O;
11. scanner явно игнорирует `.inkvault`;
12. metadata creation wired в bootstrap;
13. autosave debounce = 500 ms;
14. search debounce = 75 ms;
15. watcher debounce = 100 ms;
16. FTS5 + `unicode61` присутствуют в schema;
17. atomic save worker использует `AtomicWriteFile`;
18. UI reference = 2048×1348;
19. PNG app icon = 1024×1024;
20. ICNS распознаётся как Mac OS X icon;
21. lightweight lexer check подтверждает сбалансированные Rust delimiters во всех 85 `.rs` files.

Это **static/source validation**, не замена Rust compiler.

## 8.2. FAILED

### F-1 — Gate 0: `Cargo.lock`

`Cargo.lock` отсутствует. Причина: `cargo` недоступен; lockfile не создавался вручную.

### F-2 — native input/IME acceptance

По inspection app не содержит GPUI `EntityInputHandler`/`ElementInputHandler` integration. Следовательно, candidate bounds и marked-text composition не реализованы; Japanese IME requirement не выполнен.

### F-3 — large-note viewport acceptance

GPUI `List`/equivalent semantic virtualization не wired. Текущий editor render строит projection/visual lines по всему source snapshot. Gate 3 не выполнен.

### F-4 — complete live-preview pipeline

`MarkdownTree` worker существует в core, но live app render ещё не применяет его как incremental syntax authority. Projection в POC lexical/source-derived. Gate 2/6 не выполнены полностью.

### F-5 — complete product-shell interactions

Не завершены все handbook MVP interactions:

- real inline image paint/decode cache;
- rendered Markdown/wikilink click navigation;
- full tree rename/move/trash interaction UI;
- exact shaped-text mouse x hit-testing/drag selection;
- complete settings UI;
- whole-app quit durable-save interception.

Domain foundations для части этих операций уже присутствуют, но отсутствие wiring нельзя назвать completed product behavior.

## 8.3. NOT-RUN из-за отсутствующего native stack/toolchain

Fresh tool availability log: `/mnt/data/inkvault-native-toolchain-verification.log`.

В runtime отсутствуют:

```text
cargo            exit 127
rustc            exit 127
just             exit 127
cargo-deny       exit 127
cargo-packager   exit 127
```

Поэтому **не запускались и не заявляются успешными**:

- `cargo generate-lockfile`;
- `cargo metadata --format-version 1`;
- `cargo tree -d`;
- `cargo fmt --check`;
- `cargo clippy`;
- `cargo test --workspace`;
- `cargo deny check`;
- `cargo build --workspace --release`;
- actual GPUI launch;
- visual comparison с `ink-ref.png`;
- real macOS Russian/Japanese IME/emoji smoke;
- 5 MiB/100k editor benchmark;
- 20k vault benchmark;
- Windows native compile/run;
- macOS signed build;
- Developer ID signing;
- notarization;
- Gatekeeper validation;
- DMG package generation.

Любое утверждение, что эти проверки прошли, было бы выдумкой.

---

# 9. Первый обязательный bring-up на macOS

На Apple Silicon macOS 15+ с доступом в сеть:

```bash
# 1. Install exact toolchain
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy

# 2. Enter repo and bootstrap real dependency truth
cd inkvault-bootstrap-v1
just bootstrap

# 3. Inspect and commit generated lockfile
cargo metadata --format-version 1
cargo tree -d
cargo deny check
git add Cargo.lock
git commit -m "build: lock bootstrap dependencies"

# 4. Compiler/test gate
just check
just build-release

# 5. Run against a disposable test vault
just dev /absolute/path/to/disposable-vault

# 6. Generate/reference benchmark corpus
just fixture
just bench-core
just bench-search
```

Если compiler обнаруживает API mismatch с pinned GPUI/Floem versions, исправляется **локальный adapter implementation**. Foundation dependency versions нельзя молча менять. Если pin действительно невозможно использовать, требуется ADR с compiler/dependency evidence.

---

# 10. Приоритет блокеров после первого compile

Порядок не следует менять ради UI polish:

1. **Gate 0 compile/dependency truth:** настоящий lockfile, metadata/tree/deny, исправление compiler errors без смены архитектуры.
2. **Gate 1 native input:** GPUI input-handler/custom editor element; marked text, UTF-16 ranges, candidate bounds, shaped hit-testing, drag selection.
3. **Gate 2 syntax integration:** подключить `SyntaxWorker/MarkdownTree` к workspace revision flow и строить DisplayMap из актуального syntax snapshot с stale fallback.
4. **Gate 3 virtualization:** заменить whole-document element construction на GPUI `List` semantic/chunk units и сохранить scroll anchors.
5. **Gate 4 complete data safety:** real filesystem race tests + app close/quit durable-save lifecycle.
6. **Gate 6 product wiring:** decoded inline images, clickable links/wikilinks, rename/move/trash UI, settings controls.
7. **Gate 5/benchmark acceptance:** 20k vault + FTS/Quick Open/watcher storm measurements.
8. **Gate 7 macOS release:** real signed/notarized DMG and IME/render smoke.

До выполнения пунктов 1–4 performance/product claims из handbook нельзя считать доказанными.

---

# 11. Known limitations, не являющиеся поводом менять архитектуру

- `.inkvault/vault.json` — deliberate product override, оформленный ADR; index всё равно вне vault.
- non-UTF8 editable note paths не поддерживаются; write path не использует lossy identity.
- symlinked notes не редактируются atomic replacement path.
- iCloud-specific `NSFileCoordinator` не добавлен: MVP — normal filesystem/best-effort sync behavior с explicit conflicts.
- no plugins, graph, backlinks UI, Properties, sync, mobile, semantic search, raw HTML execution, remote image fetch, updater.
- no exact element-level Obsidian reveal parity; handbook line/block reveal остаётся contract.
- no telemetry/network required for normal vault use.

---

# 12. Что считать authority после распаковки

Порядок решений для следующего maintainer/LLM:

1. `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`;
2. `docs/adr/0001-vault-metadata-folder.md` — новое явное product override этого bootstrap;
3. после Gate 0 — committed `Cargo.lock`, actual compiler/platform evidence;
4. `inkvault-foundation-research-v2.md` только как rationale;
5. upstream docs pinned versions.

Следующий implementer не должен заново выбирать GPUI, editor core, SQLite/Nucleo или async runtime. Он должен начать с самого раннего failed gate из этого отчёта.

---

# 13. Итог

В архиве находится реальный многофайловый Rust/GPUI bootstrap с end-to-end кодом для требуемого вертикального продукта: vault launcher/metadata, file tree, note loading/editing, autosave/conflict model, live-preview POC, background indexing и interactive search.

Но проверочная граница проведена жёстко: **исходный vertical slice реализован, native build/runtime acceptance не доказан**, а несколько обязательных handbook gates ещё не wired до production-MVP уровня. Это состояние отражено в коде и в этом отчёте без попытки выдать static inspection за работающий compiled binary.

Verification evidence is also bundled under `docs/build/evidence/`.

# 14. Archive packaging verification

Перед выдачей ZIP выполняется отдельный archive preflight и `unzip -t`. В архив исключаются `target/`, `.git/`, `.DS_Store`, SQLite/WAL/SHM и Rust build artifacts. Evidence-файлы находятся в `docs/build/evidence/`.
