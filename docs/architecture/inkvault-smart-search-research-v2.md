# InkVault — Smart Search Research v2

**Дата:** 2026-09-06  
**Статус:** согласованный research / architecture decision basis по Smart Search  
**Проект:** InkVault  
**Целевая команда:** 1–2 разработчика  
**Нормативный implementation baseline:** `inkvault-implementation-foundation-handbook-v1.md`  
**Предшественник:** `inkvault-smart-search-supplement-v1.md`  
**Независимый review:** `inkvault-smart-search-review-v1.md`  
**Reference implementation:** `SEARCH_ARCHITECTURE_RESEARCH-20260802.md`, `SEARCH_BASICS-20260607.md`  
**Plugin boundary:** `inkvault-plugins-markdown-cleanup-supplement-v2.md`

> После принятия этот документ становится основным research-документом **по теме Smart Search**. Он не заменяет implementation handbook: изменение нормативного foundation всё ещё оформляется handbook delta и, где требуется, ADR.

---

# 0. Changelog v1 → v2

## 0.1. Решения v1, которые оставлены

Без принципиального изменения остаются:

1. **Lexical/navigation first.** Первый полезный результат не ждёт ML, plugin runtime или другого enrichment.
2. **Один full-text authority — SQLite FTS5 в `search-index`.** Tantivy/Bleve/второй body engine не добавляются.
3. **Nucleo остаётся matcher'ом для filename/path navigation**, прежде всего в Spotlight.
4. **Spotlight и persistent Search Sidebar остаются разными UX-поверхностями**, но используют общий search coordination, generation/cancellation и один FTS authority.
5. **Ищем по `file_name`, `title`, `rel_path` и `body`.** Папки представлены как navigation targets, а path components индексируются вместе с note.
6. **Разные классы fuzzy behavior решаются разными механизмами:** Nucleo, keyboard-layout remap, typo correction, optional trigram, semantic stage не смешиваются под словом «fuzzy».
7. **QueryIntelligence — native search infrastructure**, а не plugin: RU↔EN layout, corpus-aware typo candidates, forced raw fallback.
8. **Body trigram выключен по умолчанию.** Он допустим только как evidence-driven auxiliary FTS5 path внутри того же `search-index`.
9. **Cross-encoder/RuBERT, radix autocomplete, ANN/HNSW и LLM ranking не входят в near-term scope.**
10. **Evaluation и ablation обязательны до ручной настройки ranking coefficients.**
11. **Lexical-only всегда остаётся полноценным fallback.** Optional intelligence не может сделать обычный search unavailable.
12. **Полное тело заметки остаётся в lexical FTS index**, пока реальные benchmark'и не докажут необходимость ограничивать long-document recall как в Go reference.

## 0.2. Решения v1, которые изменены

### A. Semantic enrichment переименован и сужен

**Было:** MiniLM top-K enrichment описывался как способ «понимать смысл» и находить paraphrase/synonymy.  
**Стало:** top-K MiniLM может быть только **semantic reranker** уже найденных lexical candidates.

Причина:

```text
semantic_candidates ⊆ lexical_candidates
=> reranker cannot improve recall outside lexical top-K
```

Если документ не попал в BM25 candidate set, top-K cosine rerank его не восстановит. Поэтому zero-overlap semantic recall — отдельная задача candidate generation.

### B. Near-term semantic-neutral seam удалён

**Было:** Phase S5 заранее добавлял `SemanticRequest/Result`, merge path и fake provider.  
**Стало:** после lexical S0–S4 делаем stop point. Semantic API появляется только внутри реального spike и выносится в product code после PASS хотя бы одного implementation.

Причина: handbook прямо запрещает abstractions, которые лишь предвосхищают гипотетическую вторую implementation.

### C. Core Spotlight становится обязательным decision spike перед собственной semantic infrastructure

**Было:** после lexical план шёл сразу к MiniLM / tract / WASM / `SearchProvider`.  
**Стало:** если после lexical evaluation semantic recall всё ещё product-important, сначала выполняется **macOS Core Spotlight semantic P0 spike**. Только если он недостаточен — custom MiniLM/native/plugin spike.

Это не означает принятие Core Spotlight как shipping solution. Он остаётся platform-specific candidate, а FTS5 — authoritative lexical engine.

### D. Prefix behavior в Sidebar становится explicit contract

**Было:** unfinished prefix считался покрытым «Nucleo and normal token matching».  
**Стало:** Sidebar получает host-generated FTS5 prefix branch для **последнего токена только в `file_name/title/rel_path`**. Body prefix по умолчанию не включается.

Причина: обычный `unicode61` term query не обязан находить `architecture` по `archi`; post-retrieval bonus не может поднять документ, который retrieval не вернул.

### E. Typo correction становится действительно retrieval-aware только на редком fallback path

**Было:** `QueryInterpretation` вычислялся до FTS и назывался retrieval-aware.  
**Стало:** candidate generation остаётся corpus/navigation-aware; typo по умолчанию suggestion-first. Если raw FTS слаб/пуст и есть один сильный typo candidate, допускается **один corrected fallback FTS query** в той же generation.

High-confidence wrong-layout correction может оставаться pre-FTS, потому что это детерминированный physical-key remap, но raw query всегда видим и доступен одним действием.

### F. CorrectionSnapshot получает resource gate

**Было:** SymSpell-like structure описывался без явного RSS/build budget.  
**Стало:** перед выбором implementation сравниваются current Rust `symspell` crate и небольшой local implementation; измеряются vocabulary cardinality, build time, snapshot RSS, lookup p95 и refresh cost. Overflow/failure = raw/layout-only fallback.

SQLite `spellfix1` не принимается как default, потому что это отдельное extension, отсутствующее в standard amalgamation/bundled SQLite path.

### G. Persistent semantic identity больше не может быть SQLite rowid

**Было:** будущий provider/cache мог использовать `IndexDocumentKey(pub i64)`.  
**Стало:** SQLite rowid остаётся private derived-index identity. Future persistent semantic key должен быть rebuild-safe и строиться независимо от SQLite row numbering, например от canonical vault-relative path + content hash/version tuple.

### H. Semantic summary упрощён

**Было:** search subsystem должен был извлекать headings/first prose paragraph вне fences/frontmatter.  
**Стало:** первый semantic spike использует `title + rel_path + bounded leading body`, либо получает уже подготовленный semantic text из существующего indexing/Markdown layer, если это не нарушает dependency direction.

Не пишем второй partial Markdown parser ради optional feature.

### I. User-visible relevance score отложен

**Было:** normalized `0..100 relevance` с toggle.  
**Стало:** сохраняются typed rank diagnostics и evaluation export, но пользовательский score UI не входит в near-term scope.

### J. Неподтверждённые numeric/product claims удалены

Удаляется claim вида «~80% поисков cross-encoder почти ничего не меняет»: source pack этого не подтверждает воспроизводимым evidence. Любые thresholds кроме handbook SLO (`semantic p95`, correction precision, nDCG gain и т.п.) считаются starting spike gates, а не установленными фактами.

### K. Phrase-search semantics не добавляется молча

Foundation literal-safe query builder строит ordinary token conjunction, а не пользовательский raw FTS phrase syntax. Поэтому eval class `exact body phrase` заменяется на `multi-term / adjacent-text retrieval`. Отдельная safe phrase feature — future decision.

## 0.3. Почему review не принят механически

Review в целом правильно уменьшает semantic scope, но v2 уточняет несколько мест:

1. **Core Spotlight не объявляется «более дешёвым» или автоматически подходящим.** Его implementation bridge в Rust/GPUI, indexing scale, RU/EN quality, lifecycle, cancellation, privacy UX и cross-platform asymmetry нужно измерить.
2. **Утверждение review о том, что semantic models Core Spotlight обязательно скачиваются системой и выполняются в app process, не переносится в v2 как факт.** В доступных primary Apple materials подтверждены on-device/private indexing и semantic/lexical query APIs, но этот конкретный lifecycle claim не подтверждён достаточно надёжно.
3. **Core Spotlight spike не блокирует lexical Smart Search.** Он выполняется только после S0–S4 и только если semantic recall остаётся product priority.
4. **Custom semantic path не начинается сразу с ANN.** Если true dense retrieval позже понадобится, первым low-complexity baseline должен быть exact bounded vector scan/other simple candidate generation после lexical first paint, а ANN допускается только после benchmark evidence.
5. **Platform-specific Core Spotlight integration остаётся в `app/platform/macos`,** а не протекает в `core` или `search-index`, в соответствии с handbook.

## 0.4. Что всё ещё требует отдельного supplement/spike

До shipping отдельного решения требуют:

1. **High-cardinality search benchmark:** 50k / 100k / 200k files с отдельной осью total text bytes.
2. **FTS5 prefix spike:** 2/3/4-character prefixes, optional `prefix=` indexes, index-size/rebuild cost.
3. **Correction implementation spike:** Rust `symspell` vs local structure; memory/build/refresh economics и correction precision на техническом RU/EN corpus.
4. **Core Spotlight semantic P0:** scale, zero-overlap recall, RU/EN/mixed quality, cold/warm latency, indexing throughput, cancellation, privacy/delete lifecycle и signed/notarized build.
5. **Custom semantic P1, только если Core Spotlight insufficient:** exact-scan baseline, MiniLM model/runtime choice, native vs WASM economics, packaging and model supply-chain.
6. **Future SearchProvider supplement/ADR:** только после plugin-runtime P0 PASS и после реального semantic provider spike; не является частью текущего implementation plan.
7. **Unsaved-buffer search overlay**, если продукт действительно должен искать незаписанный editor state; baseline indexed search этого не обещает.

---

# 1. Authority и evidence model

Порядок разрешения конфликтов для этого документа:

1. `inkvault-implementation-foundation-handbook-v1.md` — implementation constitution.
2. Фактический repository / `Cargo.lock` / tests / benchmark traces — когда появятся.
3. `inkvault-plugins-markdown-cleanup-supplement-v2.md` — authority по plugin activation/runtime boundary.
4. Этот Smart Search Research v2 — основной search-specific research basis.
5. `inkvault-smart-search-supplement-v1.md` и `inkvault-smart-search-review-v1.md` — historical inputs.
6. `SEARCH_ARCHITECTURE_RESEARCH-20260802.md` — reference implementation audit, где implementation facts отделены от project observations.
7. `SEARCH_BASICS-20260607.md` — secondary reference; абсолютные performance numbers не являются InkVault acceptance evidence без reproducible harness.
8. Primary upstream sources для временно нестабильных dependency/platform facts.

Ключевые handbook constraints, которые Smart Search MUST сохранять:

- FTS authority = SQLite FTS5 в `search-index`;
- `app` не выполняет SQL;
- Nucleo остаётся Quick Open/navigation matcher;
- UI foreground не выполняет SQLite/FS/blocking work;
- global search использует `QueryGeneration`, interrupt/stale suppression и 75 ms debounce;
- Quick Open/Spotlight должен отдавать первые navigation results без FTS debounce;
- derived indexes rebuildable;
- normal vault use не требует network;
- semantic/vector search не является MVP requirement;
- plugin platform не считается активированной до P0 PASS + ADR;
- новая abstraction должна решать demonstrated implementation, а не anticipation;
- platform-specific Cocoa/AppKit code остаётся на `app/platform` edge.

---

# 2. Executive decision v2

InkVault Smart Search строится в два слоя.

## 2.1. Shipping/core search layer

```text
raw input
  │
  ├─ generation++ / stale suppression
  │
  ├─ Spotlight only:
  │    Nucleo files/folders/commands ─────────────► immediate batch
  │
  ├─ QueryIntelligence candidate analysis
  │    ├─ raw query always preserved
  │    ├─ RU↔EN layout candidate
  │    ├─ conservative typo candidate
  │    └─ forced-raw state
  │
  ├─ 75 ms debounce
  │
  ├─ FTS5 lexical query
  │    ├─ file_name
  │    ├─ title
  │    ├─ rel_path
  │    └─ body
  │         └──────────────► publish lexical batch immediately
  │
  └─ rare correction fallback only when raw retrieval is weak
       └─ at most one corrected FTS query in the generation
```

Core goals:

- nearly immediate navigation response;
- warm FTS remains inside handbook SLO;
- useful behavior on tens of thousands of files;
- explicit stress validation toward 100k–200k file counts;
- wrong-layout and common typo tolerance without destabilizing code/API names;
- no ML/runtime dependency on the critical path.

## 2.2. Optional future semantic layer

Semantic is **not** part of the current shipping baseline.

Decision sequence:

```text
S0–S4 lexical Smart Search
→ ship/evaluate lexical quality and high-cardinality behavior
→ if semantic recall still matters: Core Spotlight semantic P0 on macOS
→ if Core Spotlight insufficient: custom semantic P1
→ only after real provider PASS + plugin P0 PASS: consider public SearchProvider
```

The distinction is normative:

```text
Semantic reranking:
  reorders lexical candidates
  cannot improve recall beyond candidate set

Semantic retrieval:
  can introduce documents not present in lexical top-K
  separate future capability and cost center
```

## 2.3. Decision table

| Area | v2 decision | Status |
|---|---|---|
| Full-text engine | SQLite FTS5 / BM25 | core |
| Filename/path fuzzy | Nucleo in Spotlight | core |
| Filename/title/path prefix in Sidebar | host-generated FTS5 prefix branch | core |
| Body prefix | no by default | deferred |
| RU↔EN layout | corpus-aware native QueryIntelligence | core |
| Typo correction | suggestion-first + rare corrected fallback | core after spike |
| Body trigram | off by default; FTS5 auxiliary only if eval proves need | deferred |
| User score 0..100 | no | deferred |
| MiniLM lexical top-K rerank | not shipping now; correctly named reranker | optional future |
| Zero-overlap semantic retrieval | separate candidate source | optional future |
| Core Spotlight semantic | first macOS semantic spike | spike only |
| Custom MiniLM runtime | only if Core Spotlight insufficient | spike only |
| Cross-encoder/RuBERT | no | deferred |
| ANN/HNSW | no default; only if exact/simple retrieval misses budgets | deferred |
| Radix next-word autocomplete | no | non-goal now |
| SearchProvider WASM | no near-term API | future after real provider + plugin P0 |

---

# 3. What the Go/Wails reference actually proves

The successful Go project is valuable primarily for **pipeline shape**, not for copying its libraries or every heuristic.

Its useful demonstrated pattern is:

```text
keypress
→ short debounce + cancel stale query
→ cheap lexical/BM25 candidate generation
→ render immediately
→ MiniLM only over bounded candidates
→ much later optional heavy rerank after idle
```

This supports four InkVault decisions:

1. latency architecture matters more than a single «smart» model;
2. expensive work must be progressive and cancellable;
3. precomputation belongs in indexing, not per-keypress search;
4. lexical retrieval remains essential for identifiers, filenames, paths, exact API/code terms and rare tokens.

What the reference **does not** prove for InkVault:

- that Bleve/Tantivy is better than the already chosen FTS5;
- that its 140 ms debounce is better than InkVault's handbook 75 ms;
- that its manual ranking weights generalize;
- that limiting body to four windows is acceptable for InkVault;
- that `<100 ms`, `<3.5 ms inference`, `<60 MB ORT idle` or similar numbers are reproducible on InkVault;
- that top-K MiniLM constitutes semantic retrieval;
- that a third-stage cross-encoder is worth its lifecycle cost.

The later architecture audit explicitly notes the absence of a formal benchmark/evaluation harness. Therefore its field observations are inspiration, not acceptance criteria.

---

# 4. Search surfaces and shared coordination

## 4.1. Spotlight (`Cmd/Ctrl+P`)

Spotlight is a navigation/command surface, not a generic flat relevance list.

Recommended presentation:

```text
Commands
Files & Folders
In Notes
```

Publication order:

1. Nucleo navigation results immediately on every input mutation;
2. indexed content after the ordinary 75 ms FTS debounce;
3. no semantic stage in the current baseline.

Rules:

- commands, Nucleo and FTS scores are **not added into one float**;
- each section ranks inside its own score semantics;
- note/folder target is typed, not inferred from path string;
- explicit user selection must remain stable across later FTS publication;
- if a note appears as both strong navigation and content hit, presentation may suppress a duplicate row without changing underlying result ownership.

Typed navigation target:

```rust
pub enum NavigationTarget {
    Note(FileId),
    Folder(FileId),
}
```

Required behavior:

- `Note` opens/activates the note;
- `Folder` selects/reveals the folder and may toggle/open its tree state according to existing tree UX;
- folder target never enters editor-open code;
- rename/move invalidates or remaps target through current vault identity, not stale displayed path.

## 4.2. Persistent Search Sidebar (`Cmd/Ctrl+Shift+F`)

Sidebar is the exhaustive inspection surface:

- FTS content/name/title/path results;
- snippets;
- stable selected identity;
- QueryIntelligence suggestion/forced-raw UI;
- indexing-incomplete status;
- no parallel Nucleo stream by default.

The absence of a second Nucleo list is deliberate: path/name retrieval is handled inside the FTS query contract, including privileged-field prefix behavior.

## 4.3. Shared state

Both surfaces share:

```text
QueryGeneration
SearchWorker + InterruptHandle
literal-safe FTS builder
QueryIntelligence policy
current index-completeness state
ranking diagnostics
jump-to-current-source semantics
```

They do not share focus, selected row, open/close lifecycle, snippet density or rendered item caps.

---

# 5. Lexical index v2

## 5.1. Schema

Smart Search keeps one rebuildable SQLite authority and extends the current FTS schema with `rel_path`:

```sql
PRAGMA user_version = 2;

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
    rel_path,
    body,
    tokenize = 'unicode61 remove_diacritics 2'
);
```

Within this derived DB, `notes_fts.rowid == files.id` may remain an internal invariant. It is **not** a durable identity contract outside `search-index`.

Folders do not get fake FTS rows. They enter Spotlight through the Nucleo navigation catalog; their names also become searchable indirectly through note `rel_path` components.

## 5.2. Starting lexical ranking

Start from the least surprising extension of the handbook weights:

```sql
ORDER BY bm25(notes_fts, 8.0, 4.0, 2.0, 1.0)
LIMIT 50;
```

Columns:

```text
file_name  8.0
title      4.0
rel_path   2.0
body       1.0
```

These numbers are tuning defaults, not product semantics. FTS5 BM25's lower-is-better direction is normalized inside `search-index`; app/UI code must not know SQLite scoring direction.

Small deterministic post-retrieval signals may include:

- exact filename stem;
- exact title;
- exact full path component;
- complete token coverage.

Do not add many Go-reference coefficients until ablations show value.

## 5.3. Long-document recall

Do not copy the Go project's max-four-body-window compromise into InkVault by default.

InkVault's baseline continues to index the full note body. A change to partial body indexing requires evidence that full-body FTS cannot meet scale/storage/query budgets, because losing occurrences in the tail of long notes is a product recall regression.

---

# 6. Prefix search contract

## 6.1. Why explicit prefix retrieval is required

The foundation literal-safe builder turns ordinary user tokens into quoted FTS terms joined by `AND`. Under `unicode61`, searching `archi` is not the same as asking for token prefix `architecture`.

Therefore a later `filename prefix bonus` cannot solve the retrieval gap: a missing candidate cannot be boosted after retrieval.

SQLite FTS5 already supports prefix token queries via host-generated `*`, and optional `prefix=` indexes can accelerate those queries. This is preferable to a second edge-ngram search engine.

## 6.2. Product behavior

Near-term contract:

```text
filename prefix:        YES
note title prefix:      YES
path component prefix:  YES
body prefix:            NO by default
```

Only the **last ordinary query token** receives prefix expansion, and only in privileged fields.

Conceptually:

```text
input:  rust archi

required ordinary evidence:
  "rust"

last-token alternatives:
  exact "archi"
  OR prefix("archi") limited to file_name/title/rel_path
```

The exact generated FTS5 expression is an implementation detail covered by query-builder tests. User-supplied `*`, quotes, `OR`, column filters or other raw FTS syntax are never trusted as operators.

## 6.3. Short-prefix policy

Starting hypothesis:

- 3 Unicode characters is the default minimum for privileged-field prefix expansion;
- 2-character prefix is benchmarked separately and may be enabled only if latency/index cost is acceptable;
- 1-character prefix is not required.

Do **not** create FTS `prefix=` indexes initially. Benchmark first:

```text
no prefix index
prefix='2 3'
prefix='2 3 4'
```

Measure:

- p50/p95/p99 at 20k/50k/100k/200k files;
- 2/3/4-char query latency;
- DB size delta;
- rebuild/indexing throughput delta;
- writer/query contention.

If ordinary range-scan prefix queries already meet budget, keep the simpler schema.

---

# 7. Fuzzy behavior is not one feature

| User problem | v2 mechanism |
|---|---|
| filename/path subsequence | Nucleo |
| unfinished filename/title/path token | FTS5 privileged-field prefix |
| wrong physical RU/EN keyboard layout | deterministic remap + corpus evidence |
| ordinary typo | SymSpell-like candidate generation + Damerau–Levenshtein verification |
| substring inside a body token | optional FTS5 trigram only if measured |
| semantic paraphrase among already found docs | future semantic reranker |
| zero-overlap semantic recall | future semantic candidate source |

This separation is important because each mechanism has a different false-positive profile, data structure and resource budget.

## 7.1. Body trigram remains off

Do not create an always-on duplicate body trigram index.

Enable an auxiliary FTS5 trigram path only if labeled queries show a persistent miss class such as identifiers embedded inside long tokens that cannot be recovered by ordinary token retrieval, path/name prefix or correction.

Any trigram experiment stays in the same SQLite/search-index subsystem. It is not justification for Tantivy or another search service.

FTS5 trigram queries shorter than three Unicode characters have special limitations; LIKE/GLOB patterns without a usable trigram may degrade toward scanning. Therefore trigram is not a generic short-query fallback.

---

# 8. Query Intelligence v2

## 8.1. Placement and authority

`QueryIntelligence` lives in `search-index` and remains functional when plugins are disabled or absent.

It may:

- classify tokens;
- propose RU↔EN physical-layout alternatives;
- propose typo alternatives;
- expose evidence/confidence diagnostics;
- choose a high-confidence layout effective query;
- request one corrected fallback after weak raw lexical retrieval.

It may **not**:

- emit raw FTS syntax;
- hide the user's raw query;
- depend on a plugin runtime;
- rewrite arbitrary technical identifiers aggressively;
- execute unbounded alternate-query fanout.

## 8.2. Vocabulary source

Reuse FTS5 tokenization through `fts5vocab` rather than building a second tokenizer solely for correction.

Conceptual auxiliary view:

```sql
CREATE VIRTUAL TABLE temp.notes_vocab
USING fts5vocab(main, 'notes_fts', 'col');
```

Build an immutable `CorrectionSnapshot` and atomically replace it after refresh.

Candidate vocabulary should be much smaller than the entire FTS vocabulary. Starting filters:

- word length roughly 3..32 Unicode code points;
- body-only candidates require non-trivial document frequency;
- `file_name/title/rel_path` terms may survive even with frequency 1;
- obvious noise/control/binary-like tokens excluded;
- Latin and Cyrillic evidence retained separately;
- code/path-like terms remain searchable raw but are normally ineligible for auto typo correction.

## 8.3. Token classes

```rust
pub enum QueryTokenClass {
    NaturalWord,
    CodeLike,
    PathLike,
    MixedScript,
    NumberLike,
}
```

Examples of `CodeLike/PathLike` evidence:

- `_`, `::`, `/`, `\\`, extensions;
- multiple digits;
- issue/error IDs;
- acronym/camel patterns;
- identifiers containing punctuation.

Default policy:

```text
NaturalWord   -> typo candidate allowed
CodeLike      -> no typo auto-apply
PathLike      -> no typo auto-apply
MixedScript   -> no auto correction
NumberLike    -> no correction
```

## 8.4. RU↔EN layout

First version does not need a language model.

Use:

```text
script ratio
+ physical QWERTY ↔ ЙЦУКЕН mapping
+ corpus/privileged-field evidence
+ Nucleo filename/path evidence
```

A layout alternative can become the effective pre-FTS query only if raw evidence is very weak and remapped evidence is overwhelmingly stronger.

Raw input remains visible. The user can always execute `Search as typed` for the current generation.

## 8.5. Typo candidate generation

Use a SymSpell/symmetric-delete family approach for candidate generation, then verify actual edit distance with Damerau–Levenshtein.

Conservative starting shape:

```text
length < 4       -> no typo auto correction
length 4..5      -> max distance 1
length >= 6      -> distance 2 candidates allowed,
                    but stronger evidence required
```

Multi-token v1 policy:

- one-token query; or
- one clearly weak natural-language token while the other tokens have strong evidence.

Do not independently rewrite every token in a long query.

## 8.6. Retrieval-aware flow

The term `retrieval-aware` is reserved for a policy that actually observes raw retrieval.

Recommended flow:

```text
raw input
→ classify + generate candidates in memory
→ optional overwhelming layout remap
→ raw/effective FTS query
→ publish result

if result is weak/empty
AND exactly one strong typo alternative exists
AND token is eligible
AND corrected candidate has strong corpus evidence:
    execute at most one corrected fallback FTS query
    compare bounded retrieval evidence
    surface correction or corrected results
```

This gives a hard upper bound of one extra FTS query on the exceptional correction path instead of multiplying every keypress into multiple searches.

`weak/empty` is a tunable predicate based on result count/rank evidence; it must be versioned and benchmarked rather than hidden in UI code.

## 8.7. UI behavior

Never silently replace the query text field.

Examples:

```text
Ищем: «перевод» · исправлена раскладка      [Искать «gthtdjl»]

Возможно, вы имели в виду «архитектура»?    [Поиск]

Показаны результаты для «архитектура»       [Искать как введено]
```

The UI language may evolve, but the invariants are:

- raw query visible;
- forced raw one action away;
- correction status non-modal;
- no global setting is toggled implicitly.

## 8.8. Correction implementation gate

Before selecting code:

```text
Candidate A: current Rust symspell crate
Candidate B: tiny local implementation with explicit behavior
Candidate C: SQLite spellfix1 — reference only, not default
```

Measure on real derived vocabularies:

- terms after filters;
- delete-map entry count;
- build wall time;
- snapshot RSS/heap estimate;
- lookup p50/p95/p99;
- refresh cost after incremental changes;
- correction precision, especially API names and mixed RU/EN;
- app total RSS under 20k/50k/100k/200k fixtures.

`spellfix1` is not a zero-cost choice because it is a separate SQLite extension rather than part of the standard amalgamation/bundled build.

No fixed `30 s / 256 changed notes` rule is accepted. Refresh cadence is chosen after these measurements. Old immutable snapshot remains usable while a new one builds; failure is fail-open to raw/layout-only search.

---

# 9. Search lifecycle, freshness and incomplete indexes

## 9.1. Generation/cancellation remains foundation behavior

For every content-searching surface:

```text
input mutation
→ QueryGeneration++
→ interrupt previous active SQLite query when possible
→ enqueue latest request
→ SearchWorker drains stale queued requests
→ result carries generation
→ foreground publishes only current generation
```

Physical SQLite interruption is a latency optimization; generation check is correctness.

Nucleo navigation in Spotlight remains immediate and independent from the 75 ms FTS debounce.

## 9.2. Search freshness contract

Global indexed search reflects the **latest indexed/durable file state**, not every unsaved editor keystroke.

Normative user-facing semantics:

> Unsaved edits in an open buffer may not appear in global search until the note is durably saved and the index update is applied. Activating a result always resolves the match against the current source snapshot.

This matches the existing save/index model and avoids creating a second live-buffer overlay search system by accident.

If users later need unsaved-buffer search, implement it as a separate bounded overlay with explicit ownership and evaluation; do not silently merge it into v2.

## 9.3. Jump-to-result

Keep the handbook rule:

- FTS snippet/offset is not source authority;
- resolve current file/document;
- search the current UTF-8 source for the literal effective/raw terms;
- use snippet overlap only as a hint for choosing among current occurrences;
- if the match disappeared, open the note safely and show a non-modal changed-on-disk status.

For corrected queries, the result retains both raw and effective interpretation so navigation and explanation remain deterministic.

## 9.4. Initial/rebuild indexing UX

Search remains available over the indexed subset while initial/rebuild indexing progresses.

UI contract:

```text
Indexing — results may be incomplete
```

Rules:

- lexical queries run against whatever current index generation is valid;
- rebuild/corruption recovery never blocks note editing;
- completion switches atomically to complete state;
- any future semantic source has its own readiness and may not delay lexical availability;
- derived index corruption rebuilds rather than risking user data.

---

# 10. Performance and scale contract

## 10.1. Existing handbook budgets remain authoritative

```text
Quick Open first results:     p95 < 20 ms after corpus loaded
Global FTS first 50:          p95 < 60 ms warm, excluding 75 ms debounce
normal key handling CPU:      p95 <= 4 ms
recurring foreground work:    no task > 8 ms
```

Smart Search v2 must not weaken these without an ADR backed by measurements.

## 10.2. User goal vs current foundation scale

Current foundation benchmark is approximately:

```text
20,000 Markdown files
~500 MB text
```

The product goal explicitly contemplates tens and potentially hundreds of thousands of files. Therefore v2 does **not** claim validated support for 100k–200k yet; it adds a required high-cardinality test matrix.

## 10.3. Separate file count from text volume

Two independent stress axes:

```text
File-count fixtures:
  20k  — foundation baseline
  50k  — reference-project parity point
  100k — target stress
  200k — high-cardinality stress

Text-volume fixtures:
  ~500 MB — foundation baseline
  ~1 GB   — stress
```

A vault with 200k tiny notes stresses path catalog, per-file metadata, Nucleo and vocabulary cardinality differently from 20k large notes with the same total bytes.

## 10.4. Required measurements

For each representative fixture:

```text
Vault/Nucleo:
  snapshot build time
  incremental update time
  RSS

FTS:
  DB size
  initial indexing files/s and MB/s
  incremental writer throughput
  warm/cold query p50/p95/p99
  writer/query contention
  2/3/4-char privileged prefix latency

QueryIntelligence:
  vocabulary cardinality
  CorrectionSnapshot build/RSS
  lookup p50/p95/p99
  corrected-fallback frequency

App:
  total RSS
  foreground stalls
  time-to-first-result
  time-to-stable-ranking
```

Do not use only average latency.

## 10.5. No hard new SLO before measurement

Values such as:

```text
QueryIntelligence p95 < 2 ms
semantic p95 < 200 ms
correction precision 98–99%
>= 5% nDCG gain
```

may be useful **starting decision gates** in spikes, but they are not established foundation truth. The only hard latency targets in this document are inherited from the handbook unless an ADR promotes a measured new one.

---

# 11. Evaluation harness

## 11.1. Why evaluation is mandatory

Search quality cannot be tuned from anecdotal examples because path/title/body weighting, correction policy and semantic candidates can improve one class while breaking another.

Add:

```text
fixtures/search-eval/
  queries.jsonl
  README.md
```

Start with roughly 100–300 manually meaningful queries, then expand from real failures.

## 11.2. Query classes

Required classes:

- exact filename;
- filename prefix;
- folder/path component;
- multi-term body;
- adjacent-text body case;
- typo;
- wrong RU/EN layout;
- rare identifier;
- crate/API/error/issue ID;
- mixed RU/EN;
- long-note tail occurrence;
- ambiguous correction;
- no-result query;
- paraphrase with lexical overlap;
- **zero-overlap paraphrase** as a separate semantic-retrieval class.

Do not label a top-K reranker successful because it improves overlap paraphrases while ignoring zero-overlap cases.

## 11.3. Metrics

Quality:

```text
Recall@K
MRR@10
nDCG@10
hard-query win/loss rate
correction precision
correction fallback rate
false-correction rate on code/IDs
```

Latency/resource:

```text
time-to-first-result
time-to-stable-ranking
p50/p95/p99 query latency
index throughput
peak/steady RSS
index size
```

Correction metrics must separately report:

- layout auto-fix;
- typo suggestion;
- typo corrected fallback;
- technical-token false positives.

## 11.4. Ablation order

A practical sequence:

```text
A. foundation FTS baseline
B. + rel_path field
C. + privileged-field prefix
D. + exact/path/coverage deterministic signals
E. + layout correction
F. + typo suggestion/fallback
G. future semantic candidate/rerank experiments
```

A feature is retained because it wins representative queries without unacceptable latency/RSS/maintenance cost, not because the reference project used it.

---

# 12. Semantic contract: reranking vs retrieval

## 12.1. Semantic reranker

A reranker receives only lexical candidates:

```text
FTS top-K
→ encode query
→ compare against precomputed candidate embeddings
→ reorder/annotate same candidate set
```

Useful for:

- lexical-overlap paraphrases;
- ambiguous ranking among already retrieved documents;
- long natural-language queries where lexical candidate generation is adequate.

Not useful for:

- relevant document with no lexical overlap and absent from top-K;
- global semantic discovery by itself.

Therefore future MiniLM-over-top-50 is named `SemanticReranker`, not `SemanticRetriever`.

## 12.2. Semantic candidate source

True semantic recall requires a source that can introduce additional current-vault document identities:

```text
LexicalCandidates
+
OptionalSemanticCandidates
→ host validation against current vault/index snapshot
→ bounded union / de-duplication
→ presentation/fusion
```

This is a separate feature with separate indexing, identity, privacy, resource and cross-platform costs.

## 12.3. No semantic API in current product code

Do not add `SemanticRequest`, `SemanticResult`, provider traits or WIT solely to prepare for this possibility.

The first real spike may use spike-local structs. Only after a provider passes quality/resource/packaging gates should the smallest proven common boundary move into product code.

---

# 13. Core Spotlight semantic P0 — first platform-native spike

## 13.1. Why it is worth testing

Apple's current Core Spotlight search APIs on macOS 15+ support human-entered lexical and semantic matching over app-indexed content, ranked results, suggestions and cancellable/asynchronous query flow. Apple also documents Spotlight app indexes as on-device/private to the device owner.

That makes Core Spotlight a plausible way to test **true semantic candidate generation on the release-driving macOS platform without first shipping a custom model/runtime**.

It does **not** make Core Spotlight the InkVault search authority.

## 13.2. Architectural placement

Any Core Spotlight implementation lives under the macOS app/platform edge:

```text
crates/app/src/platform/macos/
    spotlight_semantic_spike.rs   # conceptual
```

Rules:

- `core` does not import Core Spotlight/Cocoa;
- `search-index` remains portable and owns SQLite FTS;
- FTS results are published first;
- Core Spotlight failure/unavailability is invisible to ordinary lexical search;
- no platform trait hierarchy is introduced solely for a spike.

## 13.3. Index ownership

Core Spotlight would be a **secondary derived index** of current vault content, never source of truth.

Required lifecycle:

```text
vault open / index ready
→ donate bounded searchable items

note update
→ upsert current item

rename/move
→ delete/update old identifier and donate new current identity

note delete / vault removal
→ remove donated item(s)

rebuild mismatch
→ re-donate from current vault state
```

All mappings must resolve to current InkVault identity/path before navigation.

## 13.4. First semantic document representation

Do not write a Markdown parser for this spike.

Use:

```text
title
+ rel_path components
+ bounded leading body text
```

Compare at least two payload policies:

1. title/path + short leading body;
2. a larger bounded body amount if index/query quality requires it.

Full body donation is not assumed necessary.

## 13.5. Required quality experiment

Because Core Spotlight's user query can combine lexical and semantic behavior, do not assume every returned item is a unique semantic win.

For the labeled corpus compare:

```text
A. InkVault FTS baseline
B. Core Spotlight with semantic behavior enabled
C. where API allows, corresponding lexical/non-semantic comparison
```

Record especially:

- zero-overlap relevant documents newly recovered;
- overlap paraphrase ordering;
- exact identifier/path false positives;
- RU queries;
- EN queries;
- mixed RU/EN;
- technical vocabulary.

The spike passes product-value only if it contributes relevant candidates that lexical S0–S4 genuinely misses.

## 13.6. Required scale/performance experiment

Run on the actual signed/notarized macOS app path with:

```text
20k / 50k / 100k / 200k items where feasible
~500 MB and larger representative text
```

Measure:

- initial donation/index throughput;
- incremental update throughput;
- cold/warm first query;
- p50/p95/p99 time to semantic candidates;
- app RSS/CPU during query/indexing;
- cancellation/new-query behavior;
- behavior while lexical writer is active;
- rebuild/delete lifecycle;
- app launch/search behavior when Spotlight semantic capability is unavailable or degraded.

Current Apple materials prove the capability class, **not InkVault-scale suitability**.

## 13.7. Privacy/product gate

Apple's on-device/private-index guarantee is positive, but InkVault still needs an explicit product decision because content is donated to a system-owned derived index.

Decide and test:

- enabled by default vs opt-in;
- exact fields/body amount donated;
- delete-on-vault-close vs persistent per recent vault policy;
- removal when a vault is forgotten/deleted;
- diagnostics/status wording;
- behavior for vaults the user considers sensitive;
- no network requirement introduced by InkVault itself.

## 13.8. P0 outcome

```text
PASS:
  quality gives material zero-overlap wins,
  resource/scale behavior acceptable,
  privacy/product lifecycle acceptable.

DEFER:
  useful but not yet robust enough or lower priority than lexical work.

REJECT:
  insufficient quality/scale/control or unacceptable platform/product trade-off.
```

A PASS still does not replace FTS5. It only authorizes an optional macOS candidate source and the smallest integration boundary needed for that real implementation.

---

# 14. Custom semantic P1 — only after Core Spotlight is insufficient

Custom semantic search is not the default next step. It exists to answer a concrete gap left after lexical evaluation and Core Spotlight P0.

## 14.1. Start with the simplest candidate generation that can work

Do not begin by adopting HNSW/FAISS/vector database.

A first custom retrieval spike should compare:

```text
A. lexical top-K MiniLM rerank only
B. exact scan over precomputed document embeddings after lexical first paint/idle
C. only if B misses budgets at target scale: ANN candidate index
```

Why exact scan is a valid baseline:

- it has minimal algorithm/state complexity;
- it establishes true dense-retrieval quality before adding ANN approximation;
- it may be acceptable outside the first-result critical path at InkVault scale;
- the successful Go reference already uses an exact vector scan for recommendations at ~50k documents outside per-keypress retrieval.

Raw vector memory, before metadata/runtime overhead, for 384-d float32 embeddings is approximately:

```text
50k docs   -> ~73 MiB
100k docs  -> ~146 MiB
200k docs  -> ~293 MiB
```

Those numbers are not a memory budget; they show why the experiment must measure both CPU and resident data representation before deciding ANN is necessary.

## 14.2. Semantic rerank vs exact/global retrieval

Two different experiments:

### Rerank-only

```text
FTS top 50
→ query embedding
→ cosine with vectors for those 50
→ rank fusion
```

Pros:

- very cheap comparison stage;
- small candidate payload;
- mirrors the successful Go query cascade.

Cons:

- no zero-overlap recall.

### Exact semantic candidate generation

```text
lexical results publish first
→ encode query once
→ scan current embedding set on dedicated worker
→ take bounded top semantic candidates
→ validate current identities
→ merge with lexical candidates
```

Pros:

- tests actual semantic recall;
- simple correctness model.

Cons:

- CPU/RSS grows linearly with document count;
- needs persistent embedding lifecycle.

Only benchmark evidence decides whether ANN is required.

## 14.3. Model/runtime candidates

If custom MiniLM remains justified, current candidate model can still be:

```text
sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2
384 dimensions
```

But no model/runtime is pinned in foundation by this research.

Runtime candidates are benchmark inputs, not decisions:

```text
native ort / ONNX Runtime
pure-Rust tract native
tract or another feasible pure-Wasm path after plugin P0
```

Current upstream state checked 2026-09-06:

- Rust `ort` remains on a `2.0.0-rc.*` line;
- `tract` current line is `0.23.6` and advertises ONNX/WebAssembly capability;
- Wasmtime Pulley upstream warns of roughly order-of-magnitude slowdown versus native/Cranelift for compute-intensive work;
- the MiniLM repository has an Apache-2.0 license, 384-d embeddings and current ONNX artifacts including a ~118 MB qint8 arm64 file.

These facts justify a spike, not a shipping choice.

## 14.4. Semantic text

First custom spike uses the same deliberately simple representation as the Core Spotlight experiment:

```text
title
+ rel_path components
+ bounded leading body
```

Do not add a second Markdown parser inside `search-index`.

If the existing indexing/Markdown pipeline can cheaply produce a better semantic text snapshot without dependency inversion, that may be tested as an ablation.

## 14.5. Persistent semantic identity

Never persist SQLite rowid as semantic document identity.

Separate:

```text
UI/session identity:
  FileId

SQLite derived identity:
  private rowid / files.id inside search-index

persistent semantic identity:
  deterministic current vault-relative identity + content/version keys
```

Conceptual form:

```text
SemanticDocumentKey = BLAKE3(canonical UTF-8 VaultRelativePath bytes)
EmbeddingVersionKey = (
    SemanticDocumentKey,
    content_hash,
    semantic_text_version,
    model_manifest_hash
)
```

Rename is logically delete old path key + upsert new path key. Reusing an unchanged embedding across rename is an optional optimization, not part of correctness.

Every semantic candidate must be revalidated against current vault/search state before navigation or display.

## 14.6. Model supply chain

If custom semantics ever ships, require a pinned manifest containing at least:

```text
model id
model repository revision
artifact filename
SHA-256
license
embedding dimension
sequence/tokenizer configuration
tokenizer revision
quantization method
semantic_text_version
benchmark/evaluation profile id
```

Rules:

- no runtime `latest` model resolution;
- corrupt/missing model disables semantics only;
- no network dependency for normal lexical search;
- plugin guest does not perform arbitrary model download;
- model update may rebuild semantic derived state in background but cannot block lexical search.

---

# 15. Plugin/WASM boundary

## 15.1. Current plugin research remains authoritative

Plugin platform is not active merely because Smart Search could use one.

Current P0/P1 plugin profile is intentionally narrow and transform-oriented. It has no established:

- search interception;
- index event stream;
- persistent provider storage;
- background callbacks/scheduler;
- model distribution;
- arbitrary workspace/search authority.

Building those surfaces solely for MiniLM would turn a search feature into a platform project.

## 15.2. Near-term rule

```text
S0–S4 lexical search:
  NO plugin dependency

Core Spotlight P0:
  NO plugin dependency

custom semantic P1:
  native spike is allowed as a private measurement path
  plugin/WASM comparison only after plugin-runtime P0 PASS

public SearchProvider:
  only after at least one real provider passes and a dedicated ADR approves API/economics
```

## 15.3. Future provider authority, if activated

A future provider may be allowed to return **bounded candidate IDs/scores** under host validation. It must not:

- replace FTS authority;
- execute SQL;
- emit arbitrary filesystem paths as trusted identities;
- hide lexical results;
- block first lexical result;
- own navigation identity;
- make search unavailable when disabled/faulted.

The precise WIT/profile is intentionally **not specified in v2** because doing so before a working provider would violate the project's anti-abstraction rule.

---

# 16. Ranking diagnostics, not score theater

## 16.1. Keep rank components internally

Internal diagnostics should preserve components rather than collapse everything into an opaque final float.

Example:

```rust
#[derive(Clone, Debug, Default)]
pub struct RankComponents {
    pub lexical: Option<f32>,
    pub filename_exact: bool,
    pub title_exact: bool,
    pub path_component_exact: bool,
    pub coverage: Option<f32>,
    // future fields only when a real semantic implementation exists
}
```

Exact field names may change; the invariant is explainability for tests/evaluation.

## 16.2. No user-visible 0..100 relevance in near-term scope

Reasons:

- BM25 is query-relative and not a probability;
- a normalized score creates a new UI/settings/test surface;
- users currently need ordering, snippets and correction explanation more than a synthetic number;
- internal metrics provide the engineering value without committing UX semantics.

A user-visible score can be revisited only with product evidence.

---

# 17. Failure and fallback matrix

| Failure/condition | User behavior | Technical fallback |
|---|---|---|
| FTS schema mismatch/corruption | indexing status, search may be partial during rebuild | rebuild derived DB |
| stale query generation | invisible | drop stale result |
| SQLite interrupt | invisible/new query wins | generation correctness |
| correction snapshot missing | ordinary raw/layout search | rebuild snapshot later |
| correction build over budget | no typo correction | raw/layout-only |
| uncertain typo | suggestion only | raw search remains active |
| corrected fallback returns worse evidence | keep raw results | no rewrite |
| Nucleo snapshot lag | recent navigation item may lag briefly | next vault snapshot |
| indexing in progress | “results may be incomplete” | search indexed subset |
| Core Spotlight unavailable/fails | no semantic enhancement | lexical-only |
| Core Spotlight stale candidate | candidate discarded on validation | lexical-only/current ids |
| custom model missing/corrupt | no semantic enhancement | lexical-only |
| semantic embedding stale | candidate uses lexical path only | background derived rebuild |
| future provider trap/timeout | no disruption | discard provider batch |
| future trigram index too costly/corrupt | substring fallback absent | unicode61 remains authority |

The universal fallback is **working lexical search**.

---

# 18. Privacy and diagnostics

## 18.1. Query privacy

Baseline Smart Search remains local and requires no network.

Do not log raw queries by default.

Diagnostics may record aggregate technical counters such as:

```text
query latency histogram
result count histogram
correction attempted/applied counts
prefix-query counts
stale-result drops
SQLite interrupts
index size/build timing
semantic source availability state
```

Any persisted query-content logging would be a separate explicit privacy/product decision.

## 18.2. Sensitive content

Derived indexes live in app cache/application support according to existing product policy, never as required hidden metadata inside the vault.

For any future system-owned or model-derived semantic index, lifecycle deletion and user-visible enablement must be explicit and testable.

---

# 19. Concrete code shape

Do not create new crates for Smart Search unless a real dependency/license/runtime boundary appears.

## 19.1. `crates/search-index`

Near-term modules:

```text
src/
├─ schema.rs
├─ query.rs
├─ reader.rs
├─ writer.rs
├─ rebuild.rs
├─ ranking.rs
├─ query_intelligence.rs
├─ vocab.rs
└─ correction.rs
```

Responsibilities:

- schema v2;
- literal-safe exact + privileged-prefix query building;
- FTS execution/cancellation;
- snippets;
- internal ranking components;
- fts5vocab snapshot;
- layout/typo candidate logic;
- rare corrected fallback policy inputs.

No GPUI, Core Spotlight, Wasmtime, ORT or tract dependencies.

## 19.2. `crates/app`

Extend existing search/UI modules rather than create a new search framework:

```text
src/models/search_state.rs
src/search_orchestrator.rs      # or existing coordinator naming
src/ui/quick_open.rs
src/ui/search_panel.rs
src/platform/macos/...         # Core Spotlight spike only if activated
```

`app` coordinates Nucleo and FTS publication but never executes SQL.

## 19.3. Minimal search request/batch types

Do not include semantic stages before a real implementation exists.

Conceptual:

```rust
pub enum SearchSurface {
    Spotlight,
    Sidebar,
}

pub enum SearchBatchKind {
    Navigation,
    Lexical,
    CorrectedFallback,
}

pub struct SearchRequest {
    pub generation: QueryGeneration,
    pub surface: SearchSurface,
    pub raw_query: Arc<str>,
    pub forced_raw: bool,
    pub limit: u32,
}
```

A later semantic provider may extend or introduce spike-local types; do not bake it into the current public shape.

---

# 20. Implementation sequence v2

## Phase S0 — baseline and evaluation harness

1. Reproduce handbook FTS latency locally.
2. Capture current index size and indexing throughput.
3. Add labeled search-eval fixture.
4. Record current ranking output as baseline.
5. Add 20k baseline and generators for 50k/100k/200k stress corpora.

**Pass:** foundation search behavior and benchmark measurements are reproducible.

## Phase S1 — shared orchestration, no ranking change

1. Shared `SearchCoordinator`/orchestrator in app.
2. Spotlight content and Sidebar share generation/cancellation/FTS backend.
3. Separate presentation/selection state remains.
4. Introduce typed `NavigationTarget` for note/folder.

**Pass:** no duplicate SQL/query implementation in UI modules; existing SLO not regressed.

## Phase S2 — schema v2 + path + prefix retrieval

1. Add `rel_path` to FTS.
2. Rebuild derived DB via `user_version` bump.
3. Start weights `8/4/2/1`.
4. Add folder entries to Nucleo catalog.
5. Add host-generated last-token prefix branch for `file_name/title/rel_path`.
6. Benchmark no-prefix-index vs optional FTS `prefix=` configurations.
7. Add path/prefix/ranking fixtures.

**Pass:** parent folder and partial filename/title/path searches work without raw FTS syntax and remain within performance budget on baseline; stress results are recorded.

## Phase S3 — ranking diagnostics only

1. Typed internal `RankComponents`.
2. Evaluation export/debug diagnostics.
3. No user-visible normalized relevance score.
4. Tune only from fixtures/ablations.

**Pass:** ranking changes are explainable and reproducible.

## Phase S4 — QueryIntelligence

1. `fts5vocab` snapshot.
2. Token classification.
3. RU/EN physical-layout mapping.
4. Correction implementation benchmark (`symspell` vs local).
5. Suggestion-first typo policy.
6. At most one corrected fallback after weak raw retrieval.
7. Forced raw UI.
8. Resource gates and high-cardinality measurements.

**Pass:** correction quality improves typo/layout classes without material identifier false positives or latency/RSS regression.

## STOP POINT — ship/evaluate lexical Smart Search

At this point the product already has the requested high-value core:

```text
instant Nucleo navigation
+ FTS content/name/title/path
+ privileged prefix
+ layout tolerance
+ conservative typo handling
+ snippets/current-source jump
+ cancellation/stale suppression
```

Do not proceed to semantic work merely because phases exist.

## Phase S5 — optional Core Spotlight semantic P0

Trigger only if labeled/user evidence shows a meaningful semantic-recall gap.

Run §13 spike and conclude `PASS / DEFER / REJECT`.

No permanent provider abstraction is required to perform the spike.

## Phase S6 — optional custom semantic P1

Trigger only if:

```text
semantic value remains important
AND Core Spotlight is insufficient/rejected
```

Compare rerank-only, exact semantic candidate scan and only then ANN if necessary. Compare runtime/model options. Keep lexical publication first.

Conclude with explicit ADR/spike result.

## Phase S7 — optional provider/public plugin design

Only if:

```text
real semantic implementation PASS
AND plugin-runtime P0 PASS
AND community/provider extensibility has demonstrated value
```

Then write a dedicated SearchProvider supplement/ADR from the observed implementation boundary.

There is no scheduled cross-encoder phase.

---

# 21. Proposed handbook delta after research acceptance

This research does not silently rewrite the implementation constitution. When Smart Search work is activated, update the handbook explicitly.

## 21.1. Search foundation decision

Add/clarify:

- SQLite FTS5 `unicode61` + BM25 remains sole full-text authority;
- Nucleo remains navigation matcher;
- Smart Search schema includes `rel_path` alongside filename/title/body;
- body trigram remains off by default;
- QueryIntelligence for RU/EN layout and conservative typo correction belongs to `search-index`, not plugin;
- semantic search remains optional/deferred and cannot delay lexical first results;
- top-K embedding stage, if used, is called reranking and does not imply semantic recall.

## 21.2. Literal-safe query builder

Amend the current exact-token contract carefully:

```text
User text is still never raw FTS syntax.
Ordinary tokens remain host-escaped literals.
The host MAY generate a prefix operator for the final token only in
file_name/title/rel_path according to the privileged-prefix policy.
```

Add tests proving user punctuation cannot escape into raw FTS operators.

## 21.3. Ranking

Schema order changes to:

```text
(file_name, title, rel_path, body)
```

Starting BM25 weights:

```text
8.0, 4.0, 2.0, 1.0
```

No user-visible score semantics are added.

## 21.4. Product scope/deferred wording

Clarify that:

- query-level typo/layout correction is not the same as edit-distance fuzzy body retrieval;
- full semantic/vector retrieval remains deferred unless S5+ spike is explicitly activated;
- cross-encoder, ANN and body trigram remain deferred;
- 100k/200k are stress-validation targets, not automatically promoted MVP guarantees.

## 21.5. Search UI

Add:

- Spotlight navigation may contain notes and folders via typed target;
- Search Sidebar supports partial last-token filename/title/path prefix;
- correction keeps raw query visible and offers forced-raw action;
- during indexing/rebuild, results may be incomplete and UI says so;
- indexed search reflects indexed/durable state, not guaranteed unsaved-buffer contents.

## 21.6. Platform section

If Core Spotlight P0 is activated, record it as a macOS-only spike under `app/platform/macos`; do not change core/search-index portability. Shipping integration requires its own PASS evidence and handbook/ADR update.

---

# 22. Acceptance criteria for lexical Smart Search v2

The near-term Smart Search work is successful when all of the following are true:

## Correctness

- raw user query cannot inject FTS syntax;
- stale generations never publish;
- folder navigation never enters note-open logic;
- jump-to-result re-resolves current source;
- raw query is always available after correction;
- typo correction never fan-outs into unbounded alternate searches;
- search works without correction snapshot and without any semantic component.

## Product behavior

- filename/path navigation remains immediate in Spotlight;
- Sidebar can find filename/title/path by a useful unfinished final token;
- searching a parent folder component finds notes beneath it;
- RU↔EN wrong-layout mistakes are recoverable conservatively;
- common natural-word typos can be suggested/recovered without corrupting technical-token behavior;
- long-note tail terms remain retrievable in the lexical baseline;
- indexing progress clearly indicates incomplete result state.

## Performance

- handbook Quick Open and FTS budgets still pass on the reference corpus;
- schema v2/prefix/correction overhead is recorded, not guessed;
- 50k/100k/200k stress results exist with p50/p95/p99 and RSS/index-size data;
- no new blocking SQLite/FS work reaches GPUI foreground;
- CorrectionSnapshot has an evidence-based resource budget and fail-open behavior.

## Maintainability

- no second full-text engine;
- no ML dependency in `search-index`;
- no plugin runtime dependency for core search;
- no speculative SearchProvider API;
- no second Markdown parser for semantic summary;
- no new crate unless a demonstrated dependency/runtime boundary requires it.

---

# 23. Risks and mitigations

## R1. Correction structure grows faster than expected

**Risk:** symmetric-delete maps can amplify noisy technical vocabulary at high file counts.  
**Mitigation:** vocabulary filters, measured budget, snapshot rebuild off foreground, fail-open raw/layout search.

## R2. Short FTS prefixes become range-scan hotspots

**Risk:** broad 2-character prefixes on a large vocabulary can become expensive.  
**Mitigation:** start at 3 characters; bounded LIMIT; benchmark `prefix=` indexes only if needed.

## R3. Hand-tuned ranking becomes brittle

**Risk:** many bonuses copy accidental properties of the Go corpus.  
**Mitigation:** small number of structural signals, labeled eval, ablations, versioned profile.

## R4. Correction damages technical search

**Risk:** API/crate/error IDs are «corrected» into common words.  
**Mitigation:** token classes, privileged raw evidence, suggestion-first typo, corrected fallback only after weak retrieval.

## R5. Semantic work expands into a platform rewrite

**Risk:** model lifecycle + embedding store + scheduler + provider ABI + plugin runtime overwhelms 1–2 maintainers.  
**Mitigation:** lexical stop point; Core Spotlight decision spike; custom semantic only after demonstrated gap; public provider last.

## R6. Platform-specific semantics fracture product expectations

**Risk:** macOS gains semantic retrieval while Windows/Linux stay lexical-only.  
**Mitigation:** lexical search remains complete product baseline; semantic is capability-based optional enhancement, not correctness dependency.

## R7. Multiple derived indexes duplicate note content

**Risk:** FTS + Core Spotlight + custom embedding storage all coexist.  
**Mitigation:** do not ship redundant semantic indexes «just in case»; after spikes choose the smallest configuration with measured value.

## R8. Async enrichment destabilizes keyboard interaction

**Risk:** future semantic candidates/reordering move selection under Enter.  
**Mitigation:** selection keyed by identity; after explicit user movement, late enrichment should not replace selected top item/reorder aggressively in the current generation.

---

# 24. Explicit non-goals

Smart Search v2 does not require:

- Tantivy/Bleve migration;
- second body-search service;
- raw FTS5 user syntax;
- regex global search mode;
- always-on body trigram;
- body edit-distance scan;
- radix next-word suggestions;
- user-visible relevance percentage;
- cross-encoder/RuBERT;
- LLM query rewriting/ranking;
- remote embeddings;
- HNSW/FAISS/vector database by default;
- semantic indexing on every edit;
- public SearchProvider ABI;
- plugin-controlled search authority;
- a new Markdown parser in search-index;
- unsaved-buffer global search overlay;
- claiming 100k/200k support before stress gates pass.

---

# 25. Primary-source verification — 2026-09-06

This section records unstable facts rechecked against primary/current upstream material. It does not turn every upstream capability into an InkVault decision.

## 25.1. SQLite FTS5

Primary source:  
https://www.sqlite.org/fts5.html

Verified:

- built-in `unicode61` tokenizer;
- built-in `trigram` tokenizer;
- `bm25()` lower numerical value means a better match in FTS5's convention;
- FTS5 supports token-prefix queries using `*` after the final token/string;
- optional `prefix=` indexes accelerate configured prefix lengths at storage/indexing cost;
- `fts5vocab` is a supported vocabulary interface;
- trigram is suited to substring matching but very short patterns have limitations and LIKE/GLOB can fall back to scanning.

Disposition:

- review's Sidebar prefix gap is valid;
- host-generated privileged-field prefix is accepted;
- body trigram remains optional/deferred.

## 25.2. Apple Core Spotlight / CSUserQuery

Primary sources:

- Building a search interface for your app  
  https://developer.apple.com/documentation/corespotlight/building-a-search-interface-for-your-app
- `CSUserQuery` / Core Spotlight API documentation  
  https://developer.apple.com/documentation/corespotlight/csuserquery
- WWDC24 — Support semantic search with Core Spotlight  
  https://developer.apple.com/videos/play/wwdc2024/10131/

Verified:

- macOS 15+ Core Spotlight search supports lexical and semantic matching for app-indexed content;
- `CSUserQuery` is intended for human-entered queries and supports ranked/asynchronous query behavior and suggestions;
- app-indexed Spotlight content is documented as on-device/private;
- batch/reindex lifecycle mechanisms exist.

Not established by these sources:

- acceptable behavior at 100k–200k InkVault notes;
- RU/EN quality on this corpus;
- InkVault RSS/indexing cost;
- exact amount of text that should be donated;
- a reliable product contract for every machine/state;
- the review's stronger statement about semantic model download/execution lifecycle.

Disposition: mandatory **candidate spike** before custom semantic infrastructure, not an accepted replacement for FTS5.

## 25.3. Rust typo-correction options

Primary/current sources:

- Rust `symspell`: https://docs.rs/crate/symspell/latest
- SQLite `spellfix1`: https://www.sqlite.org/spellfix1.html

Verified:

- `symspell` implements symmetric-delete spelling correction and currently exposes Unicode-oriented behavior;
- SQLite `spellfix1` is an official extension, but it is not included in the SQLite amalgamation/standard build.

Disposition:

- benchmark the Rust crate before writing local code;
- do not add `spellfix1` merely because it is mature if it expands C/extension packaging for the bundled SQLite configuration.

## 25.4. Custom semantic runtimes

Primary/current sources:

- Rust `ort`: https://docs.rs/crate/ort/latest
- tract: https://docs.rs/crate/tract/latest and https://github.com/sonos/tract
- Wasmtime Pulley: https://docs.wasmtime.dev/examples-pulley.html

Verified at review time:

- `ort` current line is still `2.0.0-rc.*` and wraps ONNX Runtime;
- tract current line is `0.23.6` and advertises ONNX plus WebAssembly-capable deployment;
- Pulley documentation warns that compute-heavy code can be roughly an order of magnitude slower than native/Cranelift and may be unsuitable for minimum-latency compute-intensive work.

Disposition: all are spike candidates only. No runtime is foundation-pinned by Smart Search v2.

## 25.5. MiniLM model candidate

Primary source:  
https://huggingface.co/sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2

Verified:

- Apache-2.0 repository;
- multilingual sentence embeddings;
- 384-dimensional embedding space;
- official ONNX artifacts exist;
- current qint8 arm64 ONNX artifact is approximately 118 MB; full ONNX artifact is substantially larger.

Disposition: candidate only if custom semantic P1 is reached; exact repository revision, tokenizer and artifact hash must be pinned before shipping.

---

# 26. Source pack disposition

## `inkvault-implementation-foundation-handbook-v1.md`

**Authority:** normative foundation.  
**Preserved:** FTS5, Nucleo, 75 ms debounce, generation/interrupt model, no SQL in app, current-source jump, performance budgets, anti-abstraction rule, platform edge, semantic deferred.

## `inkvault-plugins-markdown-cleanup-supplement-v2.md`

**Authority:** plugin boundary research.  
**Preserved:** plugin platform inactive until P0/ADR, core/search authority remains native, current transform profile has no search/background/storage API, runtime complexity must justify itself.

## `inkvault-smart-search-supplement-v1.md`

**Disposition:** retained as lexical design basis, superseded on semantic scope, prefix behavior, correction flow, persistent semantic identity and implementation sequence.

## `inkvault-smart-search-review-v1.md`

**Disposition:** most substantive corrections accepted, with Core Spotlight narrowed to a measured optional-platform spike and unsupported lifecycle claims removed.

## `SEARCH_ARCHITECTURE_RESEARCH-20260802.md`

**Disposition:** primary reference for the successful Go implementation's actual pipeline and architecture. Its strongest transferable lesson is progressive latency/candidate budgeting, not its exact stack or coefficients.

## `SEARCH_BASICS-20260607.md`

**Disposition:** useful secondary explanation and performance hypotheses. Absolute timing/RSS claims are not accepted as InkVault evidence without reproducible benchmarks; where it conflicts in rigor with the later architecture audit, the later audit wins.

---

# 27. Final architecture statement

For a team of 1–2 maintainers, the accepted Smart Search v2 architecture is:

```text
CORE / SHIP FIRST

Nucleo navigation immediately
+ SQLite FTS5 body/title/name/path
+ safe final-token prefix in privileged fields
+ conservative RU↔EN layout handling
+ suggestion-first typo correction
+ at most one corrected lexical fallback
+ snippets + current-source jump
+ cancellation / generation stale suppression
+ high-cardinality benchmark + labeled evaluation

OPTIONAL AFTER EVIDENCE

macOS Core Spotlight semantic candidate spike
    ↓ only if insufficient
custom MiniLM semantic spike
    ↓ only if exact/simple retrieval proves insufficient
ANN
    ↓ only after real provider + plugin runtime pass
community SearchProvider API
```

The governing principle is:

> **Fast authoritative lexical search is the product. Semantic search is an optional measured enhancement, not a prerequisite, not a second authority, and not a reason to pre-build a plugin/ML platform.**

This keeps the design close to the practical responsiveness of the successful Go project while preserving InkVault's existing Rust/GPUI architecture and the maintenance budget of a very small team.
