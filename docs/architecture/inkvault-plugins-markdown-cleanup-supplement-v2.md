# InkVault — Plugin Platform Foundation Research v2

**Дата:** 2026-09-05  
**Статус:** согласованный research / architecture decision basis для plugin platform, Markdown Cleanup и будущей Obsidian compatibility  
**Проект:** InkVault  
**Команда:** 1–2 разработчика  
**Основная release-driving платформа:** macOS Apple Silicon  
**Нормативный implementation baseline:** `inkvault-implementation-foundation-handbook-v1.md`  
**Предшественник:** `inkvault-plugins-markdown-cleanup-supplement-v1.md`  
**Независимый review:** `inkvault-foundation-research-review-v1.md`  
**Scope authority после принятия:** этот v2 является основным research-документом **по аспекту plugin system / plugin-host boundary / Markdown Cleanup placement**. Handbook остаётся implementation constitution до явного ADR + handbook delta.

> Важное правило чтения: этот документ не «голосует» между v1 и review. Каждое существенное расхождение разрешено заново по действующему handbook, фактам текущего проекта, upstream evidence и стоимости поддержки для команды 1–2 человека.

---

# 0. Changelog v1 → v2

## 0.1 Решения v1, которые оставлены

Оставлены без принципиального изменения:

1. **Core owns truth and safety. Plugins own optional behavior.** Editor revision/undo, vault reconcile, save/conflicts, search authority и Git state остаются у существующих InkVault subsystems.
2. **WASM Component Model / WIT остаётся preferred candidate** для собственного InkVault plugin SDK, если P0 подтвердит activation.
3. **Отдельный `plugin-runtime` crate** допустим после activation из-за тяжёлого dependency/license/runtime graph и требования не протаскивать Wasmtime в `core`.
4. **Plugin UI v1 — host-rendered/declarative only.** Commands, Spotlight contributions, generic transform preview, notices, позднее declarative settings; без arbitrary GPUI/DOM/custom view surface.
5. **Capability-oriented authority.** Никаких raw GPUI, filesystem handles, SQLite connections, Git repository/object DB handles или core object references.
6. **Git Recovery / Version History остаются core/app** поверх уже реализованного Git engine.
7. **Первый AI Assistant остаётся app-level**, а plugin providers/tools — более поздний extension point.
8. **Obsidian compatibility — adapter at the edge**, а не модель собственного InkVault API; DOM/CM6/Electron/Node/private internals не становятся compatibility target.
9. **`pulldown-cmark 0.13.4` остаётся хорошим cleanup-local parser candidate**: ephemeral parser, source-range transforms, no full AST serialization.
10. **Phased rollout** сохраняется: feasibility → bundled dogfood → native community API → Obsidian adapter → evidence-driven expansion.

## 0.2 Решения v1, которые изменены

### A. Plugin platform больше не считается уже активированной

**Было в v1:** InkVault должен иметь один собственный WASM/WIT plugin platform.  
**Стало в v2:** WASM/WIT выбран как **preferred implementation if activated**, но activation — отдельное P0/ADR решение с честным `PASS / DEFER / REJECT`.

Почему: handbook явно держит plugins deferred и требует ADR для нового execution/runtime surface. Zed доказывает жизнеспособность класса решений, но не economics конкретно InkVault.

### B. WIT v0.1 переделан в pure one-shot `DocumentTransform`

**Было в v1:** guest получает live `document` resource, вызывает `snapshot()` и может вызвать `apply-edits()`.  
**Стало в v2:** host заранее строит immutable invocation value; guest делает один `run(input) -> output`; **только host создаёт trusted `TransformPlan` и применяет edits**.

Почему: foreground владеет mutable `Document`; live guest→host mutation создаёт reentrancy/RPC/lifetime/cancellation surface, который не нужен первому workload.

### C. Удалён второй mutation path

**Было:** transform может либо вернуть `TransformPlan`, либо сразу вызвать `editor.apply-edits`.  
**Стало:** все `document-transform` v0.1 только возвращают proposal; host — единственный mutation authority.

### D. Cleanup больше не заложник runtime decision

**Было:** Markdown Cleanup = bundled WASM plugin как уже принятое placement.  
**Стало:** cleanup engine сначала проектируется **runtime-independent pure transform**. Если P0 проходит — тот же engine собирается как bundled WASM conformance workload. Если P0 откладывается/провален — cleanup всё равно можно ship'ить через native adapter без изменения core safety boundary.

### E. `Normalize` очищен от destructive semantics

Из `Normalize` убраны link stripping/endnotes, wikilink flattening, Base64 removal, heading/emphasis/highlight stripping и nested-list flattening. Всё это относится к **Simplify** или отдельным explicit destructive options.

### F. Raw HTML в v1 полностью protected

Удалена двусмысленность «HTML protected, но data URI внутри HTML иногда редактируется». В v1 cleanup raw HTML/HTML blocks byte-identical.

### G. Cranelift больше не считается автоматическим fallback на macOS

Pulley — first packaging candidate. Cranelift — conditional candidate **только после signed/notarized/Gatekeeper execution smoke** с exact entitlements. Если Pulley слишком медленный, а Cranelift packaging/security gate неприемлем — P0 может честно завершиться `DEFER/REJECT`.

### H. `5 s timeout` больше не описывается как полный end-to-end guarantee

Epoch/fuel ограничивают running Wasm, но не спасают от indefinitely blocking host calls. V0.1 поэтому специально минимизирует imports и не делает live host RPC.

### I. Threat model уточнён

In-process Wasmtime — capability/data-safety boundary против обычных buggy/overreaching plugins, но **не process-isolation promise против runtime exploit**. Marketplace/hostile-input model требует повторного review execution boundary.

### J. WASI/Tokio exception стала evidence-driven

Не принимается заранее ни «Tokio обязателен», ни «WASI не нужен». P0 обязан inspect actual component imports и Cargo graph. Только если стандартный WASIp2 authoring path реально требует `wasmtime-wasi`, ADR может разрешить scoped transitive Tokio внутри `plugin-runtime`; direct Tokio use application code остаётся запрещён.

### K. WIT v0.1 не является public ABI promise

P0/P1 profile — experimental/internal. External compatibility promise появляется только перед P2 после sample plugins и conformance corpus.

## 0.3 Почему review принят не целиком механически

Review принят там, где его вывод напрямую следует из handbook ownership/safety model или подтверждён upstream. Несколько формулировок review дополнительно ужаты:

- guest **не обязан получать даже `document-id` и `revision` как authority fields** в WIT v0.1; host сам привязывает invocation к trusted `DocumentId + Revision` и сам строит `TransformPlan`;
- `destructive: bool` также не используется как guest-controlled основание для auto-apply: preview/apply policy принадлежит host;
- P0 не начинает с обязательного `wasmtime-wasi`; сначала inspecting imports минимального real component;
- `Normalize` v1 не получает отдельную line-ending rewrite feature: existing handbook уже бережно сохраняет mixed source bytes, поэтому cleanup не должен делать whole-document line-ending normalization без отдельной продуктовой причины.

## 0.4 Что остаётся отдельным supplement/spike

До реализации или публичного обещания отдельно нужны:

1. **ADR/P0 plugin-runtime feasibility** — спецификация дана в §6; результат должен быть фактическим, не бумажным.
2. **Obsidian corpus supplement** — adoption scan, C0–C4 classification, static imports, settings API usage, DOM/CM6/Node/Electron dependency profile.
3. **Obsidian legal supplement** — отдельная юридическая оценка planned compatibility validation/marketing; research не является legal advice.
4. **P3 JS runtime benchmark** — QuickJS-inside-WASM vs native out-of-process QuickJS на реальном curated corpus.
5. **Community install/security supplement перед P2** — package size caps, update grants, storage quota, crash-loop recovery, scheduler choice и hostile-input posture.
6. **Network/secrets/tool contract** перед AI provider plugins или `network.http` capability.

---

# 1. Итоговое решение v2

## 1.1 Двухступенчатая архитектурная формулировка

### Decision A — activation

> **Plugin platform не является активированной частью текущего foundation, пока P0 feasibility ADR не получил PASS и команда явно не приняла activation.**

Это сохраняет действующий handbook: plugin/runtime/script execution surface — deferred/ADR-level change.

### Decision B — implementation if activated

> **Если plugin platform активируется, preferred native InkVault architecture = WebAssembly Component Model / WIT на Wasmtime, с host-owned semantic boundaries и без передачи core objects в guest.**

Почему именно этот candidate:

- typed, versionable interface boundary;
- generated bindings вместо собственного pointer ABI;
- language-neutral path;
- естественная capability/world model;
- возможность оставить product semantics стабильными при смене runtime topology;
- актуальный Zed production extension workflow использует `wasm32-wasip2`;
- upstream Zed experiment дополнительно подтверждает техническую возможность JS runtime внутри wasm component, но **не** делает это обязательным InkVault design.

## 1.2 Основной invariant

> **Core owns truth and safety. Plugins own optional behavior.**

Следствия:

- plugin не владеет editor/vault/search/save/Git state;
- plugin не получает mutable `EditorDocument`;
- plugin output = proposal, host validates + applies;
- stale revision никогда не «подстраивается» к новому source;
- plugin parser не становится Markdown authority;
- plugin failure не блокирует vault open/save/search/Git;
- plugin runtime не нужен для чтения и сохранения пользовательских notes.

## 1.3 Решение по activation economics

Markdown Cleanup **не является достаточным единственным основанием** построить platform. Он является хорошим conformance workload, потому что показывает реальную полезность узкого API.

Activation оправдана, если P0 показывает одновременно:

1. packaging/runtime path приемлем;
2. runtime cost приемлем;
3. WIT boundary остаётся узким без private escape hatches;
4. поддержка зависимости/SDK не выглядит непропорциональной команде;
5. есть ожидаемый набор optional/community features сверх одного cleanup.

Если это не выполняется, правильное решение — оставить plugin architecture как future candidate, а optional transforms ship'ить native через тот же `TransformPlan` seam.

---

# 2. Evidence model и authority

## 2.1 Project authority

Для этого research порядок решения конфликтов:

1. `inkvault-implementation-foundation-handbook-v1.md` — текущая implementation constitution;
2. фактическая реализованная архитектура/репозиторий/lockfile/tests;
3. этот v2 — research rationale и basis для plugin-specific ADR/handbook delta;
4. primary upstream docs/pinned dependency behavior;
5. supplement v1 и review v1 — historical inputs.

## 2.2 Действующие ограничения handbook, которые plugin design обязан сохранить

- mutable `Document` foreground-owned;
- background work получает immutable snapshots;
- UI foreground не выполняет blocking work;
- stale-capable operations несут revision/generation;
- source bytes — authority;
- tree-sitter не переписывает source и не сериализует Markdown обратно;
- save/conflict path имеет отдельную expected-base safety модель;
- Tokio/general runtime addition = ADR-level;
- macOS release требует Developer ID signing, hardened runtime, notarization и stapling;
- small-team principle: abstractions/crates добавляются только за реальный maintenance benefit.

## 2.3 Upstream facts, перепроверенные 2026-09-05

### Wasmtime

- `48.0.1` опубликован 2026-08-24; docs.rs уже показывает `49.0.0-rc.1` от 2026-09-05. Поэтому `48.0.1` — **current stable candidate during this review**, а не вечный `latest`.
- `wasmtime-wasi 48.0.1` напрямую зависит от Tokio `^1.51.1`.
- Wasmtime docs прямо говорят: epochs/fuel **не помогают**, если Wasm заблокирован внутри host call.
- Pulley docs предупреждают примерно о `~10x` slowdown относительно native/Cranelift для compute-heavy work.
- upstream issue `#11989 Support mmap flag MAP_JIT for MACOS` остаётся open на дату проверки.

### Apple hardened runtime

Apple документирует, что hardened runtime по умолчанию запрещает writable+executable JIT memory; `com.apple.security.cs.allow-jit` разрешает JIT path через `MAP_JIT`. Это делает exact signed/notarized app smoke архитектурным gate, а не release-polish detail.

### Zed

- официальная extension документация использует `wasm32-wasip2`;
- capabilities — first-class concept;
- `embedded_gpui` прямо помечен experimental spike, а не supported API;
- `embedded_gpui_js` компилирует `rquickjs = 0.12` только под wasm32 и комментирует, что QuickJS compiled into the component.

Вывод: QuickJS-inside-WASM **feasible**, но production suitability для InkVault Obsidian corpus пока unknown.

### Obsidian

- public `obsidian-api` package на дату проверки = `1.13.2`;
- declarative `getSettingDefinitions()` требует Obsidian `1.13.0+`;
- current Terms last updated 2025-02-20 содержат restriction на reverse engineering и access to develop a competing product/service, с узкой оговоркой о non-commercial third-party plugin development. Поэтому black-box parity work/marketing требует legal review.

### pulldown-cmark

- docs.rs current line показывает `0.13.4`;
- `Parser::into_offset_iter()` выдаёт `(Event, Range)` source mappings;
- `ENABLE_WIKILINKS` описан как Obsidian-style Wikilinks;
- extensions также включают tables, task lists, YAML metadata, math и др.

Это достаточно, чтобы использовать библиотеку как **candidate for explicit command-local analysis**, но не как доказательство полной Obsidian Markdown equivalence.

---

# 3. Placement: core, app, native utility или plugin

## 3.1 Rule of placement

> Если функция нужна для data safety, identity, persistence, reconciliation или fundamental UX shell — core/app. Если это optional behavior, который безопасно выражается через bounded semantic input/output — кандидат на plugin.

| Функция | Placement v2 | Почему |
|---|---|---|
| Editor revision/undo | core | authoritative correctness |
| Generic batch transaction | core | safety primitive, нужен и без plugins |
| Vault/save/conflicts/reconcile | core | user-data authority |
| Search/index authority | core/search-index | foundation service |
| Existing Git engine | core | уже privileged subsystem |
| Git Recovery / Version History restore | core/app | coordination Git + identity + save/conflict |
| `TransformPlan` preview/apply bridge | core/app boundary | generic host safety seam |
| Markdown Cleanup transform engine | runtime-independent utility module/crate | pure optional transform |
| Markdown Cleanup execution | native before/without P0; bundled WASM after P0 PASS | не блокировать feature platform decision |
| Word count / slugify / export helpers | plugin candidates after P2 | optional bounded behavior |
| Plugin manager/runtime | app + `plugin-runtime` | platform infrastructure |
| First-party Assistant UX | app | Spotlight/context/privacy/cancel/streaming |
| AI providers/tools | future plugin extension point | после network/secrets/tool contracts |
| Obsidian compatibility | future edge adapter | не определяет native InkVault API |

## 3.2 Почему Git Recovery не plugin

Git Recovery относится к restoration/user-data correctness, а не просто «команде меню». Он должен связать:

- historical Git content;
- current file/document identity;
- current revision/fingerprint;
- save/conflict semantics;
- actual user-data write path.

Плагинизация потребовала бы либо raw Git/filesystem authority, либо специального раздутого `version-control` API ради одной функции. Для 1–2 maintainers это хуже существующего core/app orchestration.

## 3.3 Почему Cleanup — хороший dogfood, но плохой единственный business case

Cleanup требует ровно того interface, который полезно проверить:

```text
immutable source snapshot
→ pure transform
→ byte-range proposal
→ host validation
→ preview
→ one revision-guarded transaction
```

Но Wasmtime/WIT/packaging/permissions/diagnostics не должны существовать **только** ради этого workload. Поэтому implementation separation обязательна.

---

# 4. Plugin architecture после P0 PASS

## 4.1 Topology

```text
InkVault / GPUI foreground
│
├─ AppModel / Documents / Vault / Search / Git / Settings
│      authoritative mutable state
│
├─ TransformHost
│      snapshot invocation
│      validate output
│      create trusted TransformPlan
│      preview/apply
│
└─ PluginRuntimeGateway
       bounded queue
       no GPUI types
       no core object handles
       │
       ▼
   crates/plugin-runtime
       shared Wasmtime Engine
       P0/P1 serial worker allowed
       Store/instance scoped to plugin execution model
       no direct app/core mutation
       │
       └─ WASM Component
            export document-transform.run(...)
```

## 4.2 Dependency direction

После activation:

```text
app  ─────────────► core
 │                  ▲
 ├──────────────► search-index
 │
 └──────────────► plugin-runtime
                       │
                       └── MUST NOT depend on GPUI/core/search-index
```

`app`/gateway превращает guest DTO в existing domain operation. `plugin-runtime` знает WIT/runtime types, но не InkVault document internals.

## 4.3 Why a separate `plugin-runtime` crate is justified

Handbook запрещает crate theater, но здесь граница реальная:

- Wasmtime/Component Model dependency graph;
- license/build/binary auditing;
- platform-specific engine configuration;
- resource limits and trap handling;
- possibility of future helper-process move without pulling editor/vault internals.

Не создавать рядом `plugin-domain`, `plugin-core`, `plugin-manager-core`, `plugin-api-core` до фактического давления.

## 4.4 P0/P1 concurrency

Для первых фаз разрешён один serial plugin worker:

- no plugin call on GPUI thread;
- bounded request queue;
- one active invocation at a time globally is acceptable for bundled-only P1;
- no core/app mutable borrow or domain lock held while guest executes.

Перед P2 community release queueing нужно измерить заново. Один slow plugin не должен навсегда стать head-of-line blocker для остальных.

---

# 5. Security and trust model

## 5.1 Security promise v1

### Мы обещаем

- guest не получает InkVault authority по умолчанию;
- input/output bounded и validated;
- note mutation идёт только через revision-guarded host transaction;
- no vault fs/network/process/raw sockets by default;
- plugin trap/time/memory failure не должен повреждать source или ломать обычный vault lifecycle;
- bundled plugin не имеет private bypass around public contract.

### Мы НЕ обещаем

- process-level containment против exploit внутри Wasmtime/Cranelift/runtime implementation;
- safe execution arbitrary hostile marketplace input без повторного threat-model review.

In-process WASM снижает authority и blast radius обычных guest bugs, но процесс остаётся общим.

## 5.2 Trust classes

После community phase:

```text
BundledFirstParty
CommunityLocal
ObsidianImported
```

Trust class не отменяет capability enforcement.

## 5.3 V0.1 capability model

У `DocumentTransform` v0.1 **нет общего `editor.read`/`editor.write` capability API**.

Сам факт invocation даёт одно narrow grant:

```text
document.transform(current immutable input)
```

Guest получает value, а не editor authority. Output — proposal, не write permission.

General capabilities (`vault.read`, `vault.write`, `metadata.read`, storage, workspace, network) появляются только под реальные P2+ use cases.

## 5.4 Reentrancy invariant

На будущее, даже когда host imports появятся:

> Host MUST NOT hold core/app mutable borrow, mutex or domain lock while executing guest code. Guest-triggered host operation MUST NOT synchronously wait on work that waits back on the same plugin invocation.

V0.1 специально устроен так, чтобы это правило почти не приходилось реализовывать: один value-in/value-out call без mutable imports.

---

# 6. ADR/P0 Feasibility Spec — Wasmtime / Pulley / Cranelift / WASI

## 6.1 Цель P0

P0 отвечает на один вопрос:

> **Стоит ли InkVault активировать plugin runtime сейчас, и может ли выбранный Wasmtime Component Model path безопасно и поддерживаемо ship'иться в реальном macOS release bundle?**

P0 — decision spike, а не «первая версия marketplace».

## 6.2 Scope P0

Обязательные artifacts:

1. tiny WIT `DocumentTransform` world из §7;
2. no-op component;
3. runtime-independent cleanup engine;
4. тот же cleanup engine, собранный как component;
5. minimal `plugin-runtime` spike crate;
6. exact Cargo metadata/tree/license outputs;
7. actual component import inspection;
8. Pulley benchmark;
9. Cranelift benchmark только если Pulley не удовлетворяет budget или нужен для comparison;
10. signed/notarized macOS app bundle smoke для каждого engine candidate, который рассматривается для ship;
11. ADR outcome `PASS / DEFER / REJECT`.

## 6.3 Explicit non-goals P0

Не делать:

- plugin manager UI;
- community install/update;
- marketplace;
- general permissions dialog;
- vault/metadata/workspace WIT;
- plugin settings;
- events/background callbacks;
- Obsidian QuickJS runner;
- arbitrary UI;
- network/secrets;
- hot reload.

Если spike начинает требовать эти поверхности, scope уже сорван.

## 6.4 Test matrix

### Runtime engine

| Variant | Цель |
|---|---|
| Pulley | first packaging-safe candidate; measure real cost |
| Cranelift | conditional candidate; measure only with exact macOS packaging/security gate |

### Guest environment

| Variant | Цель |
|---|---|
| no/custom-WASI imports if viable | проверить, насколько чистым может быть transform-only component |
| standard WASIp2 minimal host if real Rust authoring requires it | проверить DX, dependency graph и transitive Tokio reality |

P0 не должен заранее «выиграть» один из вариантов. Сначала built artifact, затем import graph.

## 6.5 Gate 1 — repository/runtime isolation

**PASS, если:**

- `plugin-runtime` не импортирует GPUI/core/search-index;
- app foreground только enqueue + apply result;
- runtime work выполняется на dedicated worker;
- no Wasmtime/WIT types в `core` public signatures;
- cleanup native adapter и WASM adapter используют один semantic `TransformPlan` seam.

**FAIL, если:**

- для полезного transform требуется передать mutable editor/core object;
- runtime начинает диктовать editor/vault ownership;
- приходится добавлять private API для bundled cleanup.

## 6.6 Gate 2 — toolchain/dependency graph

На pinned Rust `1.98.0`:

- spike workspace собирается `--release --locked`;
- exact Wasmtime line выбирается только после P0;
- `default-features = false` и features минимальны по observed need;
- `cargo tree`/`cargo metadata` фиксируют реальный graph;
- `cargo deny`/license review проходит project policy или формирует отдельный explicit exception;
- measured binary size/build-time delta записан в ADR.

### Tokio sub-gate

1. Build real transform component.
2. Inspect imports.
3. Если host может не тянуть `wasmtime-wasi` без ухудшения практического Rust authoring — Tokio exception не нужен.
4. Если standard WASIp2 host реально нужен — допускается **только scoped transitive exception** внутри `plugin-runtime` после ADR.
5. InkVault application code MUST NOT import Tokio, spawn its runtime или expose Tokio types.

**FAIL/defer**, если dependency/runtime graph заставляет менять общий application scheduler/lifecycle ради transform-only plugin API.

## 6.7 Gate 3 — macOS hardened runtime packaging

Это блокирующий gate.

Для каждого candidate engine, который может попасть в shipping config:

1. release build;
2. exact production entitlements;
3. Developer ID signature;
4. hardened runtime enabled;
5. notarization succeeds;
6. stapling succeeds;
7. artifact запускается через normal Gatekeeper path, не только из dev shell;
8. packaged app loads component;
9. component executes no-op and cleanup fixture;
10. app remains usable after guest trap/time limit.

### Pulley decision

Pulley — first candidate, потому что он не требует native JIT performance path. Но «Pulley значит JIT problem solved» **не считается доказанным**, пока packaged app smoke не пройден.

### Cranelift decision

Cranelift не считается accepted fallback автоматически.

Если exact release path требует `com.apple.security.cs.allow-jit` или иной runtime exception, ADR обязан явно записать:

- entitlement;
- зачем он нужен;
- security consequence;
- почему Pulley недостаточен;
- successful notarized smoke evidence.

Если required entitlement/process-authority expansion для продукта неприемлем — Cranelift gate = FAIL, даже если benchmark быстрый.

## 6.8 Gate 4 — execution limits and failure recovery

P0 обязан доказать минимум:

- guest linear-memory/resource limiter реально срабатывает;
- epoch/fuel interruption прерывает intentional infinite compute loop;
- trap не poison'ит последующий invocation;
- faulted guest не мутирует document, потому что plan ещё не применён;
- app/vault remains usable after timeout/trap;
- request queue bounded;
- no foreground blocking wait.

### Important timeout wording

`hard deadline` не называть end-to-end guarantee, если component может входить в blocking host/WASI calls. Wasmtime docs прямо предупреждают, что epochs/fuel не wake blocking host call.

Поэтому P0 v0.1 должен:

- иметь zero custom blocking host imports;
- минимизировать WASI imports;
- не preopen filesystem/network/process;
- отдельно проверить, что реально оставшиеся imports не дают unbounded blocking path.

## 6.9 Gate 5 — performance

Reference host — тот же класс, что handbook: M2-class / 16 GB / local SSD / release build.

P0 starting thresholds — **не handbook SLO**, а decision thresholds:

```text
foreground dispatch/enqueue work:         p95 < 1 ms
warm no-op transform round-trip:          p95 < 10 ms
1 MiB cleanup transform:                  p95 < 300 ms
5 MiB cleanup transform:                  p95 < 1.0 s
foreground recurring task caused by it:   never > handbook 8 ms limit
```

Почему no-op gate v2 = `<10 ms`, а не жёсткие `<5 ms`: цель P0 — понять platform viability, а не оптимизировать utility command ниже frame budget; foreground всё равно не ждёт guest. Если measured warm no-op стабильно 5–10 ms, это не должно само по себе отвергнуть архитектуру.

Дополнительно записать:

- cold compile/instantiate;
- warm invocation;
- RSS/linear-memory peak;
- source copy/lift cost;
- plan lower/copy cost;
- binary size delta.

**Pulley PASS:** 5 MiB transform проходит user-invoked utility budget и UI remains responsive.  
**Pulley FAIL:** workload явно неприемлем по UX/CPU/RSS; тогда только Cranelift sub-gate может спасти activation.

## 6.10 Gate 6 — authoring/tooling sanity

Минимальный Rust guest должен:

- собираться pinned documented commands;
- не требовать ручного ABI pointer glue;
- генерировать bindings из WIT;
- иметь reproducible package artifact;
- позволять написать no-op + cleanup без runtime-specific private hooks.

**FAIL/defer**, если first useful plugin требует brittle bespoke componentization steps, которые команда не сможет документировать/поддерживать.

## 6.11 Gate 7 — semantic API adequacy

Bundled cleanup через WIT должен:

- получать только immutable input;
- вернуть корректный proposal;
- не просить path/fs/core parser/private editor access;
- пройти stale-plan host test;
- пройти malicious-range host test;
- применяться одной editor transaction;
- дать exact Undo.

Если для cleanup уже нужен escape hatch, API design не готов.

## 6.12 Stop criteria

P0 обязан уметь закончиться неуспехом. `DEFER/REJECT`, если выполняется хотя бы один material condition:

- no acceptable signed/notarized macOS execution path;
- Pulley слишком медленный, а Cranelift security/packaging trade-off неприемлем;
- dependency/binary/build cost явно непропорционален;
- authoring toolchain слишком хрупкий;
- transform API требует private core escape hatches;
- runtime complexity заметно превышает ожидаемую value optional/community features;
- upstream/tooling churn делает maintenance unrealistic для 1–2 людей.

## 6.13 P0 ADR result states

### PASS

Активировать P1 bundled-only plugin subsystem. Exact engine/Wasmtime/WASI/Tokio decisions фиксируются из measured result.

### DEFER

Сохранить WIT/TransformPlan design как future candidate; Cleanup ship'ить native; не создавать community ABI promise.

### REJECT

Отказаться от текущего in-process Wasmtime architecture для ближайшего roadmap. Reopen alternatives только при новых requirements/evidence.

---

# 7. WIT v0.1 — concrete minimal `DocumentTransform`

## 7.1 Design goals

V0.1 должен доказать ровно один useful contract:

```text
host-owned immutable source
→ guest pure transform
→ bounded source edits
→ host-owned TransformPlan
```

Он **не** должен заранее решать vault API, settings, events, storage, UI, network или Obsidian lifecycle.

## 7.2 Intentional omissions

Нет:

- `resource document`;
- `snapshot()` import;
- `apply-edits()` import;
- filesystem/vault API;
- metadata API;
- workspace API;
- plugin storage;
- event subscriptions;
- arbitrary logging import;
- async functions;
- streams/futures;
- direct mutation capability.

## 7.3 WIT source

```wit
package inkvault:document-transform@0.1.0;

interface document-transform {
    enum line-ending {
        lf,
        crlf,
    }

    /// One immutable invocation prepared by the host.
    /// `command-id` selects one transform declared by the plugin manifest.
    record transform-input {
        command-id: string,
        source: string,
        preferred-line-ending: line-ending,
    }

    /// UTF-8 byte range in the original `source` value.
    record text-edit {
        start-byte: u64,
        end-byte: u64,
        replacement: string,
    }

    record warning {
        code: string,
        message: string,
    }

    /// Guest proposal only. This is not an editor transaction and carries
    /// no trusted document identity or revision.
    record transform-output {
        edits: list<text-edit>,
        summary: string,
        warnings: list<warning>,
    }

    variant transform-error {
        unsupported-command(string),
        unsupported-input(string),
        policy-limit(string),
        failed(string),
    }

    run: func(input: transform-input) -> result<transform-output, transform-error>;
}

world document-transform-plugin {
    export document-transform;
}
```

## 7.4 Почему в WIT нет `document-id` и `revision`

Они нужны host'у для stale protection, но **guest не является authority** для этих значений.

Host already knows:

```text
DocumentId D
Revision R
snapshot bytes S
```

Он вызывает guest на `S`, а после ответа сам прикрепляет `D + R` к `TransformPlan`.

Преимущества:

- guest не может «подменить» target/revision;
- WIT меньше связан с InkVault internal identity model;
- один и тот же transform проще тестировать pure input/output;
- future helper-process execution не меняет semantics.

## 7.5 Почему нет `destructive: bool`

Guest-controlled `destructive=false` нельзя использовать как safety promise.

Preview policy — host/product-owned. Guest может только вернуть warnings. В P1 safest default:

> **все document transforms проходят generic preview**, пока конкретный bundled command не получит отдельное evidence-based allowlist решение для auto-apply.

Это означает, что первый Cleanup Normalize тоже можно preview'ить. Auto-apply не нужен для доказательства платформы.

## 7.6 Manifest contribution v0.1

Минимум можно оставить declarative:

```toml
id = "inkvault.markdown-cleanup"
name = "Markdown Cleanup"
version = "0.1.0"
api = "inkvault:document-transform@0.1.0"
kind = "wasm-component"

[[commands]]
id = "markdown.cleanup.normalize"
title = "Clean Markdown: Normalize"
kind = "document-transform"

[[commands]]
id = "markdown.cleanup.simplify"
title = "Clean Markdown: Simplify"
kind = "document-transform"
```

Не добавлять generic settings/capability arrays только ради будущего. V0.1 command type сам определяет допустимую interaction shape.

---

# 8. Host-side `TransformPlan` boundary

## 8.1 Trusted invocation state

Перед worker dispatch foreground/app получает current snapshot:

```rust
pub struct TransformInvocation {
    pub plugin_id: PluginId,
    pub command_id: TransformCommandId,
    pub document_id: DocumentId,
    pub expected_revision: Revision,
    pub source: Arc<str>,
    pub preferred_line_ending: LineEnding,
}
```

`source` может быть получен из immutable rope snapshot вне guest boundary. Exact internal representation не должен протекать в WIT.

## 8.2 Guest output DTO

`plugin-runtime` преобразует WIT output в runtime DTO без доступа к editor:

```rust
pub struct GuestTransformOutput {
    pub edits: Vec<GuestTextEdit>,
    pub summary: String,
    pub warnings: Vec<GuestWarning>,
}
```

Это всё ещё untrusted proposal.

## 8.3 Trusted host plan

После validation host создаёт:

```rust
pub struct TransformPlan {
    pub source: TransformSource,
    pub document_id: DocumentId,
    pub expected_revision: Revision,
    pub edits: Vec<SourceTextEdit>,
    pub summary: String,
    pub warnings: Vec<TransformWarning>,
    pub preview_policy: PreviewPolicy,
}

pub struct TransformSource {
    pub plugin_id: PluginId,
    pub command_id: TransformCommandId,
}

pub struct SourceTextEdit {
    pub range: std::ops::Range<SourceOffset>,
    pub replacement: String,
}

pub enum PreviewPolicy {
    Always,
    HostMayAutoApply,
}
```

`document_id`, `expected_revision`, `source plugin/command` и preview policy берутся из trusted host invocation/manifest policy, **не из guest output**.

## 8.4 Generic core transaction primitive

Независимо от runtime:

```rust
pub fn apply_batch_as_transaction(
    &mut self,
    expected_revision: Revision,
    edits: &[SourceTextEdit],
    origin: EditOrigin,
    undo_label: &str,
) -> Result<EditOutcome, ApplyEditError>;
```

Требования:

- current revision must equal expected;
- offsets valid UTF-8 boundaries;
- `start <= end`;
- ranges inside source;
- edits non-overlapping;
- deterministic sort/application order;
- exactly one undo transaction;
- normal Dirty/autosave/conflict path afterward;
- no direct rope mutation from plugin code.

## 8.5 Validation layers

### Runtime boundary validation

До создания plan:

- checked `u64 -> usize`;
- input/output size policy;
- edit count policy;
- replacement bytes policy;
- string length policy;
- valid UTF-8 is guaranteed by WIT string but offsets still need source boundary validation;
- non-overlap.

### Foreground apply validation

Непосредственно перед apply повторить safety-critical checks against current document/revision. Worker validation не заменяет stale guard.

## 8.6 Provisional P0/P1 limits

Это starting caps, не eternal API guarantees:

```text
max transform input source:        8 MiB
max edit count:                    50,000
max total replacement bytes:       8 MiB
max single replacement bytes:      2 MiB
max summary bytes:                 4 KiB
max warnings:                      64
max warning code bytes:            128
max warning message bytes:         2 KiB
max command-id bytes:              256
```

Почему нужны caps уже сейчас: Store memory limiter не защищает от pathological canonical-ABI output/list sizes и host-side allocations.

Если 8 MiB note limit оказывается продуктово плохим, его меняют по benchmark, а не молча снимают все bounds.

## 8.7 Preview/apply flow

```text
foreground snapshot @ R
→ worker/guest run
→ GuestTransformOutput
→ host validate
→ TransformPlan(document D, expected R)
→ foreground checks current revision
→ generic preview
→ user Apply
→ revision checked again
→ one batch transaction
→ Dirty
→ normal autosave/save/conflict system
```

Если документ изменился во время preview — Apply возвращает stale; host не пытается автоматически rebase guest ranges.

---

# 9. Runtime limits, WASI and lifecycle

## 9.1 Default WASI authority

Если WASI вообще нужен конкретному P0 guest toolchain, default context:

- no preopened vault directory;
- no arbitrary filesystem;
- no inherited environment secrets;
- no sockets/network;
- no child process;
- no process handles;
- bounded stdout/stderr only if needed for diagnostics;
- clocks/random только если required by standard library/toolchain and proven bounded.

InkVault data всегда приходит custom invocation value, не через OS path.

## 9.2 Epoch/fuel

Use epochs as lightweight interruption candidate; fuel — deterministic/security/conformance tool where useful.

Нормативное уточнение:

> Guest execution deadline is not an end-to-end cancellation guarantee if guest can block inside a host function.

Для V0.1 лучший способ снизить риск — **не иметь таких host functions**.

## 9.3 Memory

`128 MiB/plugin` из v1 остаётся **benchmark hypothesis**, не final SLO. P0 должен измерить 100 KiB / 1 MiB / 5 MiB source + parser + output plan peak и выбрать cap с запасом.

PASS требует finite cap, который реально trap/fails gracefully.

## 9.4 Lifecycle P1

Bundled-only минимум:

```text
Discovered
→ Validated
→ Disabled
→ Starting
→ Active
→ Faulted
```

Rules:

- manifest/API checked before activation;
- no plugin failure blocks vault open;
- repeated startup failure = session circuit breaker/disable;
- disable drops host registrations;
- no automatic hot reload.

Community package/install lifecycle относится к P2, не P1.

---

# 10. Markdown Cleanup v2 semantics

## 10.1 Architectural placement

Core owns only generic transaction/plan safety seam.

Cleanup implementation:

```text
CleanupInput(source, options)
→ CleanupOutput(edits, stats, warnings)
```

No GPUI, no editor object, no filesystem, no Git, no SQLite, no core parser tree.

Adapters:

```text
native command adapter
WASM DocumentTransform adapter
```

После P0 PASS bundled WASM становится canonical shipping path; native path можно оставить только для tests/fallback/dev comparison, а не как второй пользовательский semantics implementation.

## 10.2 Parser candidate

`pulldown-cmark 0.13.4` остаётся preferred cleanup-local parser candidate, потому что даёт source offsets и нужные extensions.

Он не становится authoritative parser InkVault.

Invariant:

> All edits target byte ranges of original immutable source. No full Markdown AST reserialization.

## 10.3 Protected ranges v1

Byte-identical в Normalize и Simplify, если отдельный operation прямо не добавлен позднее:

- fenced code + fences;
- inline code;
- YAML frontmatter;
- tables;
- raw HTML / HTML blocks;
- math;
- parser-unknown/malformed region, если transform не может confidently определить границы.

Raw HTML **не мутируется** в v1.

## 10.4 Normalize — реально conservative

Цель: cosmetic/canonical source changes без намеренного удаления information/navigation structure.

V1 Normalize может включать:

### Canonical unordered list marker

`*`, `+`, `-` real unordered list markers → `-`, сохраняя:

- task marker;
- nesting;
- ordered lists;
- indentation.

### Safe prose horizontal whitespace

Collapse repeated horizontal whitespace только в parser-confirmed plain prose ranges, при этом:

- no code/frontmatter/table/HTML/math;
- no list indentation change;
- no hard-break semantic loss;
- no blank-line restructuring.

### Hard breaks

Если whitespace cleanup затрагивает two-space hard break, semantics MUST remain hard break; допустим explicit backslash form только если corpus tests подтверждают desired source policy.

### Что Normalize v1 НЕ делает

- no Markdown link stripping;
- no endnote conversion;
- no wikilink flattening;
- no Base64 data removal;
- no heading marker removal;
- no emphasis/strike/highlight delimiter removal;
- no nested-list flatten;
- no whole-document line-ending rewrite.

Initial release previews Normalize too. Auto-apply — отдельное позднее UX decision после corpus confidence.

## 10.5 Simplify — explicitly lossy

Simplify всегда preview-required и может предлагать отдельные explicit operations:

- Markdown links → plain text;
- Markdown links → endnote representation;
- wikilinks → plain-text annotation;
- embedded wikilink flattening, только по чётко заданной policy;
- ATX heading marker removal;
- Setext underline removal;
- strong/emphasis marker removal;
- strikethrough marker removal;
- Obsidian `==highlight==` delimiter removal;
- nested-list flattening;
- Markdown data URI link/image removal.

## 10.6 Base64/data URI

V1 mutates only syntactically recognized **Markdown** link/image destinations.

Не делать arbitrary base64 regex scan.

Не трогать raw HTML `src=`/`href=` в v1.

Image cleanup must preserve useful alt text where policy says so; empty image syntax removal is explicit and counted in preview stats.

## 10.7 Wikilinks

`ENABLE_WIKILINKS` — parser help, а не guarantee полной Obsidian equivalence.

Golden corpus обязателен для:

- `[[target]]`;
- `[[target|alias]]`;
- heading/fragments;
- embeds;
- escapes/malformed brackets;
- adjacent/nested formatting.

## 10.8 Highlight overlay

`==highlight==` можно обрабатывать tiny scanner только внутри parser-confirmed plain-text ranges. Scanner никогда не пересекает protected ranges.

## 10.9 Tests

### Pure transform

- no panic on malformed Markdown;
- UTF-8 edit boundaries;
- non-overlap;
- Normalize idempotence;
- Simplify idempotence where operation semantics allow;
- CRLF/source line endings preserved unless exact edit needs insertion;
- code/frontmatter/table/HTML/math byte-identical;
- hard breaks preserved;
- nested lists unchanged Normalize;
- flatten only Simplify;
- duplicate URL endnote numbering deterministic;
- Base64 inside code/HTML untouched;
- real Markdown data URI handled only under chosen Simplify operation;
- random UTF-8/property corpus.

### Host integration

- native and WASM adapters produce equivalent semantic edit plan on same fixtures;
- malicious out-of-range/overlap plan rejected;
- stale revision rejected;
- one transaction/one Undo exact source;
- normal Dirty/autosave/conflict unchanged;
- timeout/trap leaves source untouched;
- 5 MiB performance fixture.

---

# 11. Public API lifecycle

## 11.1 P0/P1 = experimental/internal

`inkvault:document-transform@0.1.0` в P0/P1 — schema version, но **не external stability promise**.

Bundled plugin can break with app during P1.

## 11.2 Before P2 external release

Сделать 3–5 plugins только через proposed public surface:

- Word Count;
- frontmatter helper;
- export/selection helper;
- link inspector;
- Markdown Cleanup.

Если они постоянно требуют private escape hatches — API не публиковать.

## 11.3 First stable external profile

Перед community release manifest должен указывать supported API/profile/min app compatibility. CI хранит conformance fixtures.

Не обещать N-2/N-3 compatibility заранее. Для маленькой команды поддерживать ровно фактически объявленный range.

## 11.4 Runtime updates != WIT updates

Wasmtime security/patch upgrade может выполняться независимо от WIT version, если observable WIT semantics не меняются.

Upgrade требует:

- runtime regression tests;
- packaged macOS smoke;
- bundled/sample conformance;
- license/dependency recheck.

---

# 12. Community plugin phase P2 — boundaries, не implementation now

## 12.1 Install path safety

Перед P2:

- selected directory = input only;
- manifest/artifact validated before activation;
- package copied atomically into InkVault app-data;
- installed bytes immutable per version;
- execute installed copy, not arbitrary Downloads/dev location;
- no path escape/symlink traversal;
- package size/manifest string/count caps;
- compile/validation off foreground;
- bounded compile queue.

## 12.2 Permission updates

```text
same/lower authority -> may update under existing grant
new privileged authority -> disabled/pending approval until user confirms
```

No silent permission expansion.

## 12.3 Crash-loop recovery

- startup failure counter/session marker;
- auto-disable repeatedly failing community plugin;
- start app/vault with community plugins disabled;
- bundled plugin failure never blocks vault open;
- diagnostics names plugin id/version/failure class.

## 12.4 Scheduler

P0/P1 serial global worker acceptable. Before P2 benchmark queue duration and choose bounded scheduler/tiny pool if needed.

Default future invariant:

> At most one active invocation per plugin unless that plugin explicitly supports concurrency.

## 12.5 Storage

Если появляется plugin storage:

- per-plugin namespace;
- finite quota/budget;
- defined uninstall behavior;
- no hidden user-note format dependency;
- vault move/key migration semantics documented.

Не строить database platform заранее.

---

# 13. Obsidian compatibility P3

## 13.1 Timing

Не начинать до того, как native host API достаточно стабилен. Adapter должен транслировать **в существующие InkVault semantic services**, а не заставлять InkVault native API копировать Obsidian.

## 13.2 Product promise

Сохраняется C0–C4 model:

| Class | Meaning |
|---|---|
| C0 | public APIs map closely |
| C1 | map with user capability approval |
| C2 | useful core works, optional surface degraded |
| C3 | known unsupported |
| C4 | unknown/untested |

Hard unsupported baseline:

- arbitrary DOM/HTMLElement/CSS execution;
- CodeMirror 6 extensions;
- Electron;
- Node `fs`/`child_process`;
- private Obsidian internals.

`styles.css` v1 compatibility profile = ignored/not executed; scanner/status должен показать degradation, если plugin на него опирается.

## 13.3 QuickJS topology decision remains open

### Candidate A — QuickJS/rquickjs inside WASM

Плюсы:

- one Wasmtime sandbox/runtime family;
- same high-level capabilities;
- per-plugin memory/time accounting;
- no second native helper executable.

Минусы:

- JS interpreter inside Wasm adds runtime layer;
- Pulley + QuickJS may be especially expensive;
- debugging/startup/RSS unknown.

Upstream `embedded_gpui` подтверждает feasibility, не superiority.

### Candidate B — native out-of-process QuickJS helper

Плюсы:

- process isolation stronger;
- likely faster native JS runtime path;
- host crash boundary better for compatibility code.

Минусы:

- second signed executable/process lifecycle;
- RPC/IPC protocol;
- duplicate operational complexity.

### P3 decision method

Curated corpus + benchmark decides. Не объявлять Candidate A foundation truth до данных.

## 13.4 Declarative settings

`getSettingDefinitions()` 1.13+ — attractive host-rendered mapping surface, но adoption unknown.

Перед implementation scan corpus:

- `getSettingDefinitions`;
- legacy `display()`;
- direct DOM;
- custom `render` callbacks;
- CodeMirror;
- Node/Electron imports.

Support declarative settings early только если corpus value подтверждена.

## 13.5 Legal boundary

Use only:

- MIT public API types;
- public official docs/changelogs;
- appropriately licensed plugin source;
- independently authored conformance fixtures.

До black-box behavior matching/proprietary app parity testing/public compatibility marketing — legal review.

## 13.6 Compatibility profile identity

`obsidian-api 1.13.2` — это version публичного type/API package, а не доказательство единого desktop behavior profile. Compatibility evidence нужно хранить отдельно:

```text
obsidian-api package version
minimum/target Obsidian app version documented by public sources
InkVault compatibility profile version
plugin id/version/hash
observed C0–C4 result
```

Не использовать маркетинговую формулировку уровня `Obsidian 1.13 support`, если фактически проверен только subset public API package.

---

# 14. AI Assistant placement

## 14.1 First-party Assistant

App-level:

```text
Spotlight/Assistant UX
→ AssistantService
→ Provider boundary
```

App owns:

- mode/navigation UX;
- context construction;
- cancellation;
- streaming presentation;
- privacy disclosure;
- provider/model errors.

## 14.2 Provider variants

Не предполагать только remote AI.

- remote provider → network/privacy/secrets ADR;
- local provider → process/resource/model distribution review.

## 14.3 Later plugin seam

Только после отдельных contracts plugins могут register:

- providers;
- prompt commands;
- tools.

Не расширять WIT v0.1 ради гипотетического AI future.

---

# 15. Error model and observability

## 15.1 Typed user-visible failures

P1 минимум:

```text
PluginLoadFailed
PluginApiMismatch
PluginTimedOut
PluginMemoryLimit
PluginTrapped
PluginOutputLimit
PluginInvalidTransform
PluginUnavailable
TransformStale
```

Raw Wasmtime stack/error идёт diagnostics log; UI показывает short actionable reason + plugin id/version.

## 15.2 Metrics P0/P1

Record:

```text
plugin_queue_depth
plugin_queue_wait_ms
plugin_compile_ms
plugin_instantiate_ms
plugin_invoke_ms
plugin_input_bytes
plugin_output_edit_count
plugin_output_replacement_bytes
plugin_traps
plugin_timeouts
plugin_memory_limit_hits
```

No note body in logs.

## 15.3 Circuit breaker

Repeated startup/invocation fault policy должен быть finite. Не бесконечный auto-restart loop.

---

# 16. Implementation sequence для команды 1–2 человека

## Step A — plugin-neutral safety seam

Сделать независимо от Wasmtime:

1. `SourceTextEdit`;
2. revision-guarded batch transaction;
3. `TransformInvocation` / `TransformPlan` host model;
4. generic preview/apply UI;
5. pure cleanup engine;
6. native tests exact Undo/stale/malicious ranges/autosave/conflict.

Это useful product work даже при `P0 = DEFER`.

## Step B — P0 decision spike

Только:

1. WIT v0.1;
2. no-op component;
3. cleanup component;
4. actual imports/WASI need;
5. dependency/license/build/binary audit;
6. memory/output limits;
7. Pulley benchmark;
8. Cranelift conditional benchmark + packaging gate;
9. signed/notarized macOS smoke;
10. ADR result.

## Step C — P1 bundled-only

Только при PASS:

- commit `plugin-runtime` crate;
- pin exact runtime versions/features;
- experimental internal WIT;
- ship Cleanup as bundled component;
- packaged conformance test;
- fault diagnostics.

No community ABI promise yet.

## Step D — P2 native community

После sample plugins:

- local install/enable/disable;
- permission model for actual new capabilities;
- storage/settings only if concrete use case;
- bounded metadata/vault/workspace services;
- stable external profile.

## Step E — P3 Obsidian

- corpus scan;
- C0–C4 target profile;
- QuickJS-in-WASM prototype;
- out-of-process QuickJS comparison;
- legal review;
- only then compatibility implementation.

---

# 17. Decision matrix v2

| Вопрос | Решение v2 | Confidence |
|---|---|---|
| Активировать plugin platform автоматически | **Нет**; P0 + explicit ADR | High |
| Preferred architecture if activated | **Wasmtime Component Model / WIT** | High as candidate |
| WIT v0.1 topology | **one-shot value-in/value-out** | High |
| Live `document` resource v0.1 | **Нет** | High |
| Guest `apply-edits` v0.1 | **Нет** | High |
| Trusted revision source | **Host invocation**, не guest output | High |
| `destructive` guest flag as apply authority | **Нет** | High |
| Generic `TransformPlan` | **Да, host-owned** | High |
| Batch transaction primitive | **core, even without plugins** | High |
| Cleanup implementation | **runtime-independent pure transform** | High |
| Cleanup after P0 PASS | **bundled WASM conformance workload** | High |
| Cleanup if P0 DEFER/REJECT | **native adapter allowed** | High |
| Normalize link/base64/wikilink stripping | **Нет** | High |
| Simplify destructive transforms | **Да, preview-required** | High |
| Raw HTML mutation v1 | **Нет** | High |
| pulldown-cmark 0.13.4 | **cleanup-local candidate** | High |
| Git Recovery | **core/app** | High |
| Arbitrary plugin UI v1 | **Нет** | High |
| P0/P1 global serial worker | **Разрешён** | Medium |
| P2 global serial worker forever | **Не обещать; re-benchmark** | High |
| WASI required | **Unknown until import inspection** | High |
| Tokio transitive exception | **Only if actual standard WASIp2 path requires it** | High |
| Pulley | **first candidate** | High |
| Cranelift | **conditional, packaged gate required** | High |
| `allow-jit` accepted | **Not pre-approved** | High |
| End-to-end timeout from epoch alone | **Нет** | High |
| In-process Wasmtime = hostile process isolation | **Нет** | High |
| WIT 0.1 public stability promise | **Нет** | High |
| Community plugins | **P2 after bundled/sample proof** | High |
| Obsidian compatibility now | **Нет, P3** | High |
| QuickJS-inside-WASM | **P3 candidate** | Medium |
| Out-of-process QuickJS | **legitimate P3 comparison/fallback** | High |
| Obsidian declarative settings | **candidate, corpus adoption first** | Medium |
| First AI assistant | **app-level** | High |
| AI plugin providers | **later after network/secrets/tools** | High |
| Marketplace | **deferred** | High |

---

# 18. Handbook delta after P0 PASS

Этот research сам по себе **не молча меняет** текущий handbook. После P0 PASS ADR должен обновить минимум:

1. §2.2 Deferred — plugin platform больше не generic deferred; записать activated narrow native plugin platform и отдельно оставить Obsidian/community/rich UI phases deferred as appropriate.
2. §5 repository — добавить `crates/plugin-runtime`, WIT directory, bundled plugins resources.
3. §7 editor adapter — добавить generic batch transaction primitive.
4. §8.8 — разрешить explicit user-invoked ephemeral parser for source-range transform без изменения Markdown authority.
5. §17 concurrency — добавить plugin worker owner/bounded channels; application Tokio rule оставить, scoped dependency exception только если P0 доказал need.
6. §18/Release — exact plugin runtime packaged smoke в signed/notarized artifact.
7. §19 commands/Spotlight — plugin commands are host-rendered contributions; no keystroke/frame-path guest execution.
8. §20 errors — plugin failures typed/non-blocking to vault core.
9. §22 diagnostics — plugin timing/trap/queue metrics.
10. Security/ADR section — threat model, selected engine, exact Wasmtime/WASI graph, permission defaults, rollback.

Если P0 = DEFER/REJECT — handbook plugin deferral остаётся; можно отдельно внести только generic `TransformPlan`/batch transaction как полезный native seam, если он реализован.

---

# 19. Acceptance criteria before calling plugin foundation “real”

## Architecture

- no GPUI/core parser/editor object in WIT;
- no direct guest mutation path;
- `TransformPlan` revision/target host-owned;
- no private API for bundled cleanup;
- no plugin call on foreground;
- normal app works with plugin subsystem disabled.

## Data safety

- stale plan cannot apply;
- invalid/overlap/overflow offsets cannot panic/apply;
- apply = one Undo transaction;
- conflict/autosave semantics unchanged;
- guest trap during compute leaves source untouched;
- preview stale check works.

## Runtime

- finite memory cap works;
- compute timeout works;
- no unbounded blocking imports in v0.1;
- trap does not poison next invocation;
- queue bounded;
- no vault-open dependency.

## Packaging

- bundled component present in real app resources;
- Developer ID signature valid;
- hardened runtime enabled;
- notarized/stapled;
- Gatekeeper launch smoke;
- selected engine runs component in that exact artifact.

## Cleanup

- protected ranges byte-identical;
- Normalize conservative/idempotent;
- Simplify explicitly previewed;
- 5 MiB fixture acceptable;
- native/WASM semantic parity fixtures;
- exact Undo.

## Public/community (later)

- sample plugins use only public profile;
- install package path safe;
- permission expansion explicit;
- safe startup with plugins disabled;
- external API lifecycle documented.

---

# 20. Final disposition

## Accepted durable direction

InkVault should **prepare for** a first-class plugin system around semantic boundaries, and Wasmtime Component Model/WIT is the strongest current candidate. The architecture is attractive precisely because it can keep editor/vault/save/search/Git ownership where the handbook already put it.

## Not accepted as a fact yet

The project should **not** declare «plugin platform activated» merely because the design is elegant or because Zed uses WASM extensions. Activation is a product/runtime/packaging decision and needs a measured P0.

## First contract to build

The first useful public-shaped seam is deliberately tiny:

> **`DocumentTransform`: immutable text value in → bounded source edits out; host owns document identity, revision, preview and mutation.**

Это самый важный v2 change. Он убирает unnecessary live-resource/reentrancy surface и делает cleanup, native utilities и future helper-process isolation совместимыми с одной semantic model.

## First dogfood

Markdown Cleanup остаётся правильным conformance workload, но его pure engine не зависит от судьбы runtime. `Normalize` в v2 действительно conservative; destructive cleaning живёт в `Simplify` и всегда previewed.

## Main stop condition

Если exact signed/notarized macOS path, Pulley/Cranelift performance/security trade-off или ongoing maintenance cost не проходят P0 — InkVault должен остановить platform activation без sunk-cost rationalization. Generic transforms и Cleanup всё равно остаются полезными.

---

# Appendix A — ADR/P0 template

```text
ADR — InkVault Plugin Runtime Activation

Status:
- Proposed / Accepted / Deferred / Rejected

Context:
- Plugins remain deferred by current handbook.
- Project wants optional/community behavior without moving core authority.
- Preferred candidate is Wasmtime Component Model/WIT.

Measured artifacts:
- Rust/toolchain:
- Wasmtime exact version/features:
- wasmtime-wasi exact version/features (or none):
- actual component imports:
- transitive Tokio present: yes/no
- release binary size delta:
- clean build time delta:
- Pulley no-op p50/p95:
- Pulley 1 MiB cleanup p50/p95:
- Pulley 5 MiB cleanup p50/p95:
- Cranelift measurements (if tested):
- peak RSS/guest memory:
- signed/notarized/Gatekeeper result:
- entitlements used:
- trap/memory/timeout recovery result:

Decision:
- PASS / DEFER / REJECT

If PASS:
- activate bundled-only P1;
- selected engine:
- exact dependency pin:
- scoped Tokio exception if required:
- WIT profile remains experimental/internal;
- DocumentTransform is one-shot value-in/value-out;
- only host creates/applies TransformPlan;
- no arbitrary plugin UI;
- no community/Obsidian activation yet.

Security statement:
- in-process Wasm is a capability/data-authority boundary;
- it is not claimed as hostile-code process isolation.

Rollback:
- disable plugin subsystem;
- vault editing/search/save/Git continue;
- no user note format depends on runtime.

Reconsideration triggers:
- Wasmtime/macOS runtime behavior changes;
- security advisory;
- public marketplace;
- concrete use case needs live host capabilities;
- serial scheduler becomes measured UX bottleneck.
```

---

# Appendix B — Reference `DocumentTransform` contract

```wit
package inkvault:document-transform@0.1.0;

interface document-transform {
    enum line-ending {
        lf,
        crlf,
    }

    record transform-input {
        command-id: string,
        source: string,
        preferred-line-ending: line-ending,
    }

    record text-edit {
        start-byte: u64,
        end-byte: u64,
        replacement: string,
    }

    record warning {
        code: string,
        message: string,
    }

    record transform-output {
        edits: list<text-edit>,
        summary: string,
        warnings: list<warning>,
    }

    variant transform-error {
        unsupported-command(string),
        unsupported-input(string),
        policy-limit(string),
        failed(string),
    }

    run: func(input: transform-input) -> result<transform-output, transform-error>;
}

world document-transform-plugin {
    export document-transform;
}
```

Host boundary:

```rust
pub struct TransformInvocation {
    pub plugin_id: PluginId,
    pub command_id: TransformCommandId,
    pub document_id: DocumentId,
    pub expected_revision: Revision,
    pub source: Arc<str>,
    pub preferred_line_ending: LineEnding,
}

pub struct TransformPlan {
    pub source: TransformSource,
    pub document_id: DocumentId,
    pub expected_revision: Revision,
    pub edits: Vec<SourceTextEdit>,
    pub summary: String,
    pub warnings: Vec<TransformWarning>,
    pub preview_policy: PreviewPolicy,
}
```

Core mutation boundary:

```rust
pub fn apply_batch_as_transaction(
    &mut self,
    expected_revision: Revision,
    edits: &[SourceTextEdit],
    origin: EditOrigin,
    undo_label: &str,
) -> Result<EditOutcome, ApplyEditError>;
```

---

# Appendix C — Primary sources rechecked 2026-09-05

## Wasmtime / Component Model

1. Wasmtime `48.0.1` crate and release list  
   https://docs.rs/crate/wasmtime/48.0.1
2. Wasmtime `Config` — epochs/fuel and blocking host-call limitation  
   https://docs.wasmtime.dev/api/wasmtime/struct.Config.html
3. Wasmtime Pulley — performance impact  
   https://docs.wasmtime.dev/examples-pulley.html
4. `wasmtime-wasi 48.0.1` dependency list  
   https://docs.rs/crate/wasmtime-wasi/48.0.1
5. Wasmtime issue `#11989 Support mmap flag MAP_JIT for MACOS`  
   https://github.com/bytecodealliance/wasmtime/issues/11989
6. Component Model WIT reference  
   https://component-model.bytecodealliance.org/design/wit.html
7. Rust `wasm32-wasip2` target docs  
   https://doc.rust-lang.org/nightly/nightly-rustc/rustc_target/spec/targets/wasm32_wasip2/

## Apple

8. Allow execution of JIT-compiled code entitlement  
   https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.cs.allow-jit
9. Porting JIT compilers to Apple silicon  
   https://developer.apple.com/documentation/apple-silicon/porting-just-in-time-compilers-to-apple-silicon

## Zed

10. Developing Extensions — `wasm32-wasip2`  
    https://zed.dev/docs/extensions/developing-extensions
11. Extension Capabilities  
    https://zed.dev/docs/extensions/capabilities
12. `embedded_gpui` README — experimental spike  
    https://github.com/zed-industries/embedded_gpui/blob/main/README.md
13. `embedded_gpui_js/Cargo.toml` — QuickJS/rquickjs in wasm guest  
    https://github.com/zed-industries/embedded_gpui/blob/main/embedded_gpui_js/Cargo.toml

## Obsidian

14. Public `obsidian-api` package  
    https://github.com/obsidianmd/obsidian-api/blob/master/package.json
15. Declarative settings migration / `getSettingDefinitions()`  
    https://docs.obsidian.md/plugins/guides/migrate-declarative-settings
16. Terms of Service  
    https://obsidian.md/terms

## Markdown

17. pulldown-cmark `0.13.4` docs  
    https://docs.rs/pulldown-cmark/0.13.4/pulldown_cmark/
18. `OffsetIter` / source ranges  
    https://docs.rs/pulldown-cmark/latest/pulldown_cmark/struct.OffsetIter.html
19. Options / `ENABLE_WIKILINKS`  
    https://docs.rs/pulldown-cmark/0.13.4/pulldown_cmark/struct.Options.html

---

# Appendix D — Source documents reconciled

- `inkvault-plugins-markdown-cleanup-supplement-v1.md` — исходное architecture proposal; сильная direction, но activation/WIT/cleanup semantics были чрезмерно ранними.
- `inkvault-foundation-research-review-v1.md` — независимый critical review; использован как список claims to re-evaluate, а не как новый authority.
- `inkvault-implementation-foundation-handbook-v1.md` — действующий implementation baseline: foreground ownership, immutable snapshots, revision guards, no second generic runtime without ADR, macOS signed/notarized release contract и small-team maintainability.

**Supersession rule:** по plugin-system aspect этот v2 заменяет необходимость одновременно читать supplement v1 + review v1 для принятого research rationale. Реализация всё равно подчиняется handbook и будущему P0 ADR.
