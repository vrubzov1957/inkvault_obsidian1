# InkVault — Bootstrap Iteration Report v2

**Дата:** 2026-09-03  
**Input:** `boot-fix2.md` — второй реальный Apple Silicon macOS compiler pass  
**Architecture authority:** `inkvault-implementation-foundation-handbook-v1.md`  
**Corrected source tree:** `inkvault-bootstrap-v1.2`  
**Status:** все diagnostics из `boot-fix2.md` имеют source-level correction; свежий Rust compiler rerun в текущем artifact sandbox невозможен; строгие handbook Gates 0–5 ещё не закрыты.

---

## 1. Короткий вывод

`boot-fix2.md` полезен тем, что подтверждает прогресс предыдущей итерации: `inkvault-core` и `inkvault-search-index` уже доходят до успешной компиляции, а failures теперь локализованы в `inkvault-app`/GPUI integration layer.

В этой итерации исправлены все 17 compiler diagnostics и warning, перечисленные в `boot-fix2.md`, без изменения foundation pins и без смены архитектуры.

Исправления:

1. app-facing vault operations/reconcile теперь re-export'ятся через `inkvault_core::vault`;
2. theme colors больше не вызывают non-const `gpui::rgba()` в `const` context;
3. функции, возвращающие interactive `.id(...)` GPUI elements, имеют корректный concrete type `Stateful<Div>`;
4. Quick Open делает scroll container stateful до `overflow_y_scroll()`;
5. `render_editor` всегда возвращает обычный `Div` wrapper, независимо от conflict state;
6. unused `AppContext` удалён, чтобы не ломать `clippy -D warnings`;
7. второй реальный macOS compiler log включён в repo как evidence;
8. добавлен `scripts/source-audit.sh` и `just audit-source` для source/package hygiene.

**Но:** этот sandbox не содержит `cargo`/`rustc`, поэтому исправленный app **не называется compile-passed**, пока команда не будет заново запущена на вашей Mac-машине.

---

## 2. Разбор `boot-fix2.md`

### 2.1. `E0432`: `create_folder`, `create_note`, `full_reconcile`

**Root cause:** функции уже существовали в `vault::operations` и `vault::reconcile`, но public boundary `vault/mod.rs` их не re-export'ил. App импортировал API, который архитектурно должен быть публичным, но физически не был экспортирован.

**Fix:**

```rust
pub use operations::{create_folder, create_note, move_to, move_to_trash, rename};
pub use reconcile::full_reconcile;
```

Это сохраняет handbook boundary: app обращается к `core::vault`, а не лезет во внутренние modules.

### 2.2. `E0015`: `gpui::rgba(...)` в constants

**Root cause:** у `gpui 0.2.2` `rgba(hex)` — обычная function, не `const fn`, поэтому её нельзя вызывать в `pub const BG_ROOT: Rgba = ...`.

**Fix:** theme module содержит локальный `const fn rgba(hex: u32) -> Rgba`, который напрямую собирает публичные `Rgba { r, g, b, a }` fields. Визуальные значения не изменены.

### 2.3. `E0308`: `Div` vs `Stateful<Div>`

**Root cause:** в GPUI 0.2.2 `.id(...)` превращает `Div` в `Stateful<Div>`. Несколько helper functions объявляли return type `gpui::Div`, хотя фактически возвращали stateful interactive elements.

**Fix:**

- `render_tree(...) -> gpui::Stateful<gpui::Div>`;
- `rail_button(...) -> gpui::Stateful<gpui::Div>`;
- `action_button(...) -> gpui::Stateful<gpui::Div>`;
- `render_editor(...)` теперь всегда имеет внешний stateless `Div` wrapper и поэтому остаётся `-> gpui::Div`.

### 2.4. `E0599`: `overflow_y_scroll` на `Div`

**Root cause:** `overflow_y_scroll()` принадлежит stateful interactive element path. Quick Open вызывал его до `.id(...)`.

**Fix:**

```rust
let mut results = div()
    .id("quick-open-results")
    .max_h(px(480.0))
    .overflow_y_scroll();
```

Остальные scroll containers уже имели `.id(...)` до scroll method.

### 2.5. warning / clippy failure: unused `AppContext`

**Root cause:** import больше не использовался.

**Fix:** удалён из `window.rs` imports. Это важно, потому что handbook gate использует `cargo clippy ... -D warnings`.

---

## 3. Что дополнительно перепроверено после fixes

### Source audit — PASSED

Команда:

```bash
./scripts/source-audit.sh
```

Результат текущего artifact sandbox:

```text
PASS=15
FAIL=0
```

Проверяется, среди прочего:

- нет generated `target/`;
- нет nested `.git`;
- нет TODO/FIXME/unimplemented macros в Rust source;
- vault re-exports исправлены;
- invalid const `gpui::rgba(...)` pattern отсутствует;
- GPUI Stateful return types исправлены;
- Quick Open scroll container stateful;
- unused `AppContext` убран;
- `boot-fix2` compiler evidence включён в repo.

Это **не compiler test**.

### Manifest/config parse — PASSED

В sandbox успешно распарсены:

- root `Cargo.toml`;
- все три crate `Cargo.toml`;
- `about.toml`;
- `packager.json`.

### Archive/source hygiene — PASSED

- `target/` отсутствует;
- generated `*.sqlite`, `*-wal`, `*-shm` отсутствуют;
- `.git/` в deliverable отсутствует.

### Native Rust verification — NOT RUN

В текущем sandbox отсутствуют:

```text
rustc
cargo
rustup
just
cargo-deny
cargo-packager
```

Network DNS для `static.rust-lang.org` также недоступен. Поэтому здесь не выполнялись и не считаются passed:

```bash
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build --workspace --release --locked
cargo run -p inkvault-app --locked
```

---

## 4. Handbook static audit

Статический audit repo против handbook дал:

```text
PASS = 38
FAIL = 1
OPEN = 6
```

### PASS — ключевые foundation pieces уже есть

- три-crate layout: `app`, `core`, `search-index`;
- Rust `1.98.0` pin;
- exact foundation dependency pins;
- GPUI только в app;
- Floem editor API только в `editor_adapter`;
- tree-sitter isolated внутри `core::markdown`;
- rusqlite isolated внутри `search-index`;
- `.inkvault/vault.json` существует как non-authoritative metadata;
- SQLite derived state хранится вне vault;
- expected-base fingerprint + atomic save;
- native watcher + 2 s PollWatcher fallback;
- SQLite writer/search worker split + `InterruptHandle`;
- literal-safe FTS query builder;
- CI/release workflow files и macOS release checklist присутствуют.

### FAIL — `Cargo.lock` отсутствует в artifact copy

Это единственный structural FAIL.

Ваш реальный Mac checkout, где выполняется `cargo run`, скорее всего уже имеет resolver-generated `Cargo.lock` (Cargo создаёт его при resolution), но этот file не был передан обратно в sandbox. Я не создаю фиктивный lockfile вручную.

**Для вашего текущего checkout:** сохраните настоящий `Cargo.lock` и переносите поверх него source из v1.2.  
**Для чистого checkout из ZIP:** один раз выполните `cargo generate-lockfile`, затем `cargo tree -d`, `cargo deny check`, tests/build и commit'ните реальный lockfile.

---

## 5. Готов ли базовый рабочий bootstrap MVP

Есть два разных уровня ответа.

### 5.1. Практический runnable vertical slice

По source сейчас уже существует полный минимальный loop:

1. launcher / выбор папки;
2. создание `.inkvault/vault.json`;
3. scan vault и file tree;
4. открытие Markdown note;
5. edit/cursor/selection basic path;
6. 500 ms autosave;
7. expected-base conflict protection;
8. native watcher/reconcile + PollWatcher fallback;
9. Nucleo Quick Open;
10. background SQLite FTS indexing/search;
11. tabs/session/status/conflict UI.

`boot-fix2` подтверждает, что core/search уже компилируются на вашей машине, а app дошёл до конкретных GPUI type/API mismatches, исправленных в v1.2.

**Verdict:** после свежего успешного `cargo run` + `just clippy` + `just test` эту ветку можно считать **базовым runnable bootstrap vertical slice** для дальнейшего ручного product smoke.

Сейчас этот verdict условный, потому что fresh compiler run после v1.2 fixes ещё отсутствует.

### 5.2. Строгий handbook-defined bootstrap complete

**Нет, ещё не готов.** Handbook явно требует Gates 0–5 до обычной feature iteration.

Открытые обязательные pieces:

#### Gate 0 — dependency truth: BLOCKED ON RERUN

Нужно получить fresh green:

- `Cargo.lock` committed;
- metadata/tree/deny;
- clippy/tests;
- release build;
- CI compile matrix.

#### Gate 1 — native editor/input feasibility: OPEN

Текущий editor принимает printable `KeyDownEvent` и clipboard commands, но ещё не реализует GPUI `EntityInputHandler` / `ElementInputHandler`.

Нужно до foundation-complete:

- marked/composition text;
- Japanese IME;
- UTF-16 selection path;
- candidate bounds;
- composition undo grouping;
- real macOS IME smoke.

#### Gate 2 — MarkdownTree-driven live preview: PARTIAL

`MarkdownWorker`/`MarkdownTree`/`DisplayMap` code существует, но live app render пока строит `DisplayMap` непосредственно из source string. Syntax revision result не является authority в UI state flow.

#### Gate 3 — large-note viewport: OPEN

Editor render пока материализует все visual blocks. Handbook требует GPUI variable-height `List` + visible/overscan work для 5 MiB / 100k lines.

Это главный performance blocker перед заявлением основного продукта "не лагает на больших заметках".

#### Gate 4 — data safety: PARTIAL

Сильная часть уже есть:

- atomic replacement;
- expected-base fingerprint;
- conflict state;
- save-in-flight revision handling;
- tab-close flush;
- symlink refusal.

Открыто:

- whole-window/app quit durable flush;
- open-document external rename/delete transitions;
- real filesystem race suite rerun.

#### Gate 5 — vault/search loop: PARTIAL

Architecture/code есть, но acceptance evidence отсутствует:

- generated 20k vault run;
- watcher storm/overflow run;
- Quick Open p95;
- FTS warm p95;
- corrupt DB rebuild smoke on target Mac.

#### Gate 6 — product shell: PARTIAL

Для final MVP ещё нужны:

- real local inline image paint;
- rename/move/trash UI wiring;
- rendered link/wikilink navigation;
- settings controls;
- live-preview wiring после Gate 2.

Gate 6 не мешает текущему compiler bring-up, но мешает называть продукт финальным MVP.

---

## 6. Что запускать на вашей Mac-машине сейчас

Рекомендованный порядок для текущего checkout с настоящим `Cargo.lock`:

```bash
cd /Users/user/Dev/inkvault_obsidian1

# Перенести/распаковать source v1.2 поверх checkout, но сохранить настоящий Cargo.lock.

test -f Cargo.lock
./scripts/source-audit.sh
cargo fmt --all --check
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo run -p inkvault-app --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build --workspace --release --locked
```

Если `cargo run` выдаёт новый compiler layer — прислать **полный output от первой ошибки до конца**, не только последний error.

После green build сделать ручной smoke на disposable vault:

1. открыть vault через picker;
2. проверить `.inkvault/vault.json` и отсутствие `.inkvault` в tree;
3. открыть `.md`, напечатать ASCII/Cyrillic, дождаться autosave;
4. изменить dirty note внешним editor — InkVault не должен silent-overwrite;
5. Cmd+P Quick Open;
6. Cmd+Shift+F full-text search во время indexing;
7. создать файл снаружи и проверить reconcile;
8. закрыть/reopen и проверить tabs/session.

Не использовать ценные заметки до прохождения data-safety smoke.

---

## 7. Файлы/evidence в исправленном repo

Добавлено/обновлено:

```text
CHANGELOG.md
README.md
Justfile
scripts/source-audit.sh
crates/core/src/vault/mod.rs
crates/app/src/ui/shell.rs
crates/app/src/ui/window.rs
docs/build/verification.md
docs/build/evidence/boot-fix2-macos-2026-09-03.md
docs/build/evidence/source-audit-v1.2.log
docs/build/evidence/handbook-static-audit-v1.2.log
docs/build/evidence/verification-v1.2.log
```

Foundation dependency versions **не менялись**.

---

## 8. Следующий правильный engineering milestone

Не добавлять новую product feature до результата следующего compiler run.

Если v1.2 app compile/build green, следующий foundation milestone по handbook — **Gate 1: настоящий GPUI input/IME bridge**, затем Gate 2/3. Именно они проверяют основную тезу InkVault: native low-latency editor, а не просто красивый file tree вокруг Markdown.

---

## 9. Deliverable packaging verification

Final archive:

```text
inkvault-bootstrap-v1.2-fixed.zip
SHA-256: 5279fde143b4f798c05ec3a38c0f14c76369db1aca622b5940946b856098a7a0
Entries: 182
```

`unzip -t` result:

```text
No errors detected in compressed data of inkvault-bootstrap-v1.2-fixed.zip.
```

Archive scan found no `target/`, nested `.git/`, `__pycache__/`, generated SQLite/WAL/SHM files, or `.DS_Store` entries.

Native Rust compile/test status remains **NOT RUN after v1.2 corrections** in this sandbox for the toolchain reasons documented above. The next authoritative evidence must come from the macOS commands in section 6.
