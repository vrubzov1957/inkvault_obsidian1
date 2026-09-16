# InkVault — Iteration 44 report

**Status: PARTIAL**

Iteration 44 связывает Read Aloud с медленным локальным OpenAI-compatible TTS без лишних
параллельных render/retry и исправляет непрерывность playback при Pause и редактировании заметки.
Статус PARTIAL выбран только потому, что в execution environment отсутствуют Rust/cargo/just и
целевые macOS/Windows audio runtimes: source-level gates доступны, но native compile/test и реальное
долгое TTS-воспроизведение здесь запустить нельзя.

## Что сделано

- Добавлен сохраняемый **Request Mode**: `Auto`, `Sequential`, `Parallel`. В `Auto` bundled
  `loopback-openai` допускает только один synthesis in-flight; online/system providers сохраняют
  bounded parallel lookahead. `Sequential`/`Parallel` позволяют явно переопределить admission для
  другого провайдера.
- Для local OpenAI-compatible следующий request не стартует, пока предыдущий HTTP response не
  получен и не прошёл `prepare_audio`, то есть ещё не стал готовым playable buffer item.
- Admission mode исключён из exact waveform/session-cache identity: переключение режима не создаёт
  лишних копий одного аудио в LRU. Существующий session prepared-audio LRU (24 items / 64 MiB)
  сохранён.
- Bundled local OpenAI-compatible wall timeout увеличен с 180 секунд до 30 минут. Host/SDK разрешают
  30 минут для HTTP, но сохраняют прежний 180-секундный safety ceiling для WebSocket. Curl-connect
  timeout остаётся коротким, Stop/seek по-прежнему cooperatively отменяют HTTP process.
- Pause теперь владеет не только platform player, но и **логической границей чанка**: worker не
  публикует terminal `Finished` во время pause, а UI откладывает уже пришедший race-event до Resume.
  Внутренний chunk index не перескакивает вперёд при клике Pause.
- Для Windows prepared-audio playback добавлен маленький host-owned control file, который PowerShell
  WPF player читает во время воспроизведения; Pause/Resume теперь реально управляют MediaPlayer, а не
  являются no-op. Unix process signalling остаётся прежним.
- Изменение озвучиваемой заметки больше не молча сбрасывает Read Aloud. Playback приостанавливается и
  показывает выбор: **Update & Continue** (перестроить plan по новой revision с source-anchor текущего
  чанка), **Keep Old Text** (продолжить immutable старый plan) или **Stop**.
- Settings schema поднята 11 → 12; старые settings благодаря `#[serde(default)]` получают
  `request_mode = Auto`. Исторические source-audit guards обновлены на текущую schema 12.
- Центральный README полностью переписан на русском как GitHub-facing описание InkVault: назначение,
  архитектура, Rust/GPUI/WASM стек, staged Obsidian compatibility, Read Aloud/Vox, запуск,
  development/release pipeline, security boundaries и contribution principles.
- Архитектурное решение зафиксировано ADR-0035 и amendment 35.23 implementation handbook; changelog
  поднят до Iteration 44. WIT ABI `inkvault:tts-provider@0.1.0` не менялся.

## Изменённые / новые файлы

- `CHANGELOG.md` → запись Iteration 44.
- `README.md` → новый русскоязычный GitHub-facing README.
- `crates/core/src/session.rs` → `TtsRequestMode`, persisted setting, schema 12 и serde/default tests.
- `crates/app/src/plugins/read_aloud.rs` → provider-aware synthesis admission, pause terminal-event
  deferral, Windows prepared-audio pause hooks и regression tests.
- `crates/app/src/plugins/tts_host.rs` → cancellable HTTP остаётся process-owned; Windows prepared-audio
  Pause/Resume через private control file.
- `crates/app/src/ui/window.rs` → Request Mode setting, document-edit continuity prompt и три explicit
  actions; revision change больше не делает silent stop.
- `crates/plugin-runtime/src/lib.rs` → transport-specific timeout ceilings: HTTP 30 min, WebSocket 180 s.
- `sdk/rust/inkvault-plugin-sdk/src/tts.rs` → author-side HTTP/WebSocket timeout validation и test.
- `plugins/read-aloud/src/lib.rs` → local OpenAI-compatible timeout 30 min.
- `plugins/read-aloud/README.md` → актуальный timeout/admission contract.
- `scripts/source-audit.sh` → Iteration 44 invariants + settings-schema guards.
- `docs/adr/0035-iteration-44-provider-aware-read-aloud-and-edit-continuity.md` → ADR Iteration 44.
- `docs/adr/README.md` → индекс ADR-0035.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → amendment 35.23.
- `docs/iteration_reports/inkvault-iteration-44-report.md` → этот отчёт.

## Важные архитектурные решения

1. **Admission policy принадлежит host scheduler.** Provider guest продолжает возвращать declarative
   transport plan и не управляет глобальной очередью. Поэтому WIT ABI не расширяется ради локального
   GPU.
2. **`Auto` serializes только bundled local profile по stable provider id `loopback-openai`.** Это
   минимальная совместимая политика без эвристик по URL/секретам. Для third-party local provider есть
   explicit `Sequential`.
3. **Sequential означает “до playable preparation”, а не “до HTTP headers”.** Active synthesis slot
   освобождается только после download + `prepare_audio`, поэтому следующий render не обгоняет ещё не
   загруженный/неподготовленный предыдущий чанк.
4. **Concurrency не входит в audio identity.** Текст/voice/model/style/speed/backend формируют render
   identity; scheduler mode меняет только порядок запуска, поэтому LRU не фрагментируется.
5. **Timeout расширен только там, где cancellation контролируема.** HTTP curl можно завершить при
   Stop/seek и ему разрешено 30 минут; WebSocket остаётся на 180 s до появления симметричного
   cancellable ownership.
6. **Pause блокирует logical completion и новое admission.** Даже race с уже завершившимся player
   не должен менять текущий chunk до Resume; уже запущенный HTTP может завершиться в prepared cache,
   но новый speculative synthesis во время Pause не стартует.
7. **Редактирование — explicit user choice.** Старая speech projection immutable; “Update & Continue”
   строит новый revision-bound plan с source anchor, “Keep Old Text” осознанно принимает stale plan.

## Checks

- `bash -n scripts/source-audit.sh` → **passed** → shell syntax корректен.
- `cmp wit/tts-provider.wit sdk/wit/tts-provider.wit && cmp wit/tts-provider.wit plugins/read-aloud/wit/tts-provider.wit`
  → **passed** → три WIT-копии byte-identical, ABI не дрейфовал.
- `INKVAULT_AUDIT_TIMING=0 bash scripts/source-audit.sh` → **failed** → 633 passed, 2 failed. Оба
  failure наследуются из `obs_v43.zip`: baseline даёт 628 passed, 2 failed с теми же guards
  (`Iteration 28 search fixture uses real Unicode paths...` и `Iteration 41 search modes use bounded
  occurrence results and repaired Unicode fixtures`). В supplied archive соответствующие fixture paths
  сохранены как literal `#U0440...`, тогда как audit ожидает реальные Unicode-имена; unrelated search
  fixtures в TTS-итерации не переписывались.
- `just fmt-check` → **not-run** → executable `just` отсутствует в execution environment.
- `cargo fmt --all --check` → **not-run** → `cargo`/`rustfmt` отсутствуют.
- `just clippy` / `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
  → **not-run** → Rust toolchain отсутствует.
- `just test` / `cargo test --workspace --locked` → **not-run** → Rust toolchain отсутствует.
- `just --justfile plugins/read-aloud/Justfile test` → **not-run** → `just`/pinned Rust toolchain
  отсутствуют.
- Реальное local VoxCPM2 long-render, Windows WPF pause и target UI interaction → **not-run** → нет
  соответствующих platform/audio/GPU runtimes в этой среде.
- Final result ZIP integrity/policy scan → **passed** → `zipfile.testzip()` не нашёл corruption;
  430 packaged files, обязательный iteration report присутствует, запрещённые build/cache dirs, `.env`,
  credentials, bytecode и `*.log` в архив не попали.

## Точные команды build / run / manual verify

```bash
# Полный репозиторный gate на подготовленной машине
just bootstrap
just check

# Read Aloud WASM provider + SDK
just --justfile plugins/read-aloud/Justfile setup
just --justfile plugins/read-aloud/Justfile test
just --justfile plugins/read-aloud/Justfile build

# Запуск InkVault
just dev
```

Ручная проверка связки с Vox:

```text
1. Settings → Plugins: установить/включить bundled Read Aloud provider.
2. Settings → Read Aloud: выбрать Local OpenAI-compatible / model=voxcpm2 / Request Mode=Auto.
3. Запустить Vox на http://127.0.0.1:8000 и озвучить документ минимум из 3 provider chunks.
4. По логам Vox убедиться: второй POST /v1/audio/speech появляется только после того, как первый
   response полностью вернулся и InkVault подготовил playable audio; одновременно local render один.
5. Во время длинного чанка нажать Pause: audible playback останавливается, current chunk/index не
   меняется. Нажать Resume: тот же чанк продолжается/завершается и только затем index увеличивается.
6. Во время TTS отредактировать текущую заметку: должен появиться prompt. Проверить отдельно
   Update & Continue, Keep Old Text и Stop.
7. Для remote Edge/OpenAI/Gemini в Request Mode=Auto убедиться, что bounded parallel lookahead остался;
   для любого нестандартного local provider выбрать Sequential вручную.
```

## Известные ограничения

- `Auto` узнаёт локальный bundled profile по id `loopback-openai`; сторонний локальный provider с иным
  id нужно перевести в `Sequential` вручную.
- Native Rust compile/fmt/clippy/test не подтверждены в этой среде из-за отсутствующего toolchain;
  поэтому статус отчёта PARTIAL даже при успешном source audit.
- Windows WPF control-file Pause/Resume требует ручной проверки на Windows; в Linux sandbox этот path
  не выполняется.
- `Update & Continue` использует source-offset начала текущего segment как best-effort anchor. Если edit
  вставляет/удаляет большой объём текста строго перед текущим segment, семантическая позиция может
  сместиться; diff-/syntax-aware anchor оставлен следующей итерации.
- 30 минут — safety wall, а не обещание latency. После него HTTP transport всё равно завершится ошибкой
  и scheduler retry policy может примениться согласно retry classification.
- Fresh external API verification не выполнялась: web search отключён в execution environment. В этой
  итерации публичный OpenAI/WIT protocol не расширялся; изменены host admission/timeout semantics.

## Что важно следующей итерации

- Прогнать `just check` и standalone Read Aloud plugin tests на машине с pinned Rust toolchain.
- На Windows проверить WPF Pause/Resume/Stop и отсутствие orphan `.ctl` файлов после normal/kill/error.
- На старой целевой GPU записать trace минимум 10 последовательных local chunks: HTTP start/end,
  playable-prepared timestamp, Vox queue/generation headers и убедиться в отсутствии overlapping POST.
- Провести matrix редактирования во время Preparing/Playing/Paused и нескольких последовательных
  revisions, особенно source-anchor около удалённого текущего абзаца.
- Если появятся другие trusted local OpenAI-compatible profiles, заменить id-check на явную
  provider capability/metadata только через отдельное совместимое ADR, а не URL-эвристику.
