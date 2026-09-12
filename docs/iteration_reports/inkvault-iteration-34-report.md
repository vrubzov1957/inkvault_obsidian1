# InkVault — Iteration 34 report

**Date:** 2026-09-12  
**Status:** **PARTIAL**

Итерация выполнена от `obs_v33(2).zip` как от единственного основного baseline. `obs33_perf1(1).md`
использован как диагностическая телеметрия; screenshot — только как визуальный reference. Другие
архивы/patch-срезы не применялись. При распаковке baseline были восстановлены реальные Unicode-имена
fixture `fixtures/search-eval/corpus/русский/...`: исходный ZIP содержит именно их, а escaped
`#U....` имена были артефактом первоначального extraction, не изменением продукта.

## Что сделано

1. **Диагностика renderer/performance.** Из предоставленного capture видно, что при 91–100% CPU
   собственные измеренные стадии InkVault занимают лишь десятки/сотни миллисекунд на 4-секундный
   интервал; на поздних интервалах cache misses уже 0, но CPU остаётся 93–100%. Поэтому
   неподтверждённая перепись editor/minimap hot path не делалась. Телеметрия расширена: tree/flat,
   Global Search и Spotlight получили build/row stages и scroll-distance counters; editor scroll
   distance теперь реально записывается; source/projection volume переведён из ошибочного
   per-frame accumulator в interval gauge; вывод stage расширен с top-8 до top-16.
2. **Read Aloud seam.** Удалена детерминированная задержка до 20 ms между завершением процесса
   текущего чанка и стартом уже подготовленного следующего. Worker poll теперь 2 ms во время
   playback, 5 ms при synthesis-only и 20 ms только в idle. Подготовка plugin audio по-прежнему
   выполняется до boundary. Отдельный platform process startup (`/usr/bin/say`/player) не объявляется
   физически gapless без target-аудиозамера.
3. **Flat Files.** В Activity Rail добавлен отдельный one-level Files mode. Он показывает
   поддерживаемые файлы без папок, использует тот же `VaultTreeSnapshot`, имеет собственную
   сортировку и собственный Manual order. Tree hierarchy не меняется.
4. **Sort / timestamps / follow / drag feedback.** Кнопка sort в Tree/Flat открывает меню Name
   A-Z/Z-A, Modified newest/oldest, Created newest/oldest, Manual. В vault model добавлено optional
   filesystem creation time. После 2 s hover показывается полный relative path, Created и Modified.
   Опция Follow active file раскрывает родителей в Tree и reveal'ит активный файл в текущем Files
   view. Manual drag файлов и reorder Activity Rail рисуют text-colored insertion line.
5. **Source Control.** Для exact-vault Git repo (`GitRepoState::Ready`) добавлена rail-панель всех
   porcelain-v2 изменений: refresh, stage/unstage, commit staged, commit all, commit одной строки.
   Individual detected rename коммитится path-limited сразу с old+new path, не поглощая unrelated
   staged work. Auto-commit добавлен в оба Settings surface: default Off, интервалы 15/30/60/120/360
   минут; автоматический `CommitAll` предварительно stage'ит только пути из текущего Git status.
6. **Architecture/persistence.** App settings schema поднята до 8; vault metadata schema — до 3.
   Independent flat manual order остаётся non-authoritative `.inkvault/vault.json` state. Решение
   зафиксировано в ADR-0025 и handbook §35.12. Новых зависимостей не добавлено.

## Изменённые/новые файлы

| Путь | Что и зачем |
|---|---|
| `crates/core/src/session.rs` | Settings schema 8; Git auto-commit preference; created sort modes; independent flat sort + follow-active session state и tests. |
| `crates/core/src/vault/model.rs` | Optional creation timestamp в nodes/observations. |
| `crates/core/src/vault/scan.rs` | Чтение `metadata.created()` при scan. |
| `crates/core/src/vault/reconcile.rs` | Creation timestamp участвует в reconcile/change observations. |
| `crates/core/src/vault/metadata.rs` | Metadata schema 3 и independent `manual_flat_file_order`. |
| `crates/core/tests/link_resolution.rs` | Constructors обновлены под `created`. |
| `crates/app/src/models/vault_model.rs` | Flat Files sort загружается/сохраняется независимо от Tree. |
| `crates/app/src/ui/file_tree.rs` | Flat projection, created sorting, independent Manual ordering и regression tests. |
| `crates/app/src/ui/window.rs` | Flat Files/UI sort menu/follow/tooltip/drag line; Git panel + auto-commit settings/timer; telemetry wiring. |
| `crates/app/src/git/worker.rs` | Serialized refresh/stage/commit requests и workspace change results. |
| `crates/app/src/git/command.rs` | Porcelain-v2 status parser, stage/unstage, commit staged/all/change, rename-safe individual commit и tests. |
| `crates/app/src/git/mod.rs` | Экспорт Git change model. |
| `crates/app/src/models/git_state.rs` | Change-list generations/loading/refresh и auto-commit deadline state. |
| `crates/app/src/plugins/read_aloud.rs` | Active playback/synthesis poll intervals, seam regression test. |
| `crates/app/src/render_telemetry.rs` | New sidebar/search stages/counters, workload gauges, wider report stage set. |
| `scripts/source-audit.sh` | Schema guard обновлён и добавлены Iteration-34 invariants. |
| `docs/adr/0025-iteration-34-sidebar-files-git-and-playback-seams.md` | Architecture decision Iteration 34. |
| `docs/adr/README.md` | ADR-0025 зарегистрирован. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | §35.12 с границами flat/Git/TTS/telemetry. |
| `CHANGELOG.md` | Iteration-34 summary. |
| `docs/iteration_reports/inkvault-iteration-34-report.md` | Этот отчёт. |

## Важные архитектурные решения

- Flat Files — projection существующего vault tree, а не новая filesystem authority.
- Creation time — optional observed OS metadata; `Unknown` корректен и не подменяется mtime.
- Git panel/automation работают только в exact vault repo и через существующий single Git worker.
- Auto-commit default Off; scope операции выводится из Git status, а не из собственного scan.
- TTS не получает второй audio engine/dependency: устранена доказанная worker-side boundary wait;
  остаточный platform startup — отдельный измеряемый риск.
- При текущей telemetry renderer rewrite отложен: высокая CPU стоимость находится вне уже
  измеренных InkVault scopes, поэтому следующая оптимизация должна следовать новому capture/
  Instruments, а не предположению о minimap/cache.

## Checks

| Команда | Статус | Причина/результат |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid. |
| `TERM=dumb bash scripts/source-audit.sh` | **passed** | `560 PASS / 0 FAIL`. |
| `bash -n` по repository `*.sh` | **passed** | 5 shell scripts parse successfully. |
| TOML/JSON/YAML/SVG structural scan | **passed** | 15 TOML, 4 JSON, 5 YAML и 36 SVG parsed successfully. |
| Git CLI scoped-commit smoke | **passed** | Stage/unstage, porcelain status, detected rename path-limited commit и all-reported-path flow verified with Git 2.47.3. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` отсутствуют в execution host. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **not-run** | Rust toolchain отсутствует в execution host. |
| `cargo test --workspace --locked` | **not-run** | Rust toolchain отсутствует; новые Rust tests не выдаются за passed. |
| macOS GPUI/TTS performance/audio smoke | **not-run** | Host не macOS и не имеет target GUI/audio runtime. |

## Точные build/run/manual verify команды

На target macOS с Rust 1.98.0:

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
bash scripts/source-audit.sh
cargo run -p inkvault-app --locked -- --diagnostics /absolute/path/to/vault
INKVAULT_RENDER_TELEMETRY=1 just debug-dev /absolute/path/to/vault
```

Manual acceptance:

1. Быстро scroll длинной заметки с line numbers + minimap + Read Aloud panel; capture telemetry должен
   показывать `editor_scroll_px`, current source/projection gauges и до 16 stage rows.
2. В Global Search и Spotlight с ~20 rows медленно/быстро scroll; сравнить process CPU с
   `search.global_*`/`spotlight.*`, row counts и scroll distance; затем подтвердить dominant work в
   Instruments, если CPU остаётся вне InkVault scopes.
3. Включить system voice и несколько минут слушать boundary между соседними chunks; измерить
   остаточный silence. Worker-owned 20 ms gap исчезнуть должен; если gap остаётся, профилировать
   process spawn/platform voice startup, не возвращая искусственные sleeps.
4. Проверить Tree ↔ Flat переключение, независимые sort modes, Created/Modified menu, Manual drag,
   2-second tooltip, Follow active file и insertion lines.
5. В exact Git repo создать tracked modification + untracked + rename: stage/unstage, commit one,
   commit staged/all; unrelated staged change не должен попасть в individual commit.
6. Включить Automatic Git commits, дождаться выбранного интервала, проверить commit только
   Git-reported changed paths; выключить — timer должен сброситься.

## Известные ограничения

- Статус **PARTIAL** обусловлен отсутствием Rust 1.98 toolchain и macOS target runtime: изменённый
  Rust/GPUI код не был нативно скомпилирован/прогнан на этом host.
- Физически gapless TTS не заявляется: worker-side 20 ms задержка устранена, но `/usr/bin/say` и
  per-chunk player startup могут добавлять platform latency; это проверяется только target audio trace.
- Создание файла не поддерживается всеми filesystem/platform комбинациями; UI показывает `Unknown`.
- Performance root cause пока локализован только отрицательно: cache/minimap/app-owned stages из
  capture не объясняют 90–100% CPU. Новый capture должен показать, относится ли остаток к GPUI
  layout/composition/invalidation или к ещё неохваченному host path.

## Что важно следующей итерации

1. Первым делом прогнать fmt/clippy/test/check на target Rust 1.98 и исправить любые GPUI API/type
   ошибки до новых функций.
2. Повторить `obs33_perf1` сценарии с расширенной telemetry и Instruments; оптимизировать только
   доминирующий измеренный участок.
3. Если system TTS всё ещё имеет слышимый seam после 2 ms poll, сделать узкий macOS spike
   persistent/native speech/audio queue вместо увеличения prefetch или скрытых sleeps.
4. После target smoke уточнить UX Source Control: commit message input/history — отдельная функция,
   не должна смешиваться с correctness этой итерации.
