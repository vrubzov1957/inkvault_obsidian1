# InkVault Iteration 42 — Read Aloud / VoxCPM continuity report

## Status

**PARTIAL**

Iteration 42 реализована поверх `obs_v41.zip` как единственного baseline. Source/ABI guards для
нового scope проходят, но execution environment не содержит Rust 1.98 toolchain (`cargo`, `rustfmt`,
`clippy`) и `just`, поэтому native compile/test/fmt gates нельзя честно пометить passed. Полный
`scripts/source-audit.sh` был запущен, но не завершился в 120-second sandbox timeout; до остановки он
печатал PASS для пройденных guards. Target desktop/audio listening также не выполнялся.

## Что сделано

- Read Aloud sidebar получил **READING STYLE** selector для provider'ов с `supports_style`.
  Presets: Narrator (default), Neutral, Calm, Expressive, Provider default; неизвестные сохранённые
  строки остаются Custom.
- `ReadAloudSettings.style` остаётся существующим `tts-provider@0.1.0` полем: WIT ABI не менялся.
  Settings schema поднята 10 → 11; legacy empty style мигрирует в Narrator.
- Смена style во время активной генерации сначала останавливает session, чтобы уже prefetched audio
  со старой instruction не смешивалось с новым режимом чтения.
- OpenAI-compatible plugin preparation передаёт style как стандартный `instructions`.
- Для line endings перед отправкой TTS: trailing spaces/tabs обозначают hard line break, а non-empty
  строка перед blank line — paragraph break. Если у такой строки нет `. ! ? … : ;`, добавляется
  точка. Обычные single newlines без trailing whitespace не переписываются.
- Только для `loopback-openai` + model `voxcpm2` добавляются локальные extensions:
  `language="ru"` при уверенном Cyrillic dominance и deterministic non-zero `seed`.
- Continuity seed зависит от model/voice/style/language и намеренно не зависит от chunk text, поэтому
  отдельные HTTP requests одного Read Aloud configuration используют один stochastic anchor.
- Public OpenAI и loopback Kokoro/Qwen/Higgs/local-tts не получают `language`/`seed` extensions.
- Обновлены plugin docs, ADR-0033, implementation handbook §35.21, CHANGELOG и source-audit guards.

## Изменённые / новые файлы

- `crates/core/src/session.rs` → schema 11, narrator default/migration, style presets + tests.
- `crates/app/src/ui/window.rs` → Reading Style control и safe active-session style transition.
- `plugins/read-aloud/src/lib.rs` → OpenAI text-boundary preparation, Vox-only language/seed
  extensions, deterministic continuity seed и regression tests.
- `plugins/read-aloud/README.md` → documented presets, punctuation preparation and Vox-specific
  request behavior.
- `docs/adr/0033-iteration-42-read-aloud-instruction-and-voxcpm-continuity.md` → architecture decision.
- `docs/adr/README.md` → ADR-0033 index entry.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → §35.21 invariants.
- `scripts/source-audit.sh` → current settings schema updated to 11 + iteration 42 ABI/provider guards.
- `CHANGELOG.md` → Iteration 42 entry.
- `docs/iteration_reports/inkvault-iteration-42-report.md` → этот отчёт.

## Важные архитектурные решения

1. **Не расширять WIT.** Требуемый instruction уже представлен `style`; UI и adapter должны
   использовать существующий контракт, а не создавать `tts-provider@0.2` ради одного preset field.
2. **Host остаётся владельцем SpeechPlan.** Continuity решается одинаковыми voice-shaping settings и
   seed на отдельных provider requests; plugin не получает authority над документом/очередью.
3. **Vox extensions строго scoped.** Нестандартные `language`/`seed` разрешены только exact model
   `voxcpm2` на local loopback origin. Public OpenAI и другие локальные engines остаются schema-safe.
4. **Language inference консервативен.** Автоматически выводится только русский при сильном Cyrillic
   dominance; Latin не приравнивается к English, чтобы не портить французский/немецкий/и т.п.
5. **Пунктуация добавляется только на explicit boundaries.** Это не общий Markdown rewrite и не
   меняет canonical note/source; преобразование существует только в provider request preparation.

Для server-side Vox control механизма проверена актуальная primary документация OpenBMB VoxCPM2,
где style control задаётся parenthesized prefix в synthesis text:
`https://github.com/OpenBMB/VoxCPM/blob/main/README.md` (проверено 2026-09-14).

## Checks

- `bash -n scripts/source-audit.sh` + targeted Iteration-42 source/ABI guards (`grep` + `cmp` canonical
  WIT copies) → **passed**.
- `cmp wit/tts-provider.wit sdk/wit/tts-provider.wit` → **passed**.
- `cmp wit/tts-provider.wit plugins/read-aloud/wit/tts-provider.wit` → **passed**.
- `bash scripts/source-audit.sh` → **failed** → sandbox timeout after 120 s before audit completion;
  guards reached before timeout reported PASS. An existing audit command also emits
  `body: command not found` from a pre-existing backtick-in-shell-pattern check; Iteration 42 did not
  introduce that guard.
- `cargo fmt --all` → **not-run** → `cargo`/Rust toolchain absent.
- `cargo fmt --manifest-path plugins/read-aloud/Cargo.toml --all` → **not-run** → `cargo` absent.
- `just fmt-check` → **not-run** → `just` absent.
- `just test-core` → **not-run** → `just`/Rust toolchain absent.
- `just check` → **not-run** → `just`/Rust toolchain absent.
- `just --justfile plugins/read-aloud/Justfile test` → **not-run** → `just`/Rust 1.98 toolchain absent.
- Desktop Read Aloud manual/listening matrix → **not-run** → no target GPUI desktop/audio runtime in
  this environment.
- Final result ZIP integrity/policy scan → **passed** → archive readable; generated build/cache/log/secret/font payloads отсутствуют. `docs/build` сохранён как source documentation.
- External standalone report vs bundled `docs/iteration_reports/...` → **passed** → byte-identical.

## Точные команды build / run / manual verify

```bash
# Repository gates on a machine with the pinned Rust 1.98 toolchain
just bootstrap
just fmt-check
just test-core
just check

# Standalone WASM TTS provider
just --justfile plugins/read-aloud/Justfile test
just --justfile plugins/read-aloud/Justfile build

# App
just dev
```

Manual verify with the Iteration-10 Vox server on `127.0.0.1:8000`:

1. Install/rebuild the bundled Read Aloud provider; select **Local OpenAI-compatible**, model
   `voxcpm2`, voice `chernyak`.
2. In Read Aloud sidebar confirm **READING STYLE = Narrator** on migrated/default settings.
3. Read a Russian note long enough to produce several InkVault chunks, especially around `#`
   headings, blank-line paragraphs and Markdown hard breaks (`two trailing spaces`). Listen for
   stable volume/emotion and native Russian pronunciation across boundaries.
4. Cycle Narrator → Calm → Expressive; confirm an active session stops rather than playing old
   prefetched style after the change, then restart and hear the selected delivery.
5. Capture the local `/v1/audio/speech` bodies (or server debug logs): all Vox chunks in the same
   configuration should carry the same non-zero `seed`, `instructions`, and inferred `language=ru`.
6. Switch local model to `kokoro` (or another non-Vox profile) and verify requests contain no
   `language`/`seed` extension. Public OpenAI likewise must receive only its standard fields.
7. Verify text preparation examples: `строка  \nследующая` sends `строка.\nследующая`; `абзац\n\n...`
   sends `абзац.\n\n...`; already punctuated `строка!\n\n` is unchanged.

## Известные ограничения

- Rust compile/clippy/fmt/plugin tests are not verified in this environment; this is the primary
  reason for `PARTIAL`.
- Stable seed mitigates model stochastic drift but cannot guarantee seamless prosody by itself.
- Russian auto-detection is intentionally narrow. Mixed-language passages rely primarily on the
  instruction to preserve source language; a future explicit language UI must be designed without
  forcing one language over genuinely multilingual text.
- Style selector cycles presets rather than exposing a free-form editor in this iteration; existing
  custom persisted style values are retained and labelled Custom.
- Downloadable ZIP не содержит bundled font binaries (`*.ttf`, `*.otf`, `*.woff*`) в соответствии с существующей artifact-delivery практикой проекта; рабочая baseline-копия их не меняет. Для native build восстановите font assets из исходного `obs_v41.zip`.

## Что важно следующей итерации

- Run the pinned Rust/native gates and desktop manual matrix on macOS/Windows target hosts.
- Perform a real long-note listening A/B against iteration 41 with Vox iteration 10, recording where
  any residual emotion/accent drift happens relative to InkVault/provider chunk boundaries.
- Only if fixed seed + repeated instruction still leaves material seams, measure whether continuity
  requires a versioned streaming/session provider contract; do not move that authority into WASM
  without evidence.
