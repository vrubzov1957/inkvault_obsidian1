# InkVault — Iteration 35 report

**Date:** 2026-09-12  
**Status:** **PARTIAL**

Итерация выполнена от сохранённого `inkvault-iteration-34-result.zip` как от фактического baseline.
`obs34_perf1.md` использован только как target-host performance telemetry, а `obs34_tts-panel.png` —
как визуальный reference текущей Read Aloud панели. Альтернативные code snapshots не смешивались с
baseline. Единственное восстановление из родительского Iteration-33 архива —
`docs/build/verification.md`: Iteration-34 packaging-фильтр случайно выкинул этот source-document
вместе с generated `build/`, хотя `scripts/source-audit.sh` продолжал требовать его. Файл восстановлен
byte-for-byte; product code из Iteration-33 не переносился.

## Что сделано

1. **Target compile/runtime regressions Iteration 34.** Подключён GPUI
   `StatefulInteractiveElement`, поэтому `tooltip_show_delay` снова находится компилятором;
   `settings_button` теперь принимает dynamic `String`/`SharedString`; удалён неиспользуемый
   `schedule_git_changes_refresh`. Tree/Flat/Activity Rail больше не накладывают второй `.hover()` на
   тот же `Stateful<Div>`: insertion-line styling встроен в единственный hover closure. Это устраняет
   показанный GPUI panic `hover style already set`, не маскируя panic handler'ом.
2. **Performance: сначала честный профиль, не renderer rewrite.** `obs34_perf1.md` прямо показывает
   Cargo `dev` как `unoptimized + debuginfo`. При быстром scroll CPU держится около 88–90% и
   Workspace/Editor идут почти 1:1 по кадрам; при этом собственные InkVault scopes занимают лишь
   сотни миллисекунд за 4 s, а Tree materialize продолжается на каждом кадре. В Global Search даже
   при 7 видимых result rows остаются 51 Workspace + 51 Editor rebuild и 714 editor-row
   materializations. Это указывает на две разные причины, которые нельзя смешивать: сильное
   искажение opt-level-0 GPUI/text/layout кода и широкую cross-surface invalidation. Поэтому dev
   переведён на `opt-level=1`, dependencies на более сильную оптимизацию, а `just perf-dev` добавляет
   release-derived `profiling` profile с symbols. Архитектурный split Workspace/Search/Sidebar не
   делался до target A/B capture под оптимизированным профилем.
3. **Read Aloud seam observability.** Остаточный seam теперь измерим. Под тем же
   `INKVAULT_RENDER_TELEMETRY=1` worker пишет `[tts-telemetry]` для `segment-prepared`,
   `segment-finished`, `segment-start` и retry: render/audio duration, next-segment readiness,
   estimated PCM/WAV trailing silence, prepared age, host handoff и process-spawn time. Для MP3 tail
   остаётся `unknown`, потому что host не вводит decoder только ради диагностики. Provider audio пока
   **не обрезается**: telemetry сначала должна доказать стабильный tail, чтобы не съесть фонемы.
4. **Read Aloud network robustness.** Transient network/remote-provider failures получают до пяти
   host-owned attempts с bounded exponential backoff 250/500/1000/2000 ms; curl transport получил
   отдельный connect timeout плюс существующий overall timeout. Credential/policy/local playback
   ошибки остаются fail-fast.
5. **Read Aloud UI.** Rail-кнопка теперь открывает центральную floating launch palette вместо
   settings sidebar. Вверху palette есть provider selector, текстовые `Start`, `Stop`, `Render file`
   / `Cancel render`, и settings gear, который открывает прежнюю подробную левую панель. Из нижнего
   transport убраны Record/Stop icon buttons; там остаются playback navigation, play/pause/retry и
   Follow. Launch palette и sidebar используют тот же `ReadAloudState`/worker.
6. **Настраиваемый chunk target.** `ReadAloudSettings` получил persisted `chunk_target_chars`,
   schema поднята до 9. Значение нормализуется только через общий `SpeechChunkPolicy`; playback и
   file render оба вызывают один policy-aware speech planner. В подробной TTS панели добавлены −/+ с
   шагом 100 chars.
7. **Files/Activity Rail polish.** Default built-in rail order: Tree → Flat Files → Search → Git →
   Read Aloud → separator → Community Plugins; create-note убран только с rail и остаётся в Files
   toolbar. Toolbar Tree/Flat центрирован. Flat row после имени показывает muted immediate-parent
   folder (не во время rename), не отдавая ему больше 7 rem. File tooltip центрирован, имеет natural
   height и переносит длинное полное имя; показываются Created/Modified. Drag Flat/Tree и Activity
   Rail сохраняет text-colored insertion line; успешный file drag включает соответствующий Manual
   sort, как и раньше.
8. **Architecture/source integrity.** Решение зафиксировано в ADR-0026 и handbook §35.13. Новых
   Cargo dependencies и второго renderer/audio/filesystem authority не добавлено.

## Изменённые/новые файлы

| Путь | Что и зачем |
|---|---|
| `Cargo.toml` | `dev` opt-level 1, stronger dependency optimization и release-derived `profiling` profile. |
| `Justfile` | `perf-dev` для target A/B CPU/FPS telemetry. |
| `crates/core/src/session.rs` | Settings schema 9; persisted/clamped Read Aloud chunk target + regression test. |
| `crates/app/src/render_telemetry.rs` | Runtime profile marker и public gate для TTS diagnostics. |
| `crates/app/src/plugins/tts_host.rs` | 5-attempt bounded backoff, connect timeout, PCM/WAV trailing-silence estimator + tests. |
| `crates/app/src/plugins/read_aloud.rs` | Segment-boundary/process telemetry, prepared-age/tail metrics and recording diagnostics. |
| `crates/app/src/ui/window.rs` | GPUI compile/panic fixes; floating TTS launcher/settings split; shared chunk target UI; rail/files/tooltip/folder-label polish. |
| `scripts/source-audit.sh` | Iteration-35 guards; superseded TTS/hover guards updated to the new intentional UI contract. |
| `docs/build/verification.md` | Restored source verification document accidentally omitted by Iteration-34 archive filtering. |
| `docs/adr/0026-iteration-35-profiled-ui-and-read-aloud-boundary-observability.md` | Architecture decision for optimized profiling, single-hover GPUI rule and TTS seam diagnostics. |
| `docs/adr/README.md` | ADR-0026 index entry. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | §35.13 Iteration-35 amendment. |
| `CHANGELOG.md` | Iteration-35 summary. |
| `docs/iteration_reports/inkvault-iteration-35-report.md` | Этот отчёт. |

## Важные архитектурные решения

- Высокий CPU из supplied capture нельзя честно приписать minimap/cache: capture был unoptimized,
  а InkVault-owned stage totals значительно меньше process CPU. Первый correction — оптимизированный
  debug/reference profile и повторный capture; GPUI entity/invalidation migration только после него.
- Одновременно telemetry уже показывает cross-surface work: при search gestures продолжается
  Editor materialization. Это кандидат на следующий узкий spike, а не основание сразу дробить весь
  `WorkspaceWindow`.
- Один GPUI stateful element получает один hover style. Drag insertion feedback — условие внутри
  него, а не второй `.hover()`.
- Floating TTS launcher и подробный sidebar — две presentation surface одного host-owned playback
  state/worker, не два workflow.
- Chunk size настраивается через один `SpeechChunkPolicy`; background recording не получает частный
  chunker.
- TTS seam до доказательства считается составным: next-item readiness + host process handoff +
  platform process/audio startup + возможный audio tail. `/usr/bin/say` не даёт callback фактического
  audible onset, поэтому process spawn ≠ гарантированный sound start.
- Tail trimming пока diagnostic-only. Это сознательная защита от обрезания тихих окончаний речи.

## Checks

| Команда | Статус | Причина/результат |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid after Iteration-35 guard updates. |
| `TERM=dumb INKVAULT_AUDIT_TIMING=0 bash scripts/source-audit.sh` | **not-run-to-completion** | На этом container монолитный 569-guard sweep дважды упёрся в execution timeout; последний uninterrupted prefix дал `332 PASS / 0 FAIL`. Не выдан за passed. |
| Те же `scripts/source-audit.sh` guards, non-overlapping segments `1..694`, `695..874`, `875..930`, `931..968`, `969..1033`, `1034..EOF` | **passed** | Все **569 / 569** исходных guards выполнены; после superseded UI-guard corrections: **0 FAIL**. Сегменты используют тот же `check`/`gq` implementation из script. |
| `bash -n` по repository `*.sh` | **passed** | 5 shell scripts parse successfully. |
| TOML/JSON/YAML/SVG parse | **passed** | 15 TOML, 4 JSON, 5 YAML, 36 SVG parsed successfully. |
| Rust lexical/delimiter structural scan | **passed** | 147 `.rs` files: balanced delimiters/comments/strings/raw strings. Это supplementary check, не compiler. |
| `unzip -t inkvault-iteration-35-result.zip` + forbidden-path scan | **passed** | Final archive integrity verified; generated `target`/root-build/`dist`/`node_modules`/caches/`.git`/`.env`/logs отсутствуют. `docs/build/verification.md` сохранён как source documentation. |
| External report vs `docs/iteration_reports/...` byte comparison | **passed** | Standalone report and bundled report are identical. |
| Iteration-35 targeted source invariants | **passed** | Tooltip trait/type fixes, single-hover drag rule, exact default rail order, launcher/chunk/TTS telemetry/profile/ADR invariants verified. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` отсутствуют в execution host. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **not-run** | Rust toolchain отсутствует в execution host. |
| `cargo test --workspace --locked` | **not-run** | Rust toolchain отсутствует; новые Rust tests не выдаются за passed. |
| `cargo run -p inkvault-app --locked -- --diagnostics` | **not-run** | `cargo` отсутствует; именно эта target compile gate должна первой подтвердить reported GPUI errors. |
| macOS GPUI/TTS audio/network/performance smoke | **not-run** | Artifact host не macOS и не имеет target GUI/audio runtime. |

## Точные build/run/manual verify команды

На target macOS:

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
bash scripts/source-audit.sh
cargo run -p inkvault-app --locked -- --diagnostics /absolute/path/to/vault
just debug-dev /absolute/path/to/vault
just perf-dev /absolute/path/to/vault
```

Manual acceptance:

1. **Compile first.** `cargo run ... --diagnostics`: ошибки `tooltip_show_delay` и dynamic
   `settings_button` должны исчезнуть; warning `schedule_git_changes_refresh` тоже должен исчезнуть.
2. **Flat drag panic.** В Flat Files зажать файл, пройти threshold и отпустить над другой строкой:
   process не падает, только hovered target показывает верхнюю линию цвета текста, mode становится
   Manual и порядок сохраняется. Повторить Activity Rail reorder.
3. **File hover.** Подержать pointer >2 s над длинным именем: полный filename переносится, tooltip
   растёт по высоте, весь текст и Created/Modified центрированы.
4. **Rail/files layout.** На новом/default settings проверить Tree → Flat → Search → Git (если repo
   exact) → TTS → separator → Community Plugins; create-note отсутствует на rail, но есть в Files
   toolbar; toolbar controls центрированы; Flat parent-folder hint muted и исчезает во время rename.
5. **Read Aloud UI.** Rail TTS открывает floating center palette, а не sidebar. Provider control
   меняет provider; gear открывает detailed sidebar; Start/Stop/Render file находятся сверху справа;
   transport не содержит record/stop icons. Изменить chunk target, restart app и убедиться, что
   значение сохранилось и одинаково применяется playback/recording.
6. **TTS seam telemetry.** Под `just debug-dev`/`INKVAULT_RENDER_TELEMETRY=1` записать минимум 5–10
   соседних boundaries для System и plugin provider. Сопоставить `segment-finished.next_state`,
   `host_handoff_ms`, `spawn_ms`, `prepared_age_ms`, `tail_silence_ms` и retry lines. Если `next_state`
   `ready`, host handoff/spawn малы, а слышимый gap остаётся — следующий spike должен измерять
   platform audible startup / persistent player, а не снова увеличивать prefetch. Если PCM/WAV tail
   стабильно велик — тогда отдельно проектировать conservative tail trim с floor/guard samples.
7. **Performance A/B.** На одном и том же vault/window/scroll/search сценарии сначала `just debug-dev`,
   затем `just perf-dev`. Сравнить process CPU, workspace/editor fps, tree/flat/search row counts и
   owned stage totals. Только если `perf-dev` всё ещё показывает высокий CPU и cross-surface Editor
   rebuild при Search/Sidebar input, делать следующий узкий GPUI entity/invalidation spike.

## Известные ограничения

- Статус **PARTIAL**: изменённый Rust/GPUI код нельзя нативно скомпилировать/прогнать на этом host,
  потому что нет Rust 1.98 toolchain и macOS runtime.
- Полный `source-audit.sh` как один process слишком медленный для execution timeout этого container;
  весь набор guards пройден тем же script implementation в непересекающихся сегментах.
- Read Aloud пока не объявляется physically gapless. System backend и plugin playback всё ещё
  стартуют platform process на segment boundary; новая telemetry нужна именно для выбора между
  persistent/native queue и format-safe tail trimming.
- MP3 trailing silence не измеряется без decoder; новый dependency ради одной диагностики не добавлен.
- Dev/profile optimization ещё не измерена на пользовательском Mac. Нельзя обещать Obsidian-level
  CPU до A/B capture; текущий trace делает opt-level-0 comparison неравным.
- `docs/build/verification.md` — source documentation и намеренно должна оставаться в полном repo;
  при упаковке Iteration 35 generated root/build outputs исключаются без удаления этого source doc.

## Что важно следующей итерации

1. Прислать первый target `cargo run`/fmt/clippy/test результат — любые Rust/GPUI API/type ошибки
   исправить до новых feature changes.
2. Прислать одинаковый performance scenario из `just debug-dev` и `just perf-dev`. Если optimized
   profile всё ещё materialize'ит editor при isolated Search/Sidebar gestures, сделать узкий spike
   независимой GPUI invalidation boundary, а не новую cache hierarchy.
3. Прислать `[tts-telemetry]` вокруг нескольких слышимых пауз. По `next_state`, handoff/spawn и
   tail-silence станет понятно, нужен ли persistent system/plugin audio path, safe tail trim или
   исправление prefetch/network lane.
