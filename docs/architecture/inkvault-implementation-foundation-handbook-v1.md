# InkVault — Implementation Foundation Handbook v1

**Дата:** 2026-09-03  
**Статус:** proposed implementation constitution; после утверждения становится обязательной архитектурной базой bootstrap и последующей MVP-разработки  
**Проект:** InkVault  
**Целевая команда:** 1–2 разработчика  
**Основная платформа MVP:** macOS Apple Silicon  
**Build-health платформы с первого дня:** macOS / Windows / Linux  
**Исходный authority:** `inkvault-foundation-research-v2.md`

> Этот документ не является новым research pass. Он превращает принятые решения Foundation Research v2 в конкретный implementation contract. Следующая LLM или разработчик не должны заново выбирать UI framework, editor core, search engine, save model, concurrency model или repository boundaries. Если реальность противоречит этому handbook, изменение делается через ADR с измеримым основанием, а не через локальную импровизацию.

---

# 0. Как читать этот документ

Нормативные слова:

- **MUST / ОБЯЗАН** — нарушение считается архитектурным дефектом или требует ADR.
- **MUST NOT / НЕЛЬЗЯ** — запрещённый путь без ADR.
- **SHOULD / СЛЕДУЕТ** — default implementation; отклонение допустимо только с конкретной локальной причиной в code review.
- **MAY / МОЖЕТ** — локальная свобода реализации, не меняющая контракт.

Этот handbook фиксирует четыре уровня:

1. **Product contract** — что пользователь должен получить.
2. **Architecture contract** — какие подсистемы существуют и кто от кого зависит.
3. **Runtime contract** — кто владеет mutable state, где выполняется blocking work, как проходят revisions/events/errors.
4. **Bootstrap/release contract** — в каком порядке строить систему и какие проверки обязательны до перехода дальше.

При конфликте источников порядок authority такой:

1. этот утверждённый handbook;
2. `inkvault-foundation-research-v2.md` как rationale/evidence;
3. committed `Cargo.lock`, `cargo metadata`, реальные platform tests — для фактического dependency/runtime behavior;
4. upstream documentation pinned versions;
5. любые старые research/review документы.

`Cargo.lock` может доказать, что конкретная версия/feature невозможна, но не имеет права молча менять архитектуру. В этом случае bootstrap останавливается, создаётся ADR и обновляется handbook.

---

# 1. Короткая архитектурная конституция

InkVault — desktop-приложение на Rust вокруг обычной папки-vault. Пользовательские Markdown-файлы и изображения остаются обычными файлами. Основной UX: дерево vault слева, tabs + Markdown editor справа, Live Preview скрывает Markdown delimiters вне текущего edit context и раскрывает syntax возле caret. Производительность на больших vault и длинных notes — часть продукта, а не post-MVP optimization.

## 1.1. Зафиксированный stack

| Область | Решение |
|---|---|
| Язык/toolchain | Rust `1.99`, edition `2024`, committed `rust-toolchain.toml` |
| UI | `gpui = =0.2.2` из crates.io |
| Theme runtime | app-owned semantic `ThemeRegistry` / `GlobalTheme`; versioned JSON via `serde`/`serde_json`; no CSS runtime |
| Editor semantics | `floem-editor-core = =0.2.0` за InkVault adapter |
| Rope | только re-export `floem_editor_core::xi_rope`, фактически `lapce-xi-rope 0.3.2`; direct rope dependency запрещена |
| Markdown | `tree-sitter = =0.26.13`, `tree-sitter-md = =0.5.3`, feature `parser` |
| Markdown parser API | `MarkdownParser` + `MarkdownTree`; собственный dual-parser lifecycle не пишем |
| Live Preview | собственный `DisplayMap` / `VisualBlock` слой |
| UTF-16 bridge | `Utf16CodeUnitsMetric` rope + rope line APIs; отдельное дублирующее UTF-16 дерево не строим |
| Vault watcher | `notify-debouncer-full = =0.7.0`; event = hint, reconcile = truth |
| Save | `atomic-write-file = =0.3.1` + BLAKE3 expected-base check перед commit |
| Full-text | `rusqlite = =0.40.2`, `bundled`, SQLite FTS5 `unicode61`, BM25 |
| Quick Open | `nucleo = =0.5.0`; MPL-2.0 dependency **разрешена** для проекта |
| Channels | bounded `async-channel`; глобального event bus нет |
| Async runtime | только GPUI executor + dedicated blocking threads; Tokio не используется |
| Cache | OS cache/application-support, никогда не обязательная metadata внутри vault |
| Packaging | `cargo-packager = 0.11.8`; `cargo-dist` в v1 handbook не используется |
| Dependency policy | `cargo-deny 0.20.2`, `cargo-about 0.9.2`, committed lockfile |
| Updater | отсутствует в MVP; нет background update network traffic |

Rust `1.99` — pinned bootstrap toolchain. Toolchain bump — отдельный PR с полной CI matrix, tests и benchmark smoke.

## 1.2. Остаточные research-развилки закрыты так

Foundation Research v2 оставлял несколько вопросов открытыми. Для implementation они закрыты следующим образом:

- **GPUI — не кандидат, а выбранный framework.** Phase 0 проверяет его пригодность. Если критический gate провален, разработка UI останавливается и нужен ADR о смене framework. Параллельной GPUI/Floem реализации нет.
- **Reveal semantics:** raw показывается текущая logical line; если конструкция многострочная и line-only reveal ломает смысл/геометрию, raw показывается containing semantic block. Exact Obsidian element parity deferred.
- **Nucleo:** MPL-2.0 разрешена. Quick Open строится на Nucleo, а не на временном самописном matcher.
- **Performance envelope:** 20k notes / 500 MB text / 5 MB или 100k-line single note становится foundation benchmark baseline. Изменить baseline можно после representative corpus через ADR/benchmark note.
- **iCloud:** best-effort ordinary folder. `NSFileCoordinator/NSFilePresenter` не входят в MVP.
- **Non-UTF8 note paths:** не редактируются и не индексируются. Lossy path никогда не используется для write/rename identity.
- **Symlinked Markdown notes:** не редактируются. Symlink recursion выключена.
- **Hard-link preservation:** не гарантируется и не является MVP feature. Там, где hard-link condition надёжно обнаружена, write запрещается с diagnostic вместо silent topology change.
- **Accessibility:** keyboard-only chrome, focus semantics и platform text input обязательны. Полноценная screen-reader semantics custom editor — hardening item, не причина строить второй UI stack до prototype evidence.
- **Search:** raw FTS5 syntax отсутствует; query builder всегда literal-safe. Body trigram и edit-distance typo search отсутствуют.
- **Release:** macOS arm64 — единственный обязательный публичный MVP artifact. Windows/Linux остаются compile/test targets до отдельных release passes.
- **Delete:** пользовательская команда delete всегда отправляет entry в OS Trash/Recycle Bin. Permanent-delete fallback автоматически не выполняется.
- **Autosave debounce:** 500 ms после последнего content edit. Explicit Save, window deactivation и close/quit делают немедленный flush.
- **Global search debounce:** 75 ms. Quick Open обновляется на каждый input без отдельного debounce.

---

# 2. Product scope

## 2.1. MVP — обязателен

### Vault

- открыть произвольную локальную папку;
- запомнить recent/last vault;
- показать tree folders + `.md` + локальные изображения;
- create note/folder;
- rename/move через команды и picker;
- delete через OS Trash;
- external create/change/rename/delete через watcher + reconcile;
- `.git` и `.obsidian` не индексировать; `.obsidian` скрывать и никогда не модифицировать;
- invalid/non-UTF8 note paths показывать как unsupported entry без write path;
- symlink recursion не выполнять.

### Editor

- несколько tabs; один editor pane;
- UTF-8 Markdown editing;
- undo/redo;
- grapheme-safe movement;
- mouse + keyboard selection;
- clipboard;
- macOS IME, Russian input, Japanese IME, emoji/ZWJ;
- headings;
- bold/italic/strikethrough;
- inline code;
- fenced code как monospaced block без language highlighting;
- unordered/ordered lists;
- task lists;
- blockquotes;
- Markdown links;
- basic `[[wikilink]]`;
- local PNG/JPEG/WebP, GIF first frame;
- source-hidden Live Preview с line/block reveal rule;
- click/hit-test/selection/copy всегда адресуют source Markdown.

### Navigation/search

- Quick Open filename/path;
- internal Markdown links;
- `[[wikilink]]` resolution;
- global body search;
- BM25;
- filename/title выше body;
- snippets;
- jump-to-current-source match;
- stale search cancellation/suppression;
- background initial/incremental indexing.

### Data safety

- debounced autosave;
- atomic replace;
- expected-base content fingerprint;
- explicit conflict state;
- no silent overwrite;
- close/quit waits for durable save outcome;
- derived index fully rebuildable.

### Session/settings

- theme selection = `ThemeSelection { mode: system|light|dark, light: ThemeName, dark: ThemeName }`; built-in fallbacks always available;
- font size;
- window geometry;
- recent vault;
- tabs + active tab;
- expanded folders;
- bounded recent cursor/scroll state.

## 2.2. Deferred

Не строить до завершения MVP foundation и отдельного feature decision:

- plugins или Obsidian plugin compatibility;
- arbitrary custom CSS / Obsidian `theme.css` execution (native data-only InkVault JSON themes are allowed by ADR-0009);
- graph view;
- backlinks panel;
- tags browser;
- Properties/YAML editor;
- Dataview/Templater;
- Canvas/Excalidraw;
- Mermaid;
- LaTeX/MathJax;
- PDF annotation;
- WYSIWYG tables;
- nested embeds/block refs polish;
- mobile;
- sync;
- collaboration/CRDT;
- encryption layer;
- semantic/vector search;
- body trigram by default;
- edit-distance fuzzy body search;
- remote image fetching;
- raw HTML execution;
- auto updater;
- Mac App Store;
- multiple vault windows;
- multi-pane editor;
- drag-and-drop tree polish;
- dozens of code highlighters;
- exact element-level Obsidian reveal parity;
- full non-UTF8 editable paths;
- symlink/hard-link preserving edits;
- first-class iCloud coordination;
- crash-recovery journal of unsaved note bodies.

## 2.3. Explicit non-goals

Это не «когда-нибудь возможно», а то, под что нельзя усложнять MVP foundation:

- web runtime / DOM / Electron / Tauri fallback;
- встроенный browser engine;
- network required for normal usage;
- telemetry by default;
- custom Markdown storage format;
- database as source of truth for notes;
- server/backend;
- second generic async runtime;
- second full-text search engine;
- copy/fork Zed editor application code;
- fork `tree-sitter-markdown` grammar ради wikilinks;
- собственная implementation cursor/undo/selection при наличии editor core;
- whole-document layout на интерактивном path.

---

# 3. Performance contract

## 3.1. Reference corpus

Reference Mac:

- Apple Silicon M2-class;
- 16 GB RAM;
- local SSD;
- current supported macOS;
- `--release` build.

Vault fixture:

- 20,000 Markdown files;
- 5,000 local images;
- ~500 MB Markdown text;
- nested directories;
- ASCII/Cyrillic/CJK/emoji names/content.

Large note:

- 5 MB source **или** 100,000 logical lines;
- lists, headings, links, images, fenced code.

## 3.2. Interactive budgets

- UI thread MUST NOT perform blocking filesystem, SQLite, initial full parse, image decode or full-vault scan.
- p95 InkVault CPU work directly in normal key-event handling: **≤ 4 ms**.
- interactive path MUST NOT create recurring foreground tasks > **8 ms** on large-note fixture.
- Quick Open first results: **p95 < 20 ms** after corpus loaded.
- Global FTS first 50 results: **p95 < 60 ms** on warm index, excluding 75 ms input debounce.
- switch to an already-open tab: next available frame.
- small warm note to editable state: **p95 < 50 ms** after bytes are available from disk worker.
- scroll MUST NOT trigger layout/shaping of the full document.
- initial scan/index MUST keep editor usable.

Shared GitHub runners do not enforce hard p95 latency. They run correctness + coarse throughput smoke. Strict latency is measured on the reference/local benchmark host.

## 3.3. Pathological block guard

A single Markdown semantic block must not become an accidental whole-document work unit.

Layout projection splits large blocks into **layout units** at line boundaries. A layout unit ends at the first reached limit:

- 256 source lines; or
- 32 KiB source bytes.

Semantic block identity is retained separately, so fences/lists/reveal semantics remain known. Rendering/layout works on units. This rule applies especially to huge code fences and huge paragraphs.

Changing these limits is performance tuning and does not require ADR unless it changes semantics.

---

# 4. Dependency and toolchain policy

## 4.1. Foundation-critical dependencies

Root workspace MUST pin exactly:

```toml
[workspace]
members = [
    "crates/app",
    "crates/core",
    "crates/search-index",
]
resolver = "3"

[workspace.package]
edition = "2024"
rust-version = "1.99"

[workspace.dependencies]
gpui = "=0.2.2"
floem-editor-core = "=0.2.0"
tree-sitter = "=0.26.13"
tree-sitter-md = { version = "=0.5.3", features = ["parser"] }
rusqlite = { version = "=0.40.2", features = ["bundled"] }
notify-debouncer-full = "=0.7.0"
atomic-write-file = "=0.3.1"
nucleo = "=0.5.0"
```

There MUST NOT be a direct `lapce-xi-rope` dependency. Rope types are referenced only through `floem_editor_core::xi_rope` inside the editor adapter.

## 4.2. Utility dependencies explicitly allowed

Use these instead of reimplementing generic plumbing:

```toml
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
tracing = "0.1"
tracing-subscriber = "0.3"
tracing-appender = "0.2"
async-channel = "2"
camino = "1"
blake3 = "1"
directories = "6"
fs2 = "0.4"
trash = "5"
image = { version = "0.25", default-features = false, features = ["png", "jpeg", "webp", "gif"] }
regex = "1"
```

Dev/test:

```toml
tempfile = "3"
proptest = "1"
```

Utility crates use a normal compatible major range plus committed `Cargo.lock`; they are not architectural pins. Adding a new utility dependency still requires a concrete reason and `cargo deny check`, but not an ADR unless it changes architecture/runtime/license policy.

## 4.3. License policy

Allowed dependency licenses by default:

- MIT;
- Apache-2.0;
- BSD-2-Clause/BSD-3-Clause;
- ISC;
- Zlib;
- Unicode licenses;
- MPL-2.0.

GPL/AGPL/SSPL/copyleft licenses outside the approved MPL-2.0 exception fail CI until an explicit ADR + legal/product decision.

Nucleo MPL-2.0 is an approved dependency.

The final license of InkVault itself is a business/legal decision and is outside this handbook. It must not be inferred from dependency licenses.

## 4.4. Tool versions

Bootstrap developer tools:

- Rust `1.99`;
- `cargo-deny 0.20.2`;
- `cargo-packager 0.11.8`;
- `cargo-about 0.9.2`;
- `just 1.57.0` installed by developer environment.

`Cargo.lock` is committed for the application workspace.

---

# 5. Repository tree and subsystem boundaries

The starting physical layout is deliberately small. Do not split the core into 8–12 crates because the logical modules are numerous.

```text
inkvault/
├─ Cargo.toml
├─ Cargo.lock
├─ rust-toolchain.toml
├─ deny.toml
├─ about.toml
├─ about.hbs
├─ Justfile
├─ README.md
├─ CHANGELOG.md
├─ packager.json
├─ .gitignore
│
├─ crates/
│  ├─ app/
│  │  ├─ Cargo.toml
│  │  ├─ assets/
│  │  │  ├─ icons/
│  │  │  └─ fonts/               # bundled native TTF pack + license/hash manifests
│  │  └─ src/
│  │     ├─ main.rs
│  │     ├─ bootstrap.rs
│  │     ├─ commands.rs
│  │     ├─ keymap.rs
│  │     ├─ app_events.rs
│  │     ├─ models/
│  │     │  ├─ mod.rs
│  │     │  ├─ app_model.rs
│  │     │  ├─ vault_model.rs
│  │     │  ├─ editor_view_state.rs
│  │     │  └─ search_state.rs
│  │     ├─ ui/
│  │     │  ├─ mod.rs
│  │     │  ├─ window.rs
│  │     │  ├─ shell.rs
│  │     │  ├─ sidebar.rs
│  │     │  ├─ file_tree.rs
│  │     │  ├─ tab_bar.rs
│  │     │  ├─ editor.rs
│  │     │  ├─ editor_block.rs
│  │     │  ├─ quick_open.rs
│  │     │  ├─ search_panel.rs
│  │     │  ├─ conflict_banner.rs
│  │     │  └─ status_bar.rs
│  │     ├─ platform/
│  │     │  ├─ mod.rs
│  │     │  ├─ paths.rs
│  │     │  ├─ macos.rs
│  │     │  ├─ windows.rs
│  │     │  └─ linux.rs
│  │     └─ diagnostics.rs
│  │
│  ├─ core/
│  │  ├─ Cargo.toml
│  │  ├─ src/
│  │  │  ├─ lib.rs
│  │  │  ├─ ids.rs
│  │  │  ├─ errors.rs
│  │  │  ├─ paths.rs
│  │  │  ├─ document/
│  │  │  │  ├─ mod.rs
│  │  │  │  ├─ model.rs
│  │  │  │  ├─ encoding.rs
│  │  │  │  ├─ editor_adapter.rs
│  │  │  │  ├─ coordinates.rs
│  │  │  │  └─ snapshot.rs
│  │  │  ├─ markdown/
│  │  │  │  ├─ mod.rs
│  │  │  │  ├─ worker.rs
│  │  │  │  ├─ syntax.rs
│  │  │  │  ├─ projection.rs
│  │  │  │  └─ wikilink.rs
│  │  │  ├─ display_map/
│  │  │  │  ├─ mod.rs
│  │  │  │  ├─ model.rs
│  │  │  │  ├─ builder.rs
│  │  │  │  ├─ hit_test.rs
│  │  │  │  └─ cache.rs
│  │  │  ├─ vault/
│  │  │  │  ├─ mod.rs
│  │  │  │  ├─ model.rs
│  │  │  │  ├─ scan.rs
│  │  │  │  ├─ reconcile.rs
│  │  │  │  ├─ watcher.rs
│  │  │  │  ├─ operations.rs
│  │  │  │  └─ lock.rs
│  │  │  ├─ save/
│  │  │  │  ├─ mod.rs
│  │  │  │  ├─ state.rs
│  │  │  │  ├─ fingerprint.rs
│  │  │  │  └─ worker.rs
│  │  │  ├─ quick_open.rs
│  │  │  ├─ links.rs
│  │  │  └─ session.rs
│  │  ├─ tests/
│  │  │  ├─ editor_properties.rs
│  │  │  ├─ display_map_golden.rs
│  │  │  ├─ vault_integration.rs
│  │  │  ├─ save_races.rs
│  │  │  └─ encoding.rs
│  │  └─ examples/
│  │     ├─ generate_benchmark.rs
│  │     └─ bench_editor.rs
│  │
│  └─ search-index/
│     ├─ Cargo.toml
│     ├─ src/
│     │  ├─ lib.rs
│     │  ├─ model.rs
│     │  ├─ schema.rs
│     │  ├─ query.rs
│     │  ├─ writer.rs
│     │  ├─ reader.rs
│     │  ├─ rebuild.rs
│     │  └─ error.rs
│     ├─ tests/
│     │  ├─ index_lifecycle.rs
│     │  ├─ query_builder.rs
│     │  ├─ cancellation.rs
│     │  └─ ranking.rs
│     └─ examples/
│        └─ bench_search.rs
│
├─ fixtures/
│  ├─ markdown/
│  │  ├─ basic/
│  │  ├─ unicode/
│  │  ├─ reveal/
│  │  ├─ conflicts/
│  │  └─ malformed/
│  └─ benchmark-vault/          # generated or gitignored large fixture
│
├─ benches/
│  ├─ README.md
│  └─ baselines/
│     └─ macos-m2-foundation.json
│
├─ docs/
│  ├─ architecture/
│  │  ├─ inkvault-foundation-research-v2.md
│  │  └─ inkvault-implementation-foundation-handbook-v1.md
│  ├─ adr/
│  │  ├─ README.md
│  │  └─ 0000-template.md
│  └─ release/
│     └─ macos-release-checklist.md
│
└─ .github/
   └─ workflows/
      ├─ ci.yml
      ├─ scheduled-audit.yml
      └─ release-macos.yml
```

## 5.1. Dependency direction

```text
                app
          GPUI / platform UI
             /        \
            v          v
          core  <--- search-index
       no GPUI      no GPUI
```

Rules:

- `app` depends on `core` and `search-index`.
- `search-index` depends only on small public IDs/DTOs from `core`, never on app.
- `core` MUST NOT depend on `search-index` or GPUI.
- Only `app` imports `gpui`.
- Only `core::document::editor_adapter` imports the direct `floem-editor-core` API.
- Only `core::markdown` imports tree-sitter/tree-sitter-md APIs.
- Only `search-index` imports rusqlite.
- `app` MUST NOT execute SQL.
- UI modules MUST NOT call `std::fs` for note/vault operations.

## 5.2. Why no more crates

Logical boundaries remain modules until one of these is true:

- a module has an independently stable public interface used by multiple crates;
- its dependency/license graph needs isolation;
- compile-time or test isolation is measurably useful;
- circular pressure appears because a real boundary exists.

Splitting a module into a crate solely to make a diagram look cleaner is prohibited without a concrete maintenance benefit.

---

# 6. Bootstrap sequence

Bootstrap is deliberately risk-first. Do not begin with visual polish or file-tree context menus.

## Stage 0 — workspace, lockfile, dependency truth

Create:

- workspace tree above;
- `rust-toolchain.toml` pinned to `1.99` with `rustfmt` and `clippy`;
- root dependencies;
- `Cargo.lock`;
- `deny.toml`;
- minimal `Justfile`;
- CI compile matrix.

Run and store successful results in the bootstrap PR description:

```text
cargo metadata --format-version 1
cargo tree -d
cargo deny check
cargo build --workspace --release
```

Stage fails if:

- GPUI/editor-core pins do not resolve;
- a second incompatible rope enters editor contracts;
- GPL/AGPL/unknown git source appears;
- macOS release build does not compile;
- Windows/Linux compile job cannot be made green without architecture changes.

Do not continue by silently changing critical versions.

## Stage 1 — GPUI shell and command/focus skeleton

Implement only:

- one window;
- sidebar region;
- tab strip region;
- editor region placeholder;
- status region;
- global actions/commands;
- focus routing;
- platform keymap;
- theme tokens.

No vault scanning yet.

Pass:

- app launches repeatedly;
- focus can move sidebar ↔ editor placeholder;
- shortcuts dispatch without global mutable locks;
- macOS window/frame behavior is stable.

## Stage 2 — editor semantics + coordinate bridge

Implement:

- `EditorDocument` adapter around `floem-editor-core`;
- `SourceOffset`, `Revision`, selection/cursor wrappers;
- UTF-8 byte ↔ UTF-16 mapping using xi-rope metric;
- byte ↔ tree-sitter point mapping using rope line methods;
- GPUI `InputHandler` adapter;
- composition transaction grouping;
- Unicode fixtures.

Pass:

- ASCII, Cyrillic, emoji/ZWJ and Japanese IME edit correctly;
- undo/redo after IME returns exact prior source;
- no linear-from-document-start UTF-16 conversion exists;
- no direct rope type leaks into app UI API.

If GPUI cannot provide correct IME/candidate geometry without building an OS-specific input subsystem, stop and write a framework ADR. Do not maintain a secret custom Cocoa/Win32 text stack beside GPUI.

## Stage 3 — Markdown parser + DisplayMap

Implement:

- `MarkdownWorker`;
- incremental revision protocol;
- `MarkdownTree` snapshot;
- wikilink overlay scanner;
- `VisualRun`, `VisualBlock`, `DisplayMap`;
- source→visual and visual→source mapping;
- reveal rule;
- golden fixtures.

Pass:

- current line/block reveals raw source deterministically;
- hidden markers never change source;
- mouse hit-testing maps to valid UTF-8 source boundaries;
- selection across hidden markers copies source text;
- stale parse result never becomes current syntax.

## Stage 4 — virtualized large-note editor

Implement:

- layout-unit splitting;
- GPUI variable-height `List`;
- visible + overscan projection/layout;
- scroll anchoring;
- block height invalidation via list state update;
- raw fallback for syntax-lag edited regions.

Pass on 5 MB/100k fixture:

- opening does not shape/layout the full document;
- scroll remains bounded;
- caret movement does not invalidate all blocks;
- reveal height changes do not produce pathological scroll jumps;
- interactive p95 budget is near/inside contract.

A custom prefix-height tree is not written in this stage. If GPUI List demonstrably cannot meet editor hit-testing/scroll requirements, that replacement requires a focused ADR with benchmark traces.

## Stage 5 — save race + durable document state

Before full vault UI, implement:

- UTF-8/BOM/line-ending load;
- BLAKE3 raw-byte base fingerprint;
- `SaveWorker`;
- atomic replacement;
- base precondition;
- self-write fingerprint;
- Dirty/Saving/Conflict/Error/Missing state;
- close flush;
- delayed-watcher/external-writer race test.

Pass:

- no tested external change can be silently overwritten by normal autosave;
- save failure never clears dirty state;
- edit during save produces Dirty on success of older revision;
- symlink target is rejected before save.

## Stage 6 — vault model, scan, watcher, file operations

Implement:

- vault lock;
- background scan;
- tree snapshot;
- create/rename/move/trash;
- watcher/debounce;
- reconcile;
- open clean/dirty external rename/delete transitions.

Pass:

- 20k tree can appear progressively;
- UI remains responsive during scan;
- missed/noisy events converge to actual filesystem state;
- app-initiated file operations do not create false conflict loops.

## Stage 7 — search and Quick Open

Implement:

- Nucleo Quick Open;
- SQLite schema v1;
- cache owner lock;
- writer thread;
- search thread + externally held InterruptHandle;
- literal FTS query builder;
- initial/incremental index;
- snippets;
- current-source jump resolution.

Pass:

- Quick Open p95 <20 ms on reference corpus;
- warm FTS first 50 p95 <60 ms excluding debounce;
- typing a new query interrupts old long query when possible;
- stale generations cannot publish;
- corrupt/schema-mismatch DB rebuilds without user-data loss.

## Stage 8 — product shell

Only now build polished product loop:

- real sidebar;
- tabs;
- tree commands;
- Quick Open overlay;
- Search sidebar;
- conflict/error banners;
- local images;
- link navigation;
- settings/session.

## Stage 9 — diagnostics, benchmarks, hardening

Add:

- structured logs;
- slow-operation spans;
- manual diagnostics summary;
- benchmark baselines;
- event storm tests;
- accessibility/focus smoke;
- corruption/rebuild tests.

## Stage 10 — macOS release pipeline

Add:

- icon/bundle metadata;
- `cargo-packager` config;
- Developer ID signing;
- notarization;
- DMG;
- third-party notices;
- release GitHub Action;
- SHA-256 checksum.

No auto-updater code is added.

---
# 7. Core domain types and contracts

The examples below are normative shape, not a demand to preserve every field name forever. The important part is ownership, identity, state transitions and type separation.

## 7.1. Strong IDs and coordinates

Do not pass raw `usize`/`u64` for unrelated concepts through public module boundaries.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VaultId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FileId(pub u64);       // stable for one tracked vault session

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DocumentId(pub u64);   // stable while document object is tracked

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revision(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceOffset(pub usize); // UTF-8 bytes

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Utf16Offset(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextPoint {
    pub row: usize,         // zero-based
    pub byte_column: usize, // byte offset from line start
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct QueryGeneration(pub u64);
```

Rules:

- `SourceOffset` is the canonical editor coordinate.
- `Utf16Offset` is only an adapter for platform input.
- `TextPoint` exists for tree-sitter edit coordinates.
- `FileId` is not a path.
- `DocumentId` is not SQLite `rowid`.
- SQLite row IDs stay inside search-index DTOs.

## 7.2. Paths

Filesystem boundary accepts native `PathBuf`. Once a Markdown file is accepted as writable/indexable, its relative path is UTF-8 and represented explicitly:

```rust
use camino::Utf8PathBuf;
use std::path::PathBuf;

pub struct VaultRoot {
    pub native: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct VaultRelativePath(pub Utf8PathBuf);

pub struct TrackedFile {
    pub id: FileId,
    pub relative_path: VaultRelativePath,
    pub kind: VaultEntryKind,
}
```

Conversion policy:

1. scanner receives native `PathBuf`;
2. derive relative native path against vault root;
3. if a note/image relative path cannot round-trip UTF-8, create an `UnsupportedEntry` for UI diagnostics;
4. never call `to_string_lossy()` and then use that result in write/rename/index identity;
5. UI display for unsupported entries may be lossy, but operations are disabled.

Vault root itself remains native `PathBuf` so opening a vault does not require pretending every platform root path is Unicode.

## 7.3. Document model

```rust
pub struct Document {
    pub id: DocumentId,
    pub file_id: FileId,
    pub path: VaultRelativePath,
    pub editor: EditorDocument,
    pub encoding: EncodingMeta,
    pub disk: DiskState,
    pub syntax: SyntaxState,
}

pub struct EncodingMeta {
    pub had_utf8_bom: bool,
    pub preferred_line_ending: LineEnding,
}

pub enum LineEnding {
    Lf,
    CrLf,
}
```

`Document` mutable state belongs to the foreground/app model. It is not placed behind a global `Arc<RwLock<Document>>`.

Background work receives immutable snapshots:

```rust
#[derive(Clone)]
pub struct DocumentSnapshot {
    pub document_id: DocumentId,
    pub file_id: FileId,
    pub path: VaultRelativePath,
    pub revision: Revision,
    pub text: floem_editor_core::xi_rope::Rope,
    pub encoding: EncodingMeta,
    pub expected_base: Option<ContentFingerprint>,
}
```

The rope clone is used as a persistent immutable snapshot. No background task receives a mutable editor object.

## 7.4. Editor adapter

Only `core::document::editor_adapter` knows Floem editor-core concrete types.

Public surface should be narrow:

```rust
pub struct EditorDocument { /* upstream types private */ }

pub enum EditOrigin {
    Keyboard,
    Paste,
    Cut,
    Command,
    TaskCheckbox,
    ImeComposition,
    ImeCommit,
    ExternalReload,
}

pub struct EditOutcome {
    pub before: Revision,
    pub after: Revision,
    pub delta: TextEditDelta,
}

pub struct TextEditDelta {
    pub old_range: std::ops::Range<SourceOffset>,
    pub new_range: std::ops::Range<SourceOffset>,
    pub start_point: TextPoint,
    pub old_end_point: TextPoint,
    pub new_end_point: TextPoint,
}

impl EditorDocument {
    pub fn revision(&self) -> Revision;
    pub fn snapshot(&self) -> floem_editor_core::xi_rope::Rope;
    pub fn apply_edit(&mut self, cmd: EditorCommand, origin: EditOrigin) -> EditOutcome;
    pub fn undo(&mut self) -> Option<EditOutcome>;
    pub fn redo(&mut self) -> Option<EditOutcome>;
    pub fn selection(&self) -> SourceSelection;
    pub fn set_selection(&mut self, selection: SourceSelection);
}
```

No app module may import `floem_editor_core::{Buffer, Cursor, Selection, ...}` directly.

## 7.5. CoordinateMapper

Do **not** build a second interval/Fenwick tree for UTF-16 unless the rope metric is proven unusable in the pinned editor-core version.

The default implementation uses the rope's own metrics:

- UTF-8 byte → UTF-16 code-unit offset: `Utf16CodeUnitsMetric` conversion;
- UTF-16 code-unit offset → byte offset: `Utf16CodeUnitsMetric` conversion with boundary validation;
- byte offset → row: rope line metric / line lookup;
- row → byte offset: rope line-start lookup;
- tree-sitter byte column = `byte_offset - line_start_byte`.

```rust
pub struct CoordinateMapper;

pub enum Affinity {
    Before,
    After,
}

impl CoordinateMapper {
    pub fn byte_to_utf16(rope: &Rope, offset: SourceOffset) -> Utf16Offset;

    pub fn utf16_to_byte(
        rope: &Rope,
        offset: Utf16Offset,
        affinity: Affinity,
    ) -> SourceOffset;

    pub fn byte_to_point(rope: &Rope, offset: SourceOffset) -> TextPoint;
}
```

Every returned byte offset MUST be a valid UTF-8 boundary. Invalid platform offsets are clamped deterministically according to affinity; they are not allowed to panic the editor.

This implementation choice removes a duplicate coordinate index and therefore a whole synchronization problem from the codebase.

## 7.6. Encoding behavior

Opening a note:

1. read raw bytes on VaultWorker;
2. compute BLAKE3 over **exact raw bytes**;
3. detect UTF-8 BOM `EF BB BF`;
4. strip BOM only for the in-memory editor buffer;
5. validate remaining bytes as UTF-8;
6. invalid UTF-8 → `UnsupportedEncoding`, no editable buffer;
7. detect preferred newline:
   - first encountered newline is `CRLF` → `CrLf`;
   - first encountered newline is `LF` → `Lf`;
   - no newline → `Lf`;
8. existing mixed line endings remain in source;
9. newly inserted newline uses `preferred_line_ending`;
10. final newline is never added/removed implicitly.

Saving serializes current rope exactly, prepending UTF-8 BOM only when `had_utf8_bom == true`.

New notes:

- UTF-8 without BOM;
- LF line endings on every platform;
- empty file initially.

The deliberate cross-platform LF default avoids silently changing repository line endings based on the machine that created a note.

---

# 8. Markdown syntax and Live Preview contracts

## 8.1. SyntaxState

```rust
use std::sync::Arc;
use tree_sitter_md::MarkdownTree;

pub struct SyntaxState {
    pub current: Option<SyntaxSnapshot>,
    pub pending_edits: Vec<RevisionedInputEdit>,
    pub parse_in_flight: Option<Revision>,
}

#[derive(Clone)]
pub struct SyntaxSnapshot {
    pub revision: Revision,
    pub tree: Arc<MarkdownTree>,
}

pub struct RevisionedInputEdit {
    pub from: Revision,
    pub to: Revision,
    pub edit: tree_sitter::InputEdit,
}
```

`MarkdownTree` is cloneable and Send/Sync in the pinned `tree-sitter-md 0.5.3`, so returning an immutable tree snapshot across a worker boundary is the chosen implementation.

`MarkdownParser` itself lives in `MarkdownWorker`; app/UI never owns it.

## 8.2. Incremental parse protocol

Every content edit:

1. mutate `EditorDocument` on foreground;
2. construct `TextEditDelta`;
3. convert it to tree-sitter `InputEdit`;
4. append revisioned edit to `SyntaxState.pending_edits`;
5. invalidate affected visual units immediately;
6. if no parse is in flight, send `ParseRequest`.

```rust
pub struct ParseRequest {
    pub document_id: DocumentId,
    pub target_revision: Revision,
    pub text: Rope,
    pub base: Option<SyntaxSnapshot>,
    pub edits: Vec<RevisionedInputEdit>,
}

pub struct ParseResult {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub tree: Arc<MarkdownTree>,
}
```

Worker algorithm:

1. clone base tree when present;
2. apply edits in exact revision order using `MarkdownTree::edit`;
3. parse new rope using `MarkdownParser` and edited old tree;
4. return result.

Foreground apply:

- result revision < current syntax revision → drop;
- result revision ≥ current syntax revision → install as latest syntax base;
- remove pending edits up to result revision;
- if document revision > result revision, immediately schedule next parse from installed base using remaining edits;
- if pending edit list exceeds **64 edits** or total inserted/deleted span exceeds **64 KiB** before a parser catches up, discard incremental edit list and schedule a fresh full parse for current snapshot.

Physical parse cancellation is not required. Revision suppression is correctness.

## 8.3. Syntax lag behavior

Typing must not wait for parser completion.

While `document.revision > syntax.current.revision`:

- any layout unit intersecting pending edited ranges renders raw source text;
- unaffected visible units may keep using previous syntax snapshot;
- caret/selection always use current source buffer;
- when syntax catches up, only affected units rebuild projection.

This avoids visual corruption from applying stale syntax to newly edited bytes.

## 8.4. DisplayMap

Normative types:

```rust
pub type VisualObjectId = u64;

pub enum VisualRun {
    Text {
        source: std::ops::Range<SourceOffset>,
        style: TextStyleId,
    },
    Hidden {
        source: std::ops::Range<SourceOffset>,
    },
    Replacement {
        source: std::ops::Range<SourceOffset>,
        object: VisualObject,
    },
    Break,
}

pub enum VisualObject {
    LocalImage(ImageRef),
    TaskCheckbox { checked: bool },
}

pub struct VisualBlock {
    pub source: std::ops::Range<SourceOffset>,
    pub semantic_block: SemanticBlockId,
    pub chunk_index: u32,
    pub runs: Vec<VisualRun>,
    pub estimated_height: f32,
}
```

DisplayMap MUST answer:

```rust
source_to_visual(source_offset, affinity) -> VisualCaret
visual_to_source(x, y, affinity) -> SourceOffset
selection_rects(source_range) -> SmallVec<Rect>
```

The exact rect/container type remains app-local. Core returns geometry-neutral mapping information; GPUI coordinates are not introduced into `core`.

## 8.5. Hidden delimiter rules

When a syntactic element is formatted and not revealed, hide only known delimiters, never arbitrary bytes based on regex alone.

MVP hidden syntax:

- heading prefix `# `;
- emphasis/strong delimiters;
- strike delimiters;
- inline-code backticks;
- Markdown link brackets/URL part as defined by projection;
- task source marker replaced by checkbox object;
- local image Markdown syntax replaced by image object;
- list marker may be visually styled/replaced but remains source-addressable;
- fenced code opening/closing fences may be styled but code content remains raw monospaced text.

Raw HTML stays source text. It is never interpreted as UI.

## 8.6. Reveal rule

The primary caret determines `RevealRegion`:

```rust
pub enum RevealRegion {
    Line { source: Range<SourceOffset> },
    SemanticBlock { source: Range<SourceOffset> },
}
```

Default:

- inline formatting, heading, ordinary paragraph/list line → current logical line raw;
- multi-line construct whose delimiters/state span lines and line-only raw would produce ambiguous mapping → semantic block raw;
- multi-line selection → all intersecting editing units expose source enough for deterministic selection; do not reveal unrelated document regions.

Caret movement normally invalidates old and new reveal units only.

## 8.7. Wikilink overlay

Do not fork grammar.

`core::markdown::wikilink` scans text ranges that tree-sitter classifies as ordinary inline text and recognizes:

```text
[[target]]
[[target|alias]]
[[target#heading]]
![[image.png]]
```

MVP navigation resolves file targets. Heading suffix may be parsed/stored but heading-level jump beyond direct file open can remain deferred unless trivial.

Overlay scanner requirements:

- linear in scanned range;
- no catastrophic regex;
- no parsing inside fenced/inline code regions;
- source ranges always byte-exact;
- property/fuzz tests for malformed brackets.

## 8.8. Tree-sitter authority boundary

Tree-sitter is a presentation/editing hint source only.

It MUST NOT be used to:

- normalize Markdown;
- rewrite a document on load/save;
- migrate syntax;
- serialize AST back to source;
- decide that user bytes are invalid and delete them.

The rope/source bytes remain authority.

---

# 9. Viewport and rendering foundation

## 9.1. GPUI List is the mandatory first implementation

Editor document presentation uses GPUI variable-height `List`.

List item = `LayoutUnit`, not necessarily semantic Markdown block or physical source line.

```rust
pub struct LayoutUnit {
    pub semantic_block: SemanticBlockId,
    pub chunk_index: u32,
    pub source: Range<SourceOffset>,
    pub estimated_height: f32,
}
```

Large semantic blocks are chunked by the limits in §3.3.

## 9.2. Visible work only

At any frame the editor may build/shape:

- visible layout units;
- approximately 1.5 viewport heights of overscan above and below;
- old/new reveal units even if just outside viewport when needed to maintain scroll anchor.

It MUST NOT materialize all GPUI text runs for the whole note.

## 9.3. Height invalidation

A layout-unit height can change because of:

- reveal on/off;
- width change;
- font/theme metrics;
- image decode;
- source edit;
- syntax update.

When a known item changes height, update GPUI list state through its item-change contract (`splice`/`reset` as appropriate). Do not mutate an invisible cache and hope scrolling fixes itself.

## 9.4. Scroll anchoring

Before an operation that can reflow heights near viewport, capture:

```text
anchor = (top_visible_source_offset, y_offset_inside_unit)
```

After list update, resolve source offset to new unit and restore visual position. This is the canonical anti-jump strategy.

Pixel scroll position alone is not stable across Live Preview reflow.

## 9.5. Width/theme invalidation

- editor width change increments `LayoutMetricsVersion`;
- font family/size change increments same version;
- projection syntax does not need rebuild solely for color/theme;
- color-only theme switch is paint/style invalidation and MUST NOT rescan vaults, reparse Markdown or replace editor/source identity;
- caches that materialize colors include `ThemeGeneration`; shaped text/layout cache does need rebuild for font/width changes, not merely for a color switch;
- offscreen units stay estimated until they approach viewport.

## 9.6. Images

Supported MVP formats:

- PNG;
- JPEG;
- WebP;
- GIF first frame.

SVG is deferred.

Image source resolution:

1. resolve link relative to note directory;
2. lexical normalize;
3. canonicalize existing target where possible;
4. verify canonical target remains inside canonical vault root;
5. reject remote URL and outside-vault target;
6. decode off foreground path;
7. enforce maximum decoded dimension **8192×8192** and maximum decoded allocation **64 MiB per image**;
8. oversized/failed decode → placeholder, editor continues.

App-local decoded cache:

- key: canonical native path + `(size, modified time)`;
- soft cap: **128 MiB** decoded memory;
- eviction: least-recently-used by monotonic access tick; simple map scan is acceptable because cache cardinality is small;
- image completion invalidates only the corresponding layout unit.

Remote image syntax displays a blocked/remote placeholder; no HTTP request is made.

---

# 10. Vault model

## 10.1. Entry types

```rust
pub enum VaultEntryKind {
    Folder,
    Markdown,
    Image(ImageKind),
    Unsupported,
}

pub struct VaultNode {
    pub id: FileId,
    pub parent: Option<FileId>,
    pub name: String,
    pub relative_path: Option<VaultRelativePath>,
    pub kind: VaultEntryKind,
    pub flags: VaultNodeFlags,
}

pub struct VaultTreeSnapshot {
    pub version: u64,
    pub nodes: Arc<[VaultNode]>,
    pub root_children: Arc<[FileId]>,
}
```

Unsupported native entries can have no writable `VaultRelativePath` and carry a diagnostic display name separately.

## 10.2. Included files

MVP recognizes case-insensitively:

Markdown:

- `.md` only.

Images:

- `.png`;
- `.jpg`;
- `.jpeg`;
- `.webp`;
- `.gif`.

Everything else is omitted from normal tree unless needed as an unsupported diagnostic. No generic binary-file browser.

## 10.3. Ignored entries

Always ignore/index-exclude:

- `.git/`;
- `.obsidian/`;
- `.DS_Store`;
- `Thumbs.db`;
- `desktop.ini`.

`.obsidian` is never deleted or mutated.

Other dotfiles are not special, but because the tree only shows supported note/image/folder entries most unrelated files naturally remain absent.

## 10.4. Sorting

Within a folder:

1. folders first;
2. files second;
3. compare Unicode lowercase display names;
4. original name as deterministic tie-breaker.

Do not add locale/natural-sort dependency before a real UX complaint.

## 10.5. Scan

`VaultWorker` uses iterative `std::fs::read_dir`, not parallel traversal initially.

Requirements:

- symlink recursion off;
- filter ignored names before descending;
- process directories in bounded batches;
- publish tree batches/versioned snapshot updates so first UI appears before full scan finishes;
- between scan batches, service high-priority open/reconcile requests;
- scan errors are per-entry when possible; one unreadable directory does not destroy the whole vault model.

Parallel walker requires benchmark evidence.

## 10.6. Vault instance lock

One InkVault process may own a vault for writable use in MVP.

On open:

1. canonicalize vault root where possible;
2. derive `vault_key` from platform-native canonical path encoding using BLAKE3;
3. create OS cache directory;
4. open `<cache>/vault.lock`;
5. acquire exclusive file lock using `fs2`;
6. if lock fails, refuse to open that vault and show: “This vault is already open in another InkVault process.”

No read-only second-process mode in MVP.

The lock is held for the vault lifetime.

---

# 11. Watcher and reconciliation

## 11.1. Event rule

Watcher events are never authoritative user-data state.

```text
OS event → debounce/coalesce → reconcile filesystem → domain transition
```

No state transition such as “file definitely deleted” is committed solely because notify sent a delete event without checking disk state.

## 11.2. Configuration

- use `notify-debouncer-full`;
- default debounce window: **100 ms**;
- watcher callback does no filesystem read and no UI mutation;
- callback pushes compact event hint to a bounded channel;
- watcher hint queue capacity: **4096**;
- if queue is full or backend requests rescan, set an atomic `full_reconcile_required` flag and drop additional hints rather than allocate unbounded memory.

## 11.3. Native watcher fallback

Startup tries native recommended watcher.

If watcher creation fails for the filesystem:

- start PollWatcher fallback at **2 s** interval;
- expose a non-modal status warning “Using polling for file changes”; 
- all correctness still comes from reconcile.

This is the only watcher fallback; do not build custom per-OS event code before notify is proven insufficient.

## 11.4. Focus health reconcile

If the app regains focus after being unfocused for more than **5 seconds**, schedule a low-priority background reconcile. This protects against missed/suspended watcher delivery.

Do not block focus or first keystroke on this scan.

## 11.5. Reconcile output

Reconcile emits domain deltas, for example:

```rust
pub enum VaultDelta {
    Created(FileObservation),
    Changed(FileObservation),
    Renamed {
        file_id: Option<FileId>,
        from: VaultRelativePath,
        to: VaultRelativePath,
    },
    Deleted {
        file_id: Option<FileId>,
        path: VaultRelativePath,
    },
    UnsupportedChanged,
}
```

The app applies deltas only against the current tree version. Stale scan batches do not roll tree state backward.

## 11.6. RecentWrite suppression

App save generates filesystem events. Use content evidence, not “ignore next event”.

```rust
pub struct RecentWrite {
    pub document_id: DocumentId,
    pub path: VaultRelativePath,
    pub save_generation: u64,
    pub committed: ContentFingerprint,
    pub expires_at: Instant,
}
```

Default lifetime: **5 seconds**.

If reconcile observes the exact committed fingerprint at expected path during that window, treat it as self-write and update observation state without external-conflict UX.

A different fingerprint is external, even if timing is close.

---

# 12. Content fingerprints and save state

## 12.1. Fingerprint

Safety-sensitive disk base identity is content-based:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContentFingerprint {
    pub blake3: [u8; 32],
    pub len: u64,
}

pub struct ObservedDiskVersion {
    pub fingerprint: ContentFingerprint,
    pub modified: Option<SystemTime>,
}
```

BLAKE3 is computed on exact raw file bytes, including BOM and original line endings.

`mtime + size` is allowed for cheap initial-index skip hints, but is **not sufficient** for the pre-save conflict guard.

## 12.2. SaveState

```rust
pub enum SaveState {
    Clean {
        revision: Revision,
        base: ContentFingerprint,
    },
    Dirty {
        revision: Revision,
        base: ContentFingerprint,
        last_edit_at: Instant,
    },
    Saving {
        snapshot_revision: Revision,
        expected_base: ContentFingerprint,
        current_revision: Revision,
    },
    Conflict {
        local_revision: Revision,
        base: ContentFingerprint,
        observed_disk: ConflictObservation,
    },
    Error {
        local_revision: Revision,
        base: Option<ContentFingerprint>,
        error: SaveFailure,
    },
    Missing {
        local_revision: Revision,
        previous_base: Option<ContentFingerprint>,
        dirty: bool,
    },
}
```

A newly created empty file obtains a real base fingerprint after creation; the in-memory note is not considered durably clean until file creation succeeds.

## 12.3. SaveRequest

```rust
pub enum SaveIntent {
    Autosave,
    Explicit,
    WindowDeactivate,
    CloseFlush,
    ConflictKeepMine {
        confirmed_against: ConflictToken,
    },
}

pub struct SaveRequest {
    pub document_id: DocumentId,
    pub file_id: FileId,
    pub target_path: PathBuf,
    pub snapshot_revision: Revision,
    pub raw_bytes: Arc<[u8]>,
    pub expected_base: SaveBase,
    pub intent: SaveIntent,
}

pub enum SaveBase {
    Existing(ContentFingerprint),
    Missing,
    ConflictConfirmed {
        observed: ContentFingerprint,
    },
}
```

## 12.4. Normal save algorithm

SaveWorker is the only normal path that writes note bodies.

For `SaveBase::Existing(F0)`:

1. `symlink_metadata(target)`; if target is symlink → fail `UnsupportedSymlink`;
2. if target missing → conflict/missing;
3. read exact current bytes and compute `Fc` immediately before replacement preparation;
4. if `Fc != F0` → return `ExternalConflict`, **do not write**;
5. create atomic replacement in target directory;
6. write snapshot bytes;
7. commit atomic replacement;
8. fingerprint written snapshot `F1` from already-available bytes;
9. read post-commit metadata for diagnostics/self-write observation;
10. return `Committed { revision, fingerprint: F1 }`.

For new file `SaveBase::Missing`:

- ensure target is still missing immediately before creation;
- create without overwriting existing file;
- if another actor created target, return conflict.

Residual TOCTOU between final read and replace is acknowledged cross-platform. No claim of transactional compare-and-swap is made.

## 12.5. Conflict “Keep Mine” is not blind overwrite

When conflict is shown, store a `ConflictToken` containing the observed disk fingerprint.

User chooses **Keep Mine**:

1. create `SaveIntent::ConflictKeepMine` scoped to that token;
2. SaveWorker re-reads disk immediately before commit;
3. if current disk fingerprint still equals token observation → user-approved replace may commit;
4. if disk changed again → return a new conflict; user must see the newer state and confirm again.

This prevents one click made against an old conflict banner from overwriting a subsequent external edit.

## 12.6. Autosave scheduler

- content edit → Dirty + restart **500 ms** timer;
- caret/selection/scroll change does not restart autosave;
- if save already in flight, do not enqueue another save immediately;
- remember that current revision is newer;
- on save completion:
  - same revision → Clean;
  - newer current revision → Dirty with new successful disk base, and schedule from last edit time;
- explicit `Cmd/Ctrl+S` bypasses debounce;
- window deactivation queues immediate save for dirty, non-conflict documents;
- close/quit queues immediate save and waits for result.

No unbounded per-keystroke save queue.

## 12.7. Save failure

Permission denied, disk full, read-only filesystem, atomic-commit failure:

- document remains recoverable in memory;
- dirty data is never marked saved;
- persistent editor banner appears;
- autosave may retry only for transient error with bounded backoff; default is no silent rapid retry loop;
- explicit Retry and Save Copy are offered.

## 12.8. Close/quit

Closing a tab/window:

- Clean → close immediately;
- Dirty → immediate save flush; close only on success;
- Saving → wait for result, then reassess current revision;
- Conflict/Error/Missing dirty → block close with choices `Resolve / Save Copy / Close Without Saving / Cancel`;
- `Close Without Saving` is destructive and requires explicit confirmation;
- application quit iterates all open documents, starts allowed flushes, and exits only when all are clean or user explicitly discarded unresolved local edits.

No “best effort then exit anyway”.

---
# 13. Domain operations and exact conflict behavior

All user-data mutations go through core services. UI should express intent, not manually sequence filesystem calls.

## 13.1. Open vault

`OpenVault(path)`:

1. GPUI path prompt returns native path;
2. validate it exists and is a directory;
3. canonicalize where platform permits;
4. derive cache/app-support paths;
5. acquire exclusive vault lock;
6. create `VaultId` and `VaultModel`;
7. open/recover search cache;
8. start VaultWorker scan;
9. start watcher;
10. publish partial tree batches;
11. start initial index comparison/update;
12. persist recent vault only after successful lock + model startup.

Failure rules:

- nonexistent/inaccessible dir → visible open error, no partial current vault switch;
- lock held → refuse open;
- watcher failed → PollWatcher fallback, vault still opens;
- index corrupt → vault opens, index rebuilds;
- session corrupt → vault opens with empty session;
- one bad file/dir → per-entry diagnostic, not whole-vault failure.

Switching vault in same window is implemented as close-current-vault then open-new-vault. Multiple simultaneous vaults are non-goal.

## 13.2. Open note

`OpenNote(FileId)`:

1. resolve current tracked path;
2. reject unsupported/non-UTF8 path for editing;
3. reject symlinked note;
4. background-read exact bytes;
5. fingerprint bytes;
6. decode per §7.6;
7. create `EditorDocument` on foreground;
8. assign stable `DocumentId`;
9. create tab immediately when editable state exists;
10. schedule full Markdown parse;
11. render raw text until syntax snapshot arrives;
12. restore bounded cursor/scroll session if valid.

Opening the same tracked `FileId` reactivates existing tab rather than creating duplicate document buffers.

## 13.3. Create note

Default destination:

- selected folder if sidebar folder is selected;
- otherwise folder of active note if active;
- otherwise vault root.

Default name:

```text
Untitled.md
Untitled 2.md
Untitled 3.md
...
```

Create uses `create_new`; it never truncates an existing path.

New file content is zero bytes. After create succeeds:

- insert into vault model;
- assign FileId;
- index empty note;
- open editor tab;
- enter inline tree rename mode selecting stem only.

## 13.4. Create folder

Same collision policy:

```text
New Folder
New Folder 2
...
```

Folder create is a single filesystem operation followed by reconcile/model update.

## 13.5. Rename note

For Markdown note, inline rename edits **stem only**; `.md` remains fixed in MVP.

App-initiated rename:

1. validate nonempty valid filename component;
2. reject separators / `.` / `..`;
3. reject collision under target filesystem comparison semantics;
4. if note open and dirty, perform immediate save flush first;
5. if save fails/conflicts, abort rename;
6. execute filesystem rename on VaultWorker;
7. preserve FileId and DocumentId;
8. update CurrentPath;
9. update search index path/title fallback;
10. record expected self-operation to reconcile watcher echo.

Case-only rename on case-insensitive filesystems uses a temporary unique sibling rename if direct rename cannot express it safely.

## 13.6. Move note/folder

MVP move is command/picker based, not drag-and-drop.

Rules:

- source remains same FileId when move is known app operation;
- dirty open note is flushed first;
- collision aborts; no implicit replace;
- moving a folder updates descendant relative paths as one domain operation after filesystem success;
- index updates are batched;
- open tabs preserve DocumentId.

## 13.7. Delete / Trash

User “Delete” means **Move to Trash/Recycle Bin** via `trash` crate.

Rules:

- no permanent-delete fallback;
- dirty open note is saved first;
- save conflict/error aborts trash operation;
- after successful trash, close clean tab and remove tree/index entry;
- trash failure shows error and leaves model unchanged until reconcile;
- folder trash follows same rules; if it contains an open dirty note, flush all affected dirty documents first.

Permanent unlink/rmdir is not exposed in MVP UI.

## 13.8. External content change — clean document

Reconcile detects fingerprint != base while local document clean:

1. background-read latest file;
2. decode; if now invalid UTF-8 → transition to unsupported/error banner, keep last buffer read-only until user closes;
3. replace source via `ExternalReload` transaction that does not pollute normal undo history;
4. set new base fingerprint;
5. clamp cursor/selection to valid offsets;
6. preserve scroll using source anchor when possible;
7. schedule parse;
8. update index.

No confirmation is needed because local state was clean.

## 13.9. External content change — dirty document

Any confirmed content fingerprint change against dirty base:

- transition to `Conflict`;
- pause autosave;
- preserve local buffer untouched;
- show persistent banner with `Keep Mine`, `Reload Disk`, `Save Copy`;
- explicit Save command focuses conflict actions, it does not silently force replace.

`Reload Disk` requires destructive confirmation because local dirty changes are discarded.

## 13.10. External rename — clean open document

When rename pair is confidently reconciled:

- keep FileId/DocumentId;
- update CurrentPath automatically;
- update tab title/tree/index;
- no conflict banner unless content also changed incompatibly.

## 13.11. External rename — dirty open document

Do not silently retarget an autosave.

Transition to `Conflict::MovedExternally { from, to, observed_fingerprint }` and pause autosave.

Actions:

- **Follow Move** — adopt new path as target only if its current fingerprint is still the observed one; local buffer remains dirty and base becomes that observed content if it is equivalent to the old base;
- **Save Copy** — choose another path;
- **Reload Moved File** — discard local edits after confirmation;
- **Close Without Saving** — explicit destructive confirmation.

If move event is ambiguous and cannot be correlated, treat old path as missing and new path as an independent created file. Do not guess identity from basename alone.

## 13.12. External delete — clean document

Document transitions to `Missing { dirty: false }`; keep tab open with last known content and banner:

- `Restore` — recreate same path only if still missing;
- `Close`.

No automatic recreation, because deletion may be intentional from another tool.

## 13.13. External delete — dirty document

Document transitions to `Missing { dirty: true }`; autosave paused.

Actions:

- `Restore Mine` — recreate only if path still missing at commit time;
- `Save Copy`;
- `Close Without Saving`;
- `Cancel`.

If another file appears at same path before Restore, it becomes a conflict instead of overwrite.

## 13.14. App-initiated file operation while save is in flight

Rename/move/trash waits for the in-flight save result for that document. Do not race path mutation against SaveWorker.

If the buffer changed during save, flush the latest dirty revision before user-initiated rename/move/trash.

---

# 14. Quick Open

Quick Open is navigation, not full-text search.

> **Superseded for `Cmd/Ctrl+P` by ADR-0004 (Iteration 12):** the compatibility action `nav.quick_open` now opens a sectioned Spotlight that combines commands, Nucleo path results, and generation-guarded hits from the existing FTS worker. The persistent global-search sidebar remains separate and no second body-search engine is introduced.

## 14.1. Model

```rust
pub struct PathItem {
    pub file_id: FileId,
    pub relative_path: String,
    pub file_name: String,
    pub title: Option<String>,
}

pub struct QuickOpenMatch {
    pub file_id: FileId,
    pub score: u32,
    pub matched_indices: Vec<u32>,
}
```

Only Markdown notes participate by default. Images are not Quick Open targets unless a later feature explicitly requests asset open.

## 14.2. Nucleo behavior

- one in-memory item set derived from current vault snapshot;
- update item set incrementally after create/rename/move/delete;
- query on every text change;
- limit displayed results to 100;
- initial visible target 20 results;
- empty query shows recent/open notes, not all 20k rows in UI.

Ranking presentation may blend Nucleo score with small deterministic bonuses:

- basename exact/prefix match;
- recently opened note;
- active folder proximity.

Do not introduce machine-learning ranking.

## 14.3. UI

Shortcut:

- macOS: `Cmd+P`;
- Windows/Linux: `Ctrl+P`.

Overlay:

- centered command-like palette;
- input focused on open;
- Up/Down selection;
- Enter opens;
- Esc closes and returns prior focus;
- result shows filename strongly and path dimmed;
- duplicate filename always shows path.

---

# 15. Full-text search

## 15.1. Search cache location

Use `directories::ProjectDirs` with bootstrap application identity:

```text
qualifier: io
organization: inkvault
application: InkVault
bundle identifier: io.inkvault.app
```

Changing application/bundle identifier is allowed once before first public release. After first public release it requires a migration ADR because config/cache/signing identity paths change.

Vault index directory:

```text
<cache_dir>/vaults/<vault-key>/
    index.sqlite
    index.sqlite-wal
    index.sqlite-shm
    vault.lock
```

The vault itself receives no `.inkvault` folder.

## 15.2. Schema v1

`PRAGMA user_version = 1`.

```sql
CREATE TABLE files (
    id            INTEGER PRIMARY KEY,
    rel_path      TEXT NOT NULL UNIQUE,
    file_name     TEXT NOT NULL,
    title         TEXT,
    mtime_ns      INTEGER NOT NULL,
    size_bytes    INTEGER NOT NULL,
    content_hash  BLOB
);

CREATE VIRTUAL TABLE notes_fts USING fts5(
    file_name,
    title,
    body,
    tokenize = 'unicode61 remove_diacritics 2'
);
```

Invariant:

```text
notes_fts.rowid == files.id
```

No external-content/contentless optimization in schema v1.

Connection initialization:

```sql
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA foreign_keys = ON;
```

`foreign_keys` is harmless even if schema v1 does not use FKs and prevents future surprise.

## 15.3. Title extraction

Deterministic MVP title extraction:

1. scan at most first **64 KiB** of source;
2. track fenced-code open/close for backtick and tilde fences;
3. outside fenced code, find first ATX H1 matching 0–3 leading spaces, one `#`, whitespace, then nonempty text;
4. trim optional closing `#` run and surrounding whitespace;
5. if none, filename stem.

Setext H1 is not used for title extraction in MVP.

Use the same function for initial indexing and Quick Open metadata to avoid title disagreement.

## 15.4. Writer ownership

`IndexWriter` is one dedicated thread with one writable connection.

Input:

```rust
pub enum IndexCommand {
    Upsert(IndexDocument),
    Delete(IndexFileKey),
    Rename { key: IndexFileKey, new_path: String, new_name: String, title: String },
    Flush,
    Shutdown,
}
```

Worker coalesces latest mutation by path/file key before transaction.

Transaction batch limits:

- up to **128 files**; or
- up to **8 MiB** body text;
- whichever comes first.

Save success enqueues one latest content snapshot; no per-keystroke indexing.

## 15.5. FTS upsert

For existing row, in one transaction:

```sql
UPDATE files ... WHERE id = ?;
DELETE FROM notes_fts WHERE rowid = ?;
INSERT INTO notes_fts(rowid, file_name, title, body) VALUES (?, ?, ?, ?);
```

For new file:

1. insert `files` row;
2. obtain rowid;
3. insert FTS row with same rowid.

Delete removes both rows in one transaction.

## 15.6. Literal-safe query builder

User text is not FTS syntax.

Contract:

- trim whitespace;
- maximum input length **512 UTF-8 bytes**; extra input is rejected with inline message rather than truncated silently;
- split on Unicode whitespace into nonempty segments;
- each segment becomes a quoted FTS5 string literal;
- embedded `"` is escaped by doubling to `""` according to FTS string-literal rules;
- join segments with `AND`;
- empty query returns no DB query.

Example conceptual transformation:

```text
user:   rust "fast" editor
fts:    "rust" AND """fast""" AND "editor"
```

The exact displayed punctuation remains user text; only internal query expression is escaped.

No advanced raw-mode toggle in MVP.

## 15.7. Ranking

Schema order is `(file_name, title, body)`.

Use:

```sql
ORDER BY bm25(notes_fts, 8.0, 4.0, 1.0)
LIMIT 50
```

Lower BM25 result is better.

Weights are foundation defaults, not sacred user-visible semantics. Tuning these numeric weights based on fixtures does not require ADR.

## 15.8. Search result DTO

```rust
pub struct SearchResult {
    pub generation: QueryGeneration,
    pub index_file_id: i64,
    pub relative_path: String,
    pub title: Option<String>,
    pub snippet: String,
    pub terms: Arc<[String]>,
    pub score: f64,
}
```

Do not expose `rusqlite::Row` or connection lifetime outside search-index.

## 15.9. SearchReader and cancellation

One dedicated SearchWorker owns one read connection.

Coordinator holds:

```rust
pub struct SearchCoordinatorState {
    pub generation: QueryGeneration,
    pub interrupt: rusqlite::InterruptHandle,
}
```

New UI query after 75 ms debounce:

1. increment generation;
2. call `interrupt()` on previous active query from coordinator/UI-side context;
3. enqueue new request;
4. SearchWorker interprets SQLite interrupt as cancellation;
5. before executing, worker drains queued stale requests and keeps latest generation;
6. result includes generation;
7. foreground publishes only if generation equals current.

Physical interrupt is optimization; generation check is mandatory correctness.

## 15.10. Jump-to-match

FTS snippet is not source offset authority.

When user activates result:

1. resolve current file path/file object;
2. open/load current document snapshot;
3. take normalized literal terms stored in result;
4. run local source search on current UTF-8 text;
5. first try exact byte substring for each original term;
6. then Unicode-aware case-insensitive `regex` search using escaped literal term;
7. choose occurrence whose nearby text best overlaps snippet terms; if only one occurrence, use it directly;
8. move caret/select term and scroll into view;
9. if no current occurrence exists, open the file at start and keep search result selected with non-modal “Match changed on disk” status.

Never jump using an offset captured from an older file revision.

## 15.11. Initial index and partial availability

First-ever index:

- create live schema;
- index in batches;
- search may return already-indexed subset;
- Search panel shows “Indexing…” and progress counts.

Corrupt/incompatible rebuild:

- if old DB still readable, build `index.sqlite.rebuild` and keep old search available;
- if corrupt, search is unavailable but editor/vault still work;
- on successful rebuild close DBs and atomically replace cache DB files;
- delete/recreate derived DB freely; never touch note data.

## 15.12. Trigram/typo policy

There is no body trigram table in schema v1.

There is no Levenshtein/edit-distance body search.

If future UX proves substring search necessary, it is a new feature with index-size/latency benchmark and schema version change.

---

# 16. Link resolution

`[[Foo]]` and local `.md` links resolve against current vault snapshot, never against arbitrary filesystem outside vault.

For wikilink target:

1. if explicit relative path is present, exact normalized path match;
2. else exact filename stem match;
3. one result → open;
4. multiple results → deterministic picker sorted by path proximity then lexical path;
5. zero results → show non-modal missing-link action with “Create note”; do not auto-create on a normal click.

User activates links with modifier-click so ordinary click remains editor caret placement:

- macOS: `Cmd+Click`;
- Windows/Linux: `Ctrl+Click`.

External `http/https` link:

- only opens after explicit modifier-click/command;
- uses GPUI/system `open_with_system` path;
- note content itself never triggers network.

---

# 17. Concurrency and ownership model

The design uses a few boring threads rather than a general service framework.

## 17.1. Owners

| Owner | Mutable state it owns | Allowed blocking work |
|---|---|---|
| GPUI foreground | AppModel, VaultModel snapshots, open Documents, cursor/selection, view state | none |
| MarkdownWorker | `MarkdownParser`; transient parse job state | tree-sitter parse |
| VaultWorker | scan/reconcile task execution | `std::fs` read/metadata/read_dir/rename/trash prep |
| SaveWorker | serialized note writes | disk read/hash + atomic write/commit |
| IndexWriter | SQLite write connection | SQLite writes/checkpoint |
| SearchWorker | SQLite read connection | SQLite search |
| notify backend thread | OS watcher callback | no app FS; only bounded enqueue |
| image background task/worker | decode request | image decode/read via background path |

No worker directly mutates GPUI model state.

## 17.2. Channels

Use bounded `async-channel` endpoints.

Rationale:

- worker threads can `send_blocking` / `recv_blocking`;
- app GPUI tasks can `recv().await` without blocking an executor thread;
- bounded queues give explicit backpressure.

No generic global `EventBus<T>`.

Each service has typed request/result channels.

Default capacities:

```text
Markdown requests:   8
Markdown results:    8
Vault high priority: 64
Vault low priority:  256
Vault results:       256
Save requests:       32
Save results:        32
Index commands:      1024
Search requests:     16
Search results:      16
Watcher hints:       4096
```

Capacity is not a license to enqueue duplicate work. Services still coalesce by document/path/generation.

## 17.3. Foreground message pump

At app bootstrap, create one small GPUI async receiver task per service result stream. It awaits channel messages and calls `cx.update(...)`/entity update to apply results.

Do not poll channels each frame.

Do not call `recv_blocking` on GPUI foreground or BackgroundExecutor.

## 17.4. No global shared mutable app state

Forbidden:

```rust
Arc<RwLock<AppState>>
Arc<Mutex<HashMap<DocumentId, Document>>>
```

as the primary application architecture.

Allowed shared state is narrow and purpose-specific, for example:

- immutable `Arc<MarkdownTree>`;
- immutable rope snapshots;
- an atomic watcher-overflow flag;
- SQLite `InterruptHandle` designed for cross-thread interruption;
- lock-free/locked tiny diagnostic counters if needed.

## 17.5. Generation/revision rule

Every asynchronous result that can become stale carries identity + revision/generation.

Examples:

```text
ParseResult(document_id, revision)
SaveResult(document_id, snapshot_revision)
SearchBatch(generation)
VaultScanBatch(vault_id, scan_generation)
ImageDecoded(path_key, file_stamp)
```

Foreground MUST compare before apply.

A stale result may be dropped silently/logged at trace level. It must never roll current state backward.

## 17.6. Backpressure rules

- Markdown: if parser falls far behind, full-parse latest snapshot instead of preserving every old edit job.
- Save: at most one in-flight save per DocumentId; newer edits collapse into current dirty revision.
- Index: latest mutation per file wins before transaction.
- Search: interrupt current; drain queued stale requests; run newest.
- Watcher: overflow flag → reconcile; never grow queue unbounded.
- Images: duplicate path/stamp requests share one in-flight decode; offscreen result may enter cache but does not force whole-editor repaint.

## 17.7. Tokio rule

Do not add Tokio for:

- timers;
- channels;
- file scanning;
- SQLite;
- watcher;
- image decode;
- local application orchestration.

A future dependency that absolutely requires Tokio is an ADR-level runtime change because it creates a second scheduler/lifecycle.

---
# 18. Platform-specific layer

## 18.1. Boundary

Platform-specific code lives only under `crates/app/src/platform/` and the packaging/release scripts. `core` and `search-index` may use portable Rust filesystem/process primitives, but they MUST NOT import Cocoa/AppKit, Win32, X11/Wayland bindings, or GPUI platform internals.

The app exposes one concrete facade, not a hierarchy of traits:

```rust
pub struct PlatformServices {
    pub paths: PlatformPaths,
}

pub struct PlatformPaths {
    pub config_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub log_dir: PathBuf,
}

impl PlatformServices {
    pub fn discover() -> Result<Self, PlatformError>;
    pub fn choose_vault(&self, cx: &mut App) -> impl Future<Output = Option<PathBuf>>;
    pub fn choose_save_copy(&self, suggested: &Path, cx: &mut App)
        -> impl Future<Output = Option<PathBuf>>;
    pub fn reveal_path(&self, path: &Path, cx: &mut App);
    pub fn open_external_url(&self, url: &str, cx: &mut App) -> Result<(), PlatformError>;
}
```

Implementation starts with GPUI built-ins for path prompts, reveal/open-system operations and input services. Native Objective-C/Win32/XDG code is only introduced after a reproduced missing behavior and an ADR.

`directories::ProjectDirs::from("io", "inkvault", "InkVault")` is used to locate app-support/cache/config directories. The bundle/application identifier is `io.inkvault.app`. It may be changed once before the first public signed release; after that, changing it requires an ADR plus a migration plan because it affects settings/cache/signing identity.

## 18.2. macOS

macOS is the release-driving platform.

Requirements:

- minimum supported architecture for the first public MVP artifact: Apple Silicon `aarch64-apple-darwin`;
- Metal/GPUI rendering path as supplied by pinned GPUI;
- vault chooser and Save Copy use GPUI path prompts;
- `Cmd` is the primary command modifier;
- Finder reveal uses GPUI `reveal_path`;
- external URLs use GPUI/system open after explicit user action;
- iCloud Drive paths are treated as ordinary folders with the same watcher/reconcile/conflict protocol;
- no `NSFileCoordinator`/`NSFilePresenter` layer in MVP;
- outside-Mac-App-Store distribution only;
- Developer ID signing, hardened runtime, notarization and stapling are release requirements.

The first release does not require an Intel macOS binary or universal bundle. Add `x86_64-apple-darwin` only after measured user need; doing so is release scope, not a core architecture change.

## 18.3. Windows

Windows remains build-green from bootstrap but is not a public MVP release blocker except where a cross-platform core bug is exposed.

Rules:

- target: `x86_64-pc-windows-msvc`;
- `Ctrl` substitutes for macOS `Cmd` in the default keymap;
- path comparison for vault reconciliation must tolerate case-insensitive behavior without lowercasing the persisted display path;
- case-only rename uses the two-step temporary rename already defined in the domain operation;
- long paths are passed as Rust `PathBuf`; app code must not impose a legacy `MAX_PATH` truncation;
- watcher behavior comes through `notify`/ReadDirectoryChangesW;
- installer packaging, signing and public Windows distribution are Phase 3, not MVP bootstrap.

## 18.4. Linux

Linux remains build-green from bootstrap and gets public beta after macOS product validation.

Rules:

- target: `x86_64-unknown-linux-gnu`;
- both Wayland and X11 support remain enabled as provided by the pinned GPUI release unless its feature contract changes through an upstream upgrade ADR;
- CI installs the system libraries needed to compile/link GPUI: `build-essential`, `clang`, `pkg-config`, `libfontconfig-dev`, `libwayland-dev`, `libx11-xcb-dev`, `libxkbcommon-x11-dev`, `libvulkan-dev`, `libasound2-dev`;
- non-UTF8 filesystem entries may be scanned for diagnostics but are not editable/indexed Markdown notes;
- packaging as AppImage/deb is deferred until Linux beta.

## 18.5. No platform abstraction theater

Do not introduce `Platform` traits across `core` merely because there are three operating systems. Keep OS conditionals at the app/platform edge. Extract a trait only when a core test actually needs to substitute a behavior or when two implementations have a stable semantic contract.

---

# 19. UI foundation and interaction model

## 19.1. Window structure

MVP is a single application window with one vault and one editor pane.

```text
┌──────────────────────────────────────────────────────────────┐
│ Tab bar                                                      │
├────────────────┬─────────────────────────────────────────────┤
│ Sidebar        │ Editor viewport                             │
│ file tree      │ one active document                        │
│                │                                             │
│                │                                             │
├────────────────┴─────────────────────────────────────────────┤
│ Status bar                                                   │
└──────────────────────────────────────────────────────────────┘
```

Defaults:

- sidebar width: 280 px;
- sidebar min/max: 180/480 px;
- status bar: 24 px;
- editor takes remaining width;
- sidebar width persists per app session/settings;
- no split panes in MVP;
- no detachable tabs;
- no command palette beyond the concrete Quick Open/Search commands required below.

The UI is deliberately boring structurally. Product differentiation belongs in editor responsiveness and live preview, not chrome complexity.

## 19.2. GPUI model ownership

The app owns four primary GPUI entities:

```text
AppModel
VaultModel
EditorModel
SearchModel
```

`AppModel` owns settings/window-level state and references the other entities. `VaultModel` owns current tree snapshot and open-document registry. `EditorModel` owns active-document view state, viewport/reveal state and input bridge. `SearchModel` owns Quick Open/global-search interaction state.

The domain `Document` itself is a `core` type wrapped/owned by foreground app state; it is not independently mutated from background threads.

A UI view may read model state and emit a command. It MUST NOT execute filesystem/search/save work directly.

## 19.3. Command routing

All user actions that mutate domain state route through named commands in `app/commands.rs`. Views do not call arbitrary model internals.

Canonical command IDs:

```text
app.open_vault
app.toggle_sidebar
app.quit

note.new
folder.new
note.rename
note.move
note.trash
note.save
note.close_tab

nav.quick_open
nav.search_all
nav.open_link
nav.reveal_in_file_manager

edit.undo
edit.redo
edit.cut
edit.copy
edit.paste
edit.select_all

conflict.keep_mine
conflict.reload_disk
conflict.save_copy
```

Default keymap:

| Command | macOS | Windows/Linux |
|---|---|---|
| Quick Open | `Cmd+P` | `Ctrl+P` |
| Global Search | `Cmd+Shift+F` | `Ctrl+Shift+F` |
| New Note | `Cmd+N` | `Ctrl+N` |
| New Folder | `Cmd+Shift+N` | `Ctrl+Shift+N` |
| Save now | `Cmd+S` | `Ctrl+S` |
| Close tab | `Cmd+W` | `Ctrl+W` |
| Toggle sidebar | `Cmd+\\` | `Ctrl+\\` |
| Undo/Redo | platform convention | platform convention |

Keybindings are declared centrally in `keymap.rs`; individual widgets do not hard-code accelerator checks.

## 19.4. File tree interaction

The tree renders a flattened list of currently visible nodes derived from `VaultTreeSnapshot`; collapsed descendants are not instantiated as GPUI rows.

Interaction:

- single click folder: select;
- double click or disclosure arrow: expand/collapse;
- single click Markdown file: open/activate tab;
- single click image: select only; double click opens with system application;
- `Enter` on selected file opens it;
- `F2`/context command invokes rename;
- context menu exposes New Note, New Folder, Rename, Move, Move to Trash, Reveal in Finder/Explorer/File Manager;
- tree mutations optimistically show a short pending state only after the domain operation has accepted the request; filesystem result remains authoritative.

Expanded folders persist by relative path in the session file. Rename/move rewrites persisted expansion keys during the same foreground transaction.

## 19.5. Tabs

A tab is keyed by `DocumentId`, never by display path.

Tab label:

```text
<filename> [dirty/error marker]
```

Rules:

- re-opening the same `DocumentId` activates its existing tab;
- rename updates label in place;
- dirty state is indicated without changing file contents;
- conflict/error has a stronger marker and persistent banner in editor area;
- closing follows the save/close contract from section 12;
- tab order is session state only.

## 19.6. Editor interaction

Default editor behavior:

- soft-wrap enabled at editor viewport width for normal text and fenced code in MVP;
- inserted indentation uses four spaces; existing tab bytes are preserved;
- `Tab` indents selected lines or inserts four spaces at caret; `Shift+Tab` unindents one indentation level;
- selection/copy/cut always operates on source Markdown, never rendered text reconstruction;
- click in rendered text maps through `DisplayMap` to source;
- moving caret into hidden syntax reveals its current line/block according to the reveal rule;
- `Cmd/Ctrl` + click on an internal Markdown/wikilink navigates;
- normal click inside link text places caret rather than navigating;
- explicit `Open Link` command works with keyboard at caret;
- task-checkbox click toggles `[ ]` to `[x]` or `[x]/[X]` to `[ ]` as one editor transaction;
- local image replacement is non-editable visual content backed by its source range; placing caret into that source range reveals raw syntax;
- raw HTML is shown/styled as source text and never mounted into a browser/web view.

There is no separate preview pane.

## 19.7. Search UI

### Quick Open

`Cmd/Ctrl+P` opens a centered modal overlay with input + ranked file results. It receives keyboard focus immediately. Results update on every input mutation using Nucleo. `Enter` opens selected file, `Esc` closes, arrows move selection.

### Global Search

`Cmd/Ctrl+Shift+F` focuses a persistent sidebar search mode. Input uses 75 ms debounce. Results show path/title + snippet. Selecting a result opens the note and resolves the match against the current source snapshot. `Esc` returns focus to the editor without destroying the current query.

Quick Open and global FTS remain visibly separate affordances; the product does not create one overloaded search box with hidden modes.

> **ADR-0004 update:** `Cmd/Ctrl+P` is now an explicit sectioned Spotlight surface (commands / paths / indexed content) with a visible breadcrumb when narrowed by `Tab`; `Cmd/Ctrl+Shift+F` remains the persistent global-search sidebar. This paragraph is retained as historical foundation rationale, but its path-only restriction is superseded by ADR-0004.

## 19.8. Conflict UI

Conflict is never a transient toast. The editor displays a persistent banner above the document containing:

- plain explanation that the file changed on disk;
- current target path;
- `Keep Mine`;
- `Reload Disk`;
- `Save Copy`.

For external rename/delete variants, the buttons are the exact actions defined in section 13. While conflict is unresolved, autosave remains paused for that document; editing the in-memory local buffer remains allowed.

## 19.9. Status bar

The status bar may show only state that helps the current task:

- `Saved` / `Saving…` / `Unsaved` / `Conflict` / `Save failed`;
- indexing progress while initial/rebuild indexing runs;
- watcher fallback warning;
- unsupported-file warning;
- current performance diagnostics only in diagnostics mode.

Do not turn it into a plugin/status ecosystem in MVP.

## 19.10. Accessibility baseline

MVP MUST have:

- complete keyboard access to tree, tabs, editor, Quick Open, search and conflict actions;
- visible focus state outside the text caret;
- sensible accessibility labels/roles for standard GPUI controls where GPUI exposes them;
- IME candidate geometry that follows caret;
- no interaction that requires drag-and-drop.

Deep screen-reader parity for the custom rich editor is a hardening item, but a Phase 0 accessibility smoke must prove the framework does not make basic focus/text services impossible. A framework switch for accessibility requires an ADR and measured prototype evidence, not assumption.

---

# 20. Error model and user-visible behavior

## 20.1. Error taxonomy

Each subsystem has typed `thiserror` enums. The app maps them to one of four behavior classes:

```rust
pub enum ErrorClass {
    UserDataBlocked,
    RecoverableDerivedState,
    UnsupportedInput,
    InternalBug,
}
```

Examples:

- `UserDataBlocked`: disk full, permission denied, external conflict, target missing during save;
- `RecoverableDerivedState`: corrupt index, stale schema, image decode failure, watcher fallback;
- `UnsupportedInput`: invalid UTF-8 note, symlink note, non-UTF8 writable note path, oversized image;
- `InternalBug`: violated revision invariant, impossible mapping range, channel owner unexpectedly gone.

## 20.2. Presentation policy

Use the least disruptive surface that still prevents data loss:

- save/conflict/write failures: persistent editor banner + status marker;
- index rebuild: status bar/progress, no modal;
- unsupported image: inline placeholder;
- unsupported note encoding/path: editor error view; never lossy-open as writable;
- non-critical watcher fallback: status warning;
- fatal bootstrap error that prevents opening any window: one startup error dialog/log path;
- internal bug: log at error level; keep application usable when isolation is possible.

Do not emit repeated modal dialogs from event storms or autosave retries.

## 20.3. Retry policy

Automatic retry is allowed only when it cannot hide a semantic conflict:

- index rebuild: automatic once;
- watcher restart/fallback: automatic;
- image decode: no loop; retry only when file stamp changes or user reopens;
- save permission/disk errors: no tight retry loop; retry on next explicit save or new edit/debounce after the user-visible error remains shown;
- external conflict: never automatic;
- SQLite interrupted query: silently treated as cancellation.

## 20.4. Panic policy

Install a panic hook during bootstrap before opening the first vault. It writes a structured panic record to the local log and preserves the default panic information. No network crash upload occurs.

Do not wrap broad application logic in `catch_unwind` to pretend recovery. Panic is a bug; protect durable data through the save protocol rather than by swallowing panics.

---

# 21. Settings and session persistence

## 21.1. Files

Under the app config/support directory:

```text
settings.json
session.json
```

Both are versioned and atomically replaced. Native user theme files live under `<config_dir>/themes/*.json`; they are application appearance data, never vault metadata and never `.obsidian` content. Invalid external themes MUST fall back safely to bundled defaults.

`settings.json`:

```json
{
  "schema": 1,
  "theme": {
    "mode": "system",
    "light": "InkVault Light",
    "dark": "InkVault Classic Dark"
  },
  "font_size": 15.0,
  "sidebar_width": 280.0
}
```

`session.json` stores:

```text
schema
last_vault
window_geometry
open_tab_paths
active_tab_path
expanded_folder_paths
recent_files
per_file_cursor_and_scroll_lru
```

Session uses paths because runtime `DocumentId` is intentionally not durable identity. Missing/moved session files are skipped safely on restore.

## 21.2. Persistence cadence

- settings: save immediately after user changes a setting, with 250 ms coalescing;
- session: coalesce writes for 1 second;
- clean application shutdown performs one final session flush;
- session write failure is logged and shown only as a non-blocking status warning because it cannot destroy vault content.

## 21.3. Limits

- recent files: 100 entries;
- per-file cursor/scroll state: LRU 200 entries;
- unknown fields are ignored for forward compatibility;
- a newer unsupported schema is not overwritten by an older binary; application starts with defaults and logs the incompatibility.

---

# 22. Diagnostics, logging and performance instrumentation

## 22.1. Logging stack

Use `tracing`, `tracing-subscriber` and `tracing-appender`.

Release default:

```text
info
```

Development default:

```text
inkvault=debug,warn
```

`RUST_LOG` may override development logging. Release builds accept it as an explicit user/developer diagnostic override.

Logs are written to stderr in development and to a daily rolling file in `PlatformPaths.log_dir` in all builds. On startup, prune log files older than 7 days and then enforce a total log-directory budget of 50 MiB by deleting oldest InkVault log files first.

## 22.2. Privacy in logs

Never log:

- note body/source excerpts;
- clipboard contents;
- search query text;
- image pixels/content;
- absolute vault path in routine telemetry-like events.

Routine structured events use `VaultId`, `FileId`, `DocumentId`, revision/generation, file size and a short BLAKE3-derived path key. A user-facing error can display the real path in the UI because the user initiated the action, but the durable log should prefer the path key.

## 22.3. Required spans/events

At minimum instrument:

```text
app.bootstrap
vault.open
vault.scan
vault.reconcile
watcher.batch
note.open
editor.edit
markdown.parse
projection.build
layout.visible
save.precondition
save.commit
index.batch
search.query
image.decode
session.flush
```

Each span includes relevant identity and duration. Do not put a `tracing` span around every glyph/run; instrumentation must not become the performance problem.

## 22.4. In-process performance recorder

`app/diagnostics/perf.rs` maintains bounded in-memory samples for:

```text
keypress_cpu_ms
parse_ms
projection_ms
visible_layout_ms
search_ms
quick_open_ms
reconcile_ms
image_decode_ms
queue_depth_* 
```

Keep the most recent 2048 samples per timing metric and current/high-water queue depths. Diagnostics mode computes p50/p95/p99 on demand, not on every sample insertion.

No performance sample leaves the device automatically.

## 22.5. Diagnostics UI/CLI

Development builds support:

```text
INKVAULT_DIAGNOSTICS=1
```

This enables a compact developer overlay with frame timing, active document revision, syntax revision, visible layout-unit range, queue depths and cache sizes.

Release builds expose `Help → Copy Diagnostics`. The copied report contains app version, OS/arch, Rust/build commit, queue high-water marks, index schema version and recent error categories. It excludes vault paths, filenames, query text and note content.

---

# 23. Build and developer workflow

## 23.1. Toolchain

`rust-toolchain.toml`:

```toml
[toolchain]
channel = "1.99"
profile = "minimal"
components = ["rustfmt", "clippy"]
```

Edition: Rust 2024. `Cargo.lock` is committed and is part of the reproducible dependency contract.

## 23.2. `just` is the human entry point

Developers should not need to remember CI incantations. The root `Justfile` is normative:

```make
set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

default:
    @just --list

bootstrap:
    rustup show
    cargo fetch --locked
    cargo install --locked cargo-deny --version 0.20.2
    cargo install --locked cargo-about --version 0.9.2
    cargo install --locked cargo-packager --version 0.11.8

dev *args:
    cargo run -p inkvault-app -- {{args}}

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all --check

clippy:
    cargo clippy --workspace --all-targets -- -D warnings

test:
    cargo test --workspace

test-core:
    cargo test -p inkvault-core

test-search:
    cargo test -p inkvault-search-index

deny:
    cargo deny check

licenses:
    cargo about generate about.hbs > THIRD_PARTY_NOTICES.html

check:
    just fmt-check
    just clippy
    just test
    just deny

build-release:
    cargo build --workspace --release --locked

bench-core:
    cargo run -p inkvault-core --release --example bench_core -- fixtures/benchmark-vault

bench-search:
    cargo run -p inkvault-search-index --release --example bench_search -- fixtures/benchmark-vault

package-macos:
    MACOSX_DEPLOYMENT_TARGET=15.0 cargo packager --release

release-check:
    just check
    just build-release
    just licenses
```

On Windows, CI invokes Cargo commands directly; `Justfile` is the primary local workflow on macOS/Linux. If Windows developers need `just`, use the same recipes under a shell environment rather than maintaining a second bespoke PowerShell build system.

## 23.3. Development launch flags

The app binary supports only a small set of foundation flags:

```text
inkvault [VAULT_PATH]
inkvault --diagnostics [VAULT_PATH]
inkvault --clear-derived-cache [VAULT_PATH]
```

No hidden universe of tuning flags. Performance thresholds/config knobs live in code constants until there is a real user need.

`--clear-derived-cache` removes only InkVault-owned derived cache for the selected/last vault after closing DB workers. It never deletes vault content.

## 23.4. Generated benchmark fixture

Do not commit 500 MiB of generated text/images. Use the committed Rust generator `crates/core/examples/generate_benchmark.rs` plus small semantic/golden fixtures. The benchmark generator takes a fixed seed and produces the canonical 20k/500MB/5MB corpus locally or in a dedicated benchmark job.

The generated directory is gitignored. Its manifest records generator version, seed and target sizes so two benchmark runs can prove they used the same corpus.

---

# 24. Test strategy

Tests are part of the architecture. A subsystem without a deterministic test seam is not considered finished merely because the UI appears to work.

## 24.1. Test layers

### Layer 1 — pure/unit tests

Run on every PR and every supported CI OS where the crate compiles.

Cover:

- IDs/path normalization;
- encoding/BOM/line-ending behavior;
- editor adapter transactions;
- coordinate conversion;
- query building;
- link parsing/resolution;
- state-machine transitions;
- title extraction;
- cache key generation.

### Layer 2 — property tests

Use `proptest` in `inkvault-core` for behaviors with a large state space:

- random valid UTF-8 edit sequences against a reference `String` model;
- byte ↔ UTF-16 round-trips at every valid source boundary;
- source ↔ visual mapping never returns an invalid source boundary;
- undo/redo round-trip;
- path operation invariants within a temp vault;
- random Markdown delimiter combinations must not panic the projection builder.

Default PR property cases: 256 per property. Nightly/scheduled CI: 4096 per property.

### Layer 3 — golden projection fixtures

Each semantic fixture is a directory:

```text
fixtures/markdown/<case>/
├─ source.md
├─ state.json
└─ projection.json
```

`state.json` contains caret/selection/reveal width assumptions. `projection.json` contains logical blocks, run kinds, source ranges and replacement descriptors — not pixel positions. Golden tests intentionally avoid font-rendering screenshots.

Required fixture families:

- headings;
- nested bold/italic/strikethrough;
- inline code;
- fenced code;
- lists/task lists;
- blockquotes;
- Markdown links;
- wikilinks/aliases;
- image embeds;
- malformed/incomplete Markdown while typing;
- mixed Unicode and emoji;
- selection crossing reveal regions.

A golden update must be reviewed as a semantic behavior change, not blindly accepted by a command.

### Layer 4 — temp-directory integration tests

`inkvault-core` tests real filesystem behavior in `tempfile::TempDir`:

- create/rename/move/trash-preflight behavior;
- external edit on clean document;
- external edit on dirty document;
- external rename/delete;
- case-only rename where the platform supports it;
- save revision race;
- expected-base mismatch;
- self-write fingerprint handling;
- invalid UTF-8;
- BOM/LF/CRLF/mixed newline preservation;
- symlink refusal;
- hard-link refusal where link count can be detected;
- permission error when reproducible on the host.

Do not write integration tests whose correctness depends on a watcher event arriving within an arbitrary sleep. Reconciliation logic is tested by direct event/hint injection. Keep only a small backend smoke that proves a real watcher sees create/change/rename on each platform.

### Layer 5 — search-index integration tests

Every test uses a fresh temp DB/cache directory.

Required:

- schema creation/version;
- WAL configuration;
- initial upsert/delete/rename;
- FTS rowid invariant;
- ranking weights;
- literal quotes/operators/punctuation;
- Cyrillic/CJK/basic Unicode query cases;
- empty/oversized query;
- physical SQLite interrupt;
- stale generation suppression;
- corrupt DB rebuild;
- incompatible schema rebuild;
- temp rebuild DB replaces old DB only after successful build;
- single-writer cache lock behavior;
- jump-to-match recomputation against modified source.

### Layer 6 — app/model tests

Without opening a real OS window, test foreground command/state coordination:

- opening the same file activates existing tab;
- rename preserves `DocumentId` and tab;
- close waits for save outcome;
- conflict banner command routes to correct save action;
- stale parse/search/index messages are ignored;
- sidebar selection/open command behavior;
- session restore skips missing files.

The app must keep these policies outside rendering callbacks so they can be tested without a GPU window.

### Layer 7 — real GUI/platform smoke

This is a release checklist on a real macOS machine, not a fragile PR screenshot suite.

Mandatory smoke:

1. launch signed build;
2. choose vault through native prompt;
3. open a Markdown file from tree;
4. type ASCII/Cyrillic;
5. compose Japanese text with IME and verify candidate window position;
6. undo/redo;
7. click/drag selection across formatted Markdown;
8. move caret into bold/link/image syntax and verify raw reveal;
9. scroll the 5 MiB fixture;
10. save and observe external edit conflict;
11. Quick Open;
12. global search and jump;
13. rename/move/trash note;
14. quit with dirty and saving states;
15. launch packaged app from DMG installation path.

Windows/Linux get equivalent smoke before their first public release, not before macOS MVP.

## 24.2. Data-safety tests are release blockers

Any failure in these categories blocks release regardless of UI polish:

- silent overwrite of externally changed note;
- incorrect Clean state after failed/stale save;
- lossy invalid-UTF8 write;
- symlink replacement;
- wrong file targeted after rename/move;
- closing while acknowledged save has not reached a terminal outcome.

## 24.3. Parser/projection failure policy in tests

Malformed Markdown is normal editor input. Tests must include partially typed constructs and ensure:

- no panic;
- source remains editable;
- projection may fall back to raw text;
- stale/failed parse cannot corrupt the buffer;
- next valid parse can recover without reopening the note.

## 24.4. Test naming

Use behavior names, for example:

```text
save_refuses_commit_when_disk_base_changed
rename_preserves_open_document_identity
utf16_roundtrip_handles_zwj_emoji
stale_search_generation_is_not_published
current_line_reveal_keeps_source_ranges_stable
```

Do not name tests after private implementation details unless that detail is itself the contract.

---

# 25. Benchmark and performance regression protocol

## 25.1. Corpus generation

The canonical benchmark corpus is generated by a Rust example, not an external scripting runtime:

```text
crates/core/examples/generate_benchmark.rs
```

Run:

```bash
cargo run -p inkvault-core --release --example generate_benchmark -- \
  fixtures/benchmark-vault
```

It uses a committed fixed seed and writes a manifest describing generator version, file count, text bytes, image count and large-note checksum. `fixtures/benchmark-vault/` is gitignored.

## 25.2. Core benchmark executable

`crates/core/examples/bench_core.rs` measures:

- 1-character insert at 50 KiB / 1 MiB / 5 MiB;
- byte ↔ UTF-16 conversions;
- incremental Markdown parse;
- projection rebuild of dirty units;
- source ↔ visual hit tests;
- vault scan/reconcile;
- link resolution.

Each case performs warm-up, then at least 200 measured iterations where meaningful, and emits JSON + human-readable p50/p95/p99.

## 25.3. Search benchmark executable

`crates/search-index/examples/bench_search.rs` measures:

- initial index throughput;
- incremental 128-file batch update;
- Quick Open equivalent corpus-preparation cost where applicable;
- common/rare/Cyrillic queries;
- 2/3/10-character queries;
- first 50 FTS results;
- cancellation latency.

## 25.4. UI latency benchmark

The authoritative interactive benchmark is captured on the reference M2-class Mac with `INKVAULT_DIAGNOSTICS=1` and the canonical large note/vault. Use the in-process recorder; do not infer UI latency from wall-clock CI job duration.

Baseline gates:

- key event own CPU p95 ≤ 4 ms;
- no recurring foreground task > 8 ms while typing;
- Quick Open first results p95 < 20 ms;
- warm FTS first 50 p95 < 60 ms after the query is dispatched;
- opening a small warm-metadata note p95 < 50 ms after bytes are available;
- no O(document) layout on caret movement or normal typing.

Shared GitHub runners report benchmark data only; they do not hard-fail on these latency numbers.

## 25.5. Performance regression handling

A change that worsens an authoritative p95 by more than 20% must include either:

- a fix before merge; or
- an ADR/performance note showing the user-visible benefit that justifies the regression and the new baseline.

Do not hide regressions by simply widening thresholds in the same feature PR.

---

# 26. CI/CD

## 26.1. General policy

CI has three purposes:

1. prove reproducible dependency/build/test health;
2. keep Windows/Linux from silently rotting while macOS leads product work;
3. produce signed/notarized artifacts only from explicit release tags.

PR workflows never receive signing/notarization secrets.

Use explicit runner labels, not `*-latest`, so an OS migration does not silently change the build environment.

Current baseline runner labels:

```text
macOS:   macos-26          # Apple Silicon
Windows: windows-2025      # x64
Linux:   ubuntu-24.04      # x64
```

## 26.2. `.github/workflows/ci.yml`

Triggers:

```text
pull_request
push to main
```

Permissions:

```yaml
permissions:
  contents: read
```

Jobs:

### `policy`

Runs on `ubuntu-24.04`:

```text
checkout
install Rust 1.99 + rustfmt + clippy
cargo fmt --all --check
cargo install cargo-deny 0.20.2 --locked
cargo deny check
```

### `test`

Matrix:

```text
macos-26
windows-2025
ubuntu-24.04
```

Linux first installs:

```bash
sudo apt-get update
sudo apt-get install -y \
  build-essential clang pkg-config \
  libfontconfig-dev libwayland-dev libx11-xcb-dev \
  libxkbcommon-x11-dev libvulkan-dev libasound2-dev
```

Then every OS runs:

```text
install Rust 1.99 + clippy
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build -p inkvault-app --release --locked
```

No CI test assumes a graphical desktop is interactive.

### `docs-artifacts`

Not required on every PR. Third-party notices are generated in release workflow; `cargo deny` is the policy gate in PRs.

## 26.3. GitHub Action versions

For the initial workflow use official GitHub actions only:

```text
actions/checkout@v7.0.1
actions/upload-artifact@v7.0.1   # release artifacts only
```

Rust is installed with shell `rustup`; no third-party Rust setup/cache action is required in foundation CI. This makes the workflow slower than a heavily cached setup but keeps the bootstrap supply chain and maintenance surface smaller. Add caching only after CI duration is measured as a real development problem.

Dependabot may propose GitHub Action release updates, but action upgrades are reviewed like dependency changes and never auto-merge.

## 26.4. Scheduled CI

Nightly or once-daily scheduled workflow runs on `ubuntu-24.04` plus `macos-26` for:

- 4096-case property tests;
- generated 20k vault scan/index smoke;
- `cargo tree -d` artifact;
- advisory/license check;
- benchmark JSON publication as a CI artifact.

It does not page/notify on harmless timing variance; correctness failures are actionable.

## 26.5. Branch protection

`main` requires:

- policy job green;
- all three test matrix jobs green;
- no direct force-push in normal development;
- at least one human/maintainer review once the repository has more than one active contributor.

For a single-developer period, self-review plus green CI is acceptable; do not invent a fake approval process.

---

# 27. Packaging, release and update policy

## 27.1. Versioning

Use SemVer for application releases:

```text
0.y.z during MVP/pre-1.0
1.0.0 when durable format/behavior commitments are ready
```

Git tag is `v<version>` and must match the workspace package version used for `inkvault-app`.

There is no separate database migration compatibility promise for derived cache: incompatible cache schema rebuilds.

## 27.2. `packager.json`

The root configuration owns packaging metadata. The initial app version is `0.1.0`; a release version bump changes both the app Cargo version and this field in the same commit. Required configuration:

```json
{
  "name": "inkvault-app",
  "productName": "InkVault",
  "version": "0.1.0",
  "identifier": "io.inkvault.app",
  "formats": ["app"],
  "outDir": "dist",
  "binariesDir": "target/release",
  "beforePackagingCommand": "cargo build -p inkvault-app --release --locked",
  "icons": ["crates/app/assets/icons/InkVault.icns"],
  "binaries": [
    { "path": "inkvault", "main": true }
  ],
  "macos": {
    "minimumSystemVersion": "15.0"
  }
}
```

`crates/app/Cargo.toml` declares the binary explicitly:

```toml
[[bin]]
name = "inkvault"
path = "src/main.rs"
```

The first public macOS artifact is Apple Silicon only. `MACOSX_DEPLOYMENT_TARGET=15.0` is set for release builds so compile and package metadata agree.

The app does not claim `.md` as the system-wide default editor in MVP; no file association is registered initially. Vaults are chosen inside the application.

## 27.3. macOS release workflow

`.github/workflows/release.yml` triggers only on tags matching `v*` and has a protected `release` environment.

Steps:

1. checkout tagged commit;
2. verify tag version equals Cargo package version;
3. install Rust 1.99;
4. run `just release-check` equivalent commands;
5. install `cargo-packager = 0.11.8` and `cargo-about = 0.9.2` with `--locked`;
6. generate `THIRD_PARTY_NOTICES.html`;
7. import Developer ID Application `.p12` from repository secret into a temporary keychain;
8. configure cargo-packager signing/notarization credentials;
9. `MACOSX_DEPLOYMENT_TARGET=15.0 cargo packager --release`;
10. verify signature with `codesign --verify --deep --strict --verbose=2`;
11. verify Gatekeeper assessment with `spctl --assess --type execute --verbose` against the packaged app;
12. verify notarization/stapling with `xcrun stapler validate` for the distributed artifact where applicable;
13. generate SHA-256 checksum;
14. upload DMG, checksum and third-party notices to the GitHub Release created for the tag.

Release secrets:

```text
APPLE_CERTIFICATE               # base64 Developer ID Application .p12
APPLE_CERTIFICATE_PASSWORD
APPLE_SIGNING_IDENTITY
APPLE_ID
APPLE_PASSWORD                  # app-specific password
APPLE_TEAM_ID
```

If signing or notarization credentials are absent/fail, the release workflow fails. It MUST NOT silently publish an unsigned fallback under an official release tag.

## 27.4. Release channel

Foundation supports one channel: stable/manual download. No nightly auto-update channel, beta update protocol or in-app patching.

A GitHub pre-release may be used for tester builds, but the application itself does not query GitHub.

## 27.5. Updater

There is deliberately **no updater code in MVP** even though cargo-packager has updater-related ecosystem support.

No:

- background update check;
- self-replacement;
- update manifest parser;
- update signing key;
- network client added solely for updates.

When update UX becomes necessary, it is a new threat-model/ADR feature. Until then, updates are downloaded manually from the release page.

## 27.6. Windows/Linux packaging

Do not maintain dormant release scripts that nobody validates. Add signed NSIS/MSI and AppImage/deb packaging when each platform enters public beta. The cross-platform domain code and app build remain CI-green beforehand.

---

# 28. Upstream and dependency strategy

## 28.1. Registry release policy

Foundation-critical crates are exact-pinned as described in section 4. Do not casually replace them with `git = ...` because an upstream example used a newer API.

Especially:

- GPUI stays on crates.io `0.2.2` until an intentional upgrade;
- Floem editor core stays on `0.2.0` and its re-exported rope family;
- do not copy Zed editor/application GPL code into InkVault;
- `tree-sitter-md` wrapper remains the first parser integration path;
- Nucleo MPL-2.0 is approved as a dependency under the project license policy, but modifications to MPL-covered files must preserve applicable MPL obligations.

## 28.2. Upstream upgrade procedure

A GPUI/Floem/tree-sitter major/minor pre-1.0 upgrade is never mixed into unrelated product work.

Upgrade PR must contain:

1. dependency version change only plus necessary compatibility changes;
2. refreshed `Cargo.lock`;
3. `cargo metadata` and `cargo tree -d` review;
4. `cargo deny check`;
5. all unit/integration tests;
6. Phase 0 editor/IME/display-map smoke relevant to the dependency;
7. benchmark before/after on the reference Mac for GPUI/editor/parser changes;
8. short note listing public API or behavior differences.

If the upgrade requires changing an architecture invariant, write an ADR first.

## 28.3. Fork policy

Forking a foundation dependency is a last resort.

A fork is allowed only when all are true:

- a release-blocking defect is reproducible;
- no acceptable released upstream version fixes it;
- the patch is small enough for 1–2 maintainers to own;
- upstream issue/PR is opened when appropriate;
- fork commit is pinned exactly;
- license/source policy passes;
- there is an explicit exit condition to return to upstream.

Do not fork `tree-sitter-markdown` merely to add wikilinks; the overlay scanner is the chosen implementation.

## 28.4. Dependabot/update automation

Dependabot may open grouped patch-level Cargo/GitHub Actions update PRs, but it must exclude automatic GPUI/Floem/tree-sitter-md upgrades from auto-merge. There is no unattended dependency auto-merge in foundation.

## 28.5. Source-of-truth order when docs disagree

For implementation facts, use this priority:

1. committed workspace source + tests;
2. `Cargo.lock`/`cargo metadata` actual resolved graph;
3. exact-version crate source/docs;
4. upstream tagged release notes;
5. current upstream main only as research, never as the API contract for an older registry release.

This rule exists specifically to avoid repeating the rope/GPUI-main confusion caught during foundation review.

---

# 29. Security and privacy baseline

InkVault is a local application. Foundation should make the safe path the cheap path.

Rules:

- normal vault use performs no network requests;
- telemetry is absent, not merely disabled by default;
- raw HTML/scripts are not executed;
- no embedded browser/webview is introduced for note content;
- remote image URLs are not fetched;
- external URL opening requires explicit user action;
- local image paths must resolve inside the vault containment policy;
- note body, search query and clipboard content are not logged;
- search index is documented as a local derived copy of searchable note text and can be cleared/rebuilt;
- cache/config/log directories use normal per-user OS locations and are not put inside the vault;
- release secrets exist only in protected release CI, never PR jobs;
- no plugin execution surface in MVP;
- no updater/network supply-chain surface in MVP.

A future network feature requires an ADR containing privacy and threat-model sections.

---

# 30. ADR governance

## 30.1. ADR format

Architecture Decision Records live under:

```text
docs/adr/NNNN-short-kebab-title.md
```

Template:

```markdown
# ADR NNNN — Title

Date: YYYY-MM-DD
Status: Proposed | Accepted | Superseded

## Context
## Decision
## Consequences
## Evidence / benchmarks
## Migration / rollback
```

An ADR should be short. It exists to record a decision that changes a durable boundary, not to narrate every refactor.

## 30.2. Changes that REQUIRE an ADR

A maintainer MUST write and accept an ADR before:

- replacing GPUI or allowing GPUI below `app`;
- replacing Floem editor core or exposing its types outside the editor adapter boundary;
- changing canonical source coordinates away from UTF-8 bytes;
- introducing a second persistent user-data store or making SQLite authoritative;
- storing required app metadata inside the vault;
- adding Tokio or another general async runtime;
- adding Tantivy/another body-search engine;
- enabling raw FTS syntax as default user input;
- changing the save strategy away from atomic replace + expected-base check;
- automatically resolving dirty external conflicts destructively;
- adding a plugin/runtime/script execution surface;
- adding a webview for core editor rendering;
- introducing network calls into normal vault operation;
- adding an auto-updater;
- changing the one-writable-process-per-vault rule;
- adding full iCloud coordination semantics;
- supporting writable symlink/non-UTF8/hard-link semantics;
- splitting `core` into more crates for architectural rather than mechanical reasons;
- changing the benchmark baseline/SLO downward as a policy rather than from new representative hardware/user evidence;
- changing application/bundle identity after first public release;
- introducing a foundation dependency with a license outside the approved allowlist.

## 30.3. Changes that do NOT require an ADR

No ADR is needed for:

- internal refactor preserving contracts;
- adding a new Markdown style within the existing projection model;
- adding a command/view that uses existing domain operations;
- patch dependency upgrades that preserve graph/license/API contracts;
- new tests/fixtures/diagnostics;
- performance optimization that preserves observable semantics;
- splitting a large source file into modules within the same crate without changing dependency direction.

---

# 31. Architectural constitution — rules not to violate without ADR

These are the shortest version of the handbook. Code review should be able to reject a change by pointing to one of these rules.

1. **Vault files are the only durable source of truth for user notes and attachments.**
2. **Derived SQLite/cache state must be deletable without losing user content.**
3. **No required `.inkvault` metadata directory is created inside the vault.**
4. **Only `inkvault-app` depends on GPUI.**
5. **Only `core::document::editor_adapter` depends directly on Floem editor-core APIs.**
6. **Only `core::markdown` depends directly on tree-sitter Markdown APIs.**
7. **Only `inkvault-search-index` executes SQL/depends directly on rusqlite.**
8. **Canonical source coordinates are UTF-8 byte offsets.**
9. **UTF-16 is an adapter metric derived from the rope; it is not a second canonical text model.**
10. **Visual projection never rewrites or normalizes Markdown source.**
11. **Tree-sitter output is syntax guidance, not authority for destructive transforms.**
12. **User input must never trigger O(document) layout/shaping/reprojection in the normal edit path.**
13. **UI callbacks do not block on filesystem, SQLite, full scan, image decode or long parse.**
14. **Every stale-capable background result carries revision/generation and is checked before publication.**
15. **All cross-thread queues are bounded or explicitly coalescing.**
16. **Watcher events are hints; filesystem reconciliation is authoritative.**
17. **Path is mutable location; it is not open-document identity.**
18. **Writable Markdown paths must round-trip as UTF-8 in MVP; never lossy-write a path.**
19. **Symlinked notes are not editable in MVP.**
20. **A normal save uses atomic replacement plus expected-base content fingerprint check.**
21. **Dirty external conflicts never auto-overwrite either copy.**
22. **Failed/stale saves never clear dirty state.**
23. **Close/quit cannot claim success while required durable-save outcome is unresolved.**
24. **File delete means OS Trash; failure does not fall back to permanent deletion.**
25. **Quick Open and body FTS are separate systems.**
26. **Default body-search input is literal-safe; raw FTS syntax is not the UI contract.**
27. **No body trigram/typo engine/Tantivy without measured product need.**
28. **One process owns writable cache/index state for a vault at a time.**
29. **No Tokio or second generic async runtime in foundation.**
30. **No network request is required for normal vault operation.**
31. **No plugin/script/raw-HTML execution surface in MVP.**
32. **No auto-updater in MVP.**
33. **No application code copied from differently licensed Zed editor/application crates just because GPUI itself is permissive.**
34. **Foundation dependency upgrades are isolated, measured and license-audited.**
35. **Performance targets are product constraints; regressions are evidence-bearing decisions, not threshold edits.**
36. **Small-team maintainability wins over speculative abstraction. A new crate/service/runtime/cache requires a concrete problem.**

---

# 32. Bootstrap completion gates

The repository is not ready for ordinary feature iteration until the following gates pass in order.

## Gate 0 — dependency truth

Evidence committed or linked from CI:

- Rust 1.99 builds the minimal workspace;
- exact foundation dependencies resolve;
- `Cargo.lock` committed;
- `cargo tree -d` inspected;
- `cargo deny check` green;
- app release-builds on macOS/Windows/Linux CI.

Failure means fix the dependency foundation before product code.

## Gate 1 — native editor/input feasibility

On real macOS:

- GPUI window + editor adapter;
- typing/selection/clipboard/undo/redo;
- byte↔UTF-16 conversion;
- Japanese IME composition + candidate bounds;
- Cyrillic/emoji/ZWJ fixtures.

Pass only if no private custom AppKit text-input subsystem is required.

If this gate fundamentally fails because GPUI cannot satisfy input/accessibility contracts, stop feature implementation and write an ADR evaluating the full-Floem fallback from research. Do not build both frameworks in parallel.

## Gate 2 — live-preview feasibility

Implement headings, bold, inline code, link, local-image placeholder and raw edit-context reveal using `MarkdownTree` + `DisplayMap`.

Pass when:

- source↔visual mapping property tests hold;
- caret/mouse/selection remain stable;
- malformed/incomplete Markdown does not break editing;
- changed projection is bounded.

## Gate 3 — large-note viewport

Use GPUI `List` with semantic/chunk layout units on 5 MiB/100k-line fixture.

Pass when:

- initial editable state does not require layout of the whole document;
- normal typing/caret movement stays bounded;
- reveal/image-height changes do not produce pathological scroll jumps;
- p95 foreground budget is near/inside the foundation target on reference Mac.

If GPUI List fails, an ADR may introduce a custom block-height index; do not preemptively keep both.

## Gate 4 — data safety

Pass deterministic and real-filesystem tests for:

- atomic save;
- expected-base mismatch;
- external edit just before commit;
- edit while prior snapshot saves;
- save failure;
- dirty close/quit;
- rename/delete while open;
- symlink refusal.

No silent overwrite in the test matrix.

## Gate 5 — vault/search loop

On generated 20k vault:

- background scan publishes usable tree before full index is done;
- watcher/reconcile handles normal operations and storm overflow;
- Quick Open responds within target on reference host;
- FTS builds incrementally and returns partial-index results;
- current FTS can be interrupted and stale results never publish;
- DB deletion/corruption causes rebuild rather than data loss.

## Gate 6 — product shell

Only after Gates 0–5:

- file tree commands;
- tabs/session;
- complete MVP Markdown styles;
- real local images;
- wikilink navigation;
- Quick Open/search UI;
- conflict/error UI;
- settings.

## Gate 7 — release foundation

Before first public MVP:

- all CI green;
- authoritative macOS benchmark recorded;
- real GUI/IME smoke complete;
- release checklist complete;
- Developer ID signed/notarized DMG passes Gatekeeper;
- third-party notices generated;
- cache clearing/rebuild tested;
- no updater/network behavior unexpectedly present.

---

# 33. Definition of MVP complete

MVP is complete when a user can install InkVault on supported Apple Silicon macOS, point it at an existing ordinary Markdown folder and use the following loop without data loss or noticeable systemic lag:

1. open vault;
2. browse file tree;
3. create/open/rename/move/trash Markdown notes and folders;
4. edit long Markdown with Unicode/IME;
5. see live-preview formatting while raw source appears at the edit context;
6. view local images;
7. switch tabs;
8. jump through basic Markdown links/wikilinks;
9. Quick Open files;
10. search note bodies;
11. autosave safely;
12. survive external file changes with explicit conflicts;
13. reopen the app with useful session state.

It is not necessary for MVP to imitate the rest of Obsidian. In particular, no plugin ecosystem, graph, backlinks panel, properties UI, sync, mobile app, semantic search, rich table editor, Mermaid/MathJax, language-aware code highlighting, exact element-level Live Preview parity or updater is required.

---

# 34. Maintainer implementation workflow

For every feature/change after bootstrap:

1. identify the owning subsystem from the repo map;
2. verify the change does not violate a constitutional rule;
3. add/adjust the lowest-level deterministic test first where feasible;
4. implement through existing domain command/event boundaries;
5. run targeted tests;
6. run `just check` before merge;
7. run relevant benchmark when editor/layout/search/vault hot paths changed;
8. update an ADR only if a durable boundary changed;
9. do not opportunistically upgrade foundation dependencies in the same PR.

Code-review questions:

- Is any blocking work reachable from a GPUI callback?
- Can this background result become stale, and where is its revision/generation check?
- Is a queue unbounded?
- Can this path write a different file than the `DocumentId` currently represents?
- Can a failed save mark content clean?
- Does a visual feature mutate source to make rendering easier?
- Did a path get converted with `to_string_lossy()` before a write/rename?
- Is SQLite leaking into app/core?
- Is a new abstraction solving a demonstrated second implementation, or merely anticipating one?
- Did performance-sensitive work add O(document) behavior?
- Did the change add a network/license/platform surface that needs ADR review?

If the answer exposes a violated invariant, fix the design rather than documenting the violation away.

---

# 35. Handoff contract for the next LLM/developer

This document is deliberately prescriptive.

The next implementation agent MUST NOT restart framework/search/editor architecture selection. It should begin at the earliest incomplete bootstrap gate and implement the structures/contracts here.

When code reality contradicts this handbook:

- for a local implementation detail, adjust the detail while preserving the constitutional contract;
- for a foundation dependency/API mismatch, prove it with the exact pinned source/compiler output and amend the handbook in the same change;
- for a constitutional change, stop and write an ADR with measured evidence before proceeding.

There are **no intentionally unresolved critical A/B decisions** in handbook v1. Deferred features are deferred; they are not invitations to redesign the MVP during bootstrap.

---

## 35.1. Iteration 21 editor/transform implementation amendment

This narrow amendment records repository reality without reopening the foundation architecture:

- persisted editor typography now has separate `editor_font_family` and `code_font_family`; fenced-code rows use the latter, while prose and inline code keep the editor family;
- optional line numbers are UI decoration, not source. The outer gutter always derives the physical file line from `VisualBlock::line_index + 1`, including every opening/body/closing fenced-code row; fenced-code body rows additionally carry projection-computed `code_line_number` for local `1..N` numbering rendered inside the code surface. Physical source identity therefore stays continuous and is never replaced by code-local numbering. Both number classes use the existing muted semantic and remain virtualized; the outer gutter stays off-layout;
- editor viewport invalidation is isolated behind a child `Entity<EditorSurface>` while `WorkspaceWindow` retains the sole document/projection/input authority and the same `ListState` remains the sole scroll authority. Parent semantic notifications flow down to the child; wheel-only list notifications do not rebuild unrelated workspace chrome. Static row preparation may use bounded revision/theme caches, and static single-line rows that fit the current viewport may additionally reuse a bounded GPUI `ShapedLine` and paint it directly. Caret/selection/search rows, wrapping-sensitive rows, hanging lists, quotes and other rich rows stay on the normal `StyledText` path; no second editor model or custom scroll authority is authorized;
- inline rename surfaces are single-line text controls and must preserve UTF-8 boundaries, selection state, standard clipboard/select-all behavior and GPUI shaped-text hit-testing;
- Git-history navigation preserves a physical top-source-line anchor across current/snapshot transitions and maps/clamps that anchor only after the target projection is available; snapshot-specific visual row numbers are not durable navigation state;
- ADR-0006 remains authoritative for document transforms. Guests return bounded source edits only. The host may precompute a Git-like diff from a validated plan and virtualize its display, but preview policy, rendering, Apply and Undo remain host-owned and no WIT expansion follows from diff presentation.

These refinements do not authorize a second editor model, arbitrary plugin UI, per-frame whole-document diffing, or theme-specific hard-coded colors.

---

## 35.2. Iteration 22 performance, transform and Settings amendment

Target-host evidence after Iteration 21 showed editor scroll peaks still around 70–80% CPU, materially above the ~30–40% reference range. This is sufficient evidence for the next previously deferred hot-path reduction without replacing the editor architecture:

- GPUI `ListState` remains the sole viewport/height/scroll authority. Materialized rows expose only the geometry required for hit testing; left/right/down/move/up ownership is consolidated on the editor viewport instead of allocating equivalent handler closures on every visible row. This is an invalidation/element-budget optimization, not a second input model.
- Static one-line text may reuse bounded `ShapedLine` objects and direct canvas paint. Physical and code-local line numbers use a separate bounded shaped-number cache so enabling the gutter does not add a fresh text-layout primitive per visible number on every scroll frame. Empty indentation-guide layers are not built. Dynamic selection/caret/search/wrapping and other rich rows stay on the established renderer. Durable per-file scroll/session anchors are coalesced independently from the 32 ms event pump; visual scroll state stays live and explicit navigation captures immediately.
- The physical file-line gutter is continuous through fenced code. Code-local `1..N` belongs inside the code surface. Narrow windows reserve a larger minimum row clearance for the absolute outer gutter; the 83-column readable maximum remains authoritative and is never widened by chrome.
- `DocumentTransform` remains one whole-document guest invocation returning bounded batch edits. Host preview generation must not truncate the source: the trusted edit-plan diff is built completely off the GPUI foreground thread with source/range sweeps linear in document size plus edit intersections, then virtualized for display. Guests should coalesce nearby micro-edits into bounded transport batches when semantics permit.
- ADR-0006 remains authoritative: Pulley is still the default developer-preview engine. Algorithmic/host costs are optimized here, but Cranelift is not enabled silently; its exact signed/notarized macOS packaging/JIT gate remains open.
- Settings persist the last visited section. Standalone Settings performs its own background installed-font refresh, and a virtualized selector opens by clicking the current font name while arrow cycling remains available. Reset controls restore repository defaults. New defaults are `PT Sans` for UI/tree/editor and `PT Mono` for fenced code; `Inter` and `JetBrains Mono` remain built-in alternatives. A compact OFL-licensed TTF pack for those four families is embedded and registered once through GPUI `TextSystem` before the first window, while system font discovery stays additive. This records the Iteration-22 state; ADR-0011 and §35.4 supersede only its default/bundled-family choice while preserving the same GPUI text-system and installed-font-discovery authority.
- Soft-wrapped text preserves semantic paragraph indentation: list continuations align to projected list content and ordinary leading spaces/tabs become the continuation prefix. Transparent macOS titlebar drag ownership belongs only to intentionally blank regions, not parent containers that also contain interactive tabs/buttons. Short plugin command choosers size naturally; tree-row hover/selection chrome spans the full sidebar width.

Bundled font bytes are application resources only: they never become vault data and do not authorize a second rasterizer, web-font stack or alternate text-layout authority.

---

## 35.3. Iteration 23 inline-title, focused search, packaging and external-file amendment

This amendment records four bounded extensions without changing the ordinary-vault authority model:

- the editor may render an editable filename title above Markdown content, but that title is UI-only. It must not enter source bytes, `DisplayMap`, Markdown line identity, undo history, plugin input or search offsets. Header edits reuse the same collision-safe file-operation path as tree rename;
- Spotlight may own a `CurrentFile` scope whose only effect is revision-guarded yellow match highlighting in the active document. It reuses the existing highlight worker and exposes no selectable match rows, so Enter cannot become a hidden navigation command;
- package/release automation may produce portable per-platform archives and `.md`/`.markdown` editor associations. During the current validation phase every repository workflow remains manual-only. Cargo Packager configuration must be selected explicitly rather than relying on working-directory autodetection;
- ADR-0010 is authoritative for files opened by the operating system outside a normal vault. Such files use one app-managed **Temporary files** workspace with opaque durable Markdown mirrors plus a small schema-2 relationship manifest. The workspace is directly available from Vault selection but is never `last_vault`/`recent_vaults`. Mirror identity is a stable `entry_id`/opaque filename independent of its current folder, so mirrors may be moved into nested folders while reconcile updates the mutable cache path and startup can repair it by unique mirror filename. New unsourced mirrors autosave locally and derive their visible name from content; Cmd+S opens Save As to attach the first external source. Autosave may update only the mirror; writing an attached external source requires explicit Save plus a current-external fingerprint check. Ordinary mirror rename/trash remains identity-managed, and history removal without an explicit discard flow is safe only for synchronized entries. The safe slice accepts only regular UTF-8 text without NUL bytes and applies a 64 MiB per-file guard on both import and outward export.

The external-file workspace is a compatibility shell around the existing document/save architecture, not a second editor or a relaxation of ordinary-vault data ownership.

Editing presentation is source-oriented: all textual rows, including Markdown headings and fenced code, use one editor font size, line height and per-row vertical spacing. Heading color/weight may still differ. Heading/code presentation sizes and larger vertical spacing belong only to Reading mode. The physical source-line gutter is viewport-anchored at the editor's visible left edge (adjacent to the file tree when present, window edge in focus mode) and uses a thin horizontal row separator; it must not move back beside the centered readable text column.

---


## 35.4. Iteration 24 editor-shell, typography and managed-file presentation amendment

Iteration 24 refines presentation and search without replacing the editor, navigation-flow, save or managed-external-file authorities. ADR-0011, ADR-0012 and the Iteration-24 addendum to ADR-0010 are authoritative where they narrow older presentation defaults.

- The virtual filename title remains UI-only and outside Markdown source, but it is materialized inside the first virtual editor row. It shares the same readable-column container as source rows, participates in `ListState` height/scroll ownership and uses shaped-text hit testing for ordinary-vault header rename. It must not create a second document/editor model or a source offset before byte zero.
- Editor width is a persisted presentation choice: the existing measured 83-column cap remains the default, while full-width mode may consume the editor viewport remaining after row/gutter/minimap chrome. Both modes keep the same source offsets, wrapping authority and virtual list.
- `show_markdown_source` is a projection presentation policy. When enabled, Markdown syntax markers remain visible even when the caret is elsewhere; Reading mode remains its separate rendered projection. Toggling source visibility must not mutate document bytes or navigation state.
- File-tree visibility owns the complete left workspace sidebar, including the activity/plugin rail. The normal-vault preference defaults visible and remains persisted; the managed Temporary-files workspace starts hidden without overwriting that normal-vault preference.
- ADR-0011 changes bundled/default typography to Inter Variable for UI/tree/editor and JetBrains Mono Variable for fenced code. PT Sans/PT Mono are system-optional only. Edit-mode heading/body/code font size and line-height equality from §35.3 remains mandatory; no separate code scale is introduced.
- ADR-0012 keeps the navigation-flow model but makes its tab strip optional and hidden by default. The topmost command bar owns Back/Forward, Git, reading, document-menu and editor-focus controls; the redundant filename/breadcrumb toolbar is removed. Enabling tabs renders the strip directly below that command bar without changing loaded-document or flow identity.
- In the managed Temporary-files workspace, metadata `display_name` is authoritative for filename search and search-result presentation. Opaque mirror paths remain internal identity/navigation keys and must not leak as the normal filename label when metadata exists.
- The managed-file status affordance appears immediately before the display name. Hover may reveal a same-status-colored discard `×`. A synchronized mirror may use the existing re-observing safe-removal path; dirty/conflicting/unsourced mirrors require explicit second-step discard confirmation, and discard deletes only mirror content plus relationship metadata, never the attached external original.
- The document command menu is host-rendered and may expose Reading mode, Show source, Find and Delete. Checkmarks describe persisted/current state; destructive behavior must route through the same ordinary-vault trash or managed-external safe/discard contracts rather than bypassing them.

These refinements are presentation and compatibility policy. They do not authorize a second tab model, a second scroll authority, path-as-document-identity, or direct autosave writes to attached external originals.

---

## 35.5. Iteration 25 persistence, source-language and manual-order amendment

Target-host testing of Iteration 24 exposed two concrete correctness bugs (destructive inline-title truncation plus stale scan-local `FileId` after rename) and a macOS path-spelling test assumption. Iteration 25 also changes state ownership. ADR-0013 and ADR-0014 are authoritative where they supersede older rules.

- Inline filename editing is never a display truncation operation. The validated full stem enters the ordinary rename path. Watcher/full reconcile treats relative path as the durable bridge and remaps scan-local `FileId` values in tabs/history/loaded documents so a renamed note remains navigable after switching away and back.
- Document/context menus must be clamped against the current GPUI window viewport. A top-right command trigger opens its menu inward; no popup may rely on a fixed right-side offset that can place content outside a narrow/restored window.
- ADR-0013 supersedes ADR-0011: PT Sans/PT Mono are bundled defaults again, while Inter/JetBrains Mono remain embedded alternatives. App-settings schema migration rewrites only the exact Iteration-24 default quartet. Editor presets expose PT Sans + PT Mono and PT Mono + PT Mono. The edit-mode one-size/one-line-height invariant still applies.
- Vault metadata schema 2 may persist only bounded vault-local presentation/organization state in addition to identity metadata: selected theme IDs/mode (not theme definitions), UI/tree/editor/code font families, UI/tree/editor sizes, sidebar visibility, optional focused-editor path, per-note source language and manual tree rank order. If no presentation snapshot exists, the vault starts from product defaults rather than inheriting another vault's presentation; normal vaults default sidebar-visible and the managed Temporary-files vault defaults sidebar-hidden. These values are resolved before the destination workspace's first paint, including in-window vault switches.
- ADR-0007's runtime focus mechanism remains separate from OS fullscreen, but ADR-0014 supersedes its prohibition on persistence for the Editor restore intent. Only the focused relative path is durable. Missing paths invalidate the restore instead of focusing an unrelated tab.
- The managed Temporary-files relationship manifest is schema 3 and preserves each external source's language independently from the opaque `.md` mirror extension. Unknown/no extension defaults to Markdown; explicit plain-text extensions use a source-preserving no-syntax projection; known programming/data/markup extensions use a canonical code language and the existing code-font/visible-row syntax presentation. Document bytes and undo/source offsets do not change.
- Manual tree sorting is presentation only. Same-parent drag establishes a durable rank order; filesystem hierarchy stays authoritative and cross-parent relocation continues to use Move. New created items enter after the active sibling when possible, and rank/language/focus metadata follow path rename/move/delete rewrites.
- Real native window fullscreen plus restore bounds are installation-local state in the app system-data SQLite database, not vault/session metadata. They are read before main-window construction so native fullscreen restores without a windowed first-frame flash. Auxiliary windows do not own this state.
- macOS external-source canonicalization remains a production invariant. Tests comparing temporary paths must compare canonical spellings (`/private/var/...` versus `/var/...`) instead of weakening source identity.

These additions do not authorize theme definitions inside vaults, a second code editor, filesystem mutation for sorting, or native-window state in vault metadata.


## 35.6. Iteration 26 scroll, Temporary-close and multi-window amendment

Iteration 26 fixes shell behavior exposed by host testing without changing the editor/source/save authorities. ADR-0015 is authoritative for the new multi-window and Temporary-close boundaries.

- Auto minimap width reservation is decided from the current editor projection before asynchronous raster publication. If the configured threshold says a minimap will appear, its column is part of first useful editor layout; late image publication may repaint pixels but must not shift text horizontally.
- Editor scrollbar thumb extent/progress must be independent from incrementally materialized GPUI row bounds and caret/selection reshaping. Stable document/source units and configured text metrics own thumb geometry; measured row bounds remain permitted only for local drag-to-`ListOffset` placement. No `measure_all()` or duplicate scroll authority is introduced.
- The minimap viewport rectangle follows the same split authority: its top edge may use measured local row geometry for precise position, but its height must come from stable source-document units mapped through the minimap source→visual prefix. Selection/caret repaint must not resize or blink the overview rectangle.
- The virtual filename title remains outside source byte offsets but uses an explicit bold weight so it reads as the document title while retaining the same editable virtual-row alignment and scrolling behavior.
- Blank tab-strip space is an explicit interaction surface: a double click creates an empty navigation flow with no fake file/path. The next normal navigation fills that flow. The interactive blank strip is not a native titlebar drag region because native double-click behavior may consume the product gesture. Blank file-tree space double-click creates a new root note; row handlers stop propagation.
- The top-right document context menu is anchored below its command-bar trigger and then clamped to the live viewport. It may not cover the button that opened it in normal supported window sizes.
- Context menus own an occluding full-workspace backdrop. Outside clicks close the popup without activating the control underneath; therefore clicking the same ellipsis while its menu is open closes it instead of close-then-reopening. Tree rows expose a compact left-click ellipsis that enters the same context-menu path as right-click and keeps the Finder-style label dot in the right-side action cluster.
- Editor text selection has a dedicated `editor.selection.background` semantic theme token, separate from generic `element.selected`. InkVault Classic Dark uses `#313F5CFF`; older partial themes inherit the matching built-in fallback. Raw colors remain app-owned theme definitions, while each vault persists its existing `ThemeSelection`, so the resolved selection background follows the vault without duplicating palette data into metadata.
- Dirty/conflicting/unsourced Temporary entry removal is transactional. A centered Save / Don’t Save / Cancel modal is the only destructive decision boundary, and live in-memory edits override a stale persisted `Synced` presentation status. Save first flushes the private mirror, then exports; an unsourced mirror requires a successful Save As path/export. Cancel, picker cancellation, mirror-save failure and export failure keep the entry. Don’t Save is explicit mirror discard and never deletes an attached external original; if a private-mirror write is already in flight, discard waits for that write to settle and then removes the mirror so no orphan can be recreated after the user chose discard.
- Temporary vault switching treats the private mirror as durability authority and attached originals as independent export targets. Conflict/missing state inside the private managed cache is refreshed and must not produce the ordinary-vault unresolved-state block. An actual inability to persist the private mirror may pause switching to avoid data loss. Ordinary-vault conflict behavior is unchanged.
- Repeated same-process vault switches may use a bounded process-local warm `VaultTreeSnapshot` to avoid a second synchronous full-directory scan before first frame. Warm trees are latency hints only: they are never persisted into the vault, never bypass `VaultInstanceLock`, and the new watcher must immediately schedule a background `full_reconcile` so filesystem truth wins after open. Cold opens and explicit derived-cache clears still scan normally.
- Multi-window is opt-in from the vault manager. Ordinary vault switches continue to replace the current workspace. “Open in New Window” constructs an independent workspace through the normal bootstrap path; the existing per-vault writable-instance lock still rejects duplicate writable windows for the same vault. The global theme registry remains app-owned, but each committed workspace resolves semantic color tokens from its own vault-owned theme selection during render. Auxiliary windows start windowed and neither consume nor persist the primary app-system fullscreen snapshot. The manager may reveal a vault in the platform file manager and remove it from launcher history without deleting vault data.
- Managed-file status UI separates status from close intent: a 6 px colored dot sits in an 18 px hit target and hover exposes a larger neutral-gray close `×`.
- Rust 1.99 warning/Clippy fixes must change source to the idiomatic form rather than add lint suppressions. Source audit checks should enforce architecture/behavior and avoid brittle exact formatting where no source spelling is architecturally required. Generated `target/` remains forbidden in result artifacts.

These refinements do not authorize a second editor model, a second scroll authority, autosave export to external originals, implicit new windows for every vault switch, or deletion of vault directories from launcher-history controls.

---

## 35.7. Iteration 27 rename/Git and Smart Search amendment

Iteration 27 activates the lexical S0–S4 portion of `inkvault-smart-search-research-v2.md` and fixes a rename lifecycle race observed on the target app. It does not activate semantic search or a plugin search-provider boundary.

- An app-initiated rename owns one expected self-operation window. Watcher snapshots that report the same operation as `Deleted(old) + Created(new)` are normalized back into a stable `Renamed` delta before document conflict/missing handling. This is correctness, not watcher-event suppression: the current scanned filesystem snapshot still replaces the tree. A Git rename may also normalize the inverse echo while a failed rename commit is rolling `git mv` back.
- Filename editing in the tree remains one single-line control, but its rendered text is horizontally offset inside a clipped viewport so the actual shaped-text caret remains visible for long names. The underlying rename value, hit testing and filesystem operation are unchanged.
- Git integration remains the existing serialized system-Git CLI architecture. Before renaming a regular file in a vault-owned ready Git repository, InkVault checks whether the path has history. If no history exists the ordinary rename continues. If history exists, a centered decision surface offers cancel, a plain filesystem rename that intentionally does not mutate Git, or a history-preserving path that performs `git mv` and a path-limited rename commit. Unrelated staged paths must remain untouched. Git history reads use explicit rename/copy detection and historical preview resolves the path that existed in each selected commit. No `git2`/libgit2 dependency is introduced.
- Search schema version 2 keeps SQLite FTS5 as the sole full-text authority and indexes `(file_name, title, rel_path, body)` with starting BM25 weights `8/4/2/1`. Existing temporary/external workspace display-name substitution remains the indexed `file_name`; opaque managed IDs are not reintroduced into visible result labels.
- User text is never raw FTS syntax. Ordinary terms are literal-safe AND clauses. The host may generate a prefix branch only for the final token, only from three Unicode characters onward, and only in `file_name/title/rel_path`; body prefix remains off. No FTS `prefix=` index is added without benchmark evidence.
- `QueryIntelligence` is native `search-index` infrastructure. It may derive a corpus-evidenced RU↔EN physical-keyboard layout interpretation and one conservative natural-word typo suggestion from an immutable `fts5vocab`-derived correction snapshot. Code/path/mixed-script/number tokens are not typo-autocorrected. A typo may cause at most one corrected FTS fallback when the normal lexical result is empty; correction-snapshot build failure fails open to raw/layout-only search. The raw query remains available through the UI.
- Spotlight preserves immediate Nucleo navigation and section ownership; indexed content uses the same 75 ms lexical delay/generation/cancellation authority as persistent search. Search Sidebar remains the exhaustive FTS surface. Rank diagnostics are typed and internal; no user-facing synthetic relevance percentage is introduced.
- The lexical implementation has an explicit stop point. Core Spotlight semantic search, MiniLM/runtime/model supply chain, ANN/HNSW and public `SearchProvider`/WIT expansion remain deferred until a separate measured spike satisfies the research gates. Search must remain fully usable without any semantic component or plugin runtime.
- Search quality changes require the repository evaluation fixture and high-cardinality measurements. 50k/100k/200k are stress targets, not shipping guarantees. The inherited hard SLOs remain authoritative until measured evidence and, where required, an ADR changes them.

These changes preserve filesystem/document identity authority, app-without-SQL layering, one FTS engine, one search worker plus one index writer, and the existing plugin activation boundary.

---

## 35.8. Iteration 28 rename-cache, progressive-search and staged Automation amendment

Iteration 28 records three narrow corrections plus one explicitly staged plugin-platform extension. ADR-0016 and ADR-0017 are authoritative where this amendment refines earlier wording.

- `VaultTreeSnapshot::version` is not a globally unique snapshot identity because local-operation reconciliation and filesystem-watcher reconciliation own independent producers/counters. Any UI cache whose rows/closures capture scan-local `FileId` values must therefore validate the actual snapshot node backing in addition to the numeric version. A same-version/different-snapshot publication must rebuild projected tree rows. Durable/session identity remains path-based as already required; this does not make `FileId` persistable.
- Git `--numstat -z` parsing must preserve the trailing tab of an empty path field for rename/copy records. Trimming record-ending whitespace before detecting the empty path destroys the marker that tells the parser to consume the following NUL-delimited source/destination paths.
- ADR-0017 supersedes the §35.7 sentence that the persistent Search Sidebar is FTS-only in presentation. On each input mutation the Sidebar may synchronously publish a small Markdown-only tranche from the already-resident Nucleo navigation catalog, while clearing stale FTS rows. SQLite FTS5 remains the sole full-text/relevance authority and publishes later under the existing debounce/generation/interrupt rules. Duplicate path rows are removed when authoritative FTS hits arrive, and selection is restored by relative path. This is progressive publication, not a second body-search engine.
- Search correction is explicitly user-controllable through a session-local non-strict/`Loose` mode. When disabled, both navigation and indexed search use the literal query. When enabled, deterministic RU↔EN keyboard-layout remapping and conservative typo handling may perform only bounded fallback work. If raw FTS is empty while the correction snapshot is stale/not-ready, one deterministic layout-remapped FTS query may use current indexed retrieval itself as corpus evidence; raw/forced-literal search remains one action away.
- ADR-0016 replaces the experimental plugin runtime's one-global-serial execution queue with a bounded dispatcher plus one bounded serial lane per plugin id. Lanes share immutable Wasmtime engine configuration but own mutable runtime/component state. Per-plugin ordering is preserved, unrelated plugins can progress independently, and no guest execution moves onto GPUI foreground. Queue saturation is a typed busy condition.
- The P2A Automation surface added in Iteration 28 is **preview-only**. App-side modules may define session-scoped opaque file/document handles, revision-guarded editor transactions, bounded whole-set dynamic commands with host-evaluable predicates, vault-scoped small storage, versioned metadata snapshots, bounded/coalescing events with `resync_required`, source-preserving frontmatter scalar patches and finite host-rendered UI request values. Preview WIT/SDK definitions live outside the installed runtime bindgen/manifest gate. They do not activate `inkvault:automation@0.1` or Obsidian JS compatibility.
- Before that gate can accept Automation components, the remaining host-call topology evidence from `inkvault-obsidian-api-compatibility-research-v2.md` still has to pass: live sync/async import behavior, user-prompt suspension, cancellation on disable/vault close/quit, timeout accounting, no-lock/no-cycle conformance and per-plugin ordering under actual host calls. P2B metadata collections, P2C privileged capabilities and P3 QuickJS/Obsidian façade remain separately gated/deferred.

These refinements preserve one filesystem/document/save authority, one lexical FTS authority, GPUI-only host UI, no durable runtime IDs, no generic DOM/CM6/Node surface and no public Automation ABI before its explicit gate passes.

---

## 35.9. Iteration 30 viewport paint and bounded Read Aloud amendment

Iteration 30 activates the narrow TTS-provider boundary from ADR-0019 through ADR-0020 and narrows the remaining editor scroll cost using the measured Nexus-style viewport paint boundary. It does not activate the staged Automation ABI or a generic plugin network surface.

- Virtualized editor rows remain owned by the existing GPUI `ListState`; no second scrolling or document-layout authority is introduced. For already-shaped, single-line, non-code rows without dynamic decorations, list items keep layout/hit-test placeholders while one viewport-level canvas paints cached text and physical line numbers. Wrapped/code/image/caret/selection/search/read-aloud rows stay on the existing rich path. The viewport scene is frame-local but retains vector capacity between scroll frames.
- A TTS component uses the dedicated `tts-provider-plugin` WIT world. `plugin-runtime` generates one private bindgen module per public WIT world, and the manifest `api` selects the exact typed instantiation path. Future public worlds require their own bindings/validator or an explicit versioning ADR; unrelated worlds must not share an unqualified generated namespace.
- TTS enablement is stronger than component compilation: the host calls the typed `providers()` export and cross-checks provider identities, defaults, model/voice catalogs, capability flags and network requirement against the manifest before the plugin is considered enabled.
- TTS transport is service-scoped and host-owned. The guest may return only bounded local/HTTP/WebSocket plans referencing manifest-declared origins/secret slots. Remote cleartext is forbidden; HTTP/WS is allowed only for loopback. Redirects are not followed. This does not grant Automation or other plugins generic socket/process/filesystem authority.
- TTS credentials are host-held in the platform credential facility and are never returned to the guest or persisted in ordinary settings. A provider/origin requires explicit first-use consent before note text is transmitted, and that consent is revocable.
- Read Aloud launch/configuration/playback UI is host-rendered and independent from document-transform command contributions: Activity Rail entry, provider/voice/model/speed/follow sidebar, Community Plugins credential/consent controls and the floating playback controller. Highlight and follow become active on the worker's audible-start event, not while remote synthesis is still pending; paused audible speech retains its highlight. Manual editor/minimap/scrollbar scrolling disables follow.
- Speech text is derived from the existing Reading `DisplayMap` semantics rather than a second Markdown parser. Hidden Markdown/link/image/code syntax is not sent to TTS, list items keep their structural boundaries without speaking list markers/task boxes, and host punctuation cleanup may normalize prose colons to sentence-like pauses while preserving time/URI separators.
- The Read Aloud worker is an ordered bounded pipeline: at most two provider syntheses are in flight and two following segments are prefetched while the current segment is audible. Playback order remains segment-index authoritative; prefetched output cannot jump ahead, and generation changes/Stop invalidate queued or prepared old work.
- Activity Rail keeps built-in/System actions and Community Plugin contributions as separate host-owned sections with a fixed visual separator and separate persisted order preferences. Drag reordering is section-local; plugin contributions cannot be persisted into the System section or vice versa, and disabled contribution keys retain their relative persisted slot for re-enable.
- Provider audio is ephemeral and playback remains host-owned. Document revision changes invalidate the speech generation and prevent late provider work from starting playback. The current bounded HTTP/WSS implementation intentionally avoids introducing a general Tokio runtime; physical cancellation of a blocked WSS helper is best-effort and must be re-evaluated only from measurements.
- The staged P2A Automation definitions from §35.8 remain preview-only. The Host-Call Topology/lifecycle/cancellation evidence required by `inkvault-obsidian-api-compatibility-research-v2.md` still gates any public Automation host imports, and no SearchProvider plugin is introduced by this iteration.

These refinements preserve one editor/source authority, one GPUI list scroll authority, host-owned safety/UI, explicit public WIT profiles and the existing Search/Automation gates. Target-host Rust checks, packaged credential/audio smokes and scroll profiling remain release evidence rather than assumptions from source inspection.

---

## 35.10. Iteration 31 adaptive Read Aloud, plugin visuals and corrected editor/minimap amendment

ADR-0021 refines the Iteration-30 provider pipeline without changing document, editor-scroll,
plugin-runtime or transport authority. Target-host feedback inside Iteration 31 also rejects the
first prepaint micro-optimization and replaces it with a narrower minimap hot-path correction.

- Read Aloud provider batches target roughly 500 characters and prefer sentence boundaries, but
  normal readable paragraphs/list blocks may share one request. Structural block pauses remain
  `\n\n` in provider text. A request remains capped at 650 characters. Fenced code/frontmatter
  exclusions are hard batch boundaries and are omitted from the authoritative `source_ranges` used
  for follow highlighting. A From-caret plan must begin at the first readable unit at/after the
  caret even when neighboring text would otherwise be coalesced.
- Playback follows a waterfall: queue the current chunk first, admit the next only after current
  reaches Prepared, and admit the conditional third visible slot only after real measurements show
  provider throughput at or below real time and current plus next are already ready/playing. At
  most two provider syntheses may be in flight as a safety bound; ordered playback/generation
  invalidation remains authoritative.
- TTS retry is host policy, not guest policy: at most three attempts with 250/500 ms exponential
  backoff for transient network/remote-provider failures. Policy, credential and playback failures
  remain fail-fast.
- Read Aloud diagnostics are ephemeral process-local UI data. The detailed sidebar may show state,
  characters, render seconds, audio seconds, chars/second, audio/render ratio and attempts. The
  floating controller uses compact traffic-light health only: green = ready/playing, yellow =
  rendering, red = queued/not-ready or failed; a preparing state uses a compact spinner without a
  status sentence that can shift the controls.
- Background Record is an independent host-owned render lane. It renders the complete document,
  publishes bounded progress, appends provider audio to a private bounded temporary file, and only
  after completion publishes a single provider-format MP3 or host-assembled WAV to the system
  Downloads directory. System voice has no record path because it exposes no provider audio
  payload. The lane is not a second playback state machine and does not grant filesystem access to
  the guest.
- Plugin visual metadata is declarative: optional package-local SVG basename plus `#RRGGBB` tint.
  Install validates and copies the SVG into the immutable app-owned plugin store. Host surfaces may
  render that copied asset via plugin ID, but no plugin gets arbitrary UI, remote-image or asset-path
  authority.
- Activity Rail continues to persist System and Community Plugin order separately. The subtle
  separator and cross-section drag rejection are invariant; plugin visuals do not alter ordering
  ownership.
- The first Iteration-31 common-row shaped-prepaint capture merge is **reverted** after target-host
  testing found no CPU improvement and a minimap regression in the same test pass. Iteration-30 row
  prepaint ownership is restored. Frame-local pointer rows use a `Vec` rather than a `HashMap`
  because hit testing is already linear.
- GPUI `ListState` remains the only editor scroll authority and Iteration-30 `ViewportScene` remains
  the static editor paint boundary. ADR-0022 supersedes the interim fixed-tile minimap attempt: the
  interactive minimap retains one bounded sampled-row atlas keyed only by immutable
  document/revision/theme/device identity, while ordinary scroll changes only clip/transform and a
  separate viewport overlay. Viewport-highlight geometry derives from the editor scrollbar's stable
  source-line units mapped through exact `source_visual_starts`; never use incrementally materialized
  `ListState::bounds_for_item` rows as minimap-thumb geometry authority. Frame-local block/pointer
  geometry uses capacity-retaining vectors and must not become a second scroll model.
- Spotlight and persistent Global Search share one host-owned single-line input behavior:
  `EntityInputHandler` UTF-16/IME semantics, click/drag caret selection, Shift-arrow extension,
  Cmd/Ctrl A/C/V/X, bounded undo/redo, and the same `EDITOR_SELECTION_BG` semantic text-selection
  surface used by the editor. Search input ownership must prevent those edit actions from mutating
  the document behind the search surface.

Target macOS CPU/frame-pacing claims still require Instruments/GPUI runtime measurement with the
same note, font, window geometry, minimap setting and display refresh rate. Source-level elimination
of minimap raster/upload work is not a substitute for that gate.

## 35.11. Iteration 32 semantic tables, occurrence-aware Spotlight, playback-ready TTS and scroll correction amendment

ADR-0023 records the narrow authority changes required by target-observed Iteration-32 correctness
issues. The underlying source/editor, FTS5, GPUI `ListState` and host/plugin trust boundaries remain
unchanged.

- Markdown pipe tables are one semantic Live Preview block group. A conservative header + delimiter
  recognizer may project inactive rows into rendered cells (including delimiter alignment), but when
  the caret enters any row the whole table group reveals source. Escaped pipes and inline-code pipes
  do not form cell boundaries. This is intentionally smaller than current Obsidian's richer table
  manipulation UI: row/column controls, cell navigation and WYSIWYG structural mutation remain a
  dedicated future editor feature rather than a second hidden document model.
- Newline caret reveal is a post-mutation/post-projection action. Enter queues the updated physical
  source line and only asks `ListState::scroll_to_reveal_item` after the new `DisplayMap` and item
  count are synchronized; editing code must not scroll against the stale pre-edit virtual list.
- Search-index schema/ranking remains one FTS5 row per note. Global/folder content search stays one
  ranked candidate per file and may annotate that row with the first literal body range plus total
  occurrence count. Exact file scope may expand the confirmed file hit host-side into source-ordered
  occurrence candidates, each with exact byte range/index/count. Spotlight presents the filename
  once, count badge at the top-right and one-line highlighted context beneath; the unscoped result
  tranche remains bounded.
- Speech planning has one provider-agnostic chunk policy shared by playback and recording: target
  1000 Unicode scalar values, preferred minimum 800 and hard planning cap 1200. Packing prefers a
  nearby complete paragraph when it fits, avoids starting a long next paragraph merely to consume
  its short opening sentence, and still honors hard exclusion/caret boundaries. The Rust TTS guest
  SDK hard input cap is raised from the stale 600 to 1200 so the provider boundary accepts every
  host-planned segment; this is the root cause of the observed internal `1..=600` recording error.
  If target testing later proves a *remote upstream* lower cap, that provider must expose/negotiate
  its capability; recording must not quietly fork a private chunker and recreate playback/record
  drift.
- In the host Read Aloud pipeline, `Prepared` means playback-ready host audio. Provider output
  conversion (including PCM-to-WAV) and private temporary-file materialization finish before a
  prepared item is published. Audible handoff starts only the platform player, and the prepared
  artifact is deleted by RAII after playback/cancellation/error. This removes known conversion/file
  work from the chunk boundary but does not claim provider silence or per-process player startup has
  disappeared; target audio/CPU traces remain the evidence gate.
- Floating Read Aloud preview text is whitespace-flattened and height-bounded; host controls may use
  larger SVGs and tooltips. Turning Follow from off to on during active playback immediately reveals
  the current chunk. macOS Now Playing/remote-command integration remains deferred under the
  cheap/simple gate because supported integration requires a native MediaPlayer
  `MPNowPlayingInfoCenter`/`MPRemoteCommandCenter` lifecycle rather than an `afplay` option.
- Header filename rename reuses the existing UTF-8-safe `RenameEdit.selection_anchor` for mouse drag
  selection. It does not introduce a separate header text buffer or rename transaction.
- GPUI `ListState` remains the only editor scroll authority. Stable source-line estimates still own
  scrollbar visibility and thumb **extent** so selection/wrapping prepaint cannot resize the thumb.
  Previous completed materialized-row bounds may be sampled only to correct thumb **progress** from
  the genuinely visible source overlap; they are observational, one-frame-late geometry and must not
  become minimap geometry or a second scroll model. A terminal thumb drag targets the final list
  item and lets `ListState` perform its real bottom clamp.

These refinements preserve the existing safety/performance gates: no new dependency or unsafe Rust,
no FTS schema migration, no new plugin authority, and no claim of native correctness/performance
without target Rust checks and macOS runtime verification.

## 35.12. Iteration 34 file projections, Source Control and render-observability amendment

ADR-0025 records the narrow additions required by the Iteration-34 sidebar and TTS/performance work.
They do not create a second vault model, Git authority or audio engine.

- The sidebar may expose both the hierarchical tree and a one-level Files projection. Both read the
  same `VaultTreeSnapshot`; folders exist only in the tree. Sort mode is session state and is
  independent per projection. Manual tree and flat-file orders are separate non-authoritative
  sequences in `.inkvault/vault.json`, so drag ordering never renames or moves filesystem entries.
- Creation time joins modification time as optional observed filesystem metadata. Unsupported
  creation timestamps remain unknown; they are not synthesized from modification time or vault
  metadata. Creation-time sorting and hover details must therefore tolerate missing values.
- “Follow active file” is one persisted session preference shared by the two Files projections.
  Navigation may expand tree ancestors and reveal the active row, but `ListState` remains the only
  scroll authority for either list.
- Source Control is host-owned and is exposed only when Git proves the vault root is the exact
  repository root. Change rows come from porcelain-v2 status, stage/unstage/commit actions remain
  serialized through the existing Git worker, and an individual detected rename commits both path
  sides together. Timed auto-commit is explicitly opt-in, defaults off, and may stage only paths
  present in the status snapshot used for that operation.
- Read Aloud removes the previous fixed 20 ms worker sleep from active segment handoff. Active
  process polling is 2 ms, synthesis-only polling is 5 ms and idle wait remains 20 ms. This removes
  InkVault-owned deterministic stitch delay without claiming that platform `say`/audio-player
  process startup is physically gapless; target-host audio traces remain the proof gate.
- Render telemetry treats current source/projection size as interval gauges, records editor/search
  scroll distance, and adds tree/flat/global-search/Spotlight build and row-materialization scopes.
  When high process CPU is not represented by those scopes, optimization must move to the measured
  GPUI/layout/composition/invalidation boundary rather than rewriting editor caches speculatively.

These changes preserve the existing no-new-dependency, filesystem-authority, `ListState` scroll and
single-worker Git/TTS boundaries.

## 35.13. Iteration 35 optimized-profile and Read Aloud seam-observability amendment

ADR-0026 narrows the next performance/audio step to evidence-bearing changes and repairs the GPUI
integration defects found by target testing. It does not add a second renderer, audio engine or
filesystem model.

- GPUI draggable rows and Activity Rail items own exactly one hover-style declaration. Conditional
  insertion feedback belongs inside that declaration; adding a second `.hover(...)` to a stateful
  element is invalid and can panic in GPUI 0.2.2. Delayed file tooltips use the framework's
  stateful-interactive extension trait and size naturally around centered, wrapped name/date text.
- The built-in Activity Rail default order is Tree, flat Files, Search, Source Control, Read Aloud,
  then the fixed separator and Community Plugin contributions. Note creation remains available in
  the Files toolbar rather than consuming a rail slot. Flat rows may show a low-emphasis immediate
  parent folder label, suppressed while that row is being renamed.
- Read Aloud's rail entry opens a centered host-owned launch palette with provider selection and
  explicit Start, Stop and Render-file actions. Its settings control opens the detailed left panel.
  The bottom transport remains playback-only (navigation, pause/resume/retry and Follow), and all
  surfaces drive the same host-owned state/worker.
- `read_aloud.chunk_target_chars` is persisted application state and is normalized exclusively
  through `SpeechChunkPolicy`. Playback and background file rendering construct plans through the
  same policy-aware planner; UI adjustment cannot bypass the provider maximum.
- Render diagnostics and TTS seam diagnostics share the `INKVAULT_RENDER_TELEMETRY` opt-in switch.
  TTS logs may report segment/generation indexes, process timing, readiness state, retry/backoff and
  PCM/WAV duration/silence estimates, but not spoken text, headers, credentials or provider payloads.
  Trailing-silence observation is non-mutating; MP3 remains unmeasured without a decoder.
- Transient provider/network failures use a host-owned bounded exponential retry schedule with five
  total attempts and explicit connection/overall timeouts. Permission, credential, policy and local
  playback failures stay fail-fast so robustness cannot turn into hidden infinite work.
- Performance comparisons must identify the Cargo profile. Interactive `dev` keeps debug assertions
  but uses modest workspace optimization plus optimized dependencies; `just perf-dev` is the
  release-derived reference with symbols. The supplied Iteration-34 target trace was an unoptimized
  dev build and its InkVault-owned wall scopes represented only a minority of process CPU, so a
  broad editor/minimap rewrite is not evidence-based. If the same optimized workload still shows
  editor/sidebar rebuilding on unrelated search/list gestures as a material cost, independently
  invalidated GPUI child entities are the next architecture spike rather than another cache layer.
- A segment boundary is not declared gapless merely because worker handoff is fast. System speech
  and prepared plugin playback currently create a platform process per segment; target telemetry must
  separate next-segment readiness, host handoff, process spawn and inspectable audio tail before a
  persistent-player or safe tail-trimming migration is accepted.

These changes keep the existing single vault/session model, speech planner, playback worker and
render ownership. Native Rust checks plus macOS CPU/audio verification remain release gates.


## 35.14. Iteration 36 continuity/search/chrome amendment

ADR-0027 supersedes the Iteration-35 delayed-tooltip assumption and narrows both TTS and search
changes to measured boundaries.

- The optimized profiling profile is the performance comparison authority for GPUI hot-path work.
  A 4 s interval showing roughly display-rate editor rebuilds with InkVault-owned work consuming
  only a small fraction of the interval is not, by itself, evidence for another renderer cache or
  entity rewrite. Visual jank must be reproducible and attributable before crossing that boundary.
- Read Aloud has one bottom floating control surface. The Activity Rail opens it; only the panel's
  explicit close action hides it and stops the session. Detailed provider/chunk settings may still
  open the existing sidebar, but there is no second launch/transport overlay.
- macOS system speech must be playback-ready before its audible boundary when possible: `/usr/bin/say
  -o` runs on the synthesis lane and produces a private prepared artifact consumed by the normal
  player handoff. The fallback direct process is retained on platforms without a host render-to-file
  path. Provider playback remains bounded by the current WIT ABI; provider-specific streaming
  protocol must not leak into host code.
- The search writer exposes a flush barrier for correctness-sensitive publication. Filesystem delta
  reconciliation may notify UI search only after queued FTS mutations pass that barrier; active body
  queries then re-dispatch against committed state. FTS5 remains the sole body-search authority.
- GPUI 0.2.2 does not expose `tooltip_show_delay` on stateful divs. File metadata tooltips use the
  supported tooltip API with soft-breakable names and natural height; a custom delayed-hover state
  machine is not introduced without product evidence.
- Top chrome may dedicate its flexible drag region to truncated breadcrumbs. Folder components are
  low-emphasis, the file component has normal emphasis, and a low-emphasis relative modified label
  trails it. Source Control belongs in the right document-control cluster.
- The default for new settings is Markdown source visibility enabled. Persisted explicit user state
  continues to win.


---

# 36. Source basis and implementation choices

## 36.1. Source-locked decisions inherited from `inkvault-foundation-research-v2.md`

This handbook treats these v2 conclusions as its research authority:

- GPUI registry release as primary UI framework and only at app layer;
- Floem editor core rather than bespoke cursor/selection/undo;
- transitive/re-exported xi-rope 0.3.2 family rather than direct 0.4 split;
- tree-sitter Markdown wrapper for incremental syntax hints;
- custom `DisplayMap` as the unique product-specific editor core;
- UTF-8 byte canonical source offsets;
- viewport/block virtualization and bounded invalidation;
- filesystem as durable truth and watcher events as hints;
- atomic replacement + base check + explicit dirty conflict;
- stable document identity separate from mutable path;
- SQLite FTS5 + separate Quick Open;
- no Tokio by default;
- derived cache outside vault;
- macOS-first staged release;
- MVP/deferred product boundary.

## 36.2. Concrete implementation policies chosen by this handbook

The research intentionally left some implementation-level latitude. Handbook v1 resolves it as follows:

- Rust toolchain fixed to 1.99 / edition 2024 at bootstrap;
- MPL-2.0 accepted for Nucleo;
- UTF-16 conversion uses rope metrics rather than a duplicate synchronized UTF-16 tree;
- parser lag collapses to latest full parse after 64 queued edits or 64 KiB accumulated changed bytes;
- layout units chunk at 256 lines or 32 KiB max for pathological blocks;
- watcher debounce 100 ms; poll fallback 2 s;
- autosave debounce 500 ms;
- global FTS UI debounce 75 ms;
- save base identity uses full BLAKE3 content hash plus byte length;
- single writable process per vault cache enforced with filesystem lock;
- note deletion uses OS Trash and has no permanent-delete fallback;
- local image decoded-dimension cap 8192×8192, 64 MiB per decoded image, 128 MiB memory cache;
- title = first ATX H1 found in first 64 KiB outside fences, else filename stem;
- search query = Unicode-whitespace tokens kept literal-safe and AND-combined, max 512 UTF-8 bytes; the host may add the Iteration-27 final-token privileged-field prefix branch described in §35.7;
- FTS schema = filename, title, relative path, body; starting BM25 weights = 8, 4, 2, 1 respectively;
- one search worker + one index writer;
- session/settings JSON with bounded LRUs;
- logging retention 7 days / 50 MiB;
- no CI caching initially;
- no automated screenshot GUI framework;
- first public artifact = Apple Silicon macOS 15+ DMG;
- no cargo-dist and no updater in v1 foundation.

These are chosen for simplicity and determinism. They may be tuned after measurements without re-architecting unless the change crosses an ADR boundary.

## 36.3. Primary sources rechecked while turning research into implementation instructions

The implementation pass rechecked time-sensitive library/tool facts against upstream documentation current on 2026-09-03. Relevant references:

### Core stack

- GPUI 0.2.2 package/docs: https://docs.rs/crate/gpui/0.2.2
- Floem editor core 0.2.0 manifest/API: https://docs.rs/crate/floem-editor-core/0.2.0/source/Cargo.toml
- Tree-sitter 0.26.13: https://docs.rs/crate/tree-sitter/0.26.13
- tree-sitter-md 0.5.3: https://docs.rs/tree-sitter-md/0.5.3/tree_sitter_md/
- rusqlite 0.40.2: https://docs.rs/crate/rusqlite/0.40.2
- SQLite FTS5: https://www.sqlite.org/fts5.html
- notify-debouncer-full 0.7.0: https://docs.rs/crate/notify-debouncer-full/0.7.0
- atomic-write-file 0.3.1: https://docs.rs/atomic-write-file/0.3.1/atomic_write_file/
- Nucleo 0.5.0: https://docs.rs/crate/nucleo/0.5.0

### Toolchain / CI / packaging

- Rust 1.99 release: https://blog.rust-lang.org/releases/
- GitHub Actions runner images: https://github.com/actions/runner-images
- actions/checkout releases: https://github.com/actions/checkout/releases
- actions/upload-artifact releases: https://github.com/actions/upload-artifact/releases
- cargo-deny: https://github.com/EmbarkStudios/cargo-deny
- cargo-about: https://github.com/EmbarkStudios/cargo-about
- cargo-packager 0.11.8 docs/config: https://docs.rs/cargo-packager/0.11.8/cargo_packager/
- Apple notarization: https://developer.apple.com/documentation/notaryapi

### Upstream strategy

- Current Zed/GPUI repository is research-only when using older registry GPUI: https://github.com/zed-industries/zed
- tree-sitter-markdown upstream warning/grammar model: https://github.com/tree-sitter-grammars/tree-sitter-markdown

---

# 37. Final implementation directive

Build InkVault from the inside out:

```text
reproducible workspace
→ native text input/editor semantics
→ coordinates
→ Markdown syntax snapshot
→ DisplayMap
→ virtualized viewport
→ safe save/conflict
→ vault scan/reconcile
→ Quick Open + FTS
→ product shell
→ diagnostics/hardening
→ signed macOS release
```

Do not start by polishing the sidebar, implementing Obsidian extensions, adding a plugin system or replacing measured bottlenecks in advance.

The first product milestone is not “looks like Obsidian”. It is:

> **An ordinary large Markdown file can be opened, edited with correct IME/caret/selection semantics, rendered through bounded live-preview projection, saved without silent overwrite, and searched/navigated in a large ordinary folder without blocking the UI.**

Once that loop is solid, the remaining MVP UI is comparatively cheap. Protect that asymmetry throughout development.

## 35.15. Iteration 37 TTS continuity, file-hover and active-file amendment

ADR-0028 makes speech-plan identity independent from the currently visible editor and tightens the
bounded Edge transport without crossing the plugin boundary.

- A Read Aloud session belongs to its `SpeechPlan.document_id` + `revision`. Opening another file
  does not stop playback or background rendering. If visible and spoken files differ, Follow is
  disabled and `To file` is emphasized; editing the spoken document still invalidates its plan.
- Background TTS file rendering is a FIFO queue owned by the host UI. Rendering continues across
  navigation, the panel exposes active/queued count and compact per-file chunk progress, and final
  Downloads names derive from the source note plus a sanitized provider suffix.
- Edge/WebSocket resource policy is byte-authoritative: the existing bounded response-byte limit is
  retained while the independent frame-count ceiling is raised from 512 to 8192 because Edge may
  split a bounded payload into many small frames. Ordinary lookahead is two successors, slow-path
  lookahead is three and no more than three synthesis requests are in flight.
- Deeper lookahead is not a gapless-audio mechanism. Physical Edge continuity requires a versioned
  streaming provider ABI and persistent/native playback queue with backpressure, cancellation and
  logical source-boundary events. Provider-specific Edge networking must not leak into app host
  code to imitate that architecture.
- Tree/Flat active-row styling derives from `vault.active_file()` independently of selection;
  Follow active file keeps using the existing reveal/ancestor-expansion path.
- File metadata tooltips are compact and pointer-anchored. Files show full name + creation/
  modification timestamps; folders show immediate child file/folder counts only. Breadcrumb file
  hover shows the full name and modification timestamp.
- Floating Read Aloud chrome is input-occluding. Git history is anchored from the right document
  control cluster, and active Git emphasis must not add a filled black icon background.
- The supplied Iteration-36 performance capture is not evidence for a renderer rewrite: editor
  cadence remains around display rate in active scroll windows and measured InkVault-owned scopes
  remain small relative to total process CPU. Further renderer changes still require attributable
  frame/jank evidence.

## 35.16. Iteration 38 editor input, macOS spellcheck and minimap-gesture amendment

ADR-0029 keeps the single editor model and single GPUI `ListState` scroll authority while making
caret, rename, minimap and platform-spelling ownership explicit.

- Terminal vertical movement is useful rather than a no-op: Down without an adjacent row lands at
  the document end and Up without a row above lands at byte zero. Shaped visual navigation may fall
  back to the rope logical-row mover when an adjacent visual hit maps to the same source byte.
- Edit-driven caret reveal is post-layout. Enter may center a low caret; ordinary typing follows only
  the viewport edge, including soft-wrap creation. Keyboard navigation avoids coarse virtual-list
  reveal snapping when shaped geometry is unavailable and instead follows known row bounds or one
  bounded directional fallback row.
- The virtual filename continues to use `RenameEdit`. While it is active, the content caret is not
  painted. Empty commit chooses a collision-free default name; double click selects a word, triple
  click selects the full name, and shaped hit testing clamps reverse drag to byte zero.
- Global create actions target the vault root. Nested creation is explicit and is supplied only by a
  clicked tree context-menu parent; selected-node state is not an implicit create destination.
- File-tree toolbar controls expose tooltips. The aggregate folder action collapses all when any
  folder is expanded and expands all when none are expanded, with a tooltip that describes the next
  action. File/breadcrumb metadata tooltips remain GPUI-native and are offset away from the hovered
  text rather than replaced by a custom hover window.
- macOS spelling is a revision-bound background decoration using system `NSSpellChecker` results.
  AppKit UTF-16 ranges convert to canonical UTF-8 source offsets; GPUI paints an error-color wavy
  underline that composes with selection/search/syntax decoration. Code/replacement surfaces are not
  spell-decorated. The JXA bridge is chosen to preserve `unsafe_code = "forbid"` and avoid a new FFI
  dependency in the absence of a target Rust/macOS toolchain.
- Minimap click and drag are one explicit pointer state machine. A stationary click animates toward
  its source target; dragging starts only after a threshold and only from the painted viewport
  marker, whose hit fraction comes from the retained minimap window. Direct drag continues to drive
  the existing editor `ListState` rather than creating a second scroll model.
- OS media-key / Control Center TTS control is deferred until a safe native bridge can own persistent
  `MPRemoteCommandCenter` target/action lifetime. A scripting or unverified unsafe shim is not an
  acceptable substitute for that lifecycle.

## 35.17. Iteration 39 editor-scroll, minimap, platform-spellcheck and search-consistency amendment

ADR-0030 tightens delayed-work ownership and platform/index boundaries without changing the single
editor model, GPUI list scroll authority or disposable-search-index architecture.

- Deferred caret reveal is valid only for the exact `DocumentId + Revision + cursor` that queued it.
  Keyboard navigation and manual scrolling cancel older reveal work before it can reclaim viewport
  ownership. A precise reveal is complete only when current shaped caret geometry exists.
- Markdown list/task hanging prefixes are not editor body columns. Source positions inside a
  separately-shaped prefix map to body visual column zero for vertical movement, caret bounds and
  viewport reveal; raw Markdown marker bytes never become the preferred vertical x-position.
- Editor hit surfaces explicitly use the text I-beam cursor. Overlay/input surfaces must not rely on
  incidental cursor inheritance when they cover the text viewport.
- Minimap pointer coordinates come from the painted minimap interaction bounds, not editor viewport
  bounds. Down/move/up share the same interaction surface; root handlers are release-out fallback
  only. Click easing and marker drag both continue to drive the sole editor `ListState`.
- System spellcheck is a revision-bound decoration service. macOS uses AppKit `NSSpellChecker` via
  the background platform adapter; Windows uses the Windows Spell Checking API through a safe
  process-hosted COM adapter. Both return UTF-16 ranges to the common worker, which converts them to
  canonical UTF-8 source offsets. GPUI owns only wavy underline rendering. The persisted setting is
  discoverable under **Settings -> Editor -> System spell checking** and defaults on for supported
  macOS/Windows targets.
- Search startup completion is a committed-data boundary: `IndexFinished` follows
  `IndexWriter::flush()`, and a successful barrier publishes `IndexChanged`. Incremental indexing
  retries bounded transient file-read failures and also publishes only after flush.
- Managed external mirror metadata must be registered before reconciliation schedules indexing. A
  missing friendly display name is never sufficient reason to skip the file body from FTS.
- Diagnostic search runs report vault Markdown cardinality, committed index cardinality, generation,
  scope and hit count so missing-index reports can distinguish reconciliation, writer and query
  failures without changing normal search behavior.

## 35.18. Iteration 40 stable edit-scroll, multilingual spelling and index-health amendment

ADR-0031 refines the Iteration-38/39 input and consistency work without changing the single-editor,
single-scroll-authority or disposable-index architecture.

- Edit-driven caret reveal is edge-follow only. Enter, ordinary typing and soft-wrap creation MUST
  NOT recenter a caret that remains inside the safe editor viewport. Deferred reveal remains bound
  to the current document/revision/cursor and is cancelled by newer keyboard/manual navigation.
- Small line-local edits preserve the editor list's logical top anchor and invalidate only affected
  virtual rows. A first typed character MUST NOT reconstruct scroll state merely to repaint the
  inline filename/title row that the user already scrolled away.
- Native text input MUST replace InkVault's non-empty selection even when the platform reports a
  collapsed replacement range. An active IME marked range is the exception and remains composition
  authority. Clipboard paste is a document edit only when a text representation exists.
- Minimap track click, viewport-marker drag and accelerated wheel scrolling are separate gestures.
  Track click keeps a short eased transition; marker drag retains its grab offset and maps pointer
  position directly through minimap projection; wheel acceleration MUST NOT scale marker dragging.
- System spellcheck derives dictionaries from platform state. macOS uses
  `userPreferredLanguages`/`availableLanguages`; Windows uses the user language list intersected with
  Spell Checking API supported providers. For each supported script run, a range is misspelled only
  if every participating configured dictionary reports it, permitting mixed-language notes without
  bundled dictionaries.
- Search health is checked from writer-serialized metadata and FTS path presence, not by rereading
  every note on every query. Missing/outdated paths are reread and upserted, stale paths are deleted,
  the writer is flushed, and a second audit reports remaining degradation. Health work is delayed,
  single-flight and event-driven after startup/reconcile.
- Diagnostic runs that already expose render telemetry MUST also expose `[search-telemetry]` on
  stderr with vault/index cardinality, query lifecycle, health/repair counts and bounded samples.
- Tree and Flat Files persist independent top-visible `VaultRelativePath` anchors. Follow active file
  has a dedicated toolbar control: activation expands parents as required and centers the current
  editor file; deactivation stops following without changing selection.
- Tree folder disclosure is presentation-only; one shared row click owns toggle behavior. The vault
  footer uses the closed-folder triangle, and the switcher remains compact, icon/path-free and
  searchable by vault folder name.

## 35.19. Iteration 41 first-half search, minimap, spell and caret-coherence amendment

ADR-0032 preserves the existing editor/index/platform boundaries while refining how current geometry,
edit revisions and search semantics are observed.

- SQLite FTS5 remains the sole lexical full-text authority. Literal user text is always quoted. For a
  non-whole-word query, InkVault may generate an exact-or-prefix branch for the final token after
  three Unicode scalar values, including body text. Global/folder/file content results are
  occurrence-granular, bounded, virtualized and publish explicit candidate/matched/occurrence/
  truncation stats. Regex stays background/cancellable and bounded. **Smart Match** is the UI name
  for layout/typo assistance; regex suppresses its execution without deleting the preference.
- The editor `ListState` remains the only scroll authority. A minimap viewport marker may use a
  completed-prepaint observation only when its captured list offset is still current, and marker
  start + extent MUST come from that same observation. Cold/stale frames fall back coherently to
  stable source-unit estimates.
- Misspelling decorations are revision-preserving provisional state. `EditOutcome` rebases unaffected
  cached ranges synchronously and drops only ranges touched by the edit; the background system
  spellchecker remains authoritative. Spelling suggestions are explicit Alt+Enter/Option+Enter work,
  revision/range guarded and capped; no platform suggestion call is performed per keystroke.
- Collapsed caret geometry uses downstream affinity at exact soft-wrap boundaries. ADR-0031's ban on
  edit-input animation remains the default, with one narrow exception: Enter from a caret already
  far outside the viewport may animate the existing list briefly toward the caret, and stale motion
  is cancelled by newer/manual navigation. The source edit itself is never delayed.
- Markdown wrapping shortcuts are language-gated. Shift+8 wraps a non-empty Markdown selection with
  `*`; code/plain-text input remains literal. Tab from inline-title rename follows the normal
  rename/Git lifecycle, then focuses content at source byte zero only after successful/no-op commit.

## 35.20. Iteration 41 runtime/state-preserving second-half amendment

ADR-0032 extends the first-half search/editor-coherence rules to foreground input, filesystem hints
and Read Aloud transitions without introducing new authorities.

- Standard editor paste is literal GPUI clipboard text: canonicalize CRLF/CR to `\n`, preserve all
  other whitespace/newline structure, and do not launch rich-clipboard child processes or
  HTML/RTF-to-Markdown conversion from the foreground paste handler. Any future rich-to-Markdown
  action must be explicit, asynchronous and guarded against stale document/selection state.
- Watcher hints MUST survive reconciliation as normalized paths. Loaded documents named by a hint
  are reread/fingerprinted even when metadata produced no `Changed` delta; overflow/rescan verifies
  loaded documents only. Hinted Markdown files also enter incremental index upsert so same-size or
  coarse-mtime edits cannot leave editor/search content stale. Fingerprint equality still absorbs
  self-save echoes and dirty local documents still enter conflict instead of being overwritten.
- Clean external reload preserves/clamps cursor, selection and the current top source-line anchor;
  projection/minimap/spell derived state is then invalidated from the reloaded canonical document.
- Rename normalization belongs to the shared commit path. Header, Tree and Flat surfaces trim outer
  Unicode whitespace before equality, duplicate, Git and filesystem decisions; Flat rename remains
  an inline Flat Files operation rather than switching to Tree.
- Popup dismissal owns one pointer sequence and occludes underlying controls. In particular the vault
  switcher uses a backdrop/owner close path rather than debounce timers, so its trigger can close an
  open menu without reopening it.
- Read Aloud Minimize is presentation-only: it MUST NOT stop playback/render work, advance generation
  or clear buffers. The panel filename comes from the speech plan's document. Next chunk is a
  same-generation `SkipTo` that preserves cached target/future waiting, synthesis and prepared
  entries; backward/paragraph navigation may retain the existing reset path.
- Git-history pointer exit restores the live editor before placing a caret, while Up/Down history
  preview remains keyboard-owned. Long history lists expose a scrollbar derived from the same
  `ListState` rather than a second scroll position.
- This amendment supersedes §35.16's native file-tooltip placement rule. GPUI 0.2.2 does not expose a
  below/right placement policy for the stock pointer tooltip, so file/tree/breadcrumb metadata uses
  one delayed workspace-owned overlay. Sidebar rows prefer the area right of the sidebar and
  breadcrumbs prefer below; bounded right/above fallbacks keep the triggering filename unobscured.
  The overlay is presentation-only and does not occlude pointer input.
- Dynamic one-line path/status labels use bounded, UTF-8-safe trailing ellipsis based on shaped width
  while InkVault is pinned to GPUI 0.2.2; do not truncate by scalar/byte count.

## 35.21. Iteration 42 Read Aloud instruction and VoxCPM continuity amendment

ADR-0033 tightens the existing host-owned Read Aloud/provider boundary without changing its WIT ABI.

- `ReadAloudSettings.style` is the single persisted provider-instruction authority. Stable host presets
  are UI mappings onto that string; arbitrary/custom values remain representable. Legacy empty style
  migrates to Narrator in settings schema 11.
- A style change MUST NOT cross an active prefetched generation boundary. Stop/reset the current
  generation before subsequent synthesis uses the new instruction.
- OpenAI-compatible adapters may normalize explicit speech boundaries before transport: trailing
  spaces/tabs or a blank-line paragraph break add a missing period to the preceding non-empty line;
  existing terminal punctuation is not duplicated.
- Provider-specific request extensions stay provider-specific. Public OpenAI and generic local
  OpenAI-compatible engines MUST NOT receive Vox-only `language`/`seed` fields.
- For `loopback-openai` + `voxcpm2`, bounded Cyrillic-dominant text may infer Russian and the adapter
  sends one deterministic non-zero continuity seed derived from voice-shaping settings, never text.
  This bridges InkVault's separate HTTP requests without moving speech-plan ownership into the plugin.
- The TTS server remains responsible for converting instructions/language hints into model-native
  control. InkVault MUST NOT embed Vox control syntax into source text or change the canonical note.

## 35.22. Iteration 43 Read Aloud recovery, priority and bounded seek-buffer amendment

ADR-0034 keeps the host-owned speech plan and `tts-provider@0.1.0` boundary while tightening how
interactive playback competes for a FIFO TTS backend.

- Playback retry timing is scheduler-owned. The currently required segment outranks speculative
  lookahead; its retry backoff prevents new future launches from jumping ahead. Prefetch may make two
  background attempts, after which further retry is foreground-only until the segment is needed.
- HTTP transport cancellation is cooperative and MUST terminate the underlying curl process on
  seek/stop/preemption. Dropping only an mpsc receiver is not cancellation: the network socket must
  close so a local OpenAI-compatible server can release a disconnected waiter/render.
- Pause/resume/stop/seek controls are reliable scheduler messages, not best-effort `try_send`
  events that may disappear behind a temporarily full prefetch mailbox. Provider/network work stays
  outside the scheduler thread so delivering a control does not wait for synthesis itself.
- Host HTTP retry classification follows the OpenAI client convention for connection failures,
  408/409/429/5xx and `x-should-retry`; bounded positive numeric `retry-after-ms`/`Retry-After`
  controls the delay. Policy/credential/cancel errors are fail-fast.
- Successful playback-ready audio may remain in a generation-local file-backed LRU of at most 24
  entries / 64 MiB. Cached audio shares one private temp file by reference, never duplicates the
  audio payload in memory, and is deleted on last-reference drop/session reset. Crash leftovers are
  best-effort swept after 48 hours.
- Segment seek preserves the immutable active speech-plan generation and reuses exact cached render
  identity only. Voice/model/speed/style/backend/document revision differences MUST NOT alias.
- The player timeline is a bounded section map (maximum 120 visual buckets), not a fabricated
  millisecond playhead. Green means prepared for immediate playback, blue means retained in session
  cache, yellow means rendering/retrying, red means failure, and the accented bucket contains the
  current segment.
- Error-state Retry targets the exact current plan segment. It MUST NOT rebuild from the live editor
  caret or silently discard already prepared future audio.
- No Vox-specific priority extension is part of this amendment. Vox Iteration 11 single-flight,
  persistent cache and disconnect cancellation are complementary server behavior, not an ABI
  dependency of the InkVault provider.

## 35.23. Iteration 44 provider-aware Read Aloud admission and edit-continuity amendment

ADR-0035 preserves the host-owned immutable speech plan and plugin transport boundary while making
single-GPU local synthesis, Pause and source-revision changes deterministic.

- Read Aloud provider admission is persisted as `Auto | Sequential | Parallel`. In `Auto`, the
  bundled `loopback-openai` provider MUST have at most one synthesis request in flight. A successor
  may launch only after the predecessor response has been completely received and converted into
  playback-ready audio. Remote providers may retain the existing bounded parallel lookahead.
- Admission policy is not waveform identity. Session cache reuse continues to depend on generation,
  document/revision/segment/text and render-affecting backend/voice/model/speed/style fields, not on
  whether those requests happened to be admitted sequentially or in parallel.
- Local OpenAI-compatible HTTP may use a 30-minute wall timeout for legacy GPUs only because HTTP is
  cooperatively cancellable at the host boundary and keeps a short connect timeout. WebSocket keeps
  the three-minute policy ceiling until it has equivalent cancellation ownership.
- Pause owns the logical chunk boundary. While Paused, the worker MUST NOT advance `next_segment` or
  publish a newly observed terminal event; a terminal event that raced into the UI mailbox before
  Pause is deferred and applied only on Resume. Windows prepared-audio playback must use a native
  player control path rather than ineffective POSIX signals.
- An editor revision change never silently tears down or mutates active speech. Playback pauses and
  the user chooses between rebuilding from the latest snapshot/current source anchor, continuing the
  immutable old plan, or stopping. Rebuild uses the normal new-generation path and exact current
  chunk source start as its resume anchor.
- Accepting an old plan applies only to the current live document revision. A subsequent edit creates
  another decision boundary; stale acceptance MUST NOT mask later changes.

## 35.24. Iteration 45 TTS input, liveness and reviewed OmniVoice amendment

ADR-0036 extends the existing Read Aloud ownership rules without changing the provider ABI.

- Provider-neutral cleanup belongs to the shared `SpeechPlan`: Markdown presentation markers and
  excluded blocks are removed before dispatch, colon/semicolon become phrase boundaries, and every
  spoken unit ending in a letter or digit is terminated with a period. Playback and file rendering
  MUST consume the same projection.
- `Preparing` is an explicit busy UI state. Start is highlighted and has no click handler while a
  session is preparing/playing/paused/error; an animated spinner must continue repainting even when
  the provider has not emitted a progress event.
- A prepared external audio process has a duration-derived bounded deadline; unknown/compressed
  duration receives a conservative five-minute deadline so Edge MP3 is bounded too. Pause duration
  extends it. Exceeding it is a visible playback error and terminates the child; it is not silently
  treated as successful completion.
- The bundled OmniVoice profile owns its reviewed stochastic seed. InkVault does not invent a seed
  for OmniVoice and does not send prose style as a model instruction; VoxCPM2 retains its deterministic
  continuity extension. This provider policy is separate from speech-plan/cache identity.
- Scheduler priority, sequential local admission, cooperative HTTP cancellation, bounded retry and
  generation-local LRU remain the only client orchestration layer. Do not add a second hidden queue.

## 35.25. Iteration 46 TTS transport liveness and render control amendment

ADR-0037 supersedes the wall-clock part of ADR-0035 and adds render-to-file control ownership.

- A producer that publishes into a UI-owned mailbox MUST NOT block. The Read Aloud worker and the
  render recorder therefore use unbounded event channels; the bounded prefetch window and
  `MAX_SYNTHESIS_IN_FLIGHT` remain the only backpressure. Do not reintroduce `sync_channel` +
  blocking `send` on an event path whose consumer is the frame loop, and do not use a blocking
  `send` for Pause/Stop/seek control messages, which run on the UI thread.
- Cancelling render-to-file is a recorder operation. It MUST advance the shared generation (so the
  worker stops before it writes the file) and cancel the active transport token. The UI adopts the
  recorder's generation; it MUST NOT invent a local generation, or a late `Canceled` from the
  unwinding worker becomes indistinguishable from the next render.
- Host-owned retry backoff MUST re-check its cancellation token in bounded slices. Sleeping a
  server-directed `Retry-After` whole would keep a superseded request alive past the gesture that
  replaced it.
- The bundled local OpenAI-compatible provider requests a 180-second per-request ceiling, equal to
  the WebSocket ceiling. The host runtime keeps a 30-minute policy ceiling for guests that need it;
  the bundled guest does not, because a stalled request and a slow request are indistinguishable
  client-side and the server's render-identity cache plus single-flight makes a timeout-driven retry
  cheap. Do not raise the bundled value without a measured trace showing a healthy chunk exceeding
  it.
- Transport telemetry MUST report the client-observed wall time together with the server's
  `X-TTS-Queue-Wait-Ms`, `X-TTS-Generation-Ms` and `X-TTS-Encode-Ms`. A slow chunk is attributed to
  a phase before any timeout or retry count is changed.
- Render-to-file exposes the running job, a Cancel action, a Clear-queue action and the queued jobs
  in the launch panel. A cancel that only resets visible state is a defect, not a feature.
- The running Start control is marked by label colour alone; an accent fill behind the link-coloured
  label reads as an error state and MUST NOT be reintroduced.

## 35.26. Iteration 47 scroll geometry, drag-selection autoscroll, Read Aloud highlight continuity and resize dead zone amendment

ADR-0039 fixes four field reports with one rule: a quantity computed from two sources flickers, and
a quantity nobody owns is never recomputed.

- Editor scroll chrome MUST resolve every frame through `editor_scrollbar_frame_units`, so the
  scrollbar thumb and the minimap viewport marker cannot disagree. `total_units` and `visible_units`
  come from the stable source-line estimate and MUST NOT change under a wheel gesture; `top_units`
  comes from the observed prepaint capture whenever one exists. Do not reintroduce a
  `if !rows_are_current { return None; }` gate on `editor_scrollbar_observed_units`: a wheel event is
  applied during the paint phase, so that gate is false on almost every frame of a wheel gesture and
  the two consumers then alternate between two formulas frame by frame — the reported thumb/marker
  jerk.
- Freshness gates only the claim that needs it. `at_real_bottom` is `last_item_fully_visible &&
  rows_are_current`, because a stale capture describes where the viewport *was*; trusting it would
  snap the thumb to the track end while the document still has scrollable distance left. A
  one-frame-stale *position*, by contrast, is imperceptible and is the deliberate choice.
- Drag-selection edge autoscroll is owned by the gesture. The window holds
  `EditorDragAutoscroll { velocity, pointer, generation }` driven by a `cx.spawn` +
  `Timer::after(EDITOR_DRAG_AUTOSCROLL_TICK)` loop. The band is
  `min(EDITOR_DRAG_AUTOSCROLL_BAND, viewport_height / 2)` so a short editor still has a live middle,
  and the velocity ramps linearly from zero at the inner edge to `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` at
  the viewport edge. The loop MUST stop at the document edge, on every mouse-up / mouse-up-out path,
  in `begin_editor_selection` and in `end_editor_selection`, and a tick whose generation no longer
  matches MUST exit without scrolling. Selection resolution outside the painted band uses
  `editor_pointer_row_for_selection`, not the `None`-returning point lookup: a pointer beyond the
  edge is a real selection position, not an absent one.
- Read Aloud highlights an explicitly accepted stale revision. The predicate is
  `plan.document_id == document_id && (plan.revision == revision || accepted_stale ==
  Some((document_id, revision)))`, resolved through `read_aloud_highlight_for_revision`. "Keep Old
  Text" deliberately keeps the old plan while the document revision has already advanced, so a gate
  that only accepts `plan.revision == revision` suppresses the yellow background for the rest of the
  session while playback stays correct — exactly the reported symptom. The acceptance is
  (document, revision)-scoped and MUST NOT generalise: a later edit withdraws the highlight again
  until the user answers the new prompt.
- The sidebar resize affordance is a straddling band, not a border. `SIDEBAR_RESIZE_GRAB_WIDTH`
  (11 px) is centred on the seam with `SIDEBAR_RESIZE_GRAB_OUTSIDE` (4 px) of it outside the
  sidebar. `#sidebar-resize-handle` is the `SIDEBAR_RESIZE_GRAB_GROUP` hover group, calls
  `cx.stop_propagation()` on mouse-down, and hosts the `#sidebar-resize-indicator` child (1 px
  accent, invisible until hover or `sidebar_resize_active`). Tree rows and Flat rows act on
  mouse-down, so both handlers MUST return early while `sidebar_resize_active`; a press that begins a
  resize MUST NOT open a file or begin a rename.
- The grab band is a dead zone for hover as well as for presses. It carries
  `block_mouse_except_scroll()`, so nothing behind it — tree rows, flat rows, the sidebar toolbar
  and footer, and the root itself — is hovered while the pointer is on the seam. Without it, moving
  along the band kept flashing the `hover` background of whatever row sat under it. A full
  `occlude()` would also cut the wheel off from the list behind the seam, so the block is
  scroll-transparent on purpose.
- A blocking band MUST drive the gesture it blocks. Blocking hover also removes the root from the
  hovered set, and the root's `on_mouse_move` is where the resize used to live, so the band carries
  its own `on_mouse_move` → `update_sidebar_resize`; the root keeps the case where the pointer has
  outrun the band. No release handler is needed on the band: the root's `on_mouse_up_out` is a
  capture-phase listener gated on the hitbox NOT being hovered, so it fires for a release over the
  band and the existing release cleanup still runs exactly once.
- A hitbox-scoped cursor cannot beat an element painted later, and the editor is painted after the
  sidebar. Where the band's cursor must win over the editor's text cursor, the band MUST promote
  itself to a window-level style (`Window::set_window_cursor_style`) for as long as
  `sidebar_resize_owns_cursor()` holds — driven by the band's own hover state, so an overlay that
  blocks the band clears both the hover and the cursor.
- A row's fixed background is the active tab's file and nothing else. `vault.selected_node` is a
  functional selection — the target of rename/delete — and MUST NOT be a visual input, because every
  row press sets it and the highlight would then outlive the gesture that set it. The transient
  highlight is the `hover` style alone.
- Open question, not a closed rule. The report also stated that a restart was required. The
  highlight gate explains the vanishing highlight, but it does not prove that
  `ReadAloudState::stop()` tears the worker down cleanly enough to exclude a second, independent
  defect in the stop/start path. Treat that as unverified until a trace shows otherwise.

## 35.27. Iteration 47 spoken-text preparation and sentence-final authority amendment

- The host owns *what is said*; the plugin owns *how it is sent*. `inkvault-core::speech` is the
  single authority for the spoken projection — Markdown syntax removal, paragraph separation and
  sentence-final marks — and it does that work once, for every provider. A TTS plugin MUST NOT
  re-derive sentence or paragraph boundaries, escaping or line-ending normalisation excepted. A
  second opinion in the plugin is how the same note came to be spoken differently by different
  providers, because only the OpenAI-compatible path ran one.
- `finalize_spoken_unit` is the single sentence-final authority and every spoken unit goes through
  it, not only the last unit of a paragraph: a provider chunk boundary can fall between any two
  units, so the guarantee has to hold per unit. A unit that finalizes to the empty string is not
  emitted.
- A sentence-final mark is appended whenever the last **significant** character is not already one,
  where "significant" means: after trimming trailing whitespace and stepping over the trailing run of
  closing quotes/brackets *and the whitespace in front of them*. Skipping the closers without
  skipping the whitespace in front of them is what left `… quote »` un-terminated, because the
  reverse scan stopped on the space.
- A trailing clause or decoration mark is **replaced** by the full stop rather than appended to
  (`слово,.` is not what a synthesizer should be handed). An ellipsis is sentence-final and is
  preserved: the requirement is the pause, not the character, and rewriting `I wonder…` to
  `I wonder.` would change the author's text.
- The spoken projection drops the Markdown the reading projection shows literally: a standalone run
  of `-` `=` `*` `_` `~` of length ≥ 3, a `#` at the start of a token, and `*` / `_` emphasis
  delimiters bounded by whitespace on the outside. The rule is narrower than CommonMark on purpose —
  speech only has to decide whether a character would be read aloud as a symbol — so `snake_case`,
  `SCREAMING_SNAKE`, `2*3`, `C#` and `F#` keep their punctuation. The reading projection itself is
  unchanged: `project_delimited` needs a matching pair, so underscore emphasis cannot be added there
  without CommonMark flanking rules, which is a rendering change with its own fixtures.
- A block that produces no spoken characters still advances the paragraph counter. Advancing only
  for blocks that produced characters handed the next paragraph the same index as the previous one,
  and equal paragraphs are joined with a single space instead of a paragraph break — so an image-only
  paragraph silently swallowed the pause around it.
- A provider cap counts the mark that finalization will add. `spoken_slice_would_grow` reports
  whether the last significant character is already sentence-final or is a droppable tail; a slice at
  `policy.max` that would grow gives one character back, which is what keeps every emitted segment
  within `MAX_SPEECH_SEGMENT_CHARS` even when the slice ends in a closer rather than a letter.
- The read-aloud plugin's `dist/read-aloud.wasm` is a gitignored build output. A plugin source change
  needs `just --justfile plugins/read-aloud/Justfile build` on the machine that runs the app;
  `just check` does not build plugins.

## 35.28. Iteration 48 in-note Find & Replace, virtualized sidebar search, editor-scoped zoom, reload identity and the published Markdown rule set amendment

ADR-0041 closes seven field reports. Three of them are the defect class this handbook has already
recorded twice — a quantity two consumers need, computed twice — and one is its cache-identity
sibling: a key that does not change when the thing it describes does.

- The Find surface owns two fields, not one. `FindState` carries `FindField { Query, Replace }` and a
  per-field caret, and **every** platform text-input callback on the window asks
  `find_accepts_platform_input()` before it resolves a target. Paste into the Find field is therefore
  one case of one rule, not a special case: routing only `⌘V` would have left IME composition, marked
  text and `replace_text_in_range` still editing the document behind a visually focused field.
- A stale platform range is **clamped, never trusted**. `replace_in_focused` floors both ends of the
  incoming range onto character boundaries, because the platform computes that range against a field
  that may have changed since.
- The sidebar result list is virtualized over a prepared page. `SearchState::rows` is an
  `Arc<[SearchResultRow]>` snapshot rebuilt only when `rows_key()` changes — the navigation epoch, the
  result epoch, the display-name epoch and the load window — and the render closure resolves one row
  through `rows.get(index)`. Row content MUST NOT be recomputed per frame: `snippet_highlights`
  compiles one regex per matched term, so a per-frame call is a per-frame thousand-regex cost on a
  large result set, and that cost is what the report measured as sidebar *and* editor lag.
- Prepared rows cache resolved display names, and that is a deliberate trade with a stated
  invalidation. Resolving a name scans the external-workspace entry list, so `SearchState` carries a
  `display_epoch` bumped from `mark_session_dirty` and `refresh_external_quick_open_items` — the two
  places every external-catalog mutation passes through. A new place that changes a display name MUST
  bump it, or an open search panel will keep showing the old title.
- The load window is one page (`SEARCH_RESULTS_PAGE`) and **the selection is bounded by the full result
  count, not by the loaded prefix**. `reveal_search_results_page_when_visible` widens the window from
  the render path when the last loaded row is already on screen, and `move_global_search_selection`
  widens it to cover the row the arrow keys land on. Bounding selection by the loaded prefix would make
  ↓ stop dead at the 50th hit.
- The reveal runs from render, *before* the element tree is built, on purpose: the list is scrolled by
  the wheel, the scrollbar and the keyboard alike, and only the render path sees all three. Mutating
  before the tree is built also keeps the newly revealed rows in the same frame, because the draw phase
  refuses a `cx.notify()` — a scroll callback would have cost one frame per page.
- GPUI dispatches key **bindings before** `on_key_down`, so a decision about which surface a shortcut
  belongs to has to live in the action handler. `zoom_shortcut_targets_editor()` is that decision for
  `⌘=` / `⌘-` / `⌘0`; a `key_context` scope would be a second, weaker copy of the same rule.
- A reload is an identity change. `EditorAdapter::reload_source` **advances** the revision exactly like
  an edit does. Rebuilding the adapter at `Revision(0)` made the document claim the revision a
  pre-reload cache was built for, so `source_snapshot`, `projection_for_language` and
  `document_stats_label` answered with the old content — the reported "only updates after refocusing".
  No reload path may reuse a revision for different content.
- An item count one frame ahead of the projection is a transient; a panic inside prepaint is not. The
  editor list's row closure resolves through `get(index)` and degrades to an empty row. Any future
  virtual list whose count is synced from one source and read from another MUST do the same.
- Window activation re-routes through the same observation path as a file-change event. A change can be
  missed entirely — the process was suspended, the platform coalesced a write into a rename, the
  channel was full — and one fingerprint comparison per focus closes that gap without inventing a
  second reload policy.
- The Markdown-cleanup whitespace rules follow the published lint set, one rule each: MD009
  (`br_spaces = 0`, with a real hard break rewritten to the **backslash** form rather than deleted),
  MD012, MD030, MD047, MD064 and MD004. The plugin README carries the table; a new whitespace
  behaviour MUST name the rule it implements, or say why no published rule covers it.
- The indentation rule is a **uniform dedent**, not a per-line strip. The artifact in pasted HTML is
  the document's common indentation, so that amount is removed from every touchable line — a uniform
  shift cannot change the relative indentation that decides nesting. A line inside a list keeps its own
  indentation, because there indentation *is* the structure. The previous per-line strip flattened
  `- a` + `  - nested` into two siblings, which is a rendering change, not a cleanup. MD023 asks
  *headings* to begin at the start of the line; it is not a rule about every line.
- An empty list item is removed **unless it owns nested content**. `- ` renders as a stray empty
  bullet, so the whole line goes; deleting the line rather than blanking it keeps the list's
  tight/loose shape, because a blank line between two items turns a tight list loose. An item whose
  next content line is indented to its own content column is that content's *parent*, and removing the
  marker would re-parent it. A bare `-` under a paragraph is a setext heading underline and is excluded
  through the parser's heading ranges — a line-based rule cannot tell the two apart on its own.
- One owner per trailing run. The trailing-whitespace rule owns the end of a line, including the
  hard-break decision; the single-trailing-newline rule owns the end of the file; the
  consecutive-space rule skips a run that reaches the end of its line. Two rules deciding the same
  bytes is exactly how the two-space hard break came to be preserved in one code path and collapsed in
  another, and it is the defect class ADR-0039 named for pixels.
- The tail of the document is written by exactly one rule, and the anchor for it MUST account for lines
  another rule deletes whole. A removed base64 embed that sat alone on its line takes the line with it
  and records its offset; otherwise the anchor lands on a line that is about to vanish and the Links
  appendix grows an orphan blank line in front of it.
- MD030 is applied only when tightening cannot re-parent a neighbouring line, and is deliberately *not*
  extended to multi-line items; MD010 is deliberately not applied inside a code fence. Both would
  require re-indenting or rewriting a body — a structural rewrite, not a whitespace cleanup.
- A chooser that runs *before* a transform must name its own target. The plugin command picker shows
  the active document's full file name, resolved from the document rather than from `tab_label`, which
  shows the note stem the way Obsidian's tab chrome does. It is bounded in both dimensions: the command
  list is always a scroll viewport with its own bound, and the card is bounded relative to the window.
  A command-count threshold cannot see the reported case — the second card of a *two*-command plugin —
  and a fixed height alone still overflows on a window smaller than it.
- The plugin `dist/` trees are gitignored build outputs. An engine change needs
  `just --justfile plugins/markdown-cleanup/Justfile build` on the machine that runs the app; `just
  check` does not build plugins.

## 35.29. Iteration 49 find-bar viewport ownership, git-shaped cleanup diff, separator command, launchable links, search progress and preview amendment

ADR-0042 closes eleven field reports. Three of them are the same defect class this handbook has
already recorded: **a surface reacting to its data as though the reader had asked for it**. Two more
are its layout sibling — a quantity two consumers need, computed twice, then read at one index.

- **A re-application caused by the data a surface displays must not move the reader.** Only a request
  from the reader may. `FindState::navigate_on_result` is set by exactly the three paths that mean
  "take me to a hit" — the query edit, the option change and the replacement — and consumed once by
  `apply_find_result` through `std::mem::take`. A result that arrived because the *document* changed
  under an open bar refreshes the match set in place and never scrolls. Any future surface that
  re-runs a query on a data revision MUST separate "the answer changed" from "the reader asked to go
  somewhere".
- **A side-by-side comparison is one aligned sequence, not two vectors read at one index.**
  `TransformPreviewDiff::rows` is an `Arc<[TransformPreviewRow]>`, and a row is one *change*: a
  deleted line carries `before: Some` and `after: None`, an inserted line the reverse, and the gap is
  drawn rather than the next line. Pairing by raw index made every later row drift by one as soon as
  an edit changed the line count. The alignment is a bounded hunk-local LCS
  (`PREVIEW_ALIGNMENT_CELL_LIMIT`); above the budget the middle is paired positionally, because an
  O(n·m) table over a document-wide hunk costs more than the transform it is previewing.
- **A scroll viewport inside a flex column needs an explicit shrink allowance.** `min-height: auto`
  refuses to shrink below content, so the viewport is pushed out of its card and the card's
  `overflow_hidden` clips the last item instead of the viewport scrolling. The chooser's command list
  is `.flex_initial().min_h(0).max_h(…)` + `.overflow_y_scroll()`. A command-count threshold cannot
  see the reported case — the second card of a *two*-command plugin — and a fixed height alone still
  overflows on a window smaller than it. A bound on each is what works.
- **The separator command is a core editor operation, and it is idempotent by shape.** A thematic
  break is written on its own paragraph with a blank line above and below, because that is the only
  shape CommonMark reads as a break in every context: `---` directly under a paragraph is a setext
  heading underline, and directly under a table row it is a delimiter row. A non-empty selection is
  replaced by the break. The command is a **no-op when the caret's line already holds a break** —
  `is_thematic_break_line` implements the CommonMark rule (three or more `-`, `*` or `_`, all the
  same, spaces allowed between), not a prefix test — so the gesture cannot stack two rules. The caret
  ends on the break line and the whole thing is one undoable transaction.
- **The insertion point is before the caret line's own newline, and the suffix must account for it.**
  Writing `"\n\n"` after the break opens a *second* blank line below the rule and makes the insertion
  asymmetric with the single blank line above it. The suffix is `""` when the source already has a
  blank line below and `"\n"` otherwise. This was caught by the unit tests written with the command,
  which is why the command has unit tests at all.
- **A link is marked by an underline as well as by colour.** Colour alone is not a signal every reader
  can see, and on a light-on-light theme it is the only cue. The underline carries the *link* colour
  so the two cues agree, and it is the plain underline the misspelling overlay later replaces with its
  red wave, so a misspelled link still reads as a misspelling.
- **A destination is split by scheme, positively.** `internal_link_at` keeps its vault meaning;
  `external_link_at` is its complement; `is_external_target` is a positive list (`http://`,
  `https://`, `mailto:`) so `javascript:`, `data:` and `file:` can never reach a launcher. An external
  destination goes to `App::open_url`, GPUI's own platform hook — macOS `NSWorkspace openURL:`,
  Windows `open_target`, Linux `open_uri` — so nothing passes through a shell and the workspace needs
  **no second `unsafe_code` exception**; the only one stays where ADR-0038 put it. Adding a scheme is
  the only way a new destination becomes launchable; a default-allow rule would be a vulnerability.
- **A long-running query must say that it is running.** `SearchState::search_in_flight` is set when a
  content query is dispatched and cleared by `apply_search_result` in every terminal arm under its own
  generation guard. Frame demand is explicit in `tick`, and that cannot spin forever because the only
  thing that clears the flag is a terminal worker result. `loading_spinner_glyph()` is the workspace's
  single spinner implementation; a second copy is a second animation that drifts.
- **An excerpt must contain the thing it is an excerpt of.** `trailing_ellipsis_to_width` keeps the
  **head** of a string, so a mid-snippet match is pushed off the right edge and the row shows text
  that does not contain the query. `excerpt_around_ranges_to_width` centres the match through
  `match_centred_char_window` and *then* clips through the head-anchored helper, so the match cannot be
  lost even when the character budget over-estimates. A file name keeps the head-anchored clip, which
  is right for a name; a snippet does not.
- **A hover card that needs file content reads it off the main thread, under a generation.** The index
  does not keep note bodies, so the preview is read with `cx.background_spawn` while the hover delay
  elapses. `file_tooltip_pending_preview` holds a read that lands before the card opens, and
  `begin_file_tooltip` takes it only when the generation matches — so a fast disk cannot lose the
  preview and a stale read cannot overwrite a newer card. A future reader who moves that read onto the
  render path reintroduces a per-frame file read on hover.
- **The preview window is bounded in two dimensions at once**: at most `SEARCH_PREVIEW_CONTEXT_CHARS`
  (200) characters *and* at most `SEARCH_PREVIEW_CONTEXT_LINES` (5) newlines on each side, with line
  structure preserved and the match ranges reported for highlighting. A character-only bound lets a
  dense table fill the card; a line-only bound lets one long line fill it.
- **One word segmenter.** `word_range_utf16` delegates to the existing `rename_word_range` and
  converts the answer back into the field's UTF-16 offsets, so the sidebar search, the Find fields and
  the rename field share one notion of what a word is. A second segmenter is a second answer to the
  same question.
- **The resize handle is neutral chrome, and the cursor is the signal.** `SCROLLBAR_THUMB` already
  exists and is already tuned to be visible against the sidebar background in both themes. A saturated
  accent flashing on every pass across the seam reads as an event rather than as something the pointer
  is about to grab. The `ResizeLeftRight` cursor affordance is unchanged.
- **The zoom chords have exactly one target and no fallback.** `set_ui_zoom` is deleted, not merely
  unused: `on_zoom_in` / `on_zoom_out` / `on_zoom_reset` consult `zoom_shortcut_targets_editor()` and
  resize the note text, and there is nothing else they can do. A predicate plus a fallback is how the
  chord went on rescaling the shell in focus mode — the sidebar was hidden, its search field was still
  focused from behind it, and the predicate therefore said "not the editor". `toggle_editor_focus_mode`
  now clears `search.input_focused`, because a hidden field must not keep owning the keyboard. The rem
  scale stays reachable from Settings ▸ Appearance ▸ Interface zoom, where the change is explicit.
- **A pending scroll is queued, not started, and the queue is drained by the pump.** The caller is the
  editor's render, and a render phase must not spawn a task that will invalidate the view it is
  building — `WindowInvalidator` refuses `cx.notify()` during a draw. `request_animated_editor_scroll`
  stores the target, `tick` calls `start_pending_editor_scroll_tween`. The one exception is a list just
  rebuilt for a different document or revision: there is no "from" position that belongs to this note,
  and tweening out of the previous note's line reads as a scroll of the wrong document. That decision
  is `list_was_current`, computed **before** `sync_editor_list` resets the list. Any manual scroll
  gesture cancels the tween, and so does a newer jump.
- **A new note starts in the body, with the caret placed explicitly.** `AppEvent::ItemCreated` calls
  `focus_editor_body_start()`; the header rename editor is not opened, because the name was already
  chosen by the vault and validated on disk. The caret is placed rather than inherited, because a note
  restored from a tab keeps that tab's saved caret. `F2` and a header click still rename, and managed
  unsourced mirrors are left alone: their opaque UUID filename is hidden, their visible title comes
  from content, and their body may open on generated text.
- **A virtual list whose count is spliced from one source and whose rows are read from another MUST
  degrade on a stale index.** The two Git lists now resolve through `get` and draw an empty row of the
  right height. A commit replaces `git.changes` and `history_entries` from the worker result, so for
  exactly one frame the count and the snapshot disagree — and a raw index there is a panic inside
  paint. This is the same rule the editor, the sidebar search and the transform preview already
  follow; the Git lists were the last two that did not.
- **A test that shares a scratch directory with a parallel test is a flaky test.** `temp_repo()`
  included only a nanosecond clock reading, and macOS's `SystemTime::now` granularity is coarser than
  that, so back-to-back calls returned the same instant and two tests raced on `.git/index.lock` about
  one run in three. A process-wide `AtomicU64` sequence makes the name unique even when the clock
  repeats.
- **The editing chords resolve through one ordered dispatch, and every text surface is in it.**
  `on_select_all` and the clipboard handlers go rename field → vault switcher → sidebar search →
  in-note Find → editor. `FindState` grows the selection model that makes this possible
  (`query_anchor` / `replace_anchor`, `focused_selection`, `focused_selection_text`,
  `set_focused_selection`, `select_all_focused`), and every mutation collapses the selection onto the
  new caret. A caret alone cannot express `Cmd+A`, a copy or a double-click word selection, and the
  platform asks for the selected range on every input callback.
- **Guards describe the code that exists.** Six guards from earlier iterations were re-pointed rather
  than deleted: three named the retired `before_lines`/`after_lines` pair, one named
  `open_internal_link_at`, one named `focus_active_editor_start_after_rename`, and the zoom guard was
  strengthened to assert the *absence* of the fallback it was written to prevent. A guard that fails
  because an identifier was deliberately renamed is not evidence of a regression, and a guard that is
  deleted to make the run green is worse than one that never existed.

## 35.30. Iteration 50 host-owned OS media session, tab locking and context-menu spelling amendment

ADR-0043 closes three field reports. One is a capability the workspace had no integration for at all,
one is a navigation-model gap, and one is a second entry point into a pipeline that already existed.

- **An OS-level capability is owned by the host, behind one neutral interface, with a capability
  constant that tells the truth.** `crates/app/src/platform/media_session.rs` exposes
  `MediaSession`, `MediaSessionEvent` and `MEDIA_SESSION_IS_WIRED`, and selects a backend by
  `#[cfg(target_os = "macos")]`. The constant is `cfg!(target_os = "macos")` — **derived from the
  target, never asserted** — in the shape ADR-0038 established for
  `rich_clipboard::PASTE_READS_RICH_TEXT`. Windows (SMTC) and Linux (MPRIS) are stubs that say so.
  Nothing in the UI may claim a session the build does not have.
- **A dependency that would add a duplicate major or a second runtime is refused on measured
  evidence, and the evidence is written down.** `souvlaki` was the obvious cross-platform choice and
  is rejected: against the committed lock it would add a third `core-graphics` and a third `cocoa`
  major, a fourth `windows` major, and on Linux either a native `libdbus-1` dependency or a second
  `zbus` major **plus a second async runtime** (its `use_zbus` backend spawns its own thread and a
  `pollster` executor). That is the same shape as the "a second scheduler/lifecycle is an ADR-level
  runtime change" rule. `objc2-media-player` costs **+12 lock lines, one package, zero duplicate
  majors**. The rejection and its numbers live in the manifest comment and the ADR, so the evaluation
  is not repeated by the next reader.
- **A second `unsafe_code` exception is allowed; an *unnoticed* one is not.** `unsafe_code` is `deny`,
  not `forbid`, and ADR-0038's guard exists so a second exception cannot appear without being named.
  The guard now pins **both** files by path, asserts the allowance sits on the `macos` submodule
  rather than the file, and asserts the platform-neutral half of the file contains no `unsafe` at all
  — so a future edit cannot move the allowance to the top and widen it to everything below.
- **A platform callback runs on a thread we do not own, so it may only enqueue.** The handler
  installed by `attach` does one thing: `events.try_send(event)`. It never touches the workspace,
  because that would be a re-entrant mutation of an entity the UI is midway through using. The pump
  drains the channel in `tick` and calls the entry points the toolbar and the keyboard already use.
  The module is GPUI-free and an audit guard asserts it — no `use gpui`, no `gpui::`, and no
  `cx.`/`workspace.`/`self.` inside the handler.
- **A mirror is derived once per pump, not pushed from every transition site.** There are many Read
  Aloud transition sites and one `sync_media_session`. Deriving both the metadata and the playback
  state from the single state machine means a new Read Aloud path cannot leave the tile stale, and
  the steady state costs two equality comparisons. `Idle`/`Error`/`Finished` all map to `Stopped`,
  which releases the now-playing slot: a frozen tile would keep the media keys captured by an
  application that is not playing.
- **`MPNowPlayingInfoPropertyPlaybackRate` is load-bearing.** `1.0` while playing and `0.0` while
  paused is what lets the system advance the scrubber itself between publishes. Without it the tile
  shows a frozen position.
- **A lock constrains what may happen to a tab, never the user's ability to reach it.** A locked tab
  refuses to close (`close_tab`) and refuses to change the file it shows (`navigate_active`,
  `go_back`, `go_forward`), while `activate_tab`, `activate_next_tab` and `move_tab` are untouched.
  Two consequences a coarser rule would get wrong: **cycling must not skip a locked tab** (that makes
  it keyboard-unreachable — a reachability bug wearing a safety badge — and lets a lock on one tab
  change how the keyboard moves between all the others), and **a locked tab may be reordered**
  (position is neither closing nor content). The model refuses as a backstop; the UI checks first,
  because only the UI can say why nothing happened.
- **A bulk close is a query plus a loop, never a bulk mutation.** `tabs_for_close_others` and
  `tabs_for_close_to_the_right` *return* candidates, sharing one definition of "which tabs does this
  close" (`closable_tab_ids` / `TabCloseScope`) so the two menu rows cannot disagree about whether a
  locked tab counts. The window then runs each candidate through `request_close_tab`, because a tab
  holding unsaved edits has to reach the same save-confirmation path a lone close uses. A mutating
  `close_other_tabs` would have been shorter and would have discarded work the user was never asked
  about. Locked tabs are **skipped and counted**, not used to refuse the whole command, and the
  summary says `Closed N of M` with `waiting for save` and `locked` appended — a deferred close is not
  a closed tab.
- **A refused gesture has to explain itself, so the affordance stays.** The locked tab keeps a
  clickable close button, dimmed, next to a padlock; hiding the button would remove the explanation
  the field report asked for. `show_notice` was already the workspace's corner popup, so no second
  toast surface was added.
- **A second entry point shares the pipeline, never the state.** The editor's right-click menu reuses
  `spell_suggestion_request_at` (the range lookup, the revision guard, the not-caught-up refusal) and
  `replace_spelling` (document exists, revision matches, the range still spells the word) — but keeps
  its own `ContextMenuSpelling` slot, because one slot would let whichever entry point fired last
  steal the other's answer and the two surfaces have different lifetimes. Opening either retires the
  other.
- **A right-click must not move the caret, so the pointer resolves its own offset.** The editor menu
  cannot ask the caret where the pointer is. `editor_offset_for_pointer` redoes the hit test against
  the rows painted during prepaint — using the **plain** hit test, not the drag-selection variant: a
  pointer outside the painted band has no word under it, and guessing the nearest row would offer
  corrections for a word the user never clicked.
- **"Still checking", "nothing to offer" and "here are the answers" are three different states.**
  `suggestions: Option<Arc<[String]>>` distinguishes them: `None` shows one placeholder row replaced
  in place (the menu never blocks on the worker), `Some(empty)` shows no row at all and leaves a plain
  Cut/Copy/Paste menu, `Some(non-empty)` shows up to `CONTEXT_MENU_SPELLING_ROWS` (3) rows **above**
  Cut/Copy/Paste — above, because fixing the word is why the menu was opened.
- **A guard that reads a fixed line window after a function is asserting geometry, not behaviour.**
  Hoisting `checked_row` and expanding the editor's height estimate pushed three older guards
  (`context menu explicitly occludes underlying hitboxes`, `Iteration 25 document menu clamps to the
  live window viewport`, `Iteration 26 document menu is anchored below its topbar trigger`) out of
  their `-A35`/`-A70`/`-A80` windows without changing any behaviour. The guards were left intact and
  the **code** was moved: the shared closure now sits after the clamp block where it is still in
  scope, and the height computation is a named free function called on one line. Weakening a guard to
  accommodate an insertion would remove the only thing watching that geometry.
- **Dead code is resolved by making it live or deleting it, never by an `allow`.** `activate_next_tab`
  was written by the tab work but had no caller. It is now bound to `Ctrl+Tab` / `Ctrl+Shift+Tab` —
  the tab-cycling convention every tabbed application shares, deliberately not `Cmd+Tab` on macOS,
  which is the system application switcher — and its skip-locked behaviour was corrected to match
  `active_tab_is_locked`'s own documentation.


## 35.31. Iteration 51 inline-title scroll, minimap drift lock, `.md` association and spoken-line amendment

ADR-0044 closes six field reports. Four are small UI corrections, one is the platform registration
Iteration 23 deliberately deferred, and one is a heuristic the requirement itself asks to keep
approximate. This section is append-only; nothing above it changes.

- **A clipped single-line field owns no scroll state; it derives its offset from the caret.** The
  inline title reuses `rename_scroll_offset` and the file-tree rename's shifted text box verbatim.
  Its width is not persisted the way `settings.sidebar_width` is, so the row captures its own painted
  bounds through the same `Rc<RefCell<Option<Bounds<Pixels>>>>` seam the minimap uses. Because the
  offset is recomputed from the caret every frame, "reset to show the start of the name" is not a
  separate behaviour to implement — it is what a caret at index 0 already produces.
- **Two indicators of the same position must be pinned by placement, not by a second geometry path.**
  A drifting minimap places its retained window so the viewport marker lands on the scrollbar thumb's
  own fraction. The marker keeps being painted from the viewport rows, so the atlas stays a pure
  transform and a document that fits keeps its previous behaviour exactly. The window cannot scroll
  past its own end, so the lock is inexact in the last few percent of a very long document; that is
  documented rather than papered over.
- **A navigation gesture follows the regime it is in.** On a drifting minimap a panel fraction no
  longer names a stable document position, so a track click pages instead of teleporting; on a
  document that fits, the exact jump is kept.
- **A transient mode remembers panel visibility instead of recomputing it.** Editor fullscreen
  minimises the Read Aloud palette and restores it only if it was on screen when the mode began. The
  transition is a pure function, the remembered flag doubles as the idempotence guard, and **every**
  path that ends the mode routes through the one helper — the toggle, the empty-workspace tick and the
  last-tab close all end it.
- **A platform capability is registered where the platform delivers it, and routed where the lock
  lives.** `App::on_open_urls` is registered on `Application` in `main.rs`; the callback is handed no
  `App` and may run off the UI thread, so it only converts and queues paths. The workspace pump
  routes: into the live window when that window already owns the managed external workspace (the
  process already holds that lock), otherwise to the ordinary external-file entry point. This is the
  lifecycle ADR-0023 refused to ship blind, and it is why the association could be registered at all.
- **A URL we cannot open is refused, not rewritten.** A non-`localhost` `file://` authority is
  dropped rather than turned into a local path that does not exist, and a scheme this application does
  not handle is not treated as a path.
- **Follow owns what it moves, and one comparison detects the user taking it back.** Read Aloud follow
  now places the caret at each chunk start — a caret, never a selection — and records the offset it
  wrote. The pump turns follow off when the live caret differs from that recorded offset. One rule in
  one place covers typing, clicking, IME and commands; a per-input-site hook would have had to be
  added to every one of them and would still have missed the next input path.
- **A heuristic that cannot be exact must be cheap, bounded and visibly approximate.** The "line being
  spoken" band is derived from the only real number the provider publishes — the chunk's measured
  audio duration — applied to the chunk's own source span. It is cached and replaced only when the
  line changes, so a ten-second chunk costs one comparison per pump rather than a repaint per frame.
  It is painted inside the authoritative chunk highlight, never instead of it, and it disappears
  rather than guessing when the duration is unknown.
- **A guard that forbids a capability must be retired with the capability, not weakened.** The
  Iteration 23 assertion that `packager.json` contains no `fileAssociations` is replaced by positive
  assertions on the exact JSON shape, because the shape is what cargo-packager turns into
  `CFBundleDocumentTypes` — verified by running the packager and reading the emitted `Info.plist`,
  not by reading its documentation.

## 35.32. Iteration 52 spoken-line band, in-chunk position clock and right pane amendment

ADR-0045 closes four field reports. Two are defects in the Iteration 51 "line being spoken" heuristic
and the TTS pause/resume path, one is a wording correction, and one is a new resizable column. This
section is append-only; nothing above it changes.

- **A highlight is a byte range over the row's text; a wrapped row is a shaped fact. Anything that
  must cover exactly one visual row has to be painted, not highlighted.** A `VisualBlock` is one
  source line and the row is rendered with `whitespace_normal()`, so GPUI wraps it into as many visual
  rows as the text needs and replays a highlight on every one of them. The wrap points exist only
  after shaping, so the "line being spoken" band is a quad computed from
  `position_for_index` + `line_height()`, inserted as a child **before** the text child — `Div::paint`
  iterates children in insertion order, so that is what puts it behind the glyphs.
- **A position is a point; a range invites the wrong widening back.** `read_aloud_offset:
  Option<SourceOffset>` replaces the source-line range deliberately. The source→visible mapping stays
  where it already was, in `prepare`, and the deleted `source_line_range_at` was the widening itself.
- **A band the reader must barely see cannot be built by lowering the alpha of a dark token.**
  `search_match_background` is a dark yellow; at any alpha over the editor background it darkens the
  row. The band is a *lift*, so it is a role of its own, light in both palettes, with its own JSON
  override key.
- **A position inside a unit of work is state with three operations, not a timestamp.** Elapsed inside
  the spoken chunk is `frozen + running`, frozen on pause, re-anchored on resume, and dropped at every
  boundary. Freezing happens **before** the worker is signalled, so the estimate and the media session
  stop advancing at the same instant the audio does. A boundary does not have to remember to clear the
  clock: the next `Started` installs a new one.
- **A no-op is not a boundary.** `seek_read_aloud_to` returns early when the target is already the
  current chunk, and the clock reset sits after that early return. A "seek" that moves nothing must
  not lose the position.
- **A quantised publish is what keeps a change-gated subscription cheap.** The OS media session is
  told whole seconds of elapsed, because the publish is gated on a change and a sub-second value would
  rebuild the framework dictionary every pump for a number the system renders as a scrollbar.
- **Do not "fix" a deferred event by ignoring it.** The worker commits to the next chunk as soon as a
  chunk's player exits and cannot un-commit, so a deferred `Finished` that the UI dropped on resume
  would leave the audio on chunk *n + 1* while the UI highlighted chunk *n*. The replay is the
  synchronisation; the defect was the previous chunk's *position* being carried across the boundary,
  and that is what was fixed.
- **A checkmark row names the state, in both halves.** "Lock" next to a tick is the same contradiction
  as "Unlock" next to a tick; changing one of the pair makes the pair read as "the checked one is the
  action".
- **A pane is chrome and its contents are modes.** The right pane owns its width, toggle, drag band,
  header, switcher and persistence; a mode contributes a `RightPaneContent` and a render arm. That is
  the whole cost of a future AI-chat or plugin surface, and it is why the pane is not an outline
  widget with a border.
- **A drag that has no absolute reference is a delta.** `MouseMoveEvent` carries no window size, so a
  right-docked pane cannot derive its width from the pointer the way the left sidebar does; the width
  captured at `begin` plus the pointer delta is the only correct form, and the clamp lives in one pure
  function that matches `normalize()`.
- **The settings are the single source of truth when nothing else previews them.** The left sidebar
  needs a runtime mirror because the settings window renders a preview of it; the right pane has no
  such consumer and no place in the vault's presentation settings, so a mirror would only be a second
  copy to disagree with.
- **A navigation surface must not re-scan the document per frame.** The outline is a revision-cached
  pure line scan, its rows are virtualized and spliced by heading offset, and it gets its own
  `ScrollbarKind` so the thumb is real. Setext underlines are deliberately not recognised: an
  underline is ambiguous with a thematic break, and a wrong guess puts a navigation target where the
  document has no heading.

## 35.33. Iteration 52 correction — the spoken band over the chunk, a drained player and the pane toggle

ADR-0046 corrects three decisions ADR-0045 had made deliberately. The build proved each one wrong, so
each is replaced by a different rule rather than repaired as a bug. This section is append-only;
nothing above it changes.

- **A band drawn *behind* the text is drawn behind everything the text paints, not behind its
  background.** `TextLayout::paint` calls `paint_background(…)` before `paint(…)` for each row, so the
  opaque `search_match_background` of the spoken chunk is painted *inside* the text element and covers
  any sibling placed before it. A band that must be visible over a highlight has to be a sibling added
  **after** the text child, and it therefore composites over the glyphs of that row. There is no
  ordering that is both behind the text element and above the highlight the text element paints; the
  faint glyph tint is the price of visibility.
- **A full-width row layout has no idea how wide its text is.** The row is rendered `w_full()`, so
  `bounds().size.width` is the column. The width of the row's *text* is a shaped fact: a `VisualBlock`
  is one source line, so the row boundaries inside it exist only in the shaped line's wrap boundaries,
  and `LineLayout::x_for_index` resolves each boundary byte to a glyph x (the line width at the end).
  Anything that must span the text — a band, a caret rule, an underline — reads that, not `bounds()`.
- **An alpha is only meaningful against the surface it composites over.** Moving the band over the
  chunk turned its backdrop from the editor background into an opaque dark yellow, so the same literal
  that was correct behind the text was nearly invisible over it. When a layer's compositing order
  changes, its alpha is part of the change, not a detail to leave alone.
- **`SIGSTOP` stops a process, not an audio device.** The samples a player has already queued keep
  draining while it is stopped, and once the queue is empty the player reaches the end of its input and
  exits **successfully** — the same status a genuinely finished unit of work produces. Any "the child
  exited cleanly, so the work is done" rule is therefore wrong for a pausable player, and a bounded
  deadline cannot rescue it: the deadline's floor is minutes, and the drain takes about a second.
- **Compare against the measured length, and never second-guess an unmeasured one.** The application
  already knew the chunk's audio duration; what it lacked was how long the chunk had been *audible*.
  With that clock, "exited cleanly well short of its own length" is decidable, and the honest repair is
  to repeat the same unit of work — no completion event, so nothing downstream can advance. A provider
  that reports no duration keeps the old behaviour: an unknown length is not evidence of truncation.
- **A repeat is not a boundary.** Replaying the same chunk must not publish a completion, or the
  consumer advances on the very event the replay exists to suppress; the replayed `Started` re-anchors
  the in-chunk clock, so the reset rule from `35.32` needs no extra case.
- **The control that changes what a strip means belongs at its edge.** The editor-fullscreen control
  hides the chrome, so it is the rightmost control; a pane toggle that appears and disappears as the
  pane opens and closes must not be the thing that shifts it.
- **An apostrophe inside a single-quoted shell guard body closes the string, comments included.** The
  error surfaces many lines later at an unrelated token, so every audit edit is followed by
  `bash -n scripts/source-audit.sh`. `grep` on this host is BSD `grep`, whose BRE has no `\|`
  alternation — `grep -n "a\|b"` matches the literal and silently returns nothing; use `grep -nE`.

## 35.34. Iteration 53 — a pause takes the player away, the spoken projection, and the row band extent

ADR-0047 replaces three rules from `35.32`/`35.33` and one from `35.31`, and it is the second time the
same physical fact has forced a change. This section is append-only; nothing above it changes.

- **A rule with a free parameter is a rule with a premise, and the premise can be wrong.** "A clean exit
  that came in short of the measured length is a pause that drained the player" needed a duration and a
  1.5 s tolerance. Both are guesses about a number the application does not own: the provider's nominal
  length, and how much of it the device had actually played. The replacement — "a player we never took
  away, that exited successfully, reached the end of its own input" — has no parameter and no premise,
  which is why it cannot fire on a real completion. Prefer the rule that cannot be tuned wrongly.
- **Stop the thing that makes the sound, not the process that feeds it.** `SIGSTOP` on a player freezes
  its execution and leaves the device queue draining, so the audio outlives the pause and the app's
  clock stops while the sound does not. Taking the player away is the only form of "pause" that is
  actually silent, and it is also what removes the drained-exit ambiguity at its source instead of
  interpreting it afterwards.
- **An absolute coordinate divided by a row height is not a row index.** `TextLayout::position_for_index`
  returns a point seeded from the layout's own origin, so `y / line_height` is a row index only for the
  block at the top of the viewport. A row index inside one source line is the **count of that line's
  wrap boundaries at or before the byte** — a property of the line, independent of where the line is
  drawn.
- **A fallback that paints a wrong answer is worse than no answer.** `row_text_extent` returning `None`
  and the caller substituting `bounds().size.width` turned a wrong row index into a stripe across the
  whole column. When a measurement cannot be made, the correct output is nothing. This is the same
  discipline `35.32` used when it replaced a byte *range* with a byte *point*: make the wrong answer
  unrepresentable rather than compensating for it at the call site.
- **Whoever computes the text owns the projection back to the source.** The spoken text is not a slice
  of the source — it drops the Markdown a synthesizer would read as symbols, collapses whitespace and
  appends a terminal full stop — so any consumer that wants to map a position in it back to the
  document needs the mapping the producer already had. Re-deriving it in the consumer is a second copy
  of the stripping rules, and the copy that drifts is the one nobody looks at.
- **A count and a position derived from the same quantity must be derived from one place.** The chunk
  was sized in spoken characters and positioned in source bytes; the two disagreed by exactly the
  stripped markup, which is what made the estimate run ahead of the voice. The repair is not to make
  two heuristics agree but to have one number.
- **A separator is spoken.** Whitespace between units is what a synthesizer pauses on, so it occupies a
  place in the spoken text and therefore a place in the projection. A map that skips separators is one
  entry short per unit boundary, and every later position drifts by the number of units in the chunk.
- **A character that is not in the source still needs a position.** The terminal full stop the planner
  appends is synthesised from nothing; anchoring it to the end of the last character actually spoken
  keeps an estimate that lands on it on the same row as the word before it, rather than on whatever
  follows the unit.
- **A mutation probe mutates the working tree, and a killed probe does not restore it.** The harness
  restores in a `finally`, which a signal does not run. After any interrupted probe, read `git diff`
  before believing a failure — the failure may be the harness's own leftover.

## 35.35. Iteration 53 (second pass) — a resume plays the paused position, and the band covers the row the character is painted on

ADR-0048 replaces the trade-off `35.34` accepted and the extent shape it introduced. This section is
append-only; nothing above it changes.

- **"The platform cannot do it" is a statement about the platform, not about the problem.** `afplay` has
  no seek — that was checked against `/usr/bin/afplay -h`, not remembered — so a resume cannot *ask the
  player* to start at a position. It can still hand the player a shorter file, and the host owns the file.
  The cost the previous iteration recorded as unavoidable was a cost of the interface it had chosen to
  solve the problem through, not a cost of the problem.
- **A cost accepted in writing is still a cost, and the reader pays it.** The previous record stated "the
  position inside the chunk is still not recoverable after a pause" as a consequence and shipped it. A
  consequence written down honestly is not thereby acceptable; it is a debt with a name, and it should be
  paid before the next feature rather than carried.
- **A measured position must accumulate.** A player started at an offset has *already* covered that
  offset. Measuring only the time since it started silently rewinds by everything the earlier pauses
  covered, so the error grows with use — the worst shape a bug can have. Where a quantity is relative to
  a start that is itself a position, the start is part of the quantity.
- **The party that knows the fact is the party that publishes it.** Only the worker knows whether the
  player got the whole chunk or a trimmed one, so the start event carries the position instead of the UI
  assuming zero. An assumption at the consumer is a second, weaker copy of a fact the producer has.
- **A degraded answer must degrade honestly.** When the artifact cannot be cut exactly, the event reports
  the position the audio *really* starts at (zero), not the position that was intended. A clock seeded
  with an intention is a highlight that lies about a sound.
- **The row's x is the layout's left edge, and its top is the row the character is painted on.** gpui
  resets the glyph origin to `origin.x` at every wrap boundary, so every row begins there; and it paints
  the glyph sitting *on* a boundary at the start of the row below, while `position_for_index` resolves
  that byte to the row above. A band whose top and width come from two different answers to "which row is
  this byte on" is a band drawn from two different rows.
- **One rule, one place, when two call sites must agree.** The caret and the band both need the *painted*
  row for a byte. Extracting that as `wrapped_row_index` is not indirection for its own sake: it is the
  only way the two can be guaranteed to agree, and it makes the rule — "a boundary byte opens the row
  below it" — nameable, testable and pinnable.
- **A container is identified by its bytes, not by the extension someone wrote.** The extension is a
  label the host sets; a payload whose label disagrees with its header would be cut with the wrong
  container's arithmetic and produce audio that is silently not the position the highlight claims.
- **In an 80-bit extended float, the exponent bias is 16383 and the mantissa carries an explicit integer
  bit.** A field layout is not a guess either: `COMM`'s fields were read off a real render, and the
  decoder was checked against one — `say` writes 22050 Hz as `400dac44000000000000`.

## 35.36. Iteration 53 (third pass) — an MPEG audio stream is cut at a frame boundary

Amends `35.35` by ADR-0049. The resume-at-position rule from `35.35` stands; what changes is which
artifacts the cut accepts.

- **A default is not a configuration.** `35.35` reasoned that the resume was survivable because the macOS
  system voice renders AIFF-C, "which is the default". This build's own settings file names the
  `loopback-openai` provider instead, and that provider answers in MP3 — so the artifact the host was
  handed was the one the cut refused, every time. A rule whose truth depends on which provider the user
  selected is a rule about one configuration, not about the feature. Before reasoning about "the default
  path", read the settings the build actually ships with.
- **A format the host can parse is a format the host can cut.** MPEG audio is a chain of self-contained
  frames, so it is cut at a frame boundary with no decoder and no re-encoding — the same walk the
  duration reader already performed. "There is no PCM to locate without a decoder" was true of the
  *samples* and false of the *container*: the frames are addressable even when the samples are not.
- **One decode, two readers.** The frame-header decode lives in `mp3_frame_at` and both the duration
  reader and the cut call it. A second copy is how two readers agree today and drift on the next change
  to either table.
- **A label the host wrote must not decide what the host can parse.** The plugin layer labels every
  OpenAI-compatible response `mp3` whatever the server sent. The cut is chosen from the file's magic, not
  from `PreparedAudioFile.extension`; otherwise a server that ignores `response_format` would have a
  perfectly cuttable WAV refused on the strength of the host's own label.
- **A refusal must be for a reason that cannot be worked around, not for one that can.** Free-format and
  reserved bitrates declare no frame length, so those stay refused; so do compressed AIFF-C, foreign
  containers, and positions outside the stream. Everything else the host can parse, it cuts.
- **A seam is acceptable; a restart is not.** MPEG Layer III's bit reservoir means the first frame kept
  can decode imperfectly — about one frame, once per resume. The alternative was replaying the whole chunk
  from its beginning, which is the report that produced this amendment. Bound the imperfection and state
  it; do not trade a bounded seam for an unbounded one.
- **Verify a format fix against the artifact, not a fixture.** The cut was checked against the stream the
  configured provider actually returns (MPEG-2 Layer III, 24 kHz, 97 frames): the offset lands past the
  ID3v2 tag at a frame boundary, and `/usr/bin/afinfo` reads the result back as a well-formed `MPG3`
  stream whose packet count is exactly the original minus the frames dropped.

## 35.37. Iteration 54 — a query edit highlights without moving the viewport, the steppers stop at the ends, the bar has two widths, and a regex replacement expands its captures

Amends `35.26` (Iteration 49's find-bar viewport ownership) by ADR-0050. The document-change half of
that rule stands: a result that arrives because the document changed under an open bar still refreshes
the match set in place and never moves the viewport. What changes is the query half.

- **Highlighting is automatic; moving the reader is not.** Iteration 49 split the viewport's owners
  into "the query asked for it" and "the document changed under it", and gave the query path the right
  to scroll. The report that produced this amendment is the same complaint that produced Iteration 49 —
  typing yanks the viewport — one field over: the writer types in the *query* field to see what
  matches, and the note jumps out from under the caret editing it. A surface may recompute and repaint
  as often as its inputs change; only an explicit request may move the viewport. The two questions that
  `navigate_on_result` answered together — *re-anchor the active index on the caret* and *move the
  viewport* — are now two flags, `anchor_on_result` and `reveal_on_result`, because both can be pending
  for the same result.
- **An unnamed control must not wrap.** `↓` at the last match jumped to the top of the note, which is
  indistinguishable from a failed search: the reader gets no sign the search went round. The steppers
  now stop at either end and raise a transient notice naming the control that does wrap. The `Find`
  button — the forward step with the edge behaviour reversed — is that control, and it is the only one
  that wraps, because a control the reader pressed *by name* can be expected to keep going. The rule is
  about the label, not the direction.
- **A reveal target after an edit is an offset, not an index.** A replacement rewrites the document, so
  the match set that arrives afterwards is a different list: the replaced match may be gone and every
  later match has moved by the length difference. An index chosen before the edit names a different
  match after it; an offset survives the edit for the cases that matter, because text before the
  replaced match is untouched. `FindRevealAnchor::FirstAtOrAfter` / `LastBefore` carry the offset, and
  `apply_find_result` resolves it to an index because that is where the new set exists.
- **A surface whose shape is fixed may not grow to hold an error.** The regex parser message was
  formatted into the counter's cell of an absolutely-positioned, content-sized bar, so a sentence —
  and the parser quotes the offending pattern, so it is sometimes a long one — widened the whole
  surface and moved the controls the pointer was travelling towards. The message is gone from the bar;
  the regex toggle carries the state instead, red when the pattern does not compile and blue when it
  does, and the message goes to the transient notice, deduped so it fires once per distinct message
  rather than on every keystroke that keeps the pattern invalid.
- **One builder turns a query into a regex.** The literal escape vs. the raw pattern, and the
  case-insensitivity, live in `build_find_regex`, and both the matcher and the replacer call it. A
  second builder is how a matcher and a replacer come to disagree about whether `(` opens a group.
- **A replacement expands its captures only when the match is re-taken identically.** With the regex
  toggle present and highlighted the writer has been told the query is a pattern, so `$1` in the
  replacement is a capture reference by every convention the toggle implies; the bar was the only
  surface in the app that disagreed with its own switch. `expand_replacement` re-takes the match at
  `range.start` and expands with the `regex` crate's own grammar (`$1`, `${name}`, `$0`, `$$`) **only
  when the re-taken match spans exactly `range`** — a range from a filtered (whole-word) set or from a
  superseded revision falls back to the literal template, which is the safe direction. Literal mode
  never expands, because `$1` is then two characters with no group to name. A writer who wants a
  literal `$1` in regex mode writes `$$1`.
- **Two widths, chosen by an explicit control, and a fixed standard width.** The bar is a set of hit
  targets: a bar that widened when the query stopped matching would move the button the pointer was
  heading for, so the standard width is fixed rather than content-sized — which is also what lets the
  two rows share one column template. `Full` spans the editor between its left inset and the
  minimap-aware right inset and is bounded below by a minimum width, so a narrow editor lets the bar
  overflow its right inset rather than squeezing its own controls to nothing: an overflowing control is
  still reachable, a zero-width one is not.
- **One column template for both rows.** The requested alignment (`replace ↓` exactly under `↓`) is a
  shared `FIND_BAR_COLUMNS` constant, not two inline builder chains, because this gpui version has no
  grid builder and a template that is data can be asserted by a test. The counter moved out of the
  query row into its own full-width strip, which is what let the columns be fixed at all — and anything
  that measured the counter's old position has to be re-read against the strip.
- **The active match is its own colour role.** The plain match colour says "this text matches"; the
  active one says "and this is the one you are on". Borrowing the plain colour for both left the `X/Y`
  counter naming a match the eye could not find — and with the automatic scroll removed, the counter and
  the highlight are now the *only* cues for which match is current. The active background is painted
  after the match background and before the selection, so the writer's own selection still outranks
  every search decoration; it is populated only when the painted ranges are the *find bar's* set,
  because the sidebar search highlight is a set with no position and taking an index from it would mark
  a match the counter never named.
- **Regex delimiters are shaded by a character rule, not by parsing.** The query field draws
  `( ) [ ] { }` a shade lighter, and only while the regex toggle is on: with regex off a `[` is a
  literal `[`, and shading it would claim a meaning it does not have. The ranges come from a character
  scan, not a parse — the field shows the writer their own text while they are still typing it, and a
  half-finished group would make a real parser disagree with itself between two keystrokes. Each field
  segment is one `StyledText` with per-range highlights rather than one element per character, because
  the text layout is what preserves the spaces inside a query and a layout seam next to every shaded
  character would let them collapse.

## 35.38. Iteration 54 correction — the tab-lock row names the state in both halves

Amends `35.32` (ADR-0045 §3) by ADR-0051. Only the illustrative line is replaced; the rule the same
section states in prose stands and is what this correction implements.

- **A record's prose is normative and its sample is illustrative.** `35.32` states the rule — "Both halves
  change, not just the one the report named — `"Lock"` next to a tick is the same contradiction as
  `"Unlock"` next to a tick" — and then shows a line of code that changes one half. The application was
  written from the sample, so since iteration 52 it has labelled the unlocked state with the command word
  its own record rejected. When a record disagrees with itself, the sentence that states the rule is the
  rule; a sample is an example of it, and an example that contradicts the rule is a typo in the example.
- **A guard that fails on the clean tree is a defect, never a pass.** The iteration-54 gate came back
  `FAIL=1` on a guard whose two assertions could not both hold — one required the literal `else { "Lock" }`
  to be present and the next required `"Lock"` to be absent. A guard is not merely "unproven" when it
  cannot pass on the tree it pins: it is **broken**, exactly as the mutation harness reports `BROKEN`
  separately from `VACUOUS`. A broken guard reads as a green light that is not there, and it hides the
  regression it was written to catch.
- **A checkmark row names the state in both halves.** The pair is `"Locked"` / `"Unlocked"`, which is the
  ADR-0043 rule `35.32` cites: when the row itself renders the truth, the label describes the truth. One
  half a state name and one half a command reads as "the checked one is the action".

## 35.39. Iteration 54 (second pass) — the find bar is a grid, a match is an outline, and a windowless app reopens

- **A shared column template lines up two rows only if their trailing runs are reconciled explicitly.**
  The find bar's query row ends with five children (`Find`, `↓`, `↑`, `⇄`, `×`) and its replace row with
  four (`Replace`, `r↓`, `r↑`, `All`). `FIND_BAR_COLUMNS` is seven columns; `All` is one child that spans
  the last two and is therefore one gap *wider* than the columns it covers, which is exactly the
  difference between the two rows' child and gap counts. One child per template entry, plus one equal
  gap, lines the rows up only when the rows have the same number of children — which they do not, so the
  arithmetic is what lines them up, not the template. The template's flexible column is the field, pinned
  at compile time by `const _: () = assert!(FIND_BAR_COLUMNS[FIND_BAR_FIELD_COLUMN] == 0.0);`.
- **A control whose size is a design decision may not be a flex shrink candidate.** gpui's `flex_shrink`
  defaults to `1.0`, so one `w_full()` in a row makes the row overflow by construction and the shrink is
  distributed across the flexible child *and* every fixed one. The find bar's fields are `flex_1`
  (`flex-basis: 0`, so the field is exactly what is left over) and every other child is `flex_none`.
- **A control's hit target and its affordance are separate decisions.** The width control is a 14 px
  full-height gutter — the hit target is the whole block — holding a 12 px chevron inset 4 px from the
  top. A square button there competed with the mode toggles for the same corner of the bar.
- **Pointer traffic decides relative control sizes.** The steppers and the close button are 28 px because
  the pointer travels to them while searching; the mode toggles are 20 px because they are set once. The
  option column is one fixed width on both rows even though the rows carry different toggles, so `W` sits
  under `Aa` and the replace field starts at the same x as the query field.
- **A blink may change a colour and nothing else.** An element whose presence is periodic may not be an
  element the layout positions. The find field's caret slot is keyed off `focused`, not off the blink
  phase; keying it off the blink moved the placeholder by the caret's width twice a second.
- **A message belongs to the surface whose state it describes.** The find bar has its own event strip —
  `FindEvent { message, is_error, expires_at }` on `FindState`, raised by `show_find_event`, expired by
  the frame `tick()`. While an event is live the strip shows it; when it expires the match counter comes
  back with no dismissal step. The regex error, both "no more matches" notices, both "replaced · no more
  matches" notices and "nothing to replace" all live there. A toast over the note being searched is the
  wrong surface for a statement about the search.
- **A decoration that is not a highlight is not a `HighlightStyle`.** `HighlightStyle` has no border
  field, so a match *outline* has to be a `PaintQuad` from a `canvas` sibling placed after the text
  child. The outlined set is its own decoration field (`BlockDecorations::find_matches`), separate from
  the filled `search_matches`, because the Read Aloud chunk is appended to `search_matches` for the
  duration of playback and would have lost its fill whenever the find bar was open. It is also part of
  `editor_block_has_dynamic_decorations`, without which a match-only row takes the cached static path and
  every outline on it vanishes.
- **A range that spans visual rows is one rectangle per row.** `match_row_segments(boundaries, len,
  range)` is a pure function over the wrap boundaries so it is testable without a shaped layout, and it
  follows the same "a boundary byte opens the row below" rule the paint does. The closing row comes from
  `end - 1` and not from `end`: a range that stops exactly on a wrap boundary ends on the row above it,
  and asking about `end` opens a row the range never reaches. Each row's x is the layout's left edge plus
  the offset within the row, never the absolute x of the range's first byte.
- **A stroke on text is drawn outside it.** gpui paints a border *inside* the quad's bounds and the
  bounds here are the text's own extent, so the outline is dilated by its own width — otherwise every
  match loses a pixel off its first and last glyph. The stroke is 1 px with a 1.5 px corner radius, and
  only the current match is filled (`ACTIVE_SEARCH_MATCH_BG`); the set itself has no background.
- **One function answers "what does the app show when it has no window".** `open_main_window_with` is
  called by both the cold start's no-paths branch and `reopen_main_window`, so a reopened vault gets the
  same instance lock, scan and session as a freshly launched one — and in particular re-acquires the
  `VaultInstanceLock` that closing the window dropped. A reopen that reimplemented window creation would
  be a second place for the lock to be set up differently.
- **`App::on_reopen` is the platform's "no windows" signal, and it is inert on Linux and Windows in gpui
  0.2.2.** Both backends store the callback and never invoke it. Registering the handler is the complete
  fix available at this layer; a platform-complete fix needs a gpui change. A handler that recreates a
  window must still check `cx.windows().is_empty()` itself, because the promise belongs to the backend.

## 35.40. Iteration 54 (third pass) — a rectangle over wrapped text, a caret that is always there, and a strip that is a readout

Append-only amendment recording [ADR-0053](../adr/0053-iteration-54-third-pass-the-strip-reads-from-the-left-and-a-match-outline-covers-every-row.md).
It replaces five rules from ADR-0050 and ADR-0052; the quotations are in that record's `Supersedes:`
header. Nothing above this section changes.

- **A caret whose *presence* is conditional is a caret that moves the text, whatever the condition
  is.** ADR-0052 §5 keyed the caret slot off `focused` instead of off the blink and removed the
  twice-a-second twitch; it left the once-per-click one, because the slot still appeared the moment
  the field took the keyboard and the placeholder sits after it in the same flex row. The slot is now
  a child of the field in every state and only its colour is conditional. An offset that never changes
  is not a movement.
- **A rectangle over wrapped text is (left edge, the row's own y, the glyph difference, the line
  height).** Any of the four taken from somewhere else is a rectangle in the wrong place. The x is
  `bounds.left()` — every wrapped row is painted from `origin.x`, so the offset within the row is the
  row's *width* and never its x. This is the same shape `spoken_row_extent` returns for the Read Aloud
  band, and for the same reason. ADR-0052 §7 stated the rule as "the layout's left edge plus the offset
  within the row", which the implementation resolved into the unwrapped glyph x of the row's first
  byte — the absolute x it was explicitly warning against.
- **The layout's wrap boundaries are offsets into one source line, so a document range has to be
  rebased on its line start before it can be compared with one.** `TextSystem::shape_text` splits on
  `\n` and shapes each line from its own text, so `glyph.index` is line-relative while a match range is
  block-relative. `line_start_for_offset` is the one place that answers where a line starts; it clamps
  and walks back to a `char` boundary, because it runs inside a paint closure where a panic is a dead
  window.
- **The row's top is the row's own y, not the block's plus a row count.** `bounds.top() +
  line_height * row` is the row's top only for the block's *first* source line: a block is several
  lines and any of them may wrap. `caret_position_for_index` answers the real position and already
  resolves a byte on a wrap boundary to the row below — the convention this file uses everywhere.
- **An option is turned on because it changes an answer the writer can see.** `build_find_regex` sets
  `multi_line(true)`, because the crate's default anchors `^` and `$` to the ends of the *haystack* and
  a `^word` typed after a newline matched nothing at all. `dot_matches_new_line` stays off — `.` not
  matching a line ending is what makes `.*` a line pattern rather than the whole note — and `crlf`
  stays off because the document source is normalised to `\n` on load, so it would be a flag that
  changes nothing.
- **A readout is not a control.** The find bar's strip is left-aligned (the row above starts at the
  left), pale (`FIND_STRIP_COUNTER_ALPHA` 0.65, `FIND_STRIP_EMPTY_ALPHA` 0.35, `FIND_STRIP_EVENT_ALPHA`
  0.85), and cross-faded: the counter and the message are two stacked layers whose alphas sum to one.
  `FIND_EVENT_TTL` is 3 s and the fade is 160 ms, and the message outlives its expiry by one fade so
  the strip fades back instead of cutting. **The fade is driven from `tick`, not from the render** — a
  render-driven fade animates at whatever rate the view happens to repaint at, which is exactly when
  the strip is not moving.
- **`Find` shows, `Replace` replaces, the arrows move.** `Find` reveals the match the counter names and
  never touches `active_index`; it does not step and does not wrap. The advance a writer sees after
  editing a query is the *re-anchor* the new result performs, so the requested behaviour falls out of
  a control that does strictly less. `Replace` replaces in place with no re-anchor and no reveal — and
  because the replaced match leaves the next match set, the untouched index lands on the *next* match
  by arithmetic rather than by a decision.
- **A replacement reports itself in characters, measured before the edit.** `apply_find_replacement`
  returns `replacement_summary(source, edits)` — `Replaced 5 characters with 3` — because the matched
  text is gone by the time the message is read and its length is the only evidence left. Every message
  in that path, including the failures, is find-local and goes on the strip; `show_notice` is no longer
  reachable from any find-bar path.
- **Shade what can be recognised locally.** The pattern's syntax is `^ $ . * + ? ( ) [ ] { } |`, and an
  escape takes the shading onto itself instead of onto the character it protects. This is still not a
  parse — a half-finished group would make a real parser disagree with itself between two keystrokes —
  but an escape always consumes exactly the next character, which is why it is the one piece of syntax
  that can be recognised without understanding the pattern around it. Group matching, class ranges and
  quantifier bodies stay out of scope.
- **A control's glyph is centred in its hit target, and it points at the change, not at the control.**
  The width gutter stretches to the block's height and its chevron is centred; a single left chevron
  widens and a single right chevron narrows. A pair of outward/inward chevrons describes a gesture and
  says nothing about the state the bar is in.
- **A guard whose name states a rule that has changed is renamed, not kept.** Four Iteration 54 guards
  were renamed with this pass (`…only the Find control wraps` → `…Find only re-finds, and Replace stays
  put`; `…shaded by a character rule` → `…the regex syntax is shaded and an escape protects what
  follows`; `…keyed off focus, not off the blink` → `…always in the layout and only its colour
  changes`; `…for five seconds` → `…cross-fade on the strip for three seconds`).

## 35.41. Iteration 55 — a mode rail that is a strip, a bar that belongs to the window, and a spelling block that is sized before it is drawn

Append-only amendment recording [ADR-0054](../adr/0054-iteration-55-horizontal-mode-rail-full-width-bar-and-a-warm-spelling-cache.md).
It replaces two rules from ADR-0012; the quotations are in that record's `Supersedes:` header. Nothing
above this section changes.

- **A mode rail cannot live inside the surface it switches.** The rail was the sidebar's first column,
  so hiding the sidebar hid the modes; it is now a strip inside the bottom bar, which is a sibling of
  the body row and therefore on screen in every state but editor focus mode. The rail keeps its identity,
  its persisted order and its drag-reorder gesture — only its axis changes. A reorder insertion point is
  a **left** edge in a row, not a top border: the vertical rail's top border would draw a line across the
  bar, and the section rule is emitted only when something follows it.
- **A strip that spans the window forces every surface it spans to stop at its top edge.** The status bar
  was the editor column's last child, which is why it ended at the sidebar's right edge; as a root sibling
  the sidebar and the right pane are its earlier siblings and it is the window's full width. The tab strip
  moved into the editor column for the same reason in reverse: as a root child it needed a
  sidebar-coloured spacer to stand in for the panel's width, and that spacer *is* the band of nothing the
  report describes. Both fixes are one edit: lift the strip into the column, the sidebar's top edge meets
  the top command bar, and the spacer has nothing left to stand in for.
- **A preference about a readout must not gate a surface.** `show_status_bar` now gates the readouts child
  alone, and `render_status` never returns early. The rail is the only way to reach the flat-files and
  git-changes panels — the command palette has no entries for them — so a setting whose own description
  names the readouts ("save/indexing state and document statistics") would otherwise take two surfaces off
  the screen. Editor focus mode is the one thing that hides the bar, and it hides the sidebar and the tab
  strip with it.
- **Anything that reserved room for the old bar asks the bar for its inset.** `status_bar_inset` answers
  "is the bar on screen" from `editor_focus_mode_active()`, not from `show_status_bar`, because the bar's
  presence and the readouts' presence stopped being the same question. The bar is 28 px, the rail's
  controls are 22 px with 14 px glyphs, and the active treatment is still `ACCENT` versus `ICON_MUTED` —
  the active state was always carried by the colour, so shrinking it loses nothing.
- **A search control opens the surface that searches everything.** The rail's search entry opens the
  command palette (`on_quick_open(&QuickOpen, …)`), because the palette is the one field that searches
  commands, file names and note content at once. The sidebar panel keeps its own entry points (its field
  and `cmd-shift-f` / `SearchAll`), so nothing became unreachable.
- **The vault selector is top-left chrome and it outlives the panel.** It took the width the folder button
  and the drag area shared, and the sidebar toggle stays its right neighbour. The folder button is gone;
  the sidebar footer is deleted and its settings gear moved into the panel's action toolbar. The
  traffic-light pad stays an explicit child rather than left padding, because padding is not a hitbox and
  a drag region overlapping a button swallows the button's clicks.
- **A glyph that changes with the wall clock only moves when the window redraws.** The palette's busy
  glyph is driven by the frame pump, whose gate now covers `SearchMode::Spotlight`; the palette used to be
  excluded on the grounds that it had no spinner to turn, which is exactly what made a slow query look like
  a hang. The field reserves room for the glyph only while it is on screen and the glyph is emitted after
  the query text so it paints above it.
- **A badge is a count, not an ordinal, unless the number is an ordinal.** `match_index`/`match_count` are
  per-file occurrence numbers, so `3 / 22` never meant "file 3 of 22" — but that is what it reads as, and
  only `crates/search-index` says otherwise. The badge is `match_count` alone (pluralised at one), which is
  also the number that does not change between two rows of the same file.
- **A floor on a query belongs to the surface the floor was asked for.** The palette does not ask the
  indexed content search for a query shorter than `SEARCH_MIN_INDEXED_QUERY_CHARS` (3): one and two
  characters match nearly every note, so the worker spends its whole budget building a result set nobody
  can read. The floor sits inside the palette's arm of `maybe_dispatch_search`, after the current-file
  scope and the empty query have both returned, and it clears `spotlight_content` rather than leaving stale
  rows as answers to a query that is no longer typed. **The sidebar's search panel is deliberately not
  floored with it** — that surface is built around short queries and its correction strip offers "did you
  mean" and a keyboard-layout remap for exactly them. The palette's file-name rows are not floored either:
  they are ranked in process from an in-memory path index, which is not the cost the floor exists to avoid.
- **A candidate found by its name is as much a match as one found by its body.** A palette row's file name
  is marked with the same range finder as a content snippet (`snippet_highlights` against `SEARCH_MATCH_BG`),
  and its terms come from `spotlight_navigation_layout` when the keyboard-layout remap fired — the rows were
  found by the remapped query, so marking the typed text would mark nothing on them.
- **The set of words a spelling menu can be opened on is exactly the set the last pass flagged, so the pass
  should answer for all of them.** `spell_suggestion_request_at` refuses any offset outside a
  `spellcheck_ranges` entry. Asking a platform for a correction costs a process launch and the lookup itself
  is a dictionary hit, so a pass that has already paid for the launch answers for every word it flagged at
  essentially no extra cost: the corrections ride in with the ranges (`SpellcheckScan { ranges, suggestions }`).
  The menu reads that cache and never queues a request of its own, so `spelling_block_height` is either
  exactly the rows it will keep or zero — the height no longer changes after the menu opens.
- **The cache is keyed by the word lowercased, and an empty list is an answer rather than a miss.** A
  document that spells one typo `Smaple` in one place and `smaple` in another has one entry. The rebase an
  edit performs moves the ranges and cannot change what a word spells, so it never invalidates an entry;
  `clear_spellcheck_pass` drops the ranges and the cache together. The map is replaced wholesale by each
  applied pass and each backend answers for a bounded number of words (96), so it needs no eviction policy
  of its own. A word the pass could not answer for draws no block rather than a row that vanishes.
- **A correction list never contains the word it corrects and stops at its cap.** `dedupe_suggestions`
  drops blanks, the word itself (case-insensitively) and duplicates, and stops at `MAX_SUGGESTIONS` (10) —
  a backend can offer the input back, and a menu row that reproduces the typo is a row that does nothing.
  The normalisation is platform-neutral in `spellcheck.rs`; both backends feed it, so macOS and Windows
  cannot diverge on what a correction list is.
- **The `Alt+Enter` popup is an explicit request and still asks the worker directly.** Only the right-click
  menu stopped asking, so the worker answer has exactly one destination and the routing function that chose
  between two is gone (`apply_context_menu_spelling_result` deleted).
- **A guard whose name states a rule that has changed is renamed, not kept.** Iteration 55 renamed the
  sidebar-shell guard to "…the panel and the bottom bar owns the mode rail", the folder-button guard to
  "…the top-left chrome is the vault selector and the folder button is gone", and the status-bar guard to
  "…the status-bar setting gates the readouts and never the mode rail"; the Iteration 30/31 rail guards were
  repointed at `render_activity_rail`.

## 35.42. Iteration 55 (corrections) — the rail shares the bar's ground and is bounded, indexing reports itself, the sidebar grows a name filter, and a find outline is drawn in the layout that holds it

Append-only amendment recording [ADR-0055](../adr/0055-iteration-55-corrections-the-rail-shares-the-bars-ground-and-the-sidebar-grows-a-name-filter.md).
It retires the "only its axis changes" half of ADR-0054 §1, the `BG_RAIL` clause of ADR-0054's rail
validation bullet, and the "`range` is rebased on its line" bullet of ADR-0053 §2; the quotations are in
that record's `Supersedes:` header. Nothing above this section changes.

- **A surface that is a child of a painting surface paints no ground of its own.** The vertical rail had to
  paint behind itself, so it carried `BG_RAIL`; as a strip inside the bottom bar it is a child of a surface
  that already paints, and a second ground on the child is what made the icons read as a darker band under a
  lighter bar. `BG_RAIL` is gone from `shell.rs` and the bar's single ground is `BG_TAB`. A theme role is
  **not** a shell token: `ThemeColorRole::RailBackground` is kept (it still resolves, to the sidebar colour)
  so a theme that names it is not broken, and the shell simply has no surface left that reads it.
- **A readout is not an event log.** The status strip says what is true right now; "the index finished" is
  true for a moment and then is simply the state of the world. `IndexFinished` calls `show_notice` (the
  channel with a TTL that floats over the content) instead of parking a changing number in the strip, and
  the strip is `.justify_end()` so the space to the right of the mode icons stays empty.
- **A strip of chrome that can grow without bound will break, so it is bounded by a display rule and one
  arrow.** `split_activity_rail_plugins` truncates plugin entries to `MAX_ACTIVITY_RAIL_PLUGIN_MODES` (16 —
  the maximum the user allows to be installed) and splits at `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` (8); the
  surplus lives behind one overflow arrow, and a rail with no overflow renders no arrow.
- **A popup's contents are derived, never stored.** Only the open bit is state; the overflow popup recomputes
  its entries every render from the same split the rail uses, so an entry can be inline or in the popup and
  never both, and uninstalling a plugin simply drops it from whichever list it was in. Storing the list would
  create a second copy of a derived fact, and the copy that goes stale is the one that is not on screen.
- **A control that opens something shows the direction it will open.** The overflow arrow points up while it
  will open a popup above the bar and down once that popup is open, and takes the accent colour while open.
  It is not a `rail_button`: that helper builds *modes* with persisted positions, and this is chrome with no
  position that must never be a reorder drop target.
- **A name filter is not a search.** The sidebar's filter narrows the names already on screen and does nothing
  else — it never reaches `maybe_dispatch_search`, never touches the index, and never changes which files
  exist. A query matching no name shows an empty list, which is the honest answer to "show me the names
  containing this".
- **A filter must see inside collapsed folders, and it must keep a match's ancestors.** A filter that honoured
  the collapsed state would hide a match inside a collapsed folder — the exact case a filter exists to rescue.
  The projection is taken with **every** folder open, then a single reverse pre-order pass keeps a row when
  its own name matches or when something below it survived; read backwards, "something below me survived" is
  exactly "the deepest survivor is deeper than I am". A folder kept only by its own name shows no children
  (`expanded` false), because nothing below it matched.
- **A filter is applied on top of a cache, never folded into the cache key.** The tree projection cache exists
  to avoid rebuilding an expensive ordering; keying it on the query too would throw the cached tree away on
  the first keystroke, which is the cost the cache exists to avoid.
- **A button that toggles between two states draws the direction it will take.** The sidebar's
  expand/collapse-all control reads the tree's real state (`any_expanded`) and paints `COLLAPSE_ALL` (chevrons
  facing each other) or `EXPAND_ALL` (chevrons pointing away). Two new SVGs are registered in `assets.rs` and
  declared in `icons.rs`; the old single `collapse.svg` and the `COLLAPSE` constant are deleted, because a
  glyph that means "collapse" in one state and "expand" in the other lies in one of them.
- **A field belongs at the top of the list it filters.** The vault switcher's name-search field is now the
  popup's first child (the menu header), ahead of the rule and the management rows, instead of its last. Its
  body moved verbatim into `render_vault_switcher_search_field`, so its caret, selection, placeholder and
  `ElementInputHandler` wiring are unchanged.
- **Claiming the keyboard means clearing the other claimants.** Four surfaces now want the platform input
  session (vault switcher, sidebar search, find bar, sidebar name filter) and exactly one may hold it.
  `focus_sidebar_filter` clears the other three focus bits, and every other surface that takes focus clears
  `sidebar_filter.focused` in return; `editor_accepts_platform_input` and the `*_targets_editor` gates exclude
  the filter so a keystroke typed into it can never reach the editor. The filter is a real
  `ElementInputHandler`, so hotkeys, copy/cut/paste, select-all, double-click word selection and IME behave as
  in every other field; its clear control's slot and its painting share one condition (see below).
- **The filter row is the tab bar's height, and its clear control rides inside the field.** The row that
  meets the tab strip is `SIDEBAR_FILTER_HEIGHT = TABBAR_HEIGHT`, not a height of its own, because a shorter
  row leaves a seam where the sidebar's top edge steps in under the strip. The row draws **no rule** of its
  own — a divider under it separates the field from the list it filters rather than from the chrome above it
  — and the field pads on the **left only**, because its right edge belongs to the clear control. The control
  is painted absolutely inside the field and **last** (after the input handler, so it is what the pointer
  meets), it is claimed by the same `!query.is_empty()` condition that reserves its slot, and it is **not**
  `.invisible()`: an unpainted control that still claims layout space is the defect this replaces.
- **A dialog is bounded by the window it floats in, and a modal need not grey the content it asks about.**
  The plugin chooser's bound is `max_h(relative(1.0))` — the overlay's own box, which its `p(px(12.0))` turns
  into "the window less one margin" — not a fraction of the window, which clipped the last command card. The
  overlay paints **no fill**: a scrim over the editor hides the note the dialog asks about, and the choice it
  offers is about that note. The dialog reads as a window from its own border and shadow, and the overlay
  still `.occlude()`s the pointer. Because the fill was the only thing the occlusion skip produced for this
  dialog, the skip was split: the workspace is built behind the chooser (the full-pane transform preview
  keeps its skip), `editor_accepts_platform_input` gains `&& self.plugin_command_picker.is_none()`, and
  `on_key_down` stops every key at the dialog except Escape, which it handles above the stop.
- **A found hit is centred, and the viewport moves only when the hit is off screen.** The editor's ordinary
  scroll puts a line against the top edge, the wrong place for a result the eye is landing on. A find hit is
  queued as `EditorScrollRequest { source_line, centred: true }` — the same animation path every editor
  scroll takes — and lands centred by scrolling to the top and then pulling up by **half the measured
  viewport** (`scroll_by(px(-half_viewport))`, which the list clamps at the document start). The viewport is
  **not** moved when `editor_source_line_is_on_screen` already shows the block; the centred request has its
  own field (`pending_centred_scroll_source_line`) so the two kinds of scroll never share a slot.
- **The match counter is an attachment to the bar, not a row of it, and it reads as a sentence.** As a row it
  read as a third field and made the bar tall enough to cover a line of the note it reported on; it is now a
  sibling of the bar in a positioned wrapper (`find-in-file-block`, `items_end`), hung off the bar's
  bottom-right corner, so the bar shrinks by the row it vacated. The block is its own surface (`BG_TAB`,
  `rounded_md`) and only as wide as the wider of its two readings, sized by an invisible copy of both so a
  message replacing the count does not resize it. `find_count_label` reads `1 of 72 matches` (and
  `No matches` at a fainter alpha), never the slash form.
- **When a bounded dialog must fit its content, compact the fixed chrome and make the content
  non-shrinkable.** A bound that is the window can only stop the dialog from *growing*; something inside
  still has to fit, and with the default `flex_shrink: 1` the thing that gave way was a command card — the
  second card of a two-command plugin came out 50.5 px against the first card's 68.5 px, which reads as
  "the bottom item is clipped" but is the card *shrinking*. The card is `flex_none()` (its height **is** its
  content), the scroll viewport is the only child allowed to shrink, and the fixed chrome is one step
  tighter (`p_4` + `gap_3` + the card's `py_2`) so the content fits the cap instead of the cap trimming the
  content. Never let a content row be the child that gives way.
- **A find outline is drawn in the layout that holds the range, and the range is in that layout's own byte
  space.** A row whose Markdown marker hangs is shaped as **two** layouts — the marker and the text after it
  — so there is no such thing as "the row's byte space" for a caller to guess at, and the outline that was
  built only on the unsplit path left every list item and every indented row with no highlight at all. One
  builder, `find_match_outline_overlay(layout, visible_offset, ranges, active)`, is called for the prefix
  layout at offset 0 and for the body layout at the prefix byte, from the *same* row-relative range set;
  each call clamps a range to its own span and rebases it, so a range is drawn by the half of the row that
  holds it and a range wholly in the other half contributes nothing. `range_row_rects` therefore takes a
  range already in the layout's byte space and has **no** `text` parameter — the rebase on a passed-in
  string could only ever be the identity, because a row's visible text never contains a line ending (assert
  it: `a_rows_visible_text_never_contains_a_line_ending` covers the editing, Reading and plain
  projections), and it was wrong by construction on a two-layout row.
- **A layout is read at paint time, when it is shaped — never while the row is being built.** `TextLayout`
  creates its shaped inner in `prepaint`, one phase after `render`, and `TextLayout::len` unwraps that inner,
  so a length read while the row was being built panicked on the very first editor block and took the window
  with it (the panic unwinds back through GPUI's recursive prepaint stack, which is why the crash report reads
  as a stack overflow). A builder may ask only the questions that do not need the layout — "is there anything
  to draw at all" — and must leave the span, the clamp and the row rectangles inside the paint closure. That
  is where `range_row_rects` already read the layout on the unsplit path, which is exactly why no unit test
  could see the regression: it needs a real window, a real `prepaint`, and a block.
- **A run that collapses a source range can only answer for the whole of it.** A collapsed run draws one
  visible token for a whole source range — the `• ` a list marker becomes, the `IMAGE · x` an embed becomes,
  the ` ` a soft line break becomes — so there is no per-byte rendering to map a partial match onto. A match
  that covers the token *is* the token and answers with the label; a match that only touches it has no
  visible counterpart and answers nothing. Answering the label for a touch is what outlined a Markdown
  marker the writer never matched — the `*` or `#` at the start of a line lighting up while the text beside
  it stayed plain.
- **A line is not a row, so a scroll that centres a hit centres the row the hit is on.** Pulling up by half
  the viewport after scrolling the line to the top places the line's **first** row in the middle; a
  soft-wrapped line is several rows, so a hit on the third of them landed low on the screen. The request
  carries the hit's **byte** (`pending_centred_scroll_offset`, not the line) as well as the line the tween
  interpolates, and the pull-up is shortened by the row's offset inside its block. That offset is the
  difference of two measurements from **one captured snapshot** — the row's y from `spoken_row_extent` (the
  helper the Read Aloud band already uses to name a row) and the block's top from the hit-testing geometry
  the editor keeps — which makes it **scroll-invariant**: the row and its block move together, so the
  correction cannot grow with the scroll it causes. Everything unmeasurable answers zero, i.e. the plain
  half-viewport rule, which is what the tween's travelling frames get. The byte resolves to its block
  through the projection, never through `EditorAdapter::source`, which materialises the whole rope and would
  run once per tween frame.
- **A guard whose name states a rule that has changed is renamed, not kept.** The Iteration 30 rail guard was
  repointed from `plugin_rail_commands` to `inline_plugins` (the same "a rule with nothing after it separates
  nothing" rule, against the variable the split now produces), and twelve new Iteration 55 guards were added.
  The first five: the bar carries no index readout and its readouts are right-aligned; the plugin modes are
  capped and the surplus lives behind one arrow; the expand/collapse control shows the direction it will
  take; the vault switcher name filter is the menu header, not its footer; the sidebar name filter is a real
  field over the names on screen. The second five (the second review round): the sidebar filter row is the
  tab bar's height and its clear control rides inside the field; the plugin command chooser is bounded by the
  window and paints no scrim; the chooser is a dialog over a live workspace and owns the keyboard while it is
  open; a find hit is centred and only scrolls when it is off screen; the find counter is a narrow
  right-aligned block hung off the bar and reads as a sentence. The third pair (the third review round): a
  command card is never the child that gives way; a find outline is drawn in the layout that holds the range.
  The Iteration 54 wrapped-outline guard was repointed at the same time — it no longer asserts a rebase,
  because there is no line start to rebase on.

## 35.43. Iteration 122 amendment — live indexing progress and derived cache lifecycle

- **The save/indexing readout shows live indexing progress again (ADR-0289, supersedes the
  Iteration 55 no-index-readout clause).** While `search.indexing` is `Some((indexed, total))` the
  bottom bar renders `Indexing files {indexed}/{total}` in the slot that normally reads `Saved`,
  translated in the Russian catalog. An urgent save state (`Unsaved`, `Saving…`, `Conflict`,
  `Save failed`, `Missing on disk`) still outranks indexing; `IndexFinished` clears the readout and
  keeps the completion notice on the notice channel. The readouts remain right-aligned as one group.
- **A vault's SQLite cache is derived data and is freed when the vault is forgotten (ADR-0289).** The
  cache contains metadata rows and FTS body copies plus session/owner/lock files, never the source
  Markdown. Removing a vault from the manager forgets it in settings and starts
  `remove_vault_cache` on a background thread; the helper validates the cache path, refuses symlinks
  and live instance locks (`Busy`), detaches/removes only the derived cache directory and never
  touches the source vault.
- **Large vaults obey linear lookup and cached projection rules (ADR-0289).** `VaultTreeSnapshot`
  owns indexed `FileId`/path maps; `VaultModel::replace_tree` is linear; tree/flat sidebar projections
  and folder counts are cached by snapshot and epoch; initial indexing audits `(mtime, size)` before
  reading a body; SQLite writes are batched and read connections do not take schema write locks.

## 35.44. Iteration 123 amendment — split panes, grouped undo, one caret reveal rule and tab chrome

- **A tab owns ordered panes (ADR-0290).** `NavigationTab` stores `panes: Vec<TabPane>` and an active
  pane index; `PaneId` keys Read Aloud plans, rows and the shared player owner, and a tab marker
  aggregates its panes. The model has no fixed pane limit; the split entry point applies a soft cap of
  eight panes per tab. A locked tab locks the pane layout (no split, close or move), while the file in
  its active pane can still change and the tab title follows it. The active pane renders the editor;
  sibling panes render a read-only preview with a short header and close cross and become active on
  click. Legacy single-pane sessions load through serde defaults. Each split column renders its own
  Read Aloud player row only when that pane has a plan.
- **Undo groups typing bursts and reveals the edit (ADR-0290).** Single-character inserts and
  single-grapheme deletions coalesce by kind, 1.2 s window and contiguity; newline, paste, selection
  edits, cursor movement, composition finish and undo/redo break the group, with history depth 256.
  Undo/redo syncs the reveal line, ensures the caret is visible, queues the navigation reveal and
  starts the tween.
- **Caret reveal has one rule (ADR-0290).** Arrow keys, typing and undo use the minimal row travel and
  the index landing with zero margin rows; blocks taller than the viewport keep the shaped sub-cell
  correction. Every travel is animated through the retargetable tween.
- **Small fixes (ADR-0290).** Code-block rows draw the find outline overlay; the find field selects all
  on a focus-acquiring click and collapses on a second click or arrow key; tab trailing icons share one
  24 px box, every tab label keeps one fixed text style (active only changes colour/ground) and labels
  truncate with `…` by their measured laid-out width; the spelling popup close cross only dismisses.
  Vertical tabs remain a right-pane mode and their description states that explicitly.
- **One file per tab (ADR-0290).** A pane never opens or navigates to a file another pane of the same
  tab already shows (split, tree/palette/link/search navigation and pane history all stop), with the
  transient notice `A file can be opened only once in this tab` in English and Russian. Another tab may
  still show that file.
