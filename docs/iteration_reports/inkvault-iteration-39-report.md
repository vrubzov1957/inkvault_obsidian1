# InkVault — Iteration 39 report

**Status: PARTIAL**

Iteration 39 is implemented against the Iteration 38 repository baseline. The supplied Iteration 38 warning-only diagnostics are addressed in source, and the requested caret/viewport, minimap, cross-platform system spellcheck, and search-index consistency work is implemented. Native Rust compilation/tests and macOS/Windows runtime verification cannot be executed in the current Linux artifact environment because Cargo/Rust/rustfmt/clippy, AppKit and Windows Spell Checking COM are unavailable. Therefore the iteration is reported as PARTIAL rather than claiming target-runtime success. The downloadable archive does not redistribute binary font payloads; keep/restore the existing `crates/app/assets/fonts/**/*.ttf` files from the local baseline when building natively.

## Что сделано

- Исправлена мелочёвка из `obs38_test.md`:
  - удалён больше не используемый `VaultModel::create_parent`, потому что после Iteration 38 scope создания задаётся явно через root/context parent;
  - тестовый helper `caret_visibility_scroll_delta` теперь компилируется только под `#[cfg(test)]`, поэтому release/debug app build не получает dead-code warning.
- Доработано вертикальное движение каретки и viewport ownership:
  - deferred reveal теперь привязан к точному `DocumentId + Revision + cursor`, а не только к номеру строки;
  - стрелочная навигация и ручной scroll отменяют более старый edit-driven reveal, поэтому отложенный frame не может вернуть экран вверх после того, как пользователь уже изменил позицию;
  - для list/task строк caret в отдельно сформированном hanging prefix переводится в visual column 0 body-layout; raw Markdown marker bytes больше не участвуют как x-coordinate вертикального перехода;
  - исправлен nested-`Option` путь точного reveal: precise follow-up считается завершённым только когда реально найдена current shaped caret geometry;
  - весь editor interaction/input surface явно выставляет `CursorStyle::IBeam`, поэтому overlay hitbox больше не должен наследовать обычную arrow-каретку;
  - editor помещён в явный `flex_1 + min_h(0)` остаток над status bar, чтобы `ListState` viewport действительно заканчивался выше нижнего chrome; дополнительно точный caret reveal держит нижний guard.
- Полностью переразведена геометрия minimap input:
  - pointer ratio считается от фактически prepainted bounds самой minimap, а не от bounds editor viewport;
  - `mouse_down/move/up/up_out` живут на одном minimap interaction surface, root остаётся только release-out fallback;
  - новый minimap gesture немедленно отменяет предыдущую click-анимацию и stale caret reveal до прохождения drag threshold, чтобы async scroll не боролся с новым pointer gesture;
  - stationary click сохраняет короткую анимацию к target, marker drag использует существующий editor `ListState`/scrollbar lifecycle; второго scroll state не введено.
- Проверка опечаток доведена до двух desktop-платформ:
  - настройка явно называется **Settings → Editor → System spell checking** и описание говорит о красном wavy underline;
  - macOS adapter использует системный `NSSpellChecker`, включает automatic language identification и документированный компактный spelling selector; работа остаётся в debounced background worker;
  - Windows adapter использует системный Windows Spell Checking API (`ISpellCheckerFactory` / `ISpellChecker::Check`) через background PowerShell-hosted C# COM bridge, сохраняя workspace policy `unsafe_code = "forbid"` и не добавляя новую Cargo dependency;
  - обе платформы возвращают UTF-16 ranges в общий revision-bound worker, а GPUI остаётся только renderer-ом существующей красной `UnderlineStyle { wavy: true }` decoration;
  - diagnostic mode теперь пишет request/result cardinality и platform failures для spellcheck.
- Найдена и исправлена конкретная причина пропуска части новых файлов в global search:
  - startup indexing раньше мог послать `IndexFinished` до `IndexWriter::flush()`, то есть UI мог считать индекс готовым до reader-visible commit tail;
  - incremental reconcile теперь делает bounded retry чтения нового файла, queue errors не игнорируются, `IndexChanged` публикуется только после успешного flush;
  - при создании managed external mirror metadata event теперь приходит **до** `VaultReconciled`; ранее reconcile мог snapshot-нуть display-name map без нового entry и навсегда пропустить файл до следующего watcher event;
  - если внешний watcher всё же опередил metadata, body теперь индексируется с cache filename вместо полного skip;
  - debug/diagnostic search logs показывают generation, query, scope, vault Markdown file count, committed indexed-document count, hit count, startup/incremental queue cardinality и flush failures.
- Добавлен regression test search writer, который фиксирует reader-visible document count после `flush()`.
- Архитектурное решение записано в ADR-0030 и handbook amendment 35.17.

## Изменённые / новые файлы

- `CHANGELOG.md` → запись Iteration 39.
- `crates/app/src/models/editor_view_state.rs` → identity для deferred caret reveal (`DocumentId`, `Revision`, cursor).
- `crates/app/src/models/vault_model.rs` → удалён obsolete `create_parent`, закрывающий warning из supplied log.
- `crates/app/src/platform/macos.rs` → исправленный AppKit/JXA `NSSpellChecker` bridge с automatic language identification.
- `crates/app/src/platform/windows.rs` → Windows Spell Checking API bridge через PowerShell-hosted C# COM adapter.
- `crates/app/src/spellcheck.rs` → Windows dispatch в общий background spellcheck worker.
- `crates/app/src/ui/window.rs` → caret reveal ownership/list-prefix geometry/I-beam/bottom viewport layout; minimap exact bounds + gesture lifecycle; spellcheck setting/diagnostics; startup/incremental search flush/retry/logging; managed external event ordering.
- `crates/core/src/session.rs` → spellcheck default для macOS и Windows и уточнённая platform semantics.
- `crates/search-index/src/lib.rs` → reader-visible `document_count()` diagnostic API.
- `crates/search-index/src/model.rs` → diagnostic flag в `SearchRequest` и committed index cardinality в results.
- `crates/search-index/src/reader.rs` → diagnostic query/index cardinality logs.
- `crates/search-index/src/writer.rs` → regression test committed document count after flush.
- `docs/adr/0030-iteration-39-editor-scroll-minimap-spellcheck-search-consistency.md` → архитектурная фиксация решений Iteration 39.
- `docs/adr/README.md` → индекс ADR-0030.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → amendment 35.17.
- `scripts/source-audit.sh` → Iteration 39 regression guards и обновлённые guards для explicit create parent / flush barrier.
- `docs/iteration_reports/inkvault-iteration-39-report.md` → этот отчёт.

## Важные архитектурные решения

1. **Scroll ownership имеет recency/identity.** Edit-driven reveal не имеет права двигать viewport после изменения document/revision/cursor или явного manual/keyboard navigation. Это устраняет root cause обратных scroll snaps вместо добавления специальных локальных компенсаций.
2. **Shaped body geometry является authority для list/task caret.** Markdown hanging prefix визуально формируется отдельно; source positions внутри него нормализуются к body column zero при вертикальном движении/reveal/IME caret bounds.
3. **Status bar исключён из editor viewport layout структурно.** Editor получает остаточную flex-height с `min_h(0)`, поэтому нижняя видимость каретки не зависит от того, будет ли статус-бар фактически перекрывать 100%-height sibling.
4. **Minimap не имеет собственного scroll model.** Она владеет только pointer geometry/gesture state и продолжает управлять существующим GPUI `ListState`.
5. **Spellcheck — platform service + GPUI decoration.** macOS/Windows словари не переносятся в core; общий worker отвечает за debounce/staleness/UTF-16 conversion, GPUI только рисует underline. Новая native dependency не добавляется.
6. **Search completion означает committed reader-visible state.** `IndexFinished`/`IndexChanged` после indexing queue не считаются корректными без writer flush barrier. Event ordering для managed mirrors теперь также является частью consistency contract.
7. **Диагностика search не меняет ranking/semantics.** Cardinality/logging включаются только в diagnostic run и нужны для различения reconcile → writer → reader/query failure.

## Checks

| Команда / проверка | Статус | Результат / причина |
| --- | --- | --- |
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax корректен. |
| `./scripts/source-audit.sh` | **passed** | `PASS=602 FAIL=0`, включая Iteration 39 guards. |
| Structural parse: TOML / JSON / YAML / SVG | **passed** | 15 TOML, 4 JSON, 5 YAML, 42 SVG. |
| Supplemental Rust lexical delimiter scan | **passed** | 153 `.rs` файла; проверка delimiter/comment/string balance, не замена rustc. |
| `node --check /tmp/inkvault-spellcheck-macos.js` | **passed** | Синтаксис извлечённого macOS JXA bridge валиден. |
| `unzip -t inkvault-iteration-39-result.zip` | **passed** | Архив читается полностью, compressed-data errors отсутствуют. |
| Archive policy scan | **passed** | 406 entries; нет `.git`, `target`, root `build`, `dist`, `node_modules`, caches, secrets/log payloads и `.ttf`; bundled report совпадает с отдельным report byte-for-byte. |
| `cargo fmt --all -- --check` | **not-run** | В текущем Linux sandbox нет `cargo`/`rustfmt`. |
| `cargo test --workspace --locked` / `just test` | **not-run** | В текущем sandbox нет Rust toolchain. Пользователь сообщил, что formal `just test` на исходном тестируемом срезе проходит, но изменения Iteration 39 этим не считаются проверенными. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **not-run** | Нет Cargo/clippy. |
| `cargo build --workspace --locked` | **not-run** | Нет Cargo/rustc. |
| macOS `NSSpellChecker` runtime | **not-run** | Sandbox Linux: AppKit/`osascript` отсутствуют. |
| Windows Spell Checking COM runtime | **not-run** | Sandbox Linux: `powershell.exe`/Windows COM отсутствуют. |
| GPUI visual caret/minimap runtime verification | **not-run** | Требуется target desktop host с нативным окном/мышью. |

## Точные команды build / run / manual verify

На целевом development host сохранить/восстановить локальные `.ttf` из baseline, затем:

```bash
just fmt-check
just test
just clippy
cargo build --workspace --locked
just dev
```

Для диагностического прогона поиска/spellcheck и render telemetry:

```bash
just debug-dev
# release-shaped profiling при необходимости
just perf-dev
```

На Windows дополнительно собрать/запустить на Windows host, чтобы `powershell.exe` и зарегистрированные системные spell-check providers были доступны:

```powershell
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo build --workspace --locked
cargo run -p inkvault-app --locked -- --diagnostics
```

Manual verify:

1. **Warnings:** native build больше не должен показывать `create_parent is never used` и `caret_visibility_scroll_delta is never used` из `obs38_test.md`.
2. **Caret/list rows:** пройти Up/Down между обычными, bullet, task, пустыми и длинными wrapped-строками; x-position должен соответствовать видимому body-тексту, а не `- ` / `* ` / checkbox source marker.
3. **Caret viewport:** добавить Enter-ами строки у нижней границы, затем печатать до soft-wrap. Каретка должна оставаться полностью выше status bar. После такого edit сразу пойти стрелками вверх/вниз и убедиться, что отложенный reveal не возвращает viewport назад.
4. **Pointer:** поводить мышью по всей editor text/input области, включая пустое место справа/между rows: курсор должен оставаться I-beam там, где click ставит caret.
5. **Minimap click:** click в разные позиции minimap должен каждый раз запускать короткий smooth переход к соответствующему месту документа.
6. **Minimap drag:** press внутри viewport marker + движение >4 px должно плавно тащить marker/list; tiny movement остаётся click; release outside завершает drag без дополнительного jump. Повторить сразу после предыдущей click animation — новый drag не должен бороться со старой animation.
7. **macOS spelling:** `Settings → Editor → System spell checking` → On; в обычном Markdown набрать явную опечатку на латинице/кириллице, дождаться debounce, проверить красную волнистую линию; исправление должно её убрать. В `just debug-dev` проверить `inkvault::spellcheck` request/result logs.
8. **Windows spelling:** повторить предыдущий сценарий на Windows 8+ с установленным соответствующим системным spelling provider; diagnostic log должен показать queued/applied result либо явную platform error, а не молча отсутствие decoration.
9. **Search new normal file:** создать новый `.md`, сразу после сохранения искать уникальную строку. В debug log сравнить `vault_markdown_files` и `indexed_documents`, затем `hits`.
10. **Search managed external mirror:** создать новый managed mirror и немедленно искать уникальный body text; `ExternalWorkspaceEntryCreated`/reconcile путь больше не должен оставлять его вне FTS. Если файл ещё физически дописывается, bounded read retry должен либо успешно проиндексировать его, либо вывести явный warning.
11. **Search startup:** открыть vault с большим количеством заметок и начать поиск сразу после `IndexFinished`; tail files должны быть reader-visible, а diagnostic count должен соответствовать committed index rows.

## Известные ограничения

- Downloadable ZIP не перераспространяет бинарные `.ttf` assets. Они не изменялись этой итерацией; target checkout должен сохранить локальные font payloads из baseline.
- Rust compile/fmt/clippy/test обязательно прогнать на целевом toolchain. Static audit не является доказательством type correctness GPUI API.
- macOS и Windows spellcheck adapters используют системные process bridges, чтобы не нарушать `unsafe_code = "forbid"`. Они работают off-UI-thread, но startup cost процесса на больших документах ещё нужно измерить на target hosts; при проблемах следующий шаг — persistent безопасный platform service, не перенос вызова на GPUI thread.
- Windows spellcheck требует Windows 8+ и зарегистрированный provider для выбранного BCP47 языка. Отсутствие provider теперь должно быть диагностируемой ошибкой, а не молчаливым empty result.
- Caret/minimap fixes зависят от target GPUI prepaint/input lifecycle; без native visual run нельзя честно объявить их окончательно verified.

## Что важно следующей итерации

- Сначала прогнать `just fmt-check && just test && just clippy && cargo build --workspace --locked` на macOS и, для Windows spellcheck, эквивалентный Windows gate.
- Сохранить `just debug-dev` лог сценария «создал файл → сразу поиск» с `vault_markdown_files/indexed_documents/hits`: новая telemetry должна быстро показать, остаётся ли проблема на reconcile, commit или query стороне.
- Если на macOS/Windows spellcheck видна системная ошибка bridge/provider, приложить diagnostic строки `inkvault::spellcheck`; если decoration не рисуется при ненулевом `misspellings`, тогда проблема уже локализована в GPUI decoration path.
- Для minimap приложить короткое описание click-vs-drag сценария и, если останется jerk, лог/видео движения — после Iteration 39 coordinate/lifecycle конфликт устранён, поэтому следующий spike можно будет направить именно на source-unit→pixel mapping, а не на pointer routing.
