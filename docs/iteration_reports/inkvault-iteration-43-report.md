# InkVault Iteration 43 — priority-aware Read Aloud recovery and seek buffer report

## Status

**PARTIAL**

Iteration 43 реализована поверх `inkvault-iteration-42-result.zip` как server-client baseline для
InkVault. `voxcpm2-tts-ru-iteration-11-result.zip` использовался только как reference текущей
server-side queue/cache/single-flight/disconnect семантики и не смешивался с репозиторием InkVault.
Targeted source/ABI guards проходят. Execution environment не содержит pinned Rust 1.98 toolchain
(`cargo`, `rustc`, `rustfmt`, `clippy`) и `just`, поэтому native compile/test/fmt/clippy gates нельзя
честно пометить passed. GPUI desktop/audio + live Vox listening gate также недоступен.

## Что сделано

- Перенесена retry-логика интерактивного Read Aloud из независимых synthesis helper threads в
  host-owned scheduler. Текущий chunk теперь имеет приоритет над speculative prefetch.
- Prefetch делает максимум две background-попытки. Дальнейшие попытки не крутятся в фоне: request
  становится foreground-only и продолжает retry только когда этот chunk реально нужен для playback.
- Во время retry текущего chunk scheduler отменяет in-flight будущие HTTP requests и requeue'ит их,
  чтобы на FIFO Vox server текущий retry не оказался за несколькими ненужными пока генерациями.
- Pause/resume/stop/seek control messages больше не теряются при кратковременном заполнении bounded
  prefetch mailbox: provider I/O остаётся вне scheduler thread, поэтому control delivery не ждёт
  GPU/network render.
- OpenAI-compatible HTTP transport получил cooperative cancellation: seek/stop/preemption убивает
  underlying `curl`, закрывая socket. Это позволяет Vox Iteration 11 снять disconnected waiter и,
  когда он последний, отменить orphaned GPU job.
- HTTP retry classification приведена к OpenAI client convention: connection failures и
  408/409/429/5xx retryable по умолчанию; `x-should-retry` имеет явный override; положительные
  numeric `retry-after-ms`/`Retry-After` до 120 s управляют backoff, больший server delay означает
  fail-fast для интерактивного request.
- Error-state Retry теперь повторяет **тот же текущий SpeechPlan segment** и generation, а не строит
  новый plan из текущего editor caret. Уже готовые future chunks не выбрасываются.
- `PreparedAudio` стал shared/RAII (`Arc` вокруг единственного private temp file), что позволило
  добавить generation-local session cache без дублирования audio bytes в memory.
- Session cache ограничен одновременно 24 prepared sections и 64 MiB, eviction — LRU. Stop/new
  generation освобождает cache; startup best-effort удаляет crash-leftover `audio-*` старше 48 h.
- Добавлена segmented seek/buffer timeline слева от playback buttons; controls сдвинуты вправо.
  Timeline показывает active/rendering/retrying/ready/cached/error sections и позволяет кликнуть для
  same-generation seek назад/вперёд. Для длинных notes UI агрегирует plan максимум в 120 buckets.
- WIT `inkvault:tts-provider@0.1.0` и OpenAI-compatible request schema не расширялись: custom
  server-side priority/job API не потребовался.
- Добавлены regression tests для current-priority backoff, foreground-only retry, cancellation при
  backward seek, future preemption/requeue, exact Error retry и bounded exact-identity session LRU.
- Добавлены ADR-0034, handbook §35.22, CHANGELOG и Iteration-43 source-audit guards.
- Maintenance pass этой же Iteration 43 устранил предупреждения `dead_code` без `#[allow]`: поля
  `Retrying.next_attempt/delay/foreground_only` теперь сохраняются в `BufferItemDebug` и видны в
  buffer diagnostics, а устаревшие `move_sentence` / `move_next_preserving_buffer` /
  `move_paragraph` удалены после проверки всех call sites. Навигация использует единый
  `seek_preserving_buffer`, поэтому duplicate state-transition logic больше не расходится.

Актуальная primary implementation OpenAI Python client была перепроверена 2026-09-14:
`https://github.com/openai/openai-python/blob/main/src/openai/_base_client.py`. На момент проверки она
использует retry для 408/409/429/5xx, obey `x-should-retry`, предпочитает `retry-after-ms`, затем
`Retry-After`, и не принимает server-directed delay больше двух минут.

## Изменённые / новые файлы

- `crates/app/src/plugins/tts_host.rs` → cancellable HTTP transport, OpenAI-style retry advice,
  shared playback temp files, bounded stale temp cleanup и host-level tests.
- `crates/app/src/plugins/read_aloud.rs` → scheduler-owned retry/backoff priority, non-droppable
  playback controls, future request preemption, same-generation seek/retry, bounded session LRU and tests;
  retry diagnostics now consume scheduler metadata and obsolete pre-Iteration-43 navigation helpers are removed.
- `crates/app/src/ui/window.rs` → exact Error retry, same-generation navigation, segmented
  seek/buffer timeline and new cache/retry visual states; buffer debug output shows retry attempt/backoff/scope.
- `docs/adr/0034-iteration-43-read-aloud-priority-retry-and-session-buffer.md` → архитектурное решение.
- `docs/adr/README.md` → ADR-0034 index entry.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → §35.22 invariants.
- `scripts/source-audit.sh` → Iteration-43 cancellation/retry/cache/timeline/ABI guards plus a guard that
  rejects reintroduction of the obsolete navigation helpers and requires retry metadata consumption.
- `CHANGELOG.md` → Iteration 43 entry.
- `docs/iteration_reports/inkvault-iteration-43-report.md` → этот отчёт.

## Важные архитектурные решения

1. **Не расширять TTS ABI/server contract.** Приоритет решается прекращением stale HTTP work и
   client scheduler ordering. Это остаётся совместимо с OpenAI-compatible `/v1/audio/speech`.
2. **Playback scheduler владеет retry timing.** Helper thread выполняет одну попытку и возвращает
   structured retryability; только scheduler знает, current это chunk или speculative future.
3. **Cancel означает закрыть transport, а не забыть receiver.** Для local Vox простое dropping
   mpsc receiver не освобождает server queue. Поэтому cancellation token доходит до curl process.
4. **Prefetch retry bounded.** Future chunk не может бесконечно отнимать server FIFO. После двух
   background attempts дальнейший retry ждёт перехода chunk в foreground.
5. **Client cache session-only и bounded.** Persisted cross-session render cache уже принадлежит
   server. InkVault держит только playback-ready временные файлы текущей generation: 24 / 64 MiB.
6. **Cache identity строгий.** Reuse требует той же generation/document revision/segment/text,
   backend/provider/origin, voice/model/speed/style; одинаковый segment number с другим render
   configuration не alias'ится.
7. **Seek — по speech sections, не fake timecode.** External OS audio player не даёт надёжный
   portable millisecond playhead. Timeline честно представляет SpeechPlan chunks/buckets.
8. **Prepared future work переживает current Error.** Уже завершённый render не выбрасывается;
   transient in-flight work отменяется, а cache остаётся доступен после Retry/seek.

## Checks

- `bash -n scripts/source-audit.sh` → **passed**.
- Warning-maintenance source guard: retry metadata is read by UI diagnostics; obsolete
  `move_sentence` / `move_next_preserving_buffer` / `move_paragraph` symbols are absent; replacement
  `seek_preserving_buffer` regression test is present → **passed**.
- Targeted Iteration-43 + affected Iteration-37 source guards (scheduler/cancellation/cache/timeline/ADR,
  non-droppable controls, panel occlusion, WIT identity, changed-line trailing whitespace) → **passed**.
- `cmp wit/tts-provider.wit sdk/wit/tts-provider.wit` → **passed**.
- `cmp wit/tts-provider.wit plugins/read-aloud/wit/tts-provider.wit` → **passed**.
- `INKVAULT_AUDIT_TIMING=0 timeout 120s bash scripts/source-audit.sh` → **failed (timeout)** →
  final full audit did not complete before the 120 s environment limit; it reached the historical
  Iteration-25 area without a new Iteration-43 failure. An earlier complete run of the same tree
  before the final control-mailbox hardening reported `PASS=626 FAIL=3`: two failures are inherited
  from the packaged Iteration-42 baseline (`fixtures/search-eval/corpus/русский/...` is stored there
  under literal `#U....` names), while the third was an Iteration-37 `-A160` context-window guard
  displaced by the new timeline. That guard was corrected to `-A220` and its exact invariant passes
  in the final targeted check. The baseline also omits one Inter italic font binary, causing an
  existing FileNotFound traceback inside the audit although its associated guard continues.
- `cargo fmt --all --check` / `just fmt-check` → **not-run** → `cargo`/`rustfmt`/`just` absent.
- `cargo test --workspace --locked` / `just test` → **not-run** → Rust toolchain absent.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` / `just clippy` →
  **not-run** → Rust toolchain absent. Поэтому именно compiler-level подтверждение отсутствия всех
  warnings в этой среде недоступно; показанные пользователем `dead_code` причины устранены структурно,
  а не подавлены атрибутами.
- `just check` → **not-run** → `just` and Rust toolchain absent.
- GPUI desktop + local Vox Iteration-11 listening/seek/cancellation matrix → **not-run** → no target
  desktop/audio/GPU model runtime in this environment.
- Final ZIP integrity/policy scan → **passed** → archive opens cleanly and contains no runtime/build caches, generated audio, `.env` or agent logs; inherited `docs/build/verification.md` is source documentation, not a build artifact.
- External report vs bundled `docs/iteration_reports/...` → **passed** → byte-identical.

## Точные команды build / run / manual verify

```bash
# InkVault repository gates on a machine with pinned Rust 1.98 toolchain
just bootstrap
cargo check -p inkvault-app --locked
just fmt-check
just test
just clippy
just audit-source
just check

# Run InkVault
just dev
```

Для Vox Iteration 11 в отдельном checkout:

```bash
just setup
just download
just test-fast
just serve-local
```

Manual verify:

1. В InkVault выбрать **Local OpenAI-compatible**, model `voxcpm2`, voice/style как обычно; запустить
   длинную заметку минимум на 20–30 chunks.
2. Под нагрузкой/временно недоступном server наблюдать текущий chunk: он должен переходить
   rendering → retrying и получать retry раньше lookahead. Future chunks после двух transient
   failures не должны продолжать бесконечный background retry.
3. Во время долгого future render нажать Back/кликнуть timeline назад. В server logs connection
   этого stale request должна закрыться; на Vox Iteration 11 последний waiter должен снять orphaned
   work, а shared request не должен отменяться, если у него остаётся другой waiter.
4. Довести current chunk до terminal Error и нажать розовую Retry. Должен повториться именно тот
   текст, который показан в player preview; перемещение editor caret в другое место не должно менять
   retry target.
5. После нескольких успешно сыгранных chunks кликнуть назад на зелёную/синюю timeline section.
   Если section ещё в 24-entry/64-MiB session cache, playback должен стартовать из prepared temp
   audio без нового `/v1/audio/speech` request. После LRU eviction повторный request допустим и
   должен воспользоваться persistent Vox disk cache.
6. Кликнуть далеко вперёд. Старое playback и уже ненужные in-flight HTTP requests должны отмениться;
   target section должен стать foreground, а его ближайший lookahead — queued после него.
7. Открыть note >120 chunks: timeline должна оставаться bounded (не более 120 visual cells),
   агрегируя contiguous sections; controls остаются справа, timeline занимает свободную ширину слева.
8. Нажать Stop/Close после большого session и проверить temp `inkvault-tts`: session files должны
   исчезнуть после drop; искусственно оставленный crash `audio-*` старше 48 h удаляется при следующем
   создании audio temp path.
9. Одновременно проверить Iteration-11 Vox diagnostics: повтор exact server request после завершения
   должен быть `X-Audio-Cache: HIT`; concurrent exact duplicates должны coalesce server-side. InkVault
   не зависит от этих diagnostic headers для корректности playback.

## Известные ограничения

- Native Rust compile/fmt/clippy/tests не выполнены в этой среде; это главная причина **PARTIAL**.
- Timeline умеет deterministic segment seek, но не intra-chunk millisecond seek: текущая portable
  playback abstraction запускает внешний OS player без надёжного playhead API.
- Cooperative cancellation реализована для HTTP provider path. Platform-native system TTS prepare
  на поддерживаемых OS пока не прерывается тем же token посередине render.
- Session cache намеренно не переживает Stop/new generation/app restart. Cross-session cache остаётся
  ответственностью Vox/server, чтобы не создавать второй persistent invalidation policy.
- Numeric `Retry-After` поддержан; HTTP-date вариант заголовка не парсится host'ом. Local Vox
  Iteration 11 использует `x-should-retry`/обычные статусы и от этого ограничения не зависит.
- ZIP artifact сохраняет существующую Iteration-42 packaging practice и не добавляет отсутствующие в
  baseline bundled font binaries; для native build используйте полный source checkout/assets.

## Что важно следующей итерации

- На target host прогнать pinned Rust/GPUI gates и live Vox Iteration-11 matrix, особенно Error →
  exact Retry, seek during render и server-side disconnect cancellation.
- Измерить server queue timestamps для current + two lookahead chunks. Если transport/thread start
  jitter реально меняет их arrival order, следующий узкий шаг — host admission acknowledgement или
  local-provider single-in-flight policy, а не custom Vox priority endpoint.
- Отдельно профилировать session cache на длинных (>500 chunk) notes: file count, 64-MiB cap,
  LRU hit rate и temp cleanup after Stop/crash.
- Если background **Render file** реально конкурирует с live playback на одном GPU, добавить общий
  host-owned admission gate, где interactive playback выше recording между recording chunks; не
  расширять provider ABI до появления измеренной необходимости.
