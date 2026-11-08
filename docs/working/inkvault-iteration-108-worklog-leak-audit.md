# InkVault: разбор роста памяти до 947 МБ

Дата: 2026-11-08
Бинарь: `/Applications/InkVault.app/Contents/MacOS/inkvault`, `0.1.0-106 (20261031.094851)`
Процесс: PID 1240, uptime 3 д 05:00, macOS 27.2 arm64
Сырые данные: `~/inkvault-mem-20261108-180537/` (и `~/inkvault-mem-20261108-180204/`)
Зонд: `tools/mem-probe/inkvault-mem-probe.sh`

---

## 1. Короткий вывод

Рост памяти — **не одна утечка, а два независимых механизма**, и оба подтверждены
измерениями, а не рассуждением.

1. **Бесконечная переиндексация поиска (P0, двигатель роста).** Health-аудит индекса
   сравнивает `mtime_ns`, записанный в базу, с реальным mtime файла. Индекс пишет **0**
   (путь починки) или **`SystemTime::now()`** (обычный путь индексации) — оба значения
   никогда не совпадут с mtime файла. Поэтому **все 550 заметок навсегда «outdated»**,
   аудит каждые 180 мс запускается заново, заново читает и перезаписывает все 550 заметок,
   и так трое суток. За 2026-11-08 — **889 циклов**, в активные часы до **395 в час**
   (один цикл каждые ~9 с).
2. **ObjC-объекты, созданные без autorelease pool (P0, чистая утечка).** Весь macOS-спеллчек
   идёт на голом `std::thread`, а `autoreleasepool` в рабочем пространстве **нет ни одного**.
   Каждый проход оставляет `NSString`/`NSArray`/XPC-клиенты навсегда:
   **1 122 651** `NSTaggedPointerStringCStringContainer`, **19 503** XPC-клиента
   `NSXPCSpellServerClientContext`, **4 162** недренированных `@autoreleasepool`.

Плюс два «хронических» источника, которые сами по себе не растут безгранично, но
удерживают сотни мегабайт: кэш снимка словаря поиска (пересобирается на каждое изменение
индекса) и кэши редактора, ключ которых содержит `revision`.

Что **не** является утечкой (проверено, см. §7): кэш инлайн-картинок, `TokenCache`,
git-история, дескрипторы, потоки, undo-стек (ropey клонируется структурно).

---

## 2. Измеренная картина

### 2.1 Где живёт память

`footprint -p 1240`:

```
Footprint: 947 MB   phys_footprint_peak: 1042 MB
  Dirty      Reclaimable   Regions   Category
 745 MB          0 B         265     Malloc Small
  95 MB          0 B          10     Malloc Large
  48 MB          0 B          13     IOSurface
  38 MB          0 B          65     IOAccelerator (graphics)
5.3 MB          0 B          21     Malloc Metadata
 1.4 MB          0 B          76     Stack
```

`vmmap -summary`:

```
Malloc Small        947.3M VSIZE   2.5M resident   737.8M DIRTY   320 regions
Malloc Large         95.8M VSIZE    0K resident     94.8M DIRTY    10 regions
IOSurface            48.2M          48.1M resident
IOAccelerator        59.1M          38.0M resident
```

**Ключевой факт: RSS процесса — 29–54 МБ, а footprint — 947 МБ.** 737 МБ грязных страниц
лежат сжатыми в компрессоре, потому что к ним давно не обращались. Поэтому «Activity Monitor
показывает 900 МБ, а `ps` — 50 МБ»: обе цифры верны, и смотреть надо на footprint.
GPU-часть (IOSurface + IOAccelerator ≈ 86 МБ) — не источник проблемы.

### 2.2 Что именно нааллоцировано

`heap -s 1240` — **10 238 104 живых узла, 801 619 144 байта**. Гистограмма по размерам:

| размер | блоков | сумма | доля байт |
|---:|---:|---:|---:|
| **32 Б** | **9 272 369** | **283.0 МБ** | **37.0 %** |
| 928 КБ (950 272 Б) | 256 | 232.0 МБ | 30.3 % |
| 48 Б | 513 404 | 23.5 МБ | 3.1 % |
| 4 КБ | 4 318 | 16.9 МБ | 2.2 % |
| 80 Б | 140 728 | 10.7 МБ | 1.4 % |
| 384 Б | 28 330 | 10.4 МБ | 1.4 % |

Два класса дают 67 % всей кучи: **9.27 млн блоков по 32 байта** и **256 блоков по ~950 КБ**.

### 2.3 ObjC-сторона

Топ таблицы классов `heap`:

| COUNT | BYTES | CLASS |
|---:|---:|---|
| 1 122 651 | 35.9 МБ | `NSTaggedPointerStringCStringContainer` |
| 4 162 | 17.0 МБ | `@autoreleasepool content` |
| 347 122 | 16.7 МБ | `NSMutableArray` |
| 1 083 | 1.66 МБ | `CVDisplayLink` |
| **19 550** | 1.56 МБ | `__NSXPCInterfaceProxy_NSXPCSpellServer` |
| **19 503** | 936 КБ | `NSXPCSpellServerClientContext` |
| 19 550 | 1.56 МБ | `dispatch_semaphore_t` |
| 98 702 | 8.4 МБ | `CFData` |
| 148 190 | 6.1 МБ | `CFString` |

Три строки, стоящие рядом — прокси XPC, контекст клиента и семафор с почти одинаковым
счётчиком (~19.5 тыс.) — это подпись одного XPC-клиента спеллчекера на один вызов
`checkSpellingOfString`/`guessesForWordRange`, который никогда не освобождается.
`NSTaggedPointerStringCStringContainer` — это буфер, который CoreFoundation создаёт при
`UTF8String`/`getCString:` у tagged-pointer строки; 1.12 млн таких буферов означает
1.12 млн строк, ушедших в никуда.

### 2.4 Рост управляется активностью, а не временем

За 5 минут наблюдения в простое: 10 237 845 → 10 238 104 узла (+259). Память **не течёт
сама по себе в простое** — она набирается, пока приложение используется. Это важно: искать
надо «что происходит на действие/на цикл», а не «что тикает по таймеру».

---

## 3. Проблема P0-1: health-аудит индекса не может сойтись никогда

### Симптом

`~/Library/Application Support/io.inkvault.InkVault/logs/inkvault.log.2026-11-08`:
**889 строк, и все — одно сообщение**:

```
WARN search index health remains degraded remaining_missing=0 remaining_outdated=550 remaining_stale=0 failed=0
```

Распределение по часам: 09 → 115, 10 → 112, 11 → 72, 12 → **395**, 13 → 119, 14 → 36.
То есть в активные часы цикл идёт каждые ~9 секунд. В простое — раз в 15 минут
(01:51, 04:29, 04:44, 04:59 … 15:14). Трое суток без единого «здорового» прохода.

Один поток съел **114:34 user + 24:25 sys CPU** за трое суток.

### Причина: два независимых писателя пишут заведомо неверный mtime

Аудит сравнивает пару `(mtime_ns, size_bytes)` индексной строки с парой из дерева vault:

```rust
// crates/search-index/src/writer.rs:219
let mut outdated_paths = expected
    .iter()
    .filter_map(|(path, expected_meta)| {
        files.get(path).filter(|indexed_meta| *indexed_meta != expected_meta).map(|_| path.clone())
    })
```

Ожидаемое значение берётся из `VaultNode::modified` — реального mtime файла:

```rust
// crates/app/src/ui/window/mod.rs:5178
let mtime_ns = node.modified
    .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
    .map_or(0, |duration| duration.as_nanos().min(i64::MAX as u128) as i64);
```

А пишут в индекс два места, и оба пишут не то:

**Писатель 1 — обычная индексация: текущее время вместо mtime файла**

```rust
// crates/app/src/ui/window/lifecycle_helpers.rs:328
mtime_ns: SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default()
    .as_nanos()
    .min(i64::MAX as u128) as i64,
```

**Писатель 2 — починка: ноль, потому что storage не отдаёт mtime**

```rust
// crates/core/src/document/file_io.rs:66  — load_note_from_storage
Ok(LoadedTextFile {
    decoded,
    fingerprint,
    raw_len: object.bytes.len() as u64,
    modified: None,          // <-- жёстко None
    storage_version: object.version,
})
```

`None` → `map_or(0, …)` → `mtime_ns = 0`. Проверено на живой базе: **все 550 строк
`files` имеют `mtime_ns = 0`**, при том что на диске у них нормальные mtime
(например `notes20261020/ obs.md`: в базе `0`, на диске `1792391424000000000`).

### Почему это не останавливается

```rust
// crates/app/src/ui/window/mod.rs:3785 — вызывается на каждый тик окна
changed |= self.maybe_reconcile_index_health();
```

`maybe_reconcile_index_health` (mod.rs:5194): если `index_health_due` наступил —
запускает поток; поток делает `audit → repair(все outdated) → flush → audit` заново
(mod.rs:5227, 5317, 5392, 5399) и присылает `IndexHealthFinished`. Обработчик
(mod.rs:4498) видит `remaining_outdated > 0`, пишет WARN и **снова ставит
`index_health_due = now + 180 ms`** (mod.rs:4453). Через 180 мс тик запускает новый проход.
Замкн: починка пишет `mtime_ns = 0`, аудит ожидает реальный mtime, поэтому «outdated»
всегда 550, и цикл не может завершиться по построению.

Комментарий в коде («Do not spin on permanently unreadable notes», mod.rs:4499) описывает
защиту, которой нет: защита от спина существует только для `error`, а не для
`remaining_outdated > 0`.

### Последствия, которые видно снаружи

* `index.sqlite` — **212 688 896 Б (202.8 МиБ)** при 56.8 МиБ исходного Markdown и
  32.8 МиБ содержимого в самом индексе. `-wal` — **32 185 472 Б** и не чекпойнтится.
* Постоянные `DELETE`+`INSERT` в FTS5 по всем 550 документам: чанк-херня в файле,
  рост базы, износ SSD.
* Постоянные `IndexChanged` → сброс `last_dispatched_query` (mod.rs:4516) → перезапуск
  поиска → и каждое изменение `data_version` пересобирает снимок словаря (§5).
* 2.3 часа CPU за трое суток на ровном месте.

### Что чинить

1. `load_note_from_storage` (file_io.rs:50) должен возвращать реальный mtime.
   У `StorageObject` нет поля времени — либо добавить его в `VaultStorage::read`, либо
   в починке брать mtime из дерева vault (он уже посчитан в `expected_search_index_files`).
2. `index_document` (lifecycle_helpers.rs:313) не должен выдумывать `SystemTime::now()`:
   ему нужен mtime файла, а не момент индексации.
3. После этого — регрессионный тест: «после починки второй аудит возвращает пустой
   `outdated_paths`». Сейчас тест `writer.rs:344` проверяет пустой аудит только для
   документов, у которых `mtime_ns` в тесте совпадает с ожидаемым, поэтому баг не ловится.
4. Отдельно: ограничить число проходов починки (например, 3 подряд), чтобы даже при
   будущем расхождении метаданных приложение не крутило полную переиндексацию вечно.

---

## 4. Проблема P0-2: macOS-спеллчек без autorelease pool

### Код

```rust
// crates/app/src/spellcheck.rs:114
thread::Builder::new()
    .name("inkvault-spellcheck".into())
    .spawn(move || worker_loop(request_rx, result_tx))
```

Это обычный `std::thread`. Внутри — `run_worker` → `SpellcheckMemory::scan` →
`platform::spellcheck_scan` → `macos_spellcheck::scan` (macos_spellcheck.rs:51), который
дёргает `NSSpellChecker::sharedSpellChecker()`, `setLanguage`, `checkSpellingOfString…`,
`guessesForWordRange…`, `NSString::from_str`, `userPreferredLanguages`,
`availableLanguages`.

Поиск по всему рабочему пространству:

```
$ rg "autoreleasepool|autorelease_pool" crates/     →  0 совпадений
```

Ни одного `autoreleasepool`. У потока, созданного через `std::thread`, нет пула
автоосвобождения, поэтому каждый autoreleased объект, созданный этими вызовами
(`NSString`, `NSArray`, прокси XPC, семафор), **не освобождается никогда** — он остаётся
в пуле потока до его смерти, а поток живёт всё время работы приложения.

### Доказательство из `heap`

* `1 122 651 × NSTaggedPointerStringCStringContainer` (35.9 МБ) — буферы строк.
* `19 503 × NSXPCSpellServerClientContext` + `19 550 × __NSXPCInterfaceProxy_NSXPCSpellServer`
  + `19 550 × dispatch_semaphore_t` — по одному XPC-клиенту на вызов, ни один не закрыт.
* `4 162 × @autoreleasepool content` (по 4096 Б) — пулы, созданные и недренированные.

19 503 вызова за трое суток ≈ один проход спеллчека каждые 13 секунд — ровно то, что даёт
`maybe_dispatch_spellcheck` при активном наборе.

### Что чинить

Обернуть каждый проход в пул:

```rust
fn scan(text: &str) -> Result<SpellcheckScan, String> {
    objc2::rc::autoreleasepool(|_| scan_inner(text))
}
```

Пул нужно ставить **в самом низу**, на границе FFI (`macos_spellcheck::scan`), а не в
воркере: тогда любой будущий вызов AppKit с этого потока окажется внутри пула.
Дополнительно стоит проверить остальные места, где код с фонового потока трогает AppKit
(шрифтовой каталог, `NSWorkspace` в `platform/macos.rs`).

Замечание по инвариантам проекта: `unsafe_code` разрешён в этом модуле ADR-0043/ADR-0115,
`autoreleasepool` — безопасная обёртка `objc2`, новых `unsafe` не добавляет.

---

## 5. Проблема P1: `CorrectionSnapshot` — три копии словаря и пересборка на каждое изменение индекса

`crates/search-index/src/correction.rs:29`:

```rust
pub struct CorrectionSnapshot {
    terms: Vec<CorrectionTerm>,          // 1-я копия каждой строки-термина
    exact: HashMap<String, usize>,       // 2-я копия каждой строки (term.text.clone())
    deletes: HashMap<String, Vec<usize>>,// до 750 000 ключей, каждый String + Vec
    stats: CorrectionBuildStats,
}
```

`build_with_limits` (correction.rs:58) клонирует каждый термин в `exact`, а затем строит
`deletes` до `MAX_DELETE_KEYS = 750_000` ключей, у каждого — свой `String` и свой
`Vec<usize>` (postings до `MAX_POSTINGS = 2_000_000`).

Сколько это на реальных данных: словарь этого vault — **122 517 различных терминов**
(3–32 символа; 70 334 с `docfreq ≥ 2`), измерено по `notes_fts_content`. То есть один
снимок — это порядка 122 тыс. `String` в `terms`, столько же в `exact` и до 750 тыс.
ключей в `deletes`: **десятки мегабайт и сотни тысяч мелких аллокаций на один снимок**.

Пересобирается он так:

```rust
// crates/search-index/src/reader.rs:150
if let Ok(version) = database.data_version()
    && version != observed_data_version
{
    observed_data_version = version;
    let _ = refresh_tx.try_send(());
}
```

То есть **на любое изменение индекса**, а индекс меняется 889 раз в день (§3). Пока
снимок не заменён, живы два (старый `Arc` + новый), а `snapshot_tx` — неограниченный
`std::sync::mpsc::channel` (reader.rs:99), и потребитель дренирует его только на приходе
запроса (reader.rs:125).

Это не 737 МБ, но это постоянный «шторм» из сотен тысяч мелких аллокаций в темпе
переиндексации, и он объясняет часть 32-байтового класса.

### Что чинить

* `exact` не нужен: индекс можно хранить в самом `terms` (`terms` отсортирован по тексту,
  `binary_search_by` даёт тот же ответ без второй копии строк).
* `deletes` строить лениво, только когда пользователь реально набирает запрос в поиске,
  и ограничить не 750 тыс. ключей, а разумным бюджетом памяти (например 16 МБ).
* Пересборку — по таймеру/по требованию, а не на каждое `data_version`; и уж точно не
  одновременно с бесконечной переиндексацией из §3.

---

## 6. Проблема P1: кэши редактора держат данные по `revision`

```rust
// crates/app/src/ui/window/mod.rs:1748
struct EditorPreparedBlockKey {
    document_id: DocumentId,
    revision: Revision,          // <-- ревизия в ключе
    projection_generation: u64,
    block_index: usize,
    theme_generation: u64,
}
```

Лимиты (mod.rs:467–472):

| кэш | лимит |
|---|---:|
| `EditorPreparedBlockCache` | 2048 |
| `EditorShapedLineCache` | 1024 |
| `EditorNumberShapeCache` | 8192 |
| `EditorTableMetricsCache` | 256 |

Ключ с `revision` означает, что записи **прошлых ревизий** остаются в кэше до вытеснения
по LRU. На большом документе (в этом vault есть заметки 1.9 МБ и 1.2 МБ) 2048 prepared
блоков от десятков ревизий — это удержанные раскладки и тексты, которые уже никогда не
понадобятся. `EditorNumberShapeCache` на 8192 записи — самый подозрительный: номера строк
меняются вместе с ревизией, а `value` в ключе — просто `usize`.

### Что чинить

* При смене ревизии чистить записи прошлых ревизий того же документа (не обязательно
  целиком — достаточно `retain` по `document_id`).
* `EditorNumberShapeKey` не должен зависеть от ревизии: номер строки шейпится один раз на
  типографику, а не на правку.
* Проверить, что `typography_generation` и `theme_generation` действительно растут только
  при смене шрифта/темы — иначе каждый кадр создаёт новый «поколение» и кэш не попадает.

---

## 7. Проверено и утечкой не является

Чтобы отчёт не превратился в список подозрений, вот что закрыто измерением или чтением кода:

| кандидат | вердикт |
|---|---|
| Кэш инлайн-картинок | Ограничен 128 МБ (`inline_image.rs:22`), вытесненные изображения дренируются каждый кадр (`mod.rs:27069`). В vault всего 20 картинок / 7 МБ. |
| Undo/redo стек | `undo: Vec<(Rope, Cursor)>`, лимит 256 (`editor_adapter.rs:1149`). `ropey 1.6.1` держит `root: Arc<Node>` и детей как `Arc<Node>`, клон — структурное разделение, а не копия документа. 256 записей не дают 256 копий. |
| `TokenCache` (спеллинг) | Настоящий LRU с вытеснением (`core/src/spelling/cache.rs:72`). |
| `SpellcheckMemory` | Хранит ответ только по одному документу (`spellcheck.rs:176`). |
| `git history_cache` | Чистится (`models/git_state.rs:128`). |
| Файловые дескрипторы | 64 на процессе за трое суток — утечки нет. |
| Потоки | 41, стабильно; стек 77 МБ виртуальных, 1.3 МБ реальных. |
| GPU | IOSurface 48 МБ + IOAccelerator 38 МБ — нормальная величина, не растёт. |
| `ViewportScene` | `clear()` вызывается на кадр (`editor_viewport_paint.rs:35`). |

---

## 8. Что осталось неатрибутированным

Два класса из §2.2 пока не привязаны к строке кода. Это не «неизвестно что», а
«известно сколько, неизвестно откуда»:

1. **9 272 369 блоков по 32 байта (283 МБ).** 32-байтовая аллокация в Rust — это обычно
   `String` длиной 17–24 байта, `Arc<T>` с 16-байтовым телом или маленький `Vec`.
   Кандидаты: строки терминов `CorrectionSnapshot` (§5), `SharedString`/`Arc<str>` в
   gpui-дереве, `String` в результатах поиска.
2. **256 блоков по ~950 272 Б (232 МБ).** Ровно 256 и ровно один размер — это подпись
   кэша с 256 слотами, а не потока документов. Единственный кэш с лимитом 256 —
   `EDITOR_TABLE_METRICS_CACHE_LIMIT` (mod.rs:472), но его записи крошечные, так что
   совпадение, скорее всего, случайное.

Ограничение метода: `lldb` к процессу не пристёгивается — бандл подписан adhoc с
hardened runtime и без `get-task-allow`, поэтому прочитать содержимое блоков нельзя
(`vmmap`/`heap`/`footprint` работают только потому, что они подписаны Apple и имеют
приватные entitlements на task port).

### Как добить за один прогон

Нужен запуск под `MallocStackLogging` — тогда `heap` назовёт типы, а `malloc_history` даст
точный стек аллокации для конкретного адреса:

```bash
# 1. Запустить приложение с логированием стеков аллокаций
MallocStackLogging=1 open -n /Applications/InkVault.app

# 2. Погонять 5–10 минут: открыть большую заметку, поскроллить, попечатать,
#    открыть поиск, вызвать контекстное меню на слове с ошибкой.

# 3. Снять профиль
PID=$(pgrep -f "InkVault.app/Contents/MacOS/inkvault" | head -1)
heap "$PID" -s | head -40                 # типы не-объектов станут известны
heap "$PID" -addresses=32 | head -200     # адреса 32-байтовых блоков
malloc_history "$PID" <адрес>             # стек, который их создал
```

Если воспроизведение не даст 32-байтового класса в том же объёме — значит он копится
только на «долгой» дистанции, и тогда нужен прогон на копии vault в течение суток.

---

## 9. Порядок работ

| # | Задача | Эффект | Риск |
|---|---|---|---|
| 1 | mtime: `load_note_from_storage` + `index_document` (§3) | Убирает 889 переиндексаций/день, 2.3 ч CPU, рост `index.sqlite` | Низкий, локально |
| 2 | `autoreleasepool` в `macos_spellcheck::scan` (§4) | Убирает 1.12 млн строк и 19.5 тыс. XPC-клиентов | Низкий |
| 3 | Ограничить число проходов починки (§3.4) | Гарантия от повторения | Низкий |
| 4 | `CorrectionSnapshot`: убрать `exact`, ленивые `deletes` (§5) | Сотни тысяч аллокаций на снимок | Средний, трогает поиск |
| 5 | Кэши редактора: чистка по ревизии (§6) | Удержание на больших заметках | Средний |
| 6 | Прогон под `MallocStackLogging` (§8) | Атрибуция 283 МБ + 232 МБ | — |

После правок — четыре гейта проекта (audit, clippy `-D warnings`, `fmt --check`,
`cargo test`), плюс новый тест на «второй аудит пуст» и тест, что `load_note_from_storage`
возвращает `Some(modified)`.

---

## 10. Приложение: как воспроизвести измерения

```bash
# лёгкая половина: PID, RSS-профиль, потоки, дескрипторы, размеры хранилища
./tools/mem-probe/inkvault-mem-probe.sh --samples 12 --interval 5

# глубокая половина (нужен root): footprint, vmmap, heap, sample
sudo ./tools/mem-probe/inkvault-mem-probe.sh --deep-only

# без 5-минутного сэмплирования
sudo ./tools/mem-probe/inkvault-mem-probe.sh --deep-only --no-samples
```

Всё складывается в `~/inkvault-mem-<timestamp>/` и упаковывается в `.tar.gz`.
Скрипт только читает: не сигналит процессу, не перезапускает его, не трогает vault.

Полезные проверки вручную:

```bash
# размер индекса против размера vault
ls -l ~/Library/Caches/io.inkvault.InkVault/vaults/*/index.sqlite*
du -sh ~/Desktop/1212

# все ли документы «outdated» и почему
sqlite3 ~/Library/Caches/io.inkvault.InkVault/vaults/*/index.sqlite \
  "SELECT mtime_ns, count(*) FROM files GROUP BY mtime_ns;"

# частота деградации индекса
grep -c "search index health remains degraded" \
  ~/Library/Application\ Support/io.inkvault.InkVault/logs/inkvault.log.$(date +%F)
```
