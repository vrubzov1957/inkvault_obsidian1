# InkVault — Bootstrap Fix & Readiness Report v1

**Дата:** 2026-09-03  
**Authority:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`  
**Входной compiler evidence:** `docs/build/evidence/boot-fix-macos-2026-09-03.md`  
**Статус:** source correction pass завершён; native compiler rerun в текущем sandbox недоступен; handbook bootstrap gates ещё не закрыты.

## 0. Вывод

Ошибки из реального macOS `cargo run -p inkvault-app` / `just clippy` разобраны как integration defects, а не как повод менять зафиксированный stack. Все конкретные diagnostics из `boot-fix.md` имеют source-level correction в этом revision. Foundation pins не менялись.

При этом репозиторий **ещё нельзя считать handbook-defined working bootstrap MVP**. Он уже является пригодной базой для продолжения bring-up, но handbook прямо запрещает обычную feature-итерацию до последовательного прохождения Gate 0–5. Сейчас первым обязательным действием остаётся свежий compiler/test rerun на Apple Silicon macOS с реальным `Cargo.lock`.

Критические незакрытые foundation items после compiler correction:

1. native GPUI `EntityInputHandler` / IME composition и candidate geometry;
2. `MarkdownTree` revision flow должен стать authority для live projection;
3. GPUI variable-height `List` вместо whole-document materialization;
4. whole-window/app quit должен ждать durable save outcome;
5. open-document external rename/delete transitions;
6. реальный 20k-vault/search/watcher benchmark pass;
7. real inline image paint и оставшаяся Gate 6 wiring.

## 1. Что было сломано по `boot-fix.md`

Реальный macOS compiler log показал девять compile errors и два warnings в первом `cargo run`; `just clippy -D warnings` превращал warnings в дополнительные build failures.

| Diagnostic | Root cause | Correction |
|---|---|---|
| `E0432 document::decode_utf8` | `encoding::decode_utf8` существовал, но не был re-exported | `document/mod.rs` re-export'ит `decode_utf8` и `encode_utf8` |
| `E0432 vault::VaultNodeKind` | enum находился в `vault::model`, public boundary его не re-export'ил | `vault/mod.rs` re-export'ит `VaultNodeKind` |
| `E0277 Revision: Hash` | `DisplayMapKey` derives `Hash`, `Revision` — нет | `Revision` derives `Hash` |
| `E0061 Cursor::set_offset` ×3 | bootstrap был написан под неверно предположенную сигнатуру с `CursorAffinity` | adapter использует pinned 0.2.0 API `set_offset(offset, modify, new_cursor)` |
| `E0061 Selection::region` | та же API mismatch | используется `Selection::region(start, end)` |
| `E0282 async_channel::bounded` | Rust не мог вывести payload type до использования request | `bounded::<SaveRequest>` / `bounded::<SaveResult>`; аналогично типы сделаны явными в других workers |
| `E0507 DebouncedEvent.paths` | попытка переместить `Vec<PathBuf>` из deref wrapper | paths клонируются через `event.paths.iter().cloned()` |
| unused `Watcher` | импорт остался после API usage | старый unused import убран; после PollWatcher fallback `Watcher` используется реально |
| unused `alias` | binding создавался только для проверки presence | заменено на `alias.is_some()` |

## 2. Дополнительные corrections, найденные при handbook audit

### 2.1. Editor/Floem boundary

Handbook разрешает прямой `floem-editor-core` / `xi_rope` API только внутри `core::document::editor_adapter`. Bootstrap нарушал это в `coordinates.rs`.

Исправлено:

- `Utf16CodeUnitsMetric` импортируется только в `editor_adapter.rs`;
- `CoordinateMapper` использует узкие adapter methods;
- UTF-16 → byte проверяет round-trip и отклоняет offset внутри surrogate pair;
- добавлены regression tests для ASCII/Cyrillic/emoji/UTF-16/tree-sitter byte point.

### 2.2. Watcher fallback

Handbook требует 2 s `PollWatcher` fallback, если native watcher не стартует.

Добавлено:

- native `notify-debouncer-full` остаётся first choice;
- при его startup failure создаётся `notify::PollWatcher` с `2 s` interval;
- symlink following выключен на native и polling paths;
- bounded 4096 hint queue и `full_reconcile_required` сохраняются;
- UI показывает non-modal `Using polling for file changes`.

Runtime fallback всё равно должен быть проверен на реальной файловой системе; наличие реализации не является Gate 5 pass.

### 2.3. Clippy policy

Первый bootstrap дополнительно включал `clippy::pedantic`, чего handbook не требует. Это увеличивало бы шум маленькой команде и не является foundation invariant.

Оставлено только:

```toml
[workspace.lints.clippy]
all = { level = "warn", priority = -1 }
```

Обязательный gate по-прежнему:

```bash
cargo clippy --workspace --all-targets --locked -- -D warnings
```

## 3. Что проверено в текущем sandbox

### PASSED — static/source checks

Свежий audit: `docs/build/evidence/static-verification-fix-v1.log`.

Результат: **30 PASS / 6 FAIL**. FAIL здесь относятся не к тем же compiler diagnostics, а к ещё незакрытым handbook gates/lockfile.

Проверено, среди прочего:

- TOML/JSON parse;
- нет `target/`, nested `.git`, generated SQLite DB;
- все перечисленные в `boot-fix.md` старые error patterns удалены;
- exact foundation dependency pins сохранены;
- channel payloads explicit;
- только `editor_adapter.rs` импортирует Floem API;
- CoordinateMapper не тащит xi-rope напрямую;
- PollWatcher fallback присутствует;
- нет global `Arc<RwLock<AppState>>`;
- derived index не хранится в `.inkvault`;
- только app crate зависит от GPUI;
- regression tests добавлены.

Patch correctness **PASSED**: `patch -p1 --dry-run` на свежей копии исходного bootstrap завершился успешно; фактическое применение patch также завершилось успешно; последующий directory diff против corrected tree — 0 bytes.

### NOT-RUN — native stack

В текущем runtime отсутствуют:

- `cargo`;
- `rustc`;
- `rustup`;
- `just`;
- `cargo-deny`;
- `cargo-packager`.

Прямой network fetch Rust toolchain также недоступен (`Temporary failure in name resolution`). Поэтому здесь **не выполнены**:

```text
cargo metadata --locked
cargo tree -d --locked
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build --workspace --release --locked
cargo run -p inkvault-app --locked
```

Нельзя считать эти команды passed до свежего запуска на вашей macOS машине.

## 4. Cargo.lock: важное различие между patch и full-copy ZIP

Ваш реальный macOS checkout уже имеет resolver output: `just clippy` использовал `--locked`, следовательно на той машине существует `Cargo.lock`.

Sandbox source copy исходно не содержал lockfile, а создавать его вручную нельзя. Поэтому:

- **предпочтительный способ обновления вашего рабочего checkout — применить patch**; он не трогает ваш настоящий `Cargo.lock`;
- full-copy ZIP удобен для inspection/backup, но в нём нет сфабрикованного lockfile;
- если создаётся новый checkout из ZIP, `Cargo.lock` нужно получить реальным `cargo generate-lockfile`, проверить и commit'нуть.

## 5. Handbook gate audit

### Gate 0 — dependency truth: BLOCKED / rerun required

Что есть:

- exact versions в manifest;
- Rust 1.98.0 toolchain declaration;
- CI/Just recipes;
- ваш Mac уже смог resolver'ом дойти до компиляции core.

Что не доказано после correction pass:

- corrected workspace compiles;
- clippy/test/deny green;
- release build green;
- Windows/Linux CI green;
- corrected tree совместим с вашим committed `Cargo.lock`.

**Решение:** сначала rerun на вашей машине. Не менять pins только ради новых compiler diagnostics.

### Gate 1 — native editor/input: OPEN

Есть:

- editor adapter;
- grapheme movement;
- byte↔UTF-16 mapper;
- keyboard/paste/cut plumbing.

Нет foundation-critical части:

- GPUI `EntityInputHandler` + `ElementInputHandler`;
- marked/composition text lifecycle;
- Japanese IME candidate bounds;
- IME undo grouping;
- shaped mouse hit-testing/drag selection.

Текущий `on_key_down` + `key_char` — только bootstrap typing path, **не** корректный IME implementation.

### Gate 2 — live preview: PARTIAL

Есть:

- `MarkdownParser` / `MarkdownTree` worker;
- `SyntaxSnapshot`;
- DisplayMap/projection prototype;
- source-preserving hidden ranges;
- tests/fixtures.

Но live UI сейчас строит projection напрямую из source string. `MarkdownTree` worker не встроен в document revision state flow и не является authority для projection. Mouse/caret mapping также упрощён до line-level geometry.

### Gate 3 — large-note viewport: OPEN

Текущий renderer materializes DisplayMap/GPUI elements для полного document. `ListState`/GPUI variable-height `List` не используется.

Это обязательный foundation blocker: без него нельзя заявлять performance thesis на 5 MiB/100k lines.

### Gate 4 — data safety: PARTIAL

Есть:

- raw-byte BLAKE3 base fingerprint;
- atomic write;
- expected-base check непосредственно перед replacement;
- dirty/saving/error/conflict flow;
- conflict Keep Mine revalidation;
- tab close waits for save;
- symlink refusal.

Открыто:

- whole-window / app quit interception и durable flush;
- deterministic external-write race suite должен быть реально запущен;
- external rename/delete of open clean/dirty document;
- case-only rename/save-in-flight transitions.

### Gate 5 — vault/search: PARTIAL

Есть:

- scanner/tree;
- native watcher + reconcile;
- теперь 2 s PollWatcher fallback;
- bounded hint channel;
- Nucleo Quick Open;
- SQLite FTS5 worker/writer split;
- external `InterruptHandle`;
- literal-safe query builder;
- rebuild path.

Открыто:

- generated 20k-vault acceptance run;
- storm/overflow/focus-health reconcile behavior;
- progressive scan/index UX measurement;
- external rename correlation currently недостаточна для стабильной identity across rename;
- p95 Quick Open / FTS targets не измерены на reference Mac.

### Gate 6 — product shell: PARTIAL

Есть базовый Obsidian-like shell, launcher, tree, tabs, editor region, Quick Open/global search, conflict banner, status, session.

Открыто:

- real local inline image paint (сейчас replacement label/placeholder);
- rename/move/trash commands в UI, хотя domain operations существуют;
- clickable rendered Markdown links/wikilinks;
- settings controls/theme/font-size UI;
- complete MVP Markdown styling/reveal behavior после Gate 2.

### Gate 7 — release: NOT READY

Recipes существуют, но signed/notarized DMG, notices, Gatekeeper smoke и authoritative benchmarks не запускались.

## 6. Готов ли базовый каркас

**Да — как архитектурный source skeleton для продолжения bootstrap.** После этого correction pass границы `app/core/search-index`, foundation pins, blocking worker ownership, save/search separation и watcher fallback выглядят согласованными с handbook.

**Нет — как базовая рабочая bootstrap MVP-версия, которую уже можно считать foundation-complete.** Handbook требует пройти gates в порядке, а Gate 0 после fixes ещё не rerun; Gate 1–3 содержат реальные implementation gaps, а не polish.

Не нужно заново проектировать stack. Нужно последовательно закрыть существующие gates.

## 7. Что делать на вашей macOS машине сейчас

Рекомендуется применить patch поверх рабочего checkout, чтобы сохранить настоящий `Cargo.lock`.

```bash
cd /Users/user/Dev/inkvault_obsidian1

# Сначала проверить patch без изменения файлов.
patch -p1 --dry-run < /path/to/inkvault-bootstrap-v1-to-v1.1-fix.patch

# Затем применить.
patch -p1 < /path/to/inkvault-bootstrap-v1-to-v1.1-fix.patch

test -f Cargo.lock
cargo fmt --all
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo run -p inkvault-app --locked
just clippy
just test
just deny
just build-release
```

Если `cargo run`/clippy обнаружит следующий слой API errors, присылайте полный output. Следующий fix должен продолжать исправлять local adapters; foundation versions не меняются без evidence/ADR.

После Gate 0 green порядок разработки не менять:

1. Gate 1 — GPUI native InputHandler/IME;
2. Gate 2 — MarkdownTree revision flow + DisplayMap/hit-testing;
3. Gate 3 — GPUI List virtualization;
4. Gate 4 — quit/rename/delete durability states;
5. Gate 5 — 20k/storm/search benchmark acceptance;
6. Gate 6 — real images + remaining product wiring;
7. Gate 7 — signed/notarized release.

## 8. Files changed in correction pass

Основные production changes:

- `crates/core/src/document/mod.rs`
- `crates/core/src/document/editor_adapter.rs`
- `crates/core/src/document/coordinates.rs`
- `crates/core/src/ids.rs`
- `crates/core/src/vault/mod.rs`
- `crates/core/src/vault/watcher.rs`
- `crates/core/src/display_map/builder.rs`
- `crates/core/src/save/worker.rs`
- `crates/core/src/markdown/worker.rs`
- `crates/search-index/src/reader.rs`
- `crates/search-index/src/writer.rs`
- `crates/app/src/app_events.rs`
- `crates/app/src/ui/window.rs`
- root `Cargo.toml`

Regression/evidence/docs:

- `crates/core/tests/editor_properties.rs`
- `crates/core/tests/coordinates.rs`
- `docs/build/evidence/boot-fix-macos-2026-09-03.md`
- `docs/build/evidence/static-verification-fix-v1.log`
- `docs/build/verification.md`
- `docs/build/bootstrap-fix-report-v1.md`
- `README.md`
- `CHANGELOG.md`

## 9. Explicit non-claims

This report does **not** claim:

- corrected code compiles until your Mac rerun is green;
- clippy/tests/deny pass;
- GPUI window launches with the corrected tree;
- Japanese IME works;
- 5 MiB/100k-line editing is bounded;
- search meets p95 targets;
- packaging/notarization works;
- the application is MVP complete.

Those claims require the corresponding fresh evidence from the handbook gates.

## 10. Artifact integrity

Final delivery packaging checks:

- source copy contains no `target/`, nested `.git`, `__pycache__`, generated `.sqlite/.db` files;
- `unzip -t inkvault-bootstrap-v1.1-fixed.zip` — **PASSED** after final packaging;
- patch dry-run — **PASSED**;
- patch application — **PASSED**;
- post-patch directory diff against corrected source (excluding the unchanged binary UI reference) — **0 bytes**.

SHA-256 values are reported alongside the delivered artifacts, not embedded here, so updating this report does not create a self-referential archive checksum.
