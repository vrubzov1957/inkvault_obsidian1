# InkVault — Obsidian API Compatibility & Native Plugin Surface Research v2

**Дата:** 2026-09-06  
**Статус:** согласованный research / architecture decision basis  
**Проект:** InkVault  
**Целевая команда:** 1–2 разработчика  
**Нормативный implementation baseline:** `inkvault-implementation-foundation-handbook-v1.md`  
**Plugin-system baseline:** `inkvault-plugins-markdown-cleanup-supplement-v2.md`  
**Предшественник:** `inkvault-obsidian-api-compatibility-supplement-v1.md`  
**Независимый review:** `inkvault-obsidian-api-compatibility-review-v1.md`  
**Scope authority после принятия:** этот v2 является основным research-документом по Obsidian API compatibility / native Automation API. Handbook остаётся implementation constitution до явного ADR + handbook delta.

> Этот документ не принимает review голосованием. Каждое существенное расхождение v1 и review разрешено заново по handbook, plugin foundation, текущему публичному Obsidian API, фактам representative plugin source и стоимости поддержки для команды 1–2 человека.

---

# 0. Changelog v1 → v2

## 0.1. Решения v1, которые оставлены

Оставлены без принципиального изменения:

1. **Совместимость измеряется пользовательскими workflow, а не процентом неизменённых `main.js`.** Цель native API — переносимость полезной non-pixel логики; direct JS compatibility — отдельная более узкая метрика.
2. **Один semantic authority, два адаптера.** Native WIT и будущий Obsidian JS façade обязаны идти в те же host/domain operations, а не иметь две реализации vault/editor/permissions/events.
3. **Native InkVault API остаётся InkVault-shaped, а не клоном Obsidian class hierarchy.** `Plugin`, `Vault`, `MetadataCache`, `Workspace` и другие Obsidian names живут только в compatibility adapter.
4. **Hard non-goals остаются:** generic DOM/HTMLElement/CSS engine, CodeMirror 6, Electron, Node `fs`, `child_process`, raw process environment, private Obsidian internals, browser runtime и произвольный custom-view framework.
5. **Plugin platform не активируется этим документом.** P0/ADR из plugin foundation остаётся обязательным; `DocumentTransform` остаётся первым pure value-in/value-out workload.
6. **Core owns truth and safety.** Все plugin writes проходят существующие editor revision / save fingerprint / vault domain operations; guest не получает mutable editor/core objects.
7. **Metadata выдаётся семантически, а не через parser/index handles:** frontmatter, tags, headings, links, tasks/list items, ranges — но не tree-sitter nodes, SQLite handles или GPUI objects.
8. **P2A/P2B/P2C/P3 остаются staged.** Metadata query, collections, suggestions, network/secrets/external-files/scheduler и JS fallback не входят автоматически в первый native Automation profile.
9. **Finite host-rendered UI остаётся предпочтительным:** commands, prompt/choose/progress/settings/context actions, а не arbitrary widgets.
10. **Scanner и representative native ports остаются обязательным evidence gate** до широкой compatibility реализации.
11. **QuickJS topology остаётся open** до P3 benchmark; native API имеет самостоятельную ценность и не зависит от JS fallback.

## 0.2. Решения v1, которые изменены

### A. Перед public P2A добавлен отдельный Host-Call Topology Spike

P1 intentionally избегает live host imports. P2A вводит storage/vault/metadata/UI/workspace/events и тем самым меняет runtime topology. Нельзя переносить P1 global-serial assumption без доказательства.

**Новый gate:** до freeze Automation ABI нужно измерить sync/async host calls, foreground handoff, cancellation, prompt lifecycle, unload/vault-close/quit, no-lock invariant и per-plugin ordering.

### B. Все editor mutations становятся revision-guarded

`replace_selection()` без expected revision удалён как wire-level primitive.

Новый pattern:

```text
active_document()
→ DocumentContext { document_id, revision, selection, ... }

commit_edits(
  document_id,
  expected_revision,
  edits,
  selection_after?
)
```

SDK может давать sugar, но не отдельный unguarded mutation path.

### C. Metadata snapshots получают explicit source version

Source ranges без версии source небезопасны для open dirty documents.

Новый contract:

```text
SourceVersion =
  OpenDocument { document_id, revision }
  ClosedFile   { fingerprint }

MetadataSnapshot {
  file
  source_version
  metadata_generation
  frontmatter
  tags[]
  headings[]
  links[]
  tasks[]
}
```

### D. Lifetime handles/tokens фиксируется явно

`FileId`, `DocumentId`, mutation tokens и cursors нельзя молча сохранять между vault sessions.

```text
FileId / FileHandle       session-scoped, not persistable
DocumentId / DocumentRef  document/session-scoped, not persistable
MutationToken             single-use + session-scoped + bounded lifetime
QueryCursor               session/query-scoped
ExternalGrantId           host-persisted only if its own policy allows
```

Persistent plugin data хранит path/link target/plugin-owned ids, а не runtime IDs.

### E. Semantic host implementation физически остаётся в `app`, не в `plugin-runtime`

`plugin-runtime` знает ABI/runtime/serialization/invocation lifecycle/limits. `app` знает VaultWorker, FileId/DocumentId, editor transactions, GPUI, search/index и product semantics.

Conceptual “one semantic host” сохраняется, но **не** превращается в один giant Rust trait/god-object.

### F. В P2A добавлен один новый capability: bounded dynamic commands

Static manifest остаётся default, но QuickAdd/Templater-class workflows требуют commands, зависящие от user config.

Добавляется whole-set primitive вроде:

```text
replace_dynamic_commands([
  { stable_local_id, title, context, predicate? }
])
```

IDs namespaced, count bounded, host owns keybindings, replacement atomic, registrations исчезают при disable/unload.

### G. Command predicates становятся host-evaluable

Arbitrary `checkCallback`/`editorCheckCallback` не вызывается синхронно на command-palette/key path.

Native predicates ограничены состояниями, которые host умеет оценить без guest execution: active document, nonempty selection, writable state, file kind, static capability state.

### H. Storage становится vault-scoped по умолчанию

P2A durable config/settings хранится вне user vault, но keying = `(plugin_id, host vault identity)`. App-global scope и large evictable cache — отдельные future scopes.

### I. Frontmatter mutation становится source-preserving patch contract

`processFrontMatter` не разрешает whole-map YAML reserialization как default. Native mutation выражается patch operations; unsupported complex YAML должен давать typed error, а не silently rewrite unrelated bytes.

Exact supported YAML subset оставлен отдельному spike перед freeze соответствующей capability.

### J. Events получают version/provenance/resync semantics

События — best-effort observations, не durable log и не watcher authority.

```text
PluginEvent {
  event_generation
  kind
  file_ref?
  source_version?
  origin: User | External | System | Plugin(plugin_id)
  coalesced: bool
}
```

При потере incremental information host посылает `resync_required`.

### K. Declarative settings больше не считаются автоматически DOM-free

Native InkVault settings schema остаётся хорошей идеей. Но Obsidian `getSettingDefinitions()` в current public API содержит как pure controls, так и `DocumentFragment`, action callbacks, imperative `render`, custom `SettingPage`, dynamic predicates/lists.

JS scanner теперь классифицирует settings в Green / Yellow / Red, а не ставит green только по наличию `getSettingDefinitions()`.

### L. Scanner должен быть AST-based и scenario-based

Regex/string grep недостаточен для bundled/minified JS. Используется mature ECMAScript parser; exact library выбирается по dependency cost. Static scan остаётся advisory, C0/C1 требует tested workflows.

### M. 80% metric становится аудируемой engineering metric

Corpus/hard non-goals/workflows/weights freeze до scoring. Публикуются:

- TotalWorkflowCoverage;
- EligibleWorkflowCoverage;
- per-plugin coverage;
- минимум equal-weight и `ln(1 + downloads)` weighting;
- functional port/conformance evidence.

Фраза “80% Obsidian plugins run” запрещена без отдельного, гораздо более сильного evidence.

### N. P2B metadata backend больше не фиксируется заранее как in-memory catalog

До implementation сравниваются:

1. paged metadata snapshots;
2. reuse/extension existing rebuildable derived SQLite/cache machinery без SQL exposure;
3. separate in-memory catalog.

Для команды 1–2 человека новый независимый whole-vault index — не default.

### O. Safe `DataAdapter` subset становится JS-only candidate

Public `Vault.adapter: DataAdapter` может дать дешёвый compatibility win для relative-vault operations. Но это scanner-gated façade поверх semantic host services, **не** новый native WIT hierarchy.

`FileSystemAdapter.getBasePath()`, arbitrary OS paths, direct `.obsidian` access и Node fs остаются unsupported.

### P. `Vault.process()` описывается как safe mapping, не доказанная exact parity

JS callback остаётся synchronous в guest; host использует snapshot/token/guarded commit. Callback не retry'ится автоматически. InkVault может вернуть stale conflict там, где Obsidian runtime повёл бы себя иначе. C0/C1 — только после conformance.

### Q. P2A UI сужен

Первый native profile:

```text
notice
confirm
prompt_text
choose
progress
context action
settings
```

Literal ribbon/status-bar ecosystem не входит в P2A. `addRibbonIcon` в JS façade может деградировать в generic action/command contribution. Persistent list/table UI относится к P2B.

### R. Arbitrary user JavaScript из vault отделён от plugin execution

Templater-like `load/eval` JS из заметок/файлов — отдельный trust transition. Initial native templating может иметь safe functions/language, но не получает автоматического права исполнять arbitrary vault JS или system commands.

### S. P2B collections становятся paged/bounded

ABI не публикует unbounded `items[]` для large vault dashboards. До P2B выбирается cursor/page или host-managed stable-ID patch model.

### T. “Recent demand / rapid growth” заменено на более точное “recent download activity”

Weekly download/update activity — proxy, а не MAU/retention/growth proof. Архитектурный sanity check можно использовать, но не делать из него adoption claim.

## 0.3. Почему review принят не автоматически

Review принят там, где он следует из действующего handbook или подтверждён primary source. Несколько пунктов намеренно не превращены в готовую implementation:

- **Frontmatter patch direction принят, exact YAML subset не принят paper-only.** Нужен spike/fixtures, иначе “source-preserving” останется лозунгом.
- **Metadata catalog correction принят, но SQLite не выбран заранее.** Reuse existing cache — preference, а не новый constitutional dependency.
- **DataAdapter correction принят только как JS façade candidate.** Его существование в Obsidian API не оправдывает расширение native API.
- **AST scanner принят, но конкретный parser crate не фиксируется research-документом.** Выбор должен минимизировать dependency/maintenance cost.
- **Dynamic commands приняты в bounded whole-set форме**, а не как generic live contribution/event callback framework.
- **Declarative settings остаются важным direction signal**, несмотря на то что current Obsidian definitions не полностью declarative/DOM-free.

## 0.4. Вопросы, которые всё ещё требуют отдельного supplement/spike

1. **P0 plugin-runtime activation ADR** — остаётся authority из plugin foundation, если ещё не завершён фактически.
2. **P2A Host-Call Topology Spike** — sync/async imports, worker/lane ownership, prompt suspension, cancellation, unload/vault-close/quit, timeout accounting.
3. **Frontmatter Mutation Spike** — source-preserving supported YAML subset, patch algorithm, complex YAML failure semantics, comments/anchors/block scalars fixtures.
4. **O0 Corpus + AST Scanner run** — frozen plugin versions/hashes, settings/DataAdapter/dynamic-command/user-code counts, real 80% score.
5. **P2B Metadata/Collection Spike** — paged snapshots vs existing derived cache vs memory catalog; cursor/page/patch ABI.
6. **P2C Privileged Capability Security supplement** — HTTP, redirects, SSRF/local network, secrets, external grants, scheduler, capability composition/data exfiltration.
7. **P3 QuickJS topology benchmark** — QuickJS-in-WASM vs native out-of-process helper.
8. **Obsidian compatibility legal review** — source licenses, black-box parity boundaries, public marketing wording; этот document не даёт legal conclusion.

---

# 1. Итоговое решение v2

## 1.1. Цель

Цель **не**:

> “80% популярных Obsidian `main.js` запускаются неизменёнными”.

Цель:

> **После activation plugin platform native InkVault API должен позволять реализовать/портировать не менее 80% заранее зафиксированных eligible core workflows representative Obsidian corpus без private host escape hatches.**

Direct Obsidian JS compatibility измеряется отдельно по конкретным version/hash и C0–C4 scenario evidence.

## 1.2. Small-team архитектурная формула

```text
                 InkVault authoritative state
        Document / Vault / Save / Metadata / UI / Search
                            │
                  app-level plugin host
          semantic operations + permissions + guards
                 /                          \
                /                            \
       native WIT adapter              Obsidian JS façade
       InkVault-shaped API             Obsidian-shaped API
                │                            │
          WASM component              QuickJS runtime (P3)
```

Нормативный смысл “one semantic host”:

- одна authority для save/conflict/file identity/revision/event/permission semantics;
- адаптеры не имеют собственной версии product truth;
- **не требуется** один giant `PluginHostServices` trait.

## 1.3. Первый useful profile

После P0 PASS/P1 и P2A host-call spike:

```text
automation@0.1

commands
storage
vault
metadata
document
workspace
events
basic ui/settings
```

Плюс bounded dynamic commands.

Не входят:

```text
metadata query DSL
collection views
editor suggest
status-bar ecosystem
network/secrets
external filesystem
scheduler
raw DataAdapter
user JS eval
process exec
DOM/CM6/Node
```

## 1.4. Success condition для команды 1–2 человека

Если strong native Automation profile + 5 representative ports покрывают полезные automation/data workflows, это уже успешный platform milestone. P2B/P2C/P3 могут быть DEFER без провала native strategy.

---

# 2. Authority и неизменяемые ограничения проекта

## 2.1. Handbook остаётся implementation constitution

Из `inkvault-implementation-foundation-handbook-v1.md` для этой области обязательны:

- mutable `Document` foreground-owned;
- background work получает immutable snapshot + revision;
- stale-capable operations несут revision/generation;
- source Markdown bytes остаются authority;
- save uses expected-base fingerprint и explicit conflict semantics;
- user-data mutations проходят core/domain operations;
- UI foreground не ждёт blocking plugin work;
- bounded channels, no global event bus;
- GPUI — единственный application UI stack;
- raw non-UTF8 write identity, writable symlinks/path escape запрещены;
- `.obsidian` не модифицируется InkVault;
- `.git` не превращается в ordinary plugin filesystem surface;
- repository/crate count остаётся малым.

В частности, handbook определяет `FileId` как stable только в tracked vault session и `DocumentId` только пока document tracked. Session persistence уже использует paths вместо runtime IDs. Это прямо запрещает durable plugin storage core IDs.

## 2.2. Plugin foundation остаётся runtime boundary authority

`inkvault-plugins-markdown-cleanup-supplement-v2.md` закрепляет:

- plugin platform активируется только через P0/ADR;
- preferred candidate if activated = Wasmtime Component Model / WIT;
- P0/P1 `DocumentTransform` pure value-in/value-out;
- host не держит core/app mutable borrow/domain lock во время guest execution;
- guest-triggered host call не должен ждать work, который ждёт тот же invocation;
- `plugin-runtime` не знает GPUI/core/search-index semantics;
- external ABI promise появляется только перед P2 после dogfood/conformance.

P2A не имеет права ослаблять эти правила только потому, что API стал interactive.

---

# 3. Temporally unstable facts rechecked 2026-09-06

## 3.1. Public Obsidian API reference

Current official `obsidian-api` package manifest на дату проверки:

```text
version = 1.13.2
peer @codemirror/state = 6.7.0
peer @codemirror/view  = 6.43.5
```

Следствие: current public surface по-прежнему напрямую связан с CM6; full API emulation не является small semantic compatibility task.

## 3.2. DOM остаётся частью public API

Current official `obsidian.d.ts` содержит `HTMLElement`, `DocumentFragment`, `createEl/createDiv`, DOM-oriented views/components и CodeMirror imports.

Следствие: hard no generic DOM/CM6 остаётся архитектурно правильным.

## 3.3. Declarative settings появились в 1.13.0, но surface смешанный

Official migration guide подтверждает `getSettingDefinitions()` с Obsidian 1.13.0+ и host rendering/persistence/validation для ordinary controls.

Одновременно current types содержат:

- `desc: string | DocumentFragment`;
- dynamic `visible`/other callbacks;
- imperative `render` callback;
- custom `SettingPage` factory;
- mutable list actions/reorder/delete.

Следствие: InkVault может заимствовать **direction**, но наличие `getSettingDefinitions()` не означает automatic DOM-free JS compatibility.

## 3.4. Templater подтверждает и пользу, и пределы declarative settings

Current Templater source действительно использует `getSettingDefinitions()`, но также:

- строит `DocumentFragment` через `createFragment/createEl`;
- использует action callbacks, dynamic lists/pages и modals;
- регистрирует template-hotkey commands из user configuration;
- поддерживает CommonJS user scripts;
- поддерживает optional system commands.

Следствие: Templater — сильный native workflow target, но плохой proof “declarative settings = direct compatibility”.

## 3.5. `Vault.process()` semantics

Official docs рекомендуют `Vault.process()` для read-modify-write и заявляют, что file не меняется между read и write внутри operation. Callback синхронный.

InkVault может безопасно map это на snapshot/token/guarded commit, но stricter stale behavior остаётся допустимым compatibility difference до conformance.

## 3.6. `DataAdapter` действительно public

Current `Vault` public surface имеет `adapter: DataAdapter`. `DataAdapter` включает relative-vault exists/stat/list/read/readBinary/write/append/process/mkdir/trash/remove/rename/copy и др.

Desktop `FileSystemAdapter` дополнительно имеет `getBasePath`, full/native path helpers и static local-file operations.

Следствие:

- safe relative-vault subset — разумный future JS façade candidate;
- `FileSystemAdapter.getBasePath()`/OS path semantics — red/C3;
- native WIT не должен копировать `DataAdapter` hierarchy.

## 3.7. `requestUrl` и `SecretStorage`

Official docs подтверждают:

- `requestUrl()` выполняет HTTP/HTTPS без browser CORS restriction;
- `SecretStorage` — current public named-secret service.

Оба остаются P2C privileged capabilities, не P2A defaults.

## 3.8. Terms / legal

Official Terms page на дату проверки по-прежнему говорит `Last updated February 20, 2025` и содержит restrictions на reverse engineering и access to develop competing product/service, с narrow third-party-plugin exception wording.

Этот research не делает legal conclusion. Public compatibility marketing / black-box parity testing остаются отдельной legal review областью.

---

# 4. Как измерять “80%”

## 4.1. Frozen corpus

O0 создаёт versioned corpus:

```text
Top all-time official download snapshot
+ recent official/secondary activity snapshot
- duplicates
+ explicit stress cases if capability family otherwise отсутствует
```

Для каждого plugin сохраняются:

```text
plugin id
version
manifest hash
main.js hash
source commit if audited
license
raw official download counter snapshot
research date
```

Moving counters не являются architecture truth после freeze.

## 4.2. Workflow scoring freeze

Для каждого plugin до implementation scoring определить 3–8 user workflows с weight:

```text
3 = primary/core value
2 = important
1 = secondary/polish
```

Coverage:

```text
1.0 = supported
0.5 = degraded but useful
0.0 = unsupported
```

Hard non-goals и workflow decomposition проходят independent review **до** выставления implementation score.

## 4.3. Обязательные метрики

Публиковать минимум:

1. `TotalWorkflowCoverage` — включает всё, в том числе canvas/DOM/CM6.
2. `EligibleWorkflowCoverage` — исключает только заранее объявленные hard non-goals.
3. per-plugin workflow coverage.
4. equal-plugin weighting.
5. `ln(1 + downloads)` weighting.

Optional sensitivity: `sqrt(downloads)`.

## 4.4. Meaning of 80%

`EligibleWorkflowCoverage >= 80%` — **engineering acceptance target native API**, не product statement “80% Obsidian plugins supported”.

Direct compatibility публикуется отдельно:

```text
C0 = substantially unchanged workflows proven
C1 = works with declared capability approvals
C2 = useful core works, optional surfaces degraded
C3 = known unsupported
C4 = not evaluated
```

C0/C1 требует scenario tests, не только successful startup/static scan.

---

# 5. Capability families из representative corpus

## 5.1. Tier A — Automation profile

Повторяются у QuickAdd/Templater/Linter/Tag Wrangler/Recent Files/Homepage/Outliner и utility plugins:

- commands + dynamic user-configured commands;
- small durable settings/storage;
- vault list/read/resolve/create/rename/trash;
- guarded content mutation;
- versioned metadata snapshots;
- active document high-level edit semantics;
- simplified workspace navigation;
- typed lifecycle/file/metadata events;
- prompt/choose/progress/context action/settings.

## 5.2. Tier B — data/render profile after evidence

Нужны Dataview/Tasks/TaskNotes/Calendar/Kanban-like workflows:

- vault-wide metadata snapshots/query;
- list/table collections;
- later board/calendar only if repeated blockers;
- editor suggestions only after latency spike;
- embedded code-block RenderSpec only if dogfood proves value.

## 5.3. Tier C — privileged integrations

- HTTP;
- secrets;
- external-file/directory grants;
- scheduler/background jobs;
- potentially domain-specific VCS/AI/provider services.

Generic raw filesystem/process остаётся non-goal.

## 5.4. Tier D — deliberately unsupported compatibility surface

- DOM/HTMLElement/CSS cascade;
- arbitrary custom GPUI view tree;
- CodeMirror 6 state/extensions;
- Electron/Node/process;
- browser window/document;
- canvas/webview engine;
- private Obsidian APIs;
- full pane/window model solely for compatibility.

---

# 6. Representative plugin matrix after reconciliation

Download counts из v1 были moving snapshot и здесь намеренно не переписываются как architecture constants. O0 обязан сохранить raw current snapshot.

| Plugin | Native workflow target | Нужный profile | JS expectation | v2 decision |
|---|---|---|---|---|
| Excalidraw | low | custom canvas | C3 | hard non-goal; не строить drawing engine |
| Templater | high core | P2A + later user-code policy | C1/C2 core; system/user code lower | commands/templates yes; no process exec; arbitrary vault JS separate |
| Dataview | high core | P2B metadata + collections | C2/C3 | port query/value workflows, not DataviewJS DOM |
| Tasks | high core | P2B tasks/collections/suggest | C2 | strong data API benchmark |
| Advanced Tables | medium/high | document transactions | C2/C3 CM live behavior | source transforms/editor commands first |
| Git | medium domain value | future narrow VCS | C3 generic | no raw fs/process |
| Calendar | medium/high | P2B calendar/collection | C2/C3 | semantic date-note workflow; no custom view emulation |
| Style Settings | low for target | CSS/theme | C3 | non-goal |
| Kanban | medium/high | P2B board | C2/C3 | generic board only after repeated evidence |
| Iconize | medium-low | finite decoration API | C2 | only if corpus proves payoff |
| Remotely Save | high but privileged | P2C | C2/C3 | separate sync/security contract |
| QuickAdd | high | P2A | C1/C2 | prime Automation dogfood; dynamic commands matter |
| Claudian | high but privileged | P2C/future AI | C3 initial | do not expand P2A for it |
| Editing Toolbar | medium | commands/document | C2 | host action contribution, not arbitrary toolbar widgets |
| Omnisearch | medium | search provider | C2 | core search already product-owned; no duplicate search platform |
| Copilot | high but privileged | P2C/future AI | C2/C3 | future provider/tools seam |
| Minimal Theme Settings | low target | CSS/theme | C3 | non-goal |
| Importer | high | P2C external grants + P2A create/progress | C1/C2 | strong privileged dogfood later |
| Outliner | high core | P2A document commands | C2/C3 drag/decor | source semantics first |
| TaskNotes | high core | P2B metadata/collections | C2 | strong P2B benchmark |
| Homepage | high/simple | P2A workspace/lifecycle | C0/C1 simplified | single-pane semantics; split requests degrade |
| Smart Connections | medium/high privileged | future search/AI | C2/C3 | not P2A driver |
| Recent Files | high core | P2A state/events/choose; P2B persistent list | C2 current bundle | P2A port uses chooser/navigation, not sidebar clone |
| Tag Wrangler | high | P2A metadata/batch writes | C1/C2 | prime mutation/versioning dogfood |
| Linter | high | P1/P2A transforms/events/settings | C0/C1 core; CM partial | prime conformance port |

Главный вывод v1 сохраняется: **core user value у большинства data/automation plugins не требует arbitrary pixel surface**, но unchanged bundle compatibility существенно ниже workflow portability.

---

# 7. Physical architecture and dependency placement

## 7.1. Logical placement

После activation и только по мере необходимости:

```text
crates/plugin-runtime/
  wit/
  src/
    protocol/
    wasm_adapter/
    obsidian_runtime/     # only runtime mechanics after P3

crates/app/src/plugins/
  host/
    commands.rs
    storage.rs
    vault.rs
    document.rs
    metadata.rs
    workspace.rs
    events.rs
    ui.rs
```

Это **логические** modules; не нужно заранее создавать все файлы/traits.

## 7.2. `plugin-runtime` owns

- WIT/ABI binding;
- Wasmtime/QuickJS runtime mechanics;
- serialization/lifting/lowering;
- invocation state machine;
- resource/time/output limits;
- runtime traps/diagnostics;
- no product-domain truth.

## 7.3. `app` host owns

- permission decisions;
- FileId/DocumentId mapping;
- VaultWorker/domain operations;
- editor revision transactions;
- metadata source/version overlay;
- GPUI interaction;
- search/index coordination;
- path/product policies;
- conversion of runtime DTO → trusted domain command.

## 7.4. No god-service

“One semantic host” означает single authority, не monolithic API object. Prefer small operation handlers/services around existing domain boundaries.

---

# 8. P2A Host-Call Topology Spike — BLOCKER before public ABI

## 8.1. Почему отдельный spike обязателен

P0/P1 `DocumentTransform` deliberately:

```text
value in → guest compute → value out
```

P2A добавляет операции, которые могут ждать:

- foreground document transaction;
- file/domain worker;
- UI prompt/user choice;
- plugin storage;
- lifecycle cancellation.

Global serial worker, достаточный для P1 bundled transform, здесь может вызвать head-of-line blocking или deadlock.

## 8.2. Spike должен зафиксировать

1. sync vs async import semantics;
2. per-plugin lane/worker ownership;
3. foreground handoff mechanism;
4. prompt/choose suspension behavior;
5. cancellation on plugin disable;
6. cancellation on vault close/switch;
7. cancellation/flush behavior on app quit;
8. timeout accounting while guest waits on host/user;
9. no core/app lock/borrow held across guest execution;
10. no host operation waits on the same invocation in a cycle;
11. ordering of callbacks/events per plugin;
12. one waiting plugin does not block all plugins.

## 8.3. Candidate models

Research does **not** preselect implementation:

- per-plugin serialized lane + continuation/resume;
- Wasmtime async host calls if compatible with selected engine path;
- effect/request model for UI interactions.

## 8.4. PASS criteria

- GPUI foreground never waits synchronously for guest;
- prompt can wait for user without occupying a global plugin execution bottleneck;
- app can disable/unload a waiting plugin deterministically;
- no domain lock across guest execution;
- revision guards remain final authority;
- bounded queues/resources;
- measured ordering/cancellation tests pass.

Public `automation@0.1` must not freeze before this gate.

---

# 9. Recommended P2A Automation profile

Exact WIT spelling remains implementation work after the topology spike; semantic contract below is the v2 decision.

## 9.1. `commands`

### Static contributions

Manifest first:

```text
id
title
context = global | document
optional host-known icon
optional host-evaluable predicate
```

### Bounded dynamic contributions

```text
replace_dynamic_commands(list)
```

Requirements:

- whole-set atomic replacement;
- finite count/bytes;
- stable local IDs namespaced by plugin;
- host owns keybindings/palette rendering;
- no callback just to decide rendering;
- automatic removal on disable/unload;
- dynamic list is plugin state, not UI object graph.

## 9.2. `storage`

P2A only small durable config/settings:

```text
scope = current_vault
plugin namespace
atomic write
finite quota
schema version/migration
clear/uninstall policy
```

No secrets. No large cache by default.

Guest never sees a durable core `VaultId`; host internally derives stable app-support storage key for the selected vault.

## 9.3. `vault`

Read/navigation side:

```text
list(scope, kinds, page)
stat(file_ref)
resolve_path(relative_path)
resolve_link(link, source_file)
read_text(file_ref) -> TextSnapshot + MutationToken
```

Mutation side:

```text
create_note(path, initial_text)
create_folder(path)
rename(file_ref, new_path)
trash(file_ref)
commit_text(token, replacement)
apply_batch(batch_plan)
```

Rules:

- no raw fd/OS path;
- no blind native `write(path, bytes)` primitive;
- `.obsidian` and `.git` policy inherited from handbook;
- symlink/non-UTF8/hard-link safety inherited from handbook;
- rename preserves host identity where domain model permits;
- delete maps to InkVault OS Trash product semantics, not permanent delete.

## 9.4. `document`

```text
active_context() -> DocumentContext?

DocumentContext {
  document_ref
  file_ref
  revision
  selection
  source_snapshot?   # bounded/paged decision if needed
}

commit_edits(
  document_ref,
  expected_revision,
  edits,
  selection_after?
)

reveal_range(document_ref, expected_revision?, range)
```

All edits:

- valid UTF-8 source offsets;
- revision checked immediately before apply;
- one existing editor transaction/Undo where appropriate;
- stale → typed error;
- no automatic rebase arbitrary plugin edits.

## 9.5. `metadata`

P2A minimum:

```text
get(file_ref) -> MetadataSnapshot
resolve_link(...)
```

`MetadataSnapshot` carries `SourceVersion` + `metadata_generation`.

For open document:

- authority = current editor source;
- if parser/metadata snapshot lags current revision, host returns explicit stale/not-ready relation, not silently mismatched ranges.

## 9.6. Frontmatter mutation sub-capability

Direction accepted:

```text
frontmatter_snapshot(file_ref)
frontmatter_apply_patch(expected_source_version, ops)
```

Candidate ops:

```text
set_path(path, value)
delete_path(path)
```

But public freeze is blocked on Frontmatter Mutation Spike.

Initial host must prefer typed `UnsupportedFrontmatterShape` over lossy whole-YAML rewrite.

## 9.7. `workspace`

Foundation remains one editor pane:

```text
active_file()
open_file(file_ref, optional_range)
reveal_file(file_ref)
layout_ready()
```

No generic split/floating leaf tree.

## 9.8. `events`

Low-frequency typed events first:

```text
vault.ready
file.created
file.renamed
file.deleted
file.changed
metadata.changed
workspace.active_file_changed
document.saved
resync_required
```

Envelope:

```text
PluginEvent {
  event_generation
  kind
  file_ref?
  source_version?
  origin
  coalesced
}
```

Rules:

- best-effort observation;
- bounded/coalesced delivery;
- own-origin suppression option;
- stateful plugin can rebuild from current snapshots;
- no event becomes filesystem truth.

High-frequency selection/editor change events wait for evidence.

## 9.9. `ui`

P2A finite surface:

```text
notice
confirm
prompt_text
choose
progress
context action
declarative settings
```

No literal status-bar ecosystem, arbitrary ribbon layout or custom view tree.

Persistent list/table UI = P2B.

---

# 10. Version and lifetime semantics

## 10.1. SourceVersion

```text
OpenDocument {
  document_ref,
  revision
}

ClosedFile {
  fingerprint
}
```

This is the common stale-safety vocabulary for snapshots/ranges.

## 10.2. MutationToken

Conceptual bridge:

```text
open document → expected revision
closed file   → expected content fingerprint
```

Token:

- opaque to guest;
- single-use;
- session-scoped;
- finite lifetime;
- invalidated on vault close/switch;
- commit follows existing editor/save/domain path.

## 10.3. Metadata range validity

A metadata source range is valid only against the exact `source_version` returned with it.

Any batch/edit derived from metadata ranges must carry the matching expected version.

## 10.4. Durable storage identity

Plugin may persist:

- normalized vault-relative path;
- semantic link target;
- plugin-owned stable IDs;
- user configuration.

Plugin must not persist:

- `FileId`/`DocumentId` runtime identities;
- MutationToken;
- query cursor;
- UI/progress handle.

---

# 11. Dynamic commands and foreground performance

## 11.1. Why dynamic commands are worth the surface

QuickAdd and Templater-class workflows derive command set from user configuration. Forcing one generic `Run...` command would materially reduce workflow portability and drive private escape hatches.

Whole-set replacement solves this without live UI callbacks.

## 11.2. Predicate policy

Native dynamic/static command predicate is declarative and host-evaluable.

Examples:

```text
active_document
selection_nonempty
writable_document
file_kind == markdown
capability_available
```

No synchronous guest call from:

- command palette open;
- palette filtering;
- key processing;
- render frame.

## 11.3. Obsidian `checkCallback` / `editorCheckCallback`

JS façade options:

1. recognize/map simple state checks;
2. use asynchronously precomputed/cached state with generation if safe;
3. classify arbitrary checks degraded/unsupported.

Never block interactive path on QuickJS.

---

# 12. Storage semantics

## 12.1. Native default

```text
vault-scoped durable config/settings
```

Stored in app support, not inside `.obsidian` and not required metadata inside user vault.

## 12.2. JS mapping

`Plugin.loadData/saveData` maps to same vault-scoped plugin storage.

This intentionally preserves “per current vault” behavior without writing to Obsidian config directory.

## 12.3. Future scopes

Only after evidence:

- app-global settings;
- larger rebuildable/evictable plugin cache.

These are distinct semantics/quotas, not hidden expansion of P2A storage.

---

# 13. Frontmatter/source-fidelity contract

## 13.1. Why v1 needed correction

Logical map → generic YAML serialization can alter unrelated source:

- ordering;
- quoting;
- comments;
- whitespace;
- block scalars;
- anchors/aliases.

That violates foundation principle “source bytes are authority” and creates a second Markdown/YAML rewrite system.

## 13.2. Native direction

Use semantic patch operations against exact `SourceVersion`.

Host edits only confident frontmatter ranges. If it cannot preserve source according to accepted policy, mutation fails diagnostically.

## 13.3. JS `FileManager.processFrontMatter`

Compatibility flow:

```text
host gets authoritative frontmatter snapshot + version
→ JS callback mutates cloned logical object
→ host diffs old/new logical state
→ convert to supported source-preserving patch
→ guarded commit
```

If diff cannot be represented safely:

```text
UnsupportedFrontmatterShape / degraded compatibility
```

No C0 claim until fixtures cover complex YAML and real plugin scenarios.

---

# 14. Event semantics

## 14.1. Provenance

`origin` distinguishes user/system/external/plugin writes and prevents easy feedback loops.

## 14.2. Coalescing

High-frequency repeated `file.changed`/`metadata.changed` can coalesce to latest state.

If plugin needs exact intermediate history, P2A event stream is the wrong abstraction.

## 14.3. Overflow

Bounded queue overflow never allocates unbounded memory.

When dropped/coalesced events make incremental state uncertain:

```text
resync_required
```

Plugin must rebuild from current snapshots.

## 14.4. Ordering

Per-plugin ordering must be defined by P2A topology ADR. Global total order across every subsystem is not promised unless implementation evidence makes it cheap.

---

# 15. Native settings schema

## 15.1. InkVault native schema

Good first-party finite controls:

```text
text
textarea
number
toggle
dropdown
slider
file/folder reference
secret-reference only after P2C
group
list/page if host-owned and bounded
validation
host-evaluable visible/disabled predicates
button/action
```

Host owns rendering, focus/accessibility, persistence integration.

Plugin receives values/events, not widget pointers.

## 15.2. Obsidian declarative settings classification

### Green

- primitive controls;
- string descriptions;
- static groups/pages;
- ordinary validation;
- simple host-evaluable visibility.

### Yellow

- action callbacks;
- dynamic lists;
- file/folder filters;
- plugin-driven page state;
- predicates requiring plugin state.

May require bounded host callback and explicit runtime tests.

### Red/degraded

- `DocumentFragment` descriptions that require DOM;
- custom imperative `render`;
- arbitrary `SettingPage` DOM;
- CSS/layout manipulation.

## 15.3. Legacy `Setting` builder

A narrow virtual builder remains a possible P3 compatibility tool, but only if corpus proves it worthwhile. It must accumulate host `SettingSpec`, not create DOM.

---

# 16. Obsidian JS compatibility profile

## 16.1. Identity

Reference profile should be explicit, e.g.:

```text
inkvault-obsidian-public-api/0.1
reference types: obsidian-api 1.13.2
```

Do not say “Obsidian 1.13 compatible” when only a public API subset is implemented.

## 16.2. `Plugin`

High-value target:

- `onload/onunload`;
- `addCommand/removeCommand` through bounded registration plan;
- `registerEvent`;
- bounded `registerInterval` only if scheduler policy allows;
- `loadData/saveData`;
- settings registration;
- basic action/ribbon request mapped to host action where practical.

Not target:

- DOM events;
- arbitrary views;
- CM extensions;
- DOM Markdown processors.

## 16.3. `App`

Supported facades only:

```text
app.vault
app.metadataCache
app.fileManager
app.workspace
app.secretStorage   # P2C only
```

Private plugin registry is not exposed.

## 16.4. `Vault`

Candidate high-value subset:

- file/folder lookup;
- Markdown/all tracked file enumeration as supported by InkVault model;
- read/cachedRead;
- create/createFolder;
- rename;
- trash;
- `process` guarded mapping.

Permanent delete is not added just for compatibility.

APIs with weaker replacement semantics than native InkVault surface must never bypass save/conflict/domain paths; exact C0/C1 status depends on scenario conformance.

## 16.5. `FileManager`

Target semantic helpers where existing domain has equivalent behavior.

`processFrontMatter` is conditional on source-preserving patch representability.

## 16.6. `MetadataCache`

Target:

- file metadata snapshot;
- tags/headings/links/frontmatter/tasks where available;
- link resolution;
- changed events.

No undocumented cache object parity.

## 16.7. `Editor`

Target high-level operations only.

Editor proxy obtained for a callback/context is associated with a specific revision. Mutation after source changes may return stale rather than silently apply to new selection/content.

Explicit unsupported:

```text
editor.cm
registerEditorExtension
raw CM6 state/extensions
```

## 16.8. `Workspace`

Synthetic single-pane mapping:

- active file;
- layout-ready;
- open/reveal file;
- active-file-like event.

Split/floating/window leaf requests degrade or fail diagnostically; foundation does not change.

## 16.9. Notices/prompts/suggest

Narrow host-rendered mapping is reasonable.

Generic Modal DOM layout is not supported.

## 16.10. `requestUrl` / `SecretStorage`

Only after P2C grants.

## 16.11. `DataAdapter`

### Scanner first

Count separately:

```text
app.vault.adapter
DataAdapter methods
FileSystemAdapter/getBasePath
Vault.configDir
binary operations
hidden/config folder access
```

### Candidate safe subset

If repeated high-value evidence exists, JS façade may map relative-vault operations to existing host services.

### Explicit red subset

- `getBasePath/getFullPath/getFilePath` if they expose native paths;
- static local file helpers;
- arbitrary `.obsidian` access;
- path escape;
- generic binary filesystem authority unless separately justified.

No `DataAdapter` clone in native WIT.

---

# 17. Imported user-code policy

Plugin bundle execution and plugin-triggered execution of code stored in user vault are different trust boundaries.

Initial rule:

> Obsidian-imported or native plugin does not automatically gain authority to load/eval arbitrary JS from vault notes/files.

Templater-like user-code mode, if ever added, requires:

- explicit separate capability/setting;
- clear warning/provenance;
- same or stricter runtime limits;
- no implicit system command authority;
- no privilege inheritance from mere `vault.read`.

Native templating can still support safe built-in functions/language without this feature.

---

# 18. Compatibility scanner and evidence

## 18.1. Static scanner implementation

Use mature ECMAScript parser, not regex-only grep.

Analyze:

- imports/requires;
- member accesses to public API;
- DOM/global usage;
- CM6 imports/registerEditorExtension;
- Node/Electron/process/fs;
- dynamic commands;
- settings definitions and imperative hooks;
- `DataAdapter`/`FileSystemAdapter`/`configDir`;
- binary/untracked file operations;
- user-code eval/load patterns;
- custom views/Markdown processors;
- requestUrl/secrets/network patterns.

Exact parser library is implementation choice after dependency review.

## 18.2. Static result is not conformance

Scanner output:

```text
static_supported_calls
static_degraded_calls
static_blockers
untested_flags
required_capability_candidates
```

It does not yield C0 alone.

## 18.3. Runtime scenario report

Per pinned plugin version/hash:

```text
tested_workflows[]
supported_calls[]
degraded_calls[]
unsupported_calls[]
capabilities[]
latency/fault summary
```

C0/C1 requires meaningful workflows, not “plugin loaded without error”.

## 18.4. Diagnostics privacy

Compatibility instrumentation remains local diagnostics by default.

Never log note bodies/query content/secrets. No upload/network telemetry without separate privacy/product ADR.

---

# 19. P2B Data profile — deferred until dogfood proves need

## 19.1. Do not build Dataview engine

Host may expose normalized metadata and bounded query/paging. Plugin owns its domain/query language.

No SQL/DQL/plugin-defined index extensions as general platform.

## 19.2. Metadata backend spike

Compare:

### A. Paged metadata snapshots

Cheapest lifecycle; plugins perform own filtering.

### B. Reuse existing derived SQLite/cache machinery

Attractive if it can stay rebuildable/background-owned/versioned and respect crate dependency boundaries.

### C. Separate in-memory catalog

Only if A/B fail measured latency/complexity requirements.

No choice before benchmark.

## 19.3. Open-document overlay

Whole-vault derived cache cannot be sole truth for dirty open note. Host must overlay current editor source/version or return explicit lag state.

## 19.4. Collection ABI

Do not ship unbounded:

```text
CollectionSpec { items[] }
```

Candidate:

```text
open_collection() -> schema + first_page + cursor?
collection_page(cursor, limit)
```

or host-managed stable-ID patches.

GPUI List/virtualization should render pages; plugin does not create widget objects.

## 19.5. First renderers

Only:

```text
list
table
```

Board/calendar later after repeated blockers.

## 19.6. Suggestions

Separate latency spike:

- host owns trigger detection;
- bounded async request;
- generation/stale suppression;
- never guest on key event path.

---

# 20. P2C privileged integrations

P2C is a separate security release, not “four more API methods”.

## 20.1. HTTP

Need:

- explicit grant;
- domain/local-network policy;
- redirect policy;
- request/response byte caps;
- timeout/cancellation;
- SSRF analysis;
- no raw sockets.

## 20.2. Secrets

Named host-owned secrets; settings store reference, not secret value.

Potential future improvement: host can inject secret into approved request without exposing raw value to guest.

## 20.3. External files/directories

User chooser → opaque revocable grant → bounded read/enumerate. No raw global filesystem.

## 20.4. Scheduler

Declared jobs, minimum cadence, bounded runtime/queue, lifecycle pause/cancel. No arbitrary resident thread.

## 20.5. Capability composition

Permission UX must consider combinations:

```text
vault.read + network.http
secrets.use + network.http
external-files.read + network.http
```

Each capability being “safe alone” is insufficient; composition can create data-exfiltration authority.

---

# 21. Implementation sequence and gates

This sequence is subordinate to plugin foundation P0/P1.

## O0 — corpus/scanner

Can run before runtime activation.

Deliver:

- pinned corpus;
- AST scanner;
- settings Green/Yellow/Red counts;
- dynamic command count;
- DataAdapter/FileSystemAdapter/configDir count;
- binary/untracked file count;
- user-code eval/load count;
- provisional workflow score.

## P0 — existing runtime activation ADR

Unchanged from plugin foundation.

If DEFER/REJECT, this document remains useful API/corpus research, but no community runtime is implied.

## P1 — existing bundled `DocumentTransform`

Cleanup remains pure conformance workload.

## P2A-0 — Host-Call Topology Spike

Must PASS before public Automation ABI.

## P2A-0b — Frontmatter Mutation Spike

Can run in parallel; frontmatter write sub-capability does not freeze before it passes.

## P2A-1 — native Automation profile + five ports

Ports:

1. **Quick Capture** — prompt/choose + create/append + dynamic commands if user config requires;
2. **Markdown Linter** — transform/events/settings;
3. **Tag Rename** — versioned metadata + guarded multi-file edits;
4. **Recent Notes** — active-file events + vault-scoped storage + `choose` navigation; persistent sidebar deliberately not required in P2A;
5. **Frontmatter Helper** — only supported source-preserving patch subset.

Pass conditions:

- no private GPUI/core escape;
- no persisted session IDs;
- no unguarded mutation;
- no whole-vault rescan per event;
- no custom UI escape;
- all ports use public-shaped API suitable for third-party docs;
- one waiting plugin cannot block all plugins.

## P2B — data ports

Dogfood:

- Tasks-lite;
- Dataview-lite;
- TaskNotes-lite dashboard.

Only after these ports choose metadata backend, collection paging and suggestion service.

## P2C — privileged ports

Importer-like + simple HTTP integration after separate security ADR.

## P3A — JS scanner/facade

Implement only corpus-proven green/high-payoff public subset.

## P3B — QuickJS topology benchmark

Compare in-WASM vs out-of-process with representative plugins.

## P3C — first published compatibility profile

Only after:

- legal review;
- package/runtime security gates;
- scenario reports;
- crash-loop recovery;
- user-visible degraded/unsupported diagnostics.

---

# 22. Acceptance criteria

## 22.1. Architecture

- one semantic authority for native + JS;
- app-level host owns product semantics;
- `plugin-runtime` owns runtime mechanics only;
- no GPUI/floem/tree-sitter/SQLite handles cross guest boundary;
- no second save/mutation/event truth model;
- no plugin call blocks foreground;
- no generic DOM/CM6/Node layer.

## 22.2. P2A safety

- every document edit revision-guarded;
- every closed-file mutation fingerprint/token guarded;
- metadata ranges versioned;
- handle lifetimes explicit;
- events have provenance/coalescing/resync;
- dynamic commands bounded;
- storage vault-scoped and quota-limited;
- path/symlink/.obsidian/.git policies inherited from handbook.

## 22.3. Native coverage

- corpus frozen before scoring;
- hard non-goals/workflows/weights frozen before implementation score;
- Total + Eligible + per-plugin results published internally;
- equal + popularity-smoothed views available;
- `EligibleWorkflowCoverage >= 80%` before claiming engineering target met;
- at least 5 representative native ports without private escapes.

## 22.4. JS compatibility

- profile references exact public API version;
- plugin id/version/hash pinned;
- C0–C4 based on tested workflows;
- unsupported DOM/CM6/Node calls fail diagnostically;
- `Vault.process`/frontmatter semantic differences documented;
- no claim of full Obsidian app parity.

## 22.5. Small-team maintainability

- one runtime crate initially;
- no browser engine;
- no second editor;
- no generic database platform;
- no arbitrary widget SDK;
- no Node compatibility layer;
- no marketplace in same milestone;
- new capability requires repeated corpus blocker or exceptional high-value use case.

---

# 23. Risks and fallbacks

## RISK-1 — Interactive host RPC becomes platform inside platform

Mitigation: P2A topology spike; per-plugin ordering; no lock across guest; finite effects/UI; no global serial wait on user interaction.

Fallback: keep native public surface one-shot/command-oriented longer and defer interactive capabilities.

## RISK-2 — Compatibility maintenance treadmill

Mitigation: versioned public subset + pinned corpus + scenario reports. Never promise generic “Obsidian compatible”.

Fallback: native ports remain primary path; P3 can DEFER.

## RISK-3 — Metadata becomes second index product

Mitigation: P2B benchmark; prefer paged snapshots/reuse existing derived machinery before new subsystem.

Fallback: plugin-side filtering over bounded pages.

## RISK-4 — Declarative UI creep

Mitigation: add repeated finite primitives only; list/table first.

Fallback: UI-heavy plugins remain C2/C3 or get native bespoke product feature, not generic plugin DOM.

## RISK-5 — YAML fidelity is deceptively expensive

Mitigation: source-preserving patch subset + typed unsupported complex cases + fixtures.

Fallback: read-only frontmatter in P2A until mutation spike passes.

## RISK-6 — Privileged capabilities create security product

Mitigation: separate P2C ADR; composition-aware permissions; no raw fs/process/sockets.

Fallback: omit P2C while Automation API ships.

## RISK-7 — Arbitrary vault JS silently expands trust

Mitigation: separate capability; no automatic user-code execution.

Fallback: safe template language/functions only.

## RISK-8 — 80% metric becomes marketing debt

Mitigation: engineering-only wording + auditable denominator + Total/Eligible distinction + per-plugin scenario data.

---

# 24. Handbook delta after acceptance/activation

Этот research сам handbook не меняет. После соответствующих PASS ADR/implementation evidence handbook должен получить delta минимум в следующих местах.

## §2 Scope

- activated native plugin platform только если P0 PASS;
- P2A Automation profile как optional subsystem;
- DOM/CM6/Node/private internals remain explicit non-goals;
- P2B/P2C/P3 остаются separately gated.

## §5 Repository/dependencies

- `crates/plugin-runtime` runtime/protocol only;
- semantic host modules under `app`;
- no crate per capability without real pressure.

## Document/editor section

- generic revision-guarded plugin edit transaction;
- `SourceVersion`/DocumentContext semantics;
- no persistent runtime document identity.

## Vault/save section

- MutationToken / expected revision/fingerprint bridge;
- plugin writes use existing domain/save path;
- file/path safety inherited unchanged.

## Metadata section

- versioned snapshot/range validity;
- open dirty document authority/lag behavior.

## Concurrency section

- selected P2A host-call topology;
- per-plugin ordering;
- bounded queues/cancellation;
- no foreground guest waits.

## Plugin API section

- profile version negotiation;
- dynamic command lifecycle;
- storage scope/quota;
- event envelope/resync;
- finite UI/settings;
- typed unsupported/stale/capability errors.

## Diagnostics/privacy

- local compatibility metrics only by default;
- no note content/secrets/automatic upload.

---

# 25. Decision matrix v2

| Question | Decision v2 | Confidence |
|---|---|---|
| Goal = 80% unchanged bundles | **No** | High |
| Goal = ≥80% auditable eligible workflow coverage | **Yes, engineering target** | High |
| Direct JS metric separate | **Yes, C0–C4 scenario-based** | High |
| One semantic authority | **Yes** | High |
| Clone Obsidian classes into native WIT | **No** | High |
| P0 activation gate remains | **Yes** | High |
| P2A before host-call spike | **No** | High |
| Global serial worker acceptable forever | **No** | High |
| All editor writes revision-guarded | **Yes** | High |
| Metadata ranges versioned | **Yes** | High |
| Runtime IDs durable | **No** | High |
| Dynamic commands | **Yes, bounded whole-set** | High |
| Guest callback on command-palette path | **No** | High |
| Storage default | **Vault-scoped small durable config** | High |
| Frontmatter whole-map reserialize | **No** | High |
| Frontmatter patch exact subset | **Spike required** | High |
| Events as durable log | **No; best-effort + resync** | High |
| AST scanner | **Yes** | High |
| Specific JS parser crate | **Not fixed yet** | High |
| Metadata backend = in-memory | **Not fixed** | High |
| Reuse existing derived cache | **Preferred candidate, benchmark first** | Medium/High |
| DataAdapter in native WIT | **No** | High |
| Safe DataAdapter in JS façade | **Scanner-gated candidate** | High |
| FileSystemAdapter/getBasePath | **Unsupported** | High |
| `Vault.process` exact parity assumed | **No** | High |
| Declarative settings automatically green | **No** | High |
| Native declarative settings | **Yes** | High |
| P2A persistent list/table view | **No** | High |
| P2B list/table | **Candidate after data dogfood** | High |
| Collection unbounded items array | **No** | High |
| Network/secrets/external/scheduler | **P2C only** | High |
| Generic process exec | **No** | High |
| Arbitrary vault JS automatic | **No** | High |
| QuickJS topology | **P3 benchmark** | High |
| JS fallback required for native platform success | **No** | High |
| Legal review before black-box parity/marketing | **Yes** | High |

---

# 26. Final disposition

## KEEP

- workflow compatibility over bundle compatibility;
- native InkVault-shaped API;
- one semantic authority for WIT + JS;
- P0 activation gate and P1 pure transform;
- hard no DOM/CM6/Node/process;
- revision/fingerprint mutation authority;
- semantic metadata/editor/workspace abstractions;
- staged P2A/P2B/P2C/P3;
- finite host-rendered UI;
- scanner + representative native ports;
- separate legal/security decisions.

## CHANGE

- add P2A host-call topology gate;
- revision-guard all document writes;
- version metadata snapshots/ranges;
- define handle/token lifetime;
- keep semantic host implementation in app/domain side;
- add bounded dynamic commands;
- host-evaluable command predicates;
- vault-scope storage;
- source-preserving frontmatter patch policy;
- event provenance/resync;
- settings Green/Yellow/Red classification;
- AST scanner + scenario evidence;
- harder-to-game 80% methodology;
- do not preselect metadata backend;
- evaluate safe DataAdapter only in JS façade;
- narrow P2A UI;
- separate arbitrary user JS trust boundary;
- paginate P2B collections.

## VERIFY / UNKNOWN

- measured ≥80% coverage on frozen corpus;
- exact P2A async/continuation model;
- frontmatter supported YAML subset;
- metadata backend;
- DataAdapter real corpus payoff;
- exact `Vault.process`/`processFrontMatter` C0 parity;
- binary/untracked-file demand;
- QuickJS topology;
- licensing/legal status of individual ports.

## Separate spikes/supplements

- P0 runtime activation;
- P2A host-call topology;
- frontmatter source-preserving mutation;
- O0 corpus/AST scanner;
- P2B metadata/collection ABI;
- P2C privileged security;
- P3 QuickJS benchmark;
- legal compatibility review.

---

# Appendix A — Primary source basis

## Project sources

- `inkvault-implementation-foundation-handbook-v1.md`
- `inkvault-plugins-markdown-cleanup-supplement-v2.md`
- `inkvault-obsidian-api-compatibility-supplement-v1.md`
- `inkvault-obsidian-api-compatibility-review-v1.md`

## Obsidian public API / docs rechecked 2026-09-06

- Official API repository: `https://github.com/obsidianmd/obsidian-api`
- Package manifest: `https://raw.githubusercontent.com/obsidianmd/obsidian-api/master/package.json`
- Type definitions: `https://raw.githubusercontent.com/obsidianmd/obsidian-api/master/obsidian.d.ts`
- Declarative settings migration: `https://docs.obsidian.md/plugins/guides/migrate-declarative-settings`
- Vault / `Vault.process`: `https://docs.obsidian.md/Plugins/Vault`
- `requestUrl`: `https://docs.obsidian.md/Reference/TypeScript%20API/requestUrl`
- Secret storage: `https://docs.obsidian.md/plugins/guides/secret-storage`
- Terms: `https://obsidian.md/terms`

## Representative plugin evidence

- Templater current settings/source: `https://github.com/SilentVoid13/Templater/blob/master/src/settings/Settings.ts`
- Templater docs: `https://github.com/SilentVoid13/Templater/blob/master/docs/src/settings.md`
- Additional representative sources from v1: Dataview, Tasks/TaskNotes, Calendar, Recent Files, Linter, Obsidian Git, Tag Wrangler.

---

# Appendix B — Evidence quality rules

1. Public Obsidian API/types prove available documented surface, not actual usage frequency.
2. Individual plugin source proves behavior only for inspected version/commit; O0 must pin versions/hashes.
3. Download counters are moving activity/popularity proxies, not active-user counts.
4. Static scan is advisory architecture evidence, not runtime conformance.
5. Source-compatible appearance is not semantic parity; scenario tests decide C0/C1.
6. LLM-assisted rewrites reduce engineering cost but do not remove source-license obligations.
7. No legal conclusion is made by this research.

